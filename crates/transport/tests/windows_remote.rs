#![cfg(windows)]

use agentbell_transport::{keys::nonce, windows};
use std::time::Duration;
use tokio::net::windows::named_pipe::{ClientOptions, ServerOptions};

#[tokio::test]
#[ignore = "Requires SMB loopback on the disposable Windows CI VM"]
async fn remote_transport_is_available_but_production_pipe_rejects_it() {
    let instance: String = nonce().unwrap()[..16]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let control = ServerOptions::new()
        .first_pipe_instance(true)
        .reject_remote_clients(false)
        .create(format!(r"\\.\pipe\AgentBell-remote-control-{instance}"))
        .unwrap();
    // A working SMB positive control is mandatory. Network/service/auth failure
    // must not be mistaken for PIPE_REJECT_REMOTE_CLIENTS enforcement.
    let remote_control = format!(r"\\localhost\pipe\AgentBell-remote-control-{instance}");
    let client = tokio::time::timeout(
        Duration::from_secs(15),
        tokio::task::spawn_blocking(move || ClientOptions::new().open(remote_control)),
    )
    .await
    .expect("SMB control deadline")
    .unwrap()
    .expect("SMB positive control must connect");
    tokio::time::timeout(Duration::from_secs(5), control.connect())
        .await
        .unwrap()
        .unwrap();
    drop(client);
    drop(control);

    let production = windows::bind_local(&instance).unwrap();
    let permitted = ClientOptions::new()
        .open(format!(r"\\.\pipe\AgentBell-{instance}"))
        .unwrap();
    production.connect().await.unwrap();
    drop(permitted);
    production.disconnect().unwrap();
    let remote = format!(r"\\localhost\pipe\AgentBell-{instance}");
    let error = tokio::time::timeout(
        Duration::from_secs(15),
        tokio::task::spawn_blocking(move || ClientOptions::new().open(remote)),
    )
    .await
    .expect("production SMB rejection deadline")
    .unwrap()
    .unwrap_err();
    assert_eq!(error.raw_os_error(), Some(5)); // ERROR_ACCESS_DENIED
}
