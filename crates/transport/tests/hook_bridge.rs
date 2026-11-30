#![cfg(windows)]

use agentbell_domain::event::{Agent, Source};
use agentbell_persistence::Store;
use agentbell_transport::{async_connection, connection::AuthorizedConnection, keys::nonce, windows, windows_credentials::Integration};
use std::{io::Write, path::Path, process::{Command, Stdio}, time::Duration};

struct VaultFixture<'a>(Integration, &'a str);

impl Drop for VaultFixture<'_> {
    fn drop(&mut self) {
        let _ = self.0.revoke(self.1);
    }
}

#[test]
fn vault_isolates_identity_and_rotates_and_revokes() {
    let instance: String = nonce().unwrap()[..16].iter().map(|byte| format!("{byte:02x}")).collect();
    let codex = Integration::CodexCli;
    let _cleanup = VaultFixture(codex, &instance);
    assert!(codex.load(&instance).is_err());
    codex.rotate(&instance).unwrap();
    let first = codex.load(&instance).unwrap();
    assert!(Integration::AntigravityCli.load(&instance).is_err());
    codex.rotate(&instance).unwrap();
    assert!(*first != *codex.load(&instance).unwrap());
    codex.revoke(&instance).unwrap();
    codex.revoke(&instance).unwrap();
    assert!(codex.load(&instance).is_err());
}

#[tokio::test]
async fn supplied_hook_executable_delivers_both_vendor_events() {
    let cases = [
        ("codex-cli", Agent::Codex, Source::Cli,
            br#"{"session_id":"fixture","hook_event_name":"Stop","prompt":"private"}"#.as_slice()),
        ("antigravity-desktop", Agent::Antigravity, Source::Desktop,
            br#"{"conversationId":"fixture","prompt":"private"}"#.as_slice()),
    ];
    for (vendor, agent, source, input) in cases {
        let instance: String = nonce().unwrap()[..16].iter().map(|byte| format!("{byte:02x}")).collect();
        let integration = Integration::parse(vendor).unwrap();
        let _cleanup = VaultFixture(integration, &instance);
        integration.rotate(&instance).unwrap();
        let root = integration.load(&instance).unwrap();
        let pipe = windows::bind_local(&instance).unwrap();
        let child_instance = instance.clone();
        let child = tokio::task::spawn_blocking(move || {
            let mut child = Command::new(env!("CARGO_BIN_EXE_agentbell-hook"))
                .args([vendor, "Stop", &child_instance])
                .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
                .spawn().unwrap();
            child.stdin.take().unwrap().write_all(input).unwrap();
            child.wait_with_output().unwrap()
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
    let instance: String = nonce().unwrap()[..16].iter().map(|byte| format!("{byte:02x}")).collect();
    let mut child = Command::new(env!("CARGO_BIN_EXE_agentbell-hook"))
        .args(["codex-cli", "Stop", &instance])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().unwrap();
    child.stdin.take().unwrap().write_all(br#"{"session_id":"fixture","hook_event_name":"Stop"}"#).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}

#[tokio::test]
async fn unprovisioned_listener_fails_before_binding() {
    let instance: String = nonce().unwrap()[..16].iter().map(|byte| format!("{byte:02x}")).collect();
    let result = Integration::CodexCli
        .serve(&instance, Path::new(":memory:"), std::future::pending()).await;
    assert_eq!(result.unwrap_err().raw_os_error(), Some(1168)); // ERROR_NOT_FOUND
    windows::bind_local(&instance).unwrap();
}
