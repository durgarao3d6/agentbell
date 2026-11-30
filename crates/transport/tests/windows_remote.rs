#![cfg(windows)]

use agentbell_transport::{keys::nonce, windows};
use std::{io, time::Duration};
use tokio::net::windows::named_pipe::{
    ClientOptions, NamedPipeClient, NamedPipeServer, ServerOptions,
};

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
    let client = open_smb(&control, remote_control)
        .await
        .expect("SMB positive control must connect");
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
    let error = open_smb(&production, remote).await.unwrap_err();
    assert_eq!(error.raw_os_error(), Some(5)); // ERROR_ACCESS_DENIED
}

async fn open_smb(server: &NamedPipeServer, remote: String) -> io::Result<NamedPipeClient> {
    let open = async {
        tokio::task::spawn_blocking(move || ClientOptions::new().open(remote))
            .await
            .expect("SMB open worker")
    };
    tokio::pin!(open);
    tokio::time::timeout(Duration::from_secs(15), async {
        // Poll ConnectNamedPipe first. After DisconnectNamedPipe, an open made
        // before reconnect is armed can report PIPE_BUSY rather than test ACLs.
        tokio::select! {
            biased;
            accepted = server.connect() => {
                accepted?;
                open.await
            }
            result = &mut open => result,
        }
    })
    .await
    .expect("SMB connection deadline")
}
