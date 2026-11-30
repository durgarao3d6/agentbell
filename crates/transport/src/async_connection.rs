//! Bounded asynchronous I/O for an already authorized stream.
//! This module does not create a listener or authenticate OS peers.
use crate::{checked_length, connection::AuthorizedConnection};
#[cfg(any(windows, test))]
use crate::{client, handshake};
use agentbell_persistence::Store;
use std::{io, time::Duration};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    time::timeout,
};

const IO_DEADLINE: Duration = Duration::from_secs(3);

async fn read_request(stream: &mut (impl AsyncRead + Unpin)) -> io::Result<Vec<u8>> {
    timeout(IO_DEADLINE, async {
        let mut prefix = [0; 4];
        stream.read_exact(&mut prefix).await?;
        let size = checked_length(u32::from_be_bytes(prefix) as usize)?;
        let mut frame = vec![0; size];
        stream.read_exact(&mut frame).await?;
        Ok(frame)
    })
    .await
    .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "request deadline"))?
}

async fn write_response(stream: &mut (impl AsyncWrite + Unpin), frame: &[u8]) -> io::Result<()> {
    let size = checked_length(frame.len())?;
    timeout(IO_DEADLINE, async {
        stream.write_all(&(size as u32).to_be_bytes()).await?;
        stream.write_all(frame).await?;
        stream.flush().await
    })
    .await
    .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "response deadline"))?
}

/// Authenticate the server before sending the event and return a verified receipt.
#[cfg(any(windows, test))]
pub(crate) async fn exchange(
    mut stream: impl AsyncRead + AsyncWrite + Unpin,
    root: &[u8; 32],
    body: &[u8],
) -> io::Result<client::Receipt> {
    let keys = handshake::client(&mut stream, root).await?;
    let (frame, pending) = client::prepare(*keys.request, *keys.response, body)?;
    write_response(&mut stream, &frame).await?;
    pending.verify(&read_request(&mut stream).await?)
}

/// Own the stream and connection; neither can be reused after an error.
/// The caller must authorize the peer, provision fresh keys, and bound
/// concurrent calls. SQLite runs on a blocking worker, not the async reactor.
/// A lost response does not imply rollback; retry using the same delivery ID.
pub async fn serve(
    mut stream: impl AsyncRead + AsyncWrite + Unpin,
    mut connection: AuthorizedConnection,
    mut store: Store,
) -> io::Result<Store> {
    let request = read_request(&mut stream).await?;
    let (store, response) = tokio::task::spawn_blocking(move || {
        let response = connection.respond(&request, &mut store)?;
        Ok::<_, io::Error>((store, response))
    })
    .await
    .map_err(|_| io::Error::other("storage worker failed"))??;
    write_response(&mut stream, &response).await?;
    Ok(store)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::{prepare, Receipt};
    use agentbell_domain::event::{Agent, Source};
    use std::path::Path;

    #[tokio::test]
    async fn wrong_server_root_gets_no_event() {
        let (client, mut server) = tokio::io::duplex(256);
        let peer = async {
            assert!(handshake::server(&mut server, &[8; 32]).await.is_err());
            assert_eq!(server.read(&mut [0]).await.unwrap(), 0);
        };
        let (result, ()) = tokio::join!(exchange(client, &[7; 32], b"event"), peer);
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
    }

    #[tokio::test]
    async fn round_trip() {
        let (mut client, server) = tokio::io::duplex(4096);
        let body = br#"{"delivery_id":"e1","hook":"Stop","payload":"{\"session_id\":\"s1\",\"hook_event_name\":\"Stop\"}"}"#;
        let (frame, pending) = prepare([1; 32], [2; 32], body).unwrap();
        let connection =
            AuthorizedConnection::new([1; 32], [2; 32], Agent::Codex, Source::Cli).unwrap();
        let store = Store::open(Path::new(":memory:")).unwrap();
        let exchange = async {
            write_response(&mut client, &frame).await.unwrap();
            let reply = read_request(&mut client).await.unwrap();
            assert_eq!(pending.verify(&reply).unwrap(), Receipt::Recorded);
        };
        let (result, ()) = tokio::join!(serve(server, connection, store), exchange);
        assert_eq!(result.unwrap().sessions().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn lost_receipt_can_be_retried_after_reopen() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let directory = std::env::temp_dir().join(format!(
            "agentbell-retry-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&directory).unwrap();
        let path = directory.join("journal.sqlite3");
        let body = br#"{"delivery_id":"e1","hook":"Stop","payload":"{\"session_id\":\"s1\",\"hook_event_name\":\"Stop\"}"}"#;
        let (mut client, server) = tokio::io::duplex(4096);
        let (frame, _) = prepare([1; 32], [2; 32], body).unwrap();
        write_response(&mut client, &frame).await.unwrap();
        drop(client);
        let connection =
            AuthorizedConnection::new([1; 32], [2; 32], Agent::Codex, Source::Cli).unwrap();
        let store = Store::open(&path).unwrap();
        assert!(serve(server, connection, store).await.is_err());
        let store = Store::open(&path).unwrap();
        assert_eq!(store.sessions().unwrap().len(), 1);
        let (mut client, server) = tokio::io::duplex(4096);
        let (frame, pending) = prepare([3; 32], [4; 32], body).unwrap();
        let connection =
            AuthorizedConnection::new([3; 32], [4; 32], Agent::Codex, Source::Cli).unwrap();
        let exchange = async {
            write_response(&mut client, &frame).await.unwrap();
            let reply = read_request(&mut client).await.unwrap();
            assert_eq!(pending.verify(&reply).unwrap(), Receipt::Duplicate);
        };
        let (result, ()) = tokio::join!(serve(server, connection, store), exchange);
        let store = result.unwrap();
        assert_eq!(store.sessions().unwrap()[0].sequence(), 1);
        drop(store);
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[tokio::test]
    async fn rejects_oversized_prefix_and_truncation() {
        let (mut client, mut server) = tokio::io::duplex(64);
        client.write_all(&u32::MAX.to_be_bytes()).await.unwrap();
        assert_eq!(
            read_request(&mut server).await.unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        let (mut client, mut server) = tokio::io::duplex(64);
        client.write_all(&45u32.to_be_bytes()).await.unwrap();
        drop(client);
        assert_eq!(
            read_request(&mut server).await.unwrap_err().kind(),
            io::ErrorKind::UnexpectedEof
        );
    }

    #[tokio::test]
    async fn stalled_peer_times_out() {
        let (_client, mut server) = tokio::io::duplex(64);
        assert_eq!(
            read_request(&mut server).await.unwrap_err().kind(),
            io::ErrorKind::TimedOut
        );
    }
}
