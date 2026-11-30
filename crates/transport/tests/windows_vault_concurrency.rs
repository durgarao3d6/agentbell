#![cfg(windows)]

use agentbell_transport::{keys::nonce, windows_credentials::Integration};
use std::{
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

struct Fixture(String);

impl Fixture {
    fn new() -> Self {
        Self(
            nonce().unwrap()[..16]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect(),
        )
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = Integration::CodexCli.revoke(&self.0);
    }
}

fn mutations(instance: &str) {
    for _ in 0..12 {
        Integration::CodexCli
            .rotate(instance)
            .expect("concurrent credential write");
        assert!(
            Integration::CodexCli.load(instance).is_ok(),
            "concurrent credential read"
        );
        std::thread::yield_now();
        Integration::CodexCli
            .revoke(instance)
            .expect("concurrent credential delete");
        assert!(
            Integration::CodexCli.load(instance).is_err(),
            "revoked credential survived"
        );
    }
    Integration::CodexCli
        .rotate(instance)
        .expect("final credential write");
}

#[test]
fn interleaved_threads_preserve_distinct_vault_entries() {
    let fixtures: Vec<_> = (0..4).map(|_| Fixture::new()).collect();
    std::thread::scope(|scope| {
        let handles: Vec<_> = fixtures
            .iter()
            .map(|fixture| scope.spawn(|| mutations(&fixture.0)))
            .collect();
        for handle in handles {
            handle.join().unwrap();
        }
    });
    for fixture in &fixtures {
        assert!(Integration::CodexCli.load(&fixture.0).is_ok());
    }
}

struct Worker(Child);

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn interleaved_processes_preserve_distinct_vault_entries() {
    let fixtures: Vec<_> = (0..4).map(|_| Fixture::new()).collect();
    let mut workers: Vec<_> = fixtures
        .iter()
        .map(|fixture| {
            Worker(
                Command::new(std::env::current_exe().unwrap())
                    .args(["--ignored", "--exact", "vault_process_worker"])
                    // A disposable public instance identifier, never a secret/root.
                    .env("AGENTBELL_TEST_VAULT_INSTANCE", &fixture.0)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .unwrap(),
            )
        })
        .collect();
    let deadline = Instant::now() + Duration::from_secs(30);
    for worker in &mut workers {
        loop {
            if let Some(status) = worker.0.try_wait().unwrap() {
                assert!(status.success(), "credential worker failed");
                break;
            }
            assert!(Instant::now() < deadline, "credential worker deadline");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    for fixture in &fixtures {
        assert!(Integration::CodexCli.load(&fixture.0).is_ok());
    }
}

#[test]
#[ignore = "Invoked in isolated child processes by the concurrency regression"]
fn vault_process_worker() {
    let instance = std::env::var("AGENTBELL_TEST_VAULT_INSTANCE").expect("test instance");
    mutations(&instance);
}
