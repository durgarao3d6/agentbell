//! Mutual proof of possession over an already selected integration credential.
//! OS peer authorization and credential provisioning are separate prerequisites.
use crate::keys::{connection_keys, nonce, DirectionalKeys, Nonce};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::{io, time::Duration};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    time::timeout,
};

const DEADLINE: Duration = Duration::from_secs(3);
const VERSION: u8 = 1;

fn proof(root: &[u8; 32], client: &Nonce, server: &Nonce, role: &[u8]) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(root).expect("valid HMAC key length");
    mac.update(b"AgentBell/handshake/v1\0");
    mac.update(&[VERSION]);
    mac.update(client);
    mac.update(server);
    mac.update(role);
    mac
}

fn verify(
    root: &[u8; 32],
    client: &Nonce,
    server: &Nonce,
    role: &[u8],
    tag: &[u8; 32],
) -> io::Result<()> {
    proof(root, client, server, role)
        .verify_slice(tag)
        .map_err(|_| io::Error::new(io::ErrorKind::PermissionDenied, "authentication failed"))
}

pub async fn client(
    stream: &mut (impl AsyncRead + AsyncWrite + Unpin),
    root: &[u8; 32],
) -> io::Result<DirectionalKeys> {
    timeout(DEADLINE, async {
        let c = nonce()?;
        stream.write_u8(VERSION).await?;
        stream.write_all(&c).await?;
        stream.flush().await?;
        let mut s = [0; 32];
        let mut tag = [0; 32];
        stream.read_exact(&mut s).await?;
        stream.read_exact(&mut tag).await?;
        let keys = connection_keys(root, &c, &s)?;
        verify(root, &c, &s, b"server", &tag)?;
        stream
            .write_all(&proof(root, &c, &s, b"client").finalize().into_bytes())
            .await?;
        stream.flush().await?;
        Ok(keys)
    })
    .await
    .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "handshake deadline"))?
}

pub async fn server(
    stream: &mut (impl AsyncRead + AsyncWrite + Unpin),
    root: &[u8; 32],
) -> io::Result<DirectionalKeys> {
    server_checked(stream, root, |_| Ok(())).await
}

pub(crate) async fn server_checked<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    root: &[u8; 32],
    verify_peer: impl FnOnce(&S) -> io::Result<()>,
) -> io::Result<DirectionalKeys> {
    timeout(DEADLINE, async {
        if stream.read_u8().await? != VERSION {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unsupported handshake",
            ));
        }
        let mut c = [0; 32];
        stream.read_exact(&mut c).await?;
        verify_peer(stream)?;
        let s = nonce()?;
        let keys = connection_keys(root, &c, &s)?;
        stream.write_all(&s).await?;
        stream
            .write_all(&proof(root, &c, &s, b"server").finalize().into_bytes())
            .await?;
        stream.flush().await?;
        let mut tag = [0; 32];
        stream.read_exact(&mut tag).await?;
        verify(root, &c, &s, b"client", &tag)?;
        Ok(keys)
    })
    .await
    .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "handshake deadline"))?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn peers_agree_on_fresh_keys() {
        let (mut a, mut b) = tokio::io::duplex(256);
        let (x, y) = tokio::join!(client(&mut a, &[7; 32]), server(&mut b, &[7; 32]));
        let (x, y) = (x.unwrap(), y.unwrap());
        assert_eq!(*x.request, *y.request);
        assert_eq!(*x.response, *y.response);
        assert_ne!(*x.request, *x.response);
    }
    #[tokio::test]
    async fn wrong_root_rejected() {
        let (mut a, mut b) = tokio::io::duplex(256);
        let attempt = async move { client(&mut a, &[7; 32]).await };
        let (x, y) = tokio::join!(attempt, server(&mut b, &[8; 32]));
        assert_eq!(x.err().unwrap().kind(), io::ErrorKind::PermissionDenied);
        assert!(y.is_err());
    }
    #[test]
    fn replay_and_reflection_rejected() {
        let tag: [u8; 32] = proof(&[7; 32], &[1; 32], &[2; 32], b"client")
            .finalize()
            .into_bytes()
            .into();
        assert!(verify(&[7; 32], &[1; 32], &[2; 32], b"client", &tag).is_ok());
        assert!(verify(&[7; 32], &[1; 32], &[3; 32], b"client", &tag).is_err());
        assert!(verify(&[7; 32], &[1; 32], &[2; 32], b"server", &tag).is_err());
    }
    #[tokio::test]
    async fn stalled_peer_rejected() {
        let (_a, mut b) = tokio::io::duplex(256);
        assert_eq!(
            server(&mut b, &[7; 32]).await.err().unwrap().kind(),
            io::ErrorKind::TimedOut
        );
    }
}
