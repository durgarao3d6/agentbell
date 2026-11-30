#![cfg(windows)]

use agentbell_domain::event::{Agent, Source};
use agentbell_persistence::Store;
use agentbell_transport::{async_connection, connection::AuthorizedConnection, keys::nonce, windows};
use std::{io::Write, path::Path, process::{Command, Stdio}, time::Duration};

#[tokio::test]
async fn supplied_hook_executable_delivers_both_vendor_events() {
    let cases = [
        ("codex-cli", Agent::Codex, Source::Cli,
            br#"{"session_id":"fixture","hook_event_name":"Stop","prompt":"private"}"#.as_slice()),
        ("antigravity-desktop", Agent::Antigravity, Source::Desktop,
            br#"{"conversationId":"fixture","prompt":"private"}"#.as_slice()),
    ];
    for (vendor, agent, source, input) in cases {
        let root = nonce().unwrap();
        let instance: String = nonce().unwrap()[..16].iter().map(|byte| format!("{byte:02x}")).collect();
        let path = std::env::temp_dir().join(format!("agentbell-bridge-{instance}.dpapi"));
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&path).unwrap();
        file.write_all(&windows::protect_root(&root).unwrap()).unwrap();
        drop(file);
        let pipe = windows::bind_local(&instance).unwrap();
        let child = tokio::task::spawn_blocking(move || {
            let mut child = Command::new(env!("CARGO_BIN_EXE_agentbell-hook"))
                .args([vendor, "Stop", &instance])
                .arg(&path)
                .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
                .spawn().unwrap();
            child.stdin.take().unwrap().write_all(input).unwrap();
            let output = child.wait_with_output().unwrap();
            std::fs::remove_file(path).unwrap();
            output
        });
        let server = async {
            let (pipe, keys) = windows::accept_authenticated(pipe, &root, std::future::pending())
                .await.unwrap().unwrap();
            let connection = AuthorizedConnection::new(*keys.request, *keys.response, agent, source).unwrap();
            async_connection::serve(pipe, connection, Store::open(Path::new(":memory:")).unwrap())
                .await.unwrap()
        };
        let (store, output) = tokio::time::timeout(Duration::from_secs(10), async {
            tokio::join!(server, child)
        }).await.unwrap();
        let output = output.unwrap();
        assert!(output.status.success());
        assert!(output.stdout.is_empty());
        assert!(output.stderr.is_empty());
        let sessions = store.sessions().unwrap();
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].key().agent, agent);
        assert_eq!(sessions[0].key().source, source);
    }
}

#[test]
fn missing_provisioning_keeps_hook_neutral() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_agentbell-hook"))
        .args(["codex-cli", "Stop", "0123456789abcdef0123456789abcdef", "relative.dpapi"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().unwrap();
    child.stdin.take().unwrap().write_all(br#"{"session_id":"fixture","hook_event_name":"Stop"}"#).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}
