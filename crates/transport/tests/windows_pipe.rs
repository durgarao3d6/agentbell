#![cfg(windows)]
// Test-only listener. Default Windows ACL is NOT a production security policy.
use agentbell_transport::{handshake, keys::nonce};
use tokio::{net::windows::named_pipe::{ClientOptions, ServerOptions}, time::timeout};
use std::{fmt::Write, time::Duration};

#[tokio::test]
async fn real_local_pipe_mutual_authentication() {
    let mut suffix = String::new();
    for byte in nonce().unwrap() {
        write!(&mut suffix, "{byte:02x}").unwrap();
    }
    let path = format!(r"\\.\pipe\AgentBell-test-{}", suffix);
    let mut server = ServerOptions::new()
        .first_pipe_instance(true)
        .reject_remote_clients(true)
        .create(&path).unwrap();
    let mut client = ClientOptions::new()
        .security_qos_flags(0x0010_0000)
        .open(&path).unwrap();
    let root = nonce().unwrap();
    let exchange = async {
        server.connect().await.unwrap();
        handshake::server(&mut server,&root).await.unwrap()
    };
    let (server_keys,client_keys) = timeout(Duration::from_secs(5),async {
        tokio::join!(exchange,handshake::client(&mut client,&root))
    }).await.unwrap();
    let client_keys = client_keys.unwrap();
    assert_eq!(*server_keys.request,*client_keys.request);
    assert_eq!(*server_keys.response,*client_keys.response);
}

#[tokio::test]
async fn authenticated_exchange_persists_one_event() {
    use agentbell_domain::event::{Agent, Source};
    use agentbell_persistence::Store;
    use agentbell_transport::{async_connection, client::Receipt, connection::AuthorizedConnection, windows};
    use std::path::Path;

    let mut instance = String::new();
    for byte in &nonce().unwrap()[..16] {
        write!(&mut instance, "{byte:02x}").unwrap();
    }
    let pipe = windows::bind_local(&instance).unwrap();
    assert!(windows::bind_local(&instance).is_err());
    let root = nonce().unwrap();
    let server = async {
        let (pipe, keys) = windows::accept_authenticated(pipe, &root, std::future::pending())
            .await.unwrap().unwrap();
        let connection = AuthorizedConnection::new(*keys.request, *keys.response, Agent::Codex, Source::Cli).unwrap();
        let store = Store::open(Path::new(":memory:")).unwrap();
        async_connection::serve(pipe, connection, store).await.unwrap()
    };
    let event = br#"{"delivery_id":"e1","hook":"Stop","payload":"{\"session_id\":\"s1\",\"hook_event_name\":\"Stop\"}"}"#;
    let (store, receipt) = timeout(Duration::from_secs(10), async {
        tokio::join!(server, windows::exchange(&instance, &root, event))
    }).await.unwrap();
    assert_eq!(receipt.unwrap(), Receipt::Recorded);
    let sessions = store.sessions().unwrap();
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].sequence(), 1);
    windows::bind_local(&instance).unwrap();
}

#[test]
fn dpapi_round_trip_and_rejects_tampering() {
    use agentbell_transport::windows;
    let root = nonce().unwrap();
    let mut protected = windows::protect_root(&root).unwrap();
    assert_eq!(*windows::unprotect_root(&protected).unwrap(), root);
    protected.truncate(protected.len() / 2);
    assert!(windows::unprotect_root(&protected).is_err());
    assert!(windows::protect_root(&[0; 32]).is_err());
}

#[tokio::test]
async fn peer_authorization_rejects_anonymous_client() {
    use agentbell_transport::windows;
    let mut instance = String::new();
    for byte in &nonce().unwrap()[..16] {
        write!(&mut instance, "{byte:02x}").unwrap();
    }
    let mut pipe = windows::bind_local(&instance).unwrap();
    let root = nonce().unwrap();
    let server = async move {
        pipe.connect().await.unwrap();
        assert!(windows::authenticate_peer(&mut pipe, &root).await.is_err());
    };
    let client = async {
        let path = format!(r"\\.\pipe\AgentBell-{}", instance);
        let mut client = ClientOptions::new().security_qos_flags(0x0010_0000).open(path).unwrap();
        assert!(handshake::client(&mut client, &root).await.is_err());
    };
    timeout(Duration::from_secs(5), async { tokio::join!(server, client); }).await.unwrap();
}

#[tokio::test]
async fn shutdown_cancels_accept_and_releases_endpoint() {
    use agentbell_transport::windows;
    let mut instance = String::new();
    for byte in &nonce().unwrap()[..16] {
        write!(&mut instance, "{byte:02x}").unwrap();
    }
    let pipe = windows::bind_local(&instance).unwrap();
    let root = nonce().unwrap();
    let shutdown = async {
        tokio::task::yield_now().await;
    };
    let result = timeout(Duration::from_secs(5), windows::accept_authenticated(pipe, &root, shutdown))
        .await.unwrap().unwrap();
    assert!(result.is_none());
    // Windows can retain the instance while pending overlapped I/O is cancelled.
    timeout(Duration::from_secs(5), async {
        loop {
            match windows::bind_local(&instance) {
                Ok(_) => break,
                Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
                Err(error) => panic!("unexpected rebind error: {error}"),
            }
        }
    }).await.expect("cancelled endpoint was not released");
}
