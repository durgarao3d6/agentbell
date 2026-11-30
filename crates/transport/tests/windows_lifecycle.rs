#![cfg(windows)]

use agentbell_persistence::Store;
use agentbell_transport::{
    client::{self, Receipt},
    handshake,
    keys::nonce,
    windows,
    windows_credentials::Integration,
    windows_lifecycle::{Listener, Status},
};
use std::{io, path::PathBuf, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::windows::named_pipe::ClientOptions,
    time::{sleep, timeout},
};

const EVENT: &[u8] = br#"{"delivery_id":"lifecycle-event","hook":"Stop","payload":"{\"session_id\":\"fixture\",\"hook_event_name\":\"Stop\"}"}"#;

struct Fixture {
    instance: String,
    directory: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let instance: String = nonce().unwrap()[..16]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let directory = std::env::temp_dir().join(format!("agentbell-lifecycle-{instance}"));
        std::fs::create_dir(&directory).unwrap();
        Integration::CodexCli.rotate(&instance).unwrap();
        Self {
            instance,
            directory,
        }
    }

    fn journal(&self) -> PathBuf {
        self.directory.join("journal.sqlite3")
    }

    async fn start(&self) -> Listener {
        Listener::start(Integration::CodexCli, self.instance.clone(), self.journal())
            .await
            .unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = Integration::CodexCli.revoke(&self.instance);
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

async fn exchange(instance: &str, root: &[u8; 32]) -> io::Result<Receipt> {
    timeout(Duration::from_secs(8), async {
        loop {
            match windows::exchange(instance, root, EVENT).await {
                Err(error) if error.raw_os_error() == Some(231) => {
                    sleep(Duration::from_millis(10)).await
                }
                result => return result,
            }
        }
    })
    .await
    .expect("exchange deadline")
}

async fn released(instance: &str) {
    timeout(Duration::from_secs(5), async {
        loop {
            match windows::bind_local(instance) {
                Ok(_) => return,
                Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                    sleep(Duration::from_millis(10)).await
                }
                Err(error) => panic!("unexpected bind error: {error}"),
            }
        }
    })
    .await
    .expect("endpoint not released");
}

#[tokio::test]
async fn rotates_restarts_and_revokes_without_replaying_an_event() {
    let fixture = Fixture::new();
    let root = Integration::CodexCli.load(&fixture.instance).unwrap();
    let listener = fixture.start().await;
    assert_eq!(listener.status(), Status::Running);
    assert!(Listener::start(
        Integration::CodexCli,
        fixture.instance.clone(),
        fixture.journal()
    )
    .await
    .is_err());
    assert_eq!(
        exchange(&fixture.instance, &root).await.unwrap(),
        Receipt::Recorded
    );
    listener.restart().await.unwrap();
    assert_eq!(
        exchange(&fixture.instance, &root).await.unwrap(),
        Receipt::Duplicate
    );
    listener.rotate().await.unwrap();
    assert!(windows::bind_local(&fixture.instance).is_err());
    assert_eq!(
        exchange(&fixture.instance, &root).await.unwrap_err().kind(),
        io::ErrorKind::PermissionDenied
    );
    let rotated = Integration::CodexCli.load(&fixture.instance).unwrap();
    assert!(*root != *rotated);
    assert_eq!(
        exchange(&fixture.instance, &rotated).await.unwrap(),
        Receipt::Duplicate
    );
    listener.revoke().await.unwrap();
    assert_eq!(listener.status(), Status::Stopped);
    assert!(Integration::CodexCli.load(&fixture.instance).is_err());
    assert!(listener.restart().await.is_err());
    released(&fixture.instance).await;
    assert_eq!(
        Store::open(&fixture.journal()).unwrap().sessions().unwrap()[0].sequence(),
        1
    );
}

#[tokio::test]
async fn rotation_drains_an_authenticated_request_even_if_caller_cancels() {
    let fixture = Fixture::new();
    let root = Integration::CodexCli.load(&fixture.instance).unwrap();
    let listener = fixture.start().await;
    let mut peer = ClientOptions::new()
        .security_qos_flags(0x0011_0000)
        .open(format!(r"\\.\pipe\AgentBell-{}", fixture.instance))
        .unwrap();
    let keys = handshake::client(&mut peer, &root).await.unwrap();
    // The journal is opened only after the server verifies the final proof.
    timeout(Duration::from_secs(5), async {
        while !fixture.journal().exists() {
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();
    {
        let rotation = listener.rotate();
        tokio::pin!(rotation);
        tokio::select! {
            result = &mut rotation => panic!("rotation did not drain the request: {result:?}"),
            () = async {
                while listener.status() != Status::Draining { tokio::task::yield_now().await; }
            } => {}
        }
        // Drop the awaiting caller; the accepted operation still owns its drain.
    }
    assert!(*Integration::CodexCli.load(&fixture.instance).unwrap() == *root);
    assert!(windows::bind_local(&fixture.instance).is_err());
    let (frame, reply) = client::prepare(*keys.request, *keys.response, EVENT).unwrap();
    peer.write_u32(frame.len() as u32).await.unwrap();
    peer.write_all(&frame).await.unwrap();
    let length = peer.read_u32().await.unwrap() as usize;
    assert!((agentbell_transport::MIN_FRAME..=agentbell_transport::MAX_FRAME).contains(&length));
    let mut receipt = vec![0; length];
    peer.read_exact(&mut receipt).await.unwrap();
    assert_eq!(reply.verify(&receipt).unwrap(), Receipt::Recorded);
    drop(peer);
    timeout(Duration::from_secs(8), async {
        while listener.status() != Status::Running {
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();
    assert!(*Integration::CodexCli.load(&fixture.instance).unwrap() != *root);
    listener.shutdown().await.unwrap();
}

#[tokio::test]
async fn shutdown_interrupts_a_stalled_handshake_and_preserves_credential() {
    let fixture = Fixture::new();
    let root = Integration::CodexCli.load(&fixture.instance).unwrap();
    let listener = fixture.start().await;
    let peer = ClientOptions::new()
        .open(format!(r"\\.\pipe\AgentBell-{}", fixture.instance))
        .unwrap();
    timeout(Duration::from_secs(2), listener.shutdown())
        .await
        .unwrap()
        .unwrap();
    drop(peer);
    released(&fixture.instance).await;
    assert!(*Integration::CodexCli.load(&fixture.instance).unwrap() == *root);
    assert!(!fixture.journal().exists());
}

#[tokio::test]
async fn missing_credential_on_restart_fails_closed() {
    let fixture = Fixture::new();
    let listener = fixture.start().await;
    // Simulate external deletion by the account owner while listening.
    Integration::CodexCli.revoke(&fixture.instance).unwrap();
    assert!(listener.restart().await.is_err());
    assert_eq!(listener.status(), Status::Failed);
    released(&fixture.instance).await;
}

#[tokio::test]
async fn dropping_controller_drains_and_releases_its_endpoint() {
    let fixture = Fixture::new();
    let listener = fixture.start().await;
    drop(listener);
    released(&fixture.instance).await;
    assert!(Integration::CodexCli.load(&fixture.instance).is_ok());
}
