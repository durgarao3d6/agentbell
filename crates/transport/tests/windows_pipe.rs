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
