#![cfg(windows)]

use agentbell_adapters::install_plan::{InstallPlan, Target};
use agentbell_transport::{keys::nonce, windows_installation::Transaction};
use serde_json::{json, Value};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver},
    time::Duration,
};

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// No thread/model run is started. This checks vendor configuration loading and
// preserves vendor hook trust: every generated hook must remain untrusted.
#[test]
#[ignore = "Requires the pinned Codex 0.172.0 Windows release supplied by CI"]
fn real_codex_discovers_installed_hooks_and_observes_rollback() {
    let executable =
        PathBuf::from(std::env::var_os("AGENTBELL_CODEX_EXE").expect("pinned Codex path"));
    let version = Command::new(&executable).arg("--version").output().unwrap();
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8_lossy(&version.stdout).trim(),
        "codex-cli 0.172.0"
    );
    let instance: String = nonce().unwrap()[..16]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let fixture = Fixture(std::env::temp_dir().join(format!("agentbell-codex-{instance}")));
    let profile = fixture.0.join("profile");
    let project = fixture.0.join("project");
    fs::create_dir_all(&profile).unwrap();
    fs::create_dir(&project).unwrap();
    fs::write(
        profile.join("config.toml"),
        "[features]\nhooks = true\n[analytics]\nenabled = false\n",
    )
    .unwrap();
    let bridge = fixture.0.join("agentbell-hook.exe");
    fs::copy(env!("CARGO_BIN_EXE_agentbell-hook"), &bridge).unwrap();
    let plan =
        InstallPlan::new(None, Target::CodexCli, &instance, bridge.to_str().unwrap()).unwrap();
    let transaction = Transaction::prepare(&profile.join("hooks.json"), &plan).unwrap();
    transaction.commit().unwrap();
    {
        let mut codex = Rpc::start(&executable, &profile, &project);
        let hooks = codex.list_hooks(&project);
        assert_eq!(hooks.len(), 5, "vendor must discover every generated hook");
        let names = [
            "sessionStart",
            "userPromptSubmit",
            "stop",
            "permissionRequest",
            "sessionEnd",
        ];
        for (name, event) in names.into_iter().zip(Target::CodexCli.hooks()) {
            let matching: Vec<_> = hooks
                .iter()
                .filter(|hook| hook["eventName"] == name)
                .collect();
            assert_eq!(matching.len(), 1, "vendor event must be unique");
            let hook = matching[0];
            assert_eq!(hook["handlerType"], "command");
            assert_eq!(hook["timeoutSec"], 3);
            assert_eq!(hook["enabled"], true);
            assert_eq!(hook["isManaged"], false);
            assert_eq!(hook["trustStatus"], "untrusted");
            assert_eq!(
                hook["command"],
                format!(
                    "{} codex-cli {event} {instance}",
                    bridge.to_str().unwrap().replace('\\', "/")
                )
            );
        }
    }
    transaction.rollback().unwrap();
    assert!(!profile.join("hooks.json").exists());
    let mut codex = Rpc::start(&executable, &profile, &project);
    assert!(
        codex.list_hooks(&project).is_empty(),
        "rolled-back hooks must disappear"
    );
}

struct Rpc {
    process: Child,
    input: ChildStdin,
    messages: Receiver<Value>,
    next_id: u64,
}

impl Drop for Rpc {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

impl Rpc {
    fn start(executable: &Path, profile: &Path, project: &Path) -> Self {
        let mut command = Command::new(executable);
        command.arg("app-server").current_dir(project).env_clear();
        // Preserve only OS process-launch inputs. No inherited API keys, tokens,
        // proxy credentials or real Codex profile are passed to this fixture.
        for key in [
            "SystemRoot",
            "WINDIR",
            "PATH",
            "TEMP",
            "TMP",
            "COMSPEC",
            "USERPROFILE",
            "LOCALAPPDATA",
            "APPDATA",
        ] {
            if let Some(value) = std::env::var_os(key) {
                command.env(key, value);
            }
        }
        // Use the vendor's documented child-process profile setting for its
        // intended purpose; do not change the parent workspace environment.
        command
            .env("CODEX_HOME", profile)
            .env("CODEX_SQLITE_HOME", profile)
            .env("TOKIO_WORKER_THREADS", "2")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut process = command.spawn().unwrap();
        let input = process.stdin.take().unwrap();
        let output = process.stdout.take().unwrap();
        let (sender, messages) = mpsc::sync_channel(16);
        std::thread::spawn(move || {
            let mut reader = BufReader::new(output);
            loop {
                let mut line = Vec::new();
                let count = reader
                    .by_ref()
                    .take(1024 * 1024 + 1)
                    .read_until(b'\n', &mut line)
                    .unwrap_or(0);
                if count == 0 || count > 1024 * 1024 {
                    break;
                }
                let Ok(message) = serde_json::from_slice(&line) else {
                    break;
                };
                if sender.send(message).is_err() {
                    break;
                }
            }
        });
        let mut rpc = Self {
            process,
            input,
            messages,
            next_id: 0,
        };
        rpc.call("initialize", json!({"clientInfo":{"name":"agentbell-compatibility-test","version":"0.1.0"},"capabilities":{"experimentalApi":true}}));
        writeln!(rpc.input, "{}", json!({"method":"initialized"})).unwrap();
        rpc.input.flush().unwrap();
        rpc
    }

    fn call(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        writeln!(
            self.input,
            "{}",
            json!({"id":id,"method":method,"params":params})
        )
        .unwrap();
        self.input.flush().unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        for _ in 0..64 {
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            let message = self
                .messages
                .recv_timeout(remaining)
                .expect("bounded vendor RPC response");
            if message.get("id") == Some(&json!(id)) {
                assert!(message.get("error").is_none(), "vendor rejected {method}");
                return message.get("result").expect("vendor RPC result").clone();
            }
            assert!(message.get("id").is_none(), "unexpected vendor request");
        }
        panic!("vendor RPC notification limit");
    }

    fn list_hooks(&mut self, project: &Path) -> Vec<Value> {
        let result = self.call("hooks/list", json!({"cwds":[project]}));
        let data = result["data"].as_array().expect("hook entries");
        assert_eq!(data.len(), 1);
        assert!(data[0]["errors"].as_array().unwrap().is_empty());
        data[0]["hooks"].as_array().expect("hook metadata").clone()
    }
}
