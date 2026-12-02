#![cfg(windows)]

use agentbell_adapters::install_plan::{InstallPlan, Target};
use agentbell_domain::{
    event::{Agent, Source},
    session::Status,
};
use agentbell_persistence::Store;
use agentbell_transport::{
    keys::nonce, windows_credentials::Integration, windows_installation::Transaction,
    windows_lifecycle::Listener,
};
#[path = "support/codex_model.rs"]
mod codex_model;
use serde_json::{json, Value};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    os::windows::process::CommandExt,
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
    let executable = pinned_executable();
    let installation = Installation::new();
    let Installation {
        profile,
        project,
        bridge,
        instance,
        transaction,
        ..
    } = &installation;
    {
        let mut codex = Rpc::start(&executable, profile, project);
        let hooks = codex.list_hooks(project);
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
    let mut codex = Rpc::start(&executable, profile, project);
    assert!(
        codex.list_hooks(project).is_empty(),
        "rolled-back hooks must disappear"
    );
}

fn pinned_executable() -> PathBuf {
    let executable =
        PathBuf::from(std::env::var_os("AGENTBELL_CODEX_EXE").expect("pinned Codex path"));
    let version = Command::new(&executable).arg("--version").output().unwrap();
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8_lossy(&version.stdout).trim(),
        "codex-cli 0.172.0"
    );
    executable
}

struct Installation {
    _directory: Fixture,
    instance: String,
    profile: PathBuf,
    project: PathBuf,
    bridge: PathBuf,
    transaction: Transaction,
}

impl Installation {
    fn new() -> Self {
        let instance: String = nonce().unwrap()[..16]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let fixture = Fixture(std::env::temp_dir().join(format!("agentbell-codex-{instance}")));
        let profile = fixture.0.join("profile");
        let project = fixture.0.join("project");
        fs::create_dir_all(&profile).unwrap();
        fs::create_dir(&project).unwrap();
        // Windows temp_dir may return an 8.3 alias. Use one canonical identity
        // for both app-server trust registration and CLI runtime discovery.
        let profile = fs::canonicalize(profile).unwrap();
        let project = fs::canonicalize(project).unwrap();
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
        // Match the pinned vendor's raw cmd.exe wrapping, not Rust's normal
        // argument quoting. Empty input is deliberately a passive bridge no-op.
        let commands: Value = serde_json::from_slice(plan.preview()).unwrap();
        let command = commands["hooks"]["Stop"][0]["hooks"][0]["command"]
            .as_str()
            .unwrap();
        let output = Command::new("cmd.exe")
            .arg("/C")
            .raw_arg(format!("\"{command}\""))
            .current_dir(&project)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(output.status.success(), "vendor shell must launch bridge");
        assert!(output.stdout.is_empty() && output.stderr.is_empty());

        Self {
            _directory: fixture,
            instance,
            profile,
            project,
            bridge,
            transaction,
        }
    }
}

struct Root(String);
impl Drop for Root {
    fn drop(&mut self) {
        let _ = Integration::CodexCli.revoke(&self.0);
    }
}

#[tokio::test]
#[ignore = "Requires the pinned Windows vendor runtime and uses only a fixed loopback response"]
async fn real_codex_events_reach_sqlite_only_after_fixture_trust_and_stop_after_rollback() {
    let executable = pinned_executable();
    let installation = Installation::new();
    let journal = installation._directory.0.join("sessions.sqlite3");
    Store::open(&journal)
        .unwrap()
        .claim_notification_batch()
        .unwrap();
    let _root = Root(installation.instance.clone());
    Integration::CodexCli
        .rotate(&installation.instance)
        .unwrap();
    bridge_preflight(&installation).await;
    let listener = Listener::start(
        Integration::CodexCli,
        installation.instance.clone(),
        journal.clone(),
    )
    .await
    .unwrap();
    let model = codex_model::Model::start();
    run_vendor(&executable, &installation, &model.url).await;
    assert!(
        Store::open(&journal)
            .unwrap()
            .sessions()
            .unwrap()
            .is_empty(),
        "untrusted hooks must not execute"
    );
    {
        let mut rpc = Rpc::start(&executable, &installation.profile, &installation.project);
        let hooks = rpc.list_hooks(&installation.project);
        assert_eq!(hooks.len(), 5);
        let mut trusted = serde_json::Map::new();
        for hook in hooks {
            assert_eq!(hook["trustStatus"], "untrusted");
            assert_eq!(hook["isManaged"], false);
            assert_eq!(hook["timeoutSec"], 3);
            assert_eq!(
                fs::canonicalize(Path::new(hook["sourcePath"].as_str().unwrap())).unwrap(),
                fs::canonicalize(installation.profile.join("hooks.json")).unwrap()
            );
            let command = hook["command"].as_str().unwrap();
            let prefix = format!(
                "{} codex-cli ",
                installation.bridge.to_str().unwrap().replace('\\', "/")
            );
            let suffix = format!(" {}", installation.instance);
            assert!(command.starts_with(&prefix) && command.ends_with(&suffix));
            let event = &command[prefix.len()..command.len() - suffix.len()];
            assert!(Target::CodexCli.hooks().contains(&event));
            trusted.insert(
                hook["key"].as_str().unwrap().to_owned(),
                json!({"trusted_hash":hook["currentHash"]}),
            );
        }
        // Trust only these explicitly checked, synthetic fixture definitions in
        // the disposable profile. No trust bypass or tool approval is requested.
        rpc.call("config/batchWrite", json!({"edits":[{"keyPath":"hooks.state","value":trusted,"mergeStrategy":"upsert"}],"reloadUserConfig":true}));
    }
    {
        let mut reloaded = Rpc::start(&executable, &installation.profile, &installation.project);
        for hook in reloaded.list_hooks(&installation.project) {
            assert_eq!(
                hook["trustStatus"], "trusted",
                "fixture trust must survive vendor restart"
            );
        }
    }
    assert!(
        Integration::CodexCli.load(&installation.instance).is_ok(),
        "fixture credential missing before vendor execution"
    );
    run_vendor(&executable, &installation, &model.url).await;
    assert!(
        Integration::CodexCli.load(&installation.instance).is_ok(),
        "fixture credential missing after vendor execution"
    );
    assert_eq!(
        listener.status(),
        agentbell_transport::windows_lifecycle::Status::Running
    );
    if Store::open(&journal)
        .unwrap()
        .sessions()
        .unwrap()
        .is_empty()
    {
        diagnose_runtime(&executable, &installation, &model.url).await;
        eprintln!(
            "diagnostic app-server sessions={}",
            Store::open(&journal).unwrap().sessions().unwrap().len()
        );
        let probe = std::env::var_os("AGENTBELL_HOOK_PROBE_EXE").expect("fixture-only probe");
        let bridge = installation.bridge.clone();
        tokio::task::spawn_blocking(move || {
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            loop {
                match fs::copy(&probe, &bridge) {
                    Ok(_) => break,
                    Err(error)
                        if matches!(error.raw_os_error(), Some(32 | 33))
                            && std::time::Instant::now() < deadline =>
                    {
                        std::thread::sleep(Duration::from_millis(20))
                    }
                    Err(error) => panic!("fixture probe replacement: {error}"),
                }
            }
        })
        .await
        .unwrap();
        run_vendor(&executable, &installation, &model.url).await;
        let mut report = Vec::new();
        fs::File::open(installation._directory.0.join("hook-probe.jsonl"))
            .expect("probe must be invoked")
            .take(16 * 1024 + 1)
            .read_to_end(&mut report)
            .unwrap();
        assert!(report.len() <= 16 * 1024);
        // The fixture-only probe emits static phases, counts, flags and OS codes.
        eprintln!("probe: {}", String::from_utf8(report).unwrap());
        panic!("CLI hooks produced no journal observations; runtime diagnosis is not acceptance");
    }
    assert_observed_session(&journal);
    installation.transaction.rollback().unwrap();
    run_vendor(&executable, &installation, &model.url).await;
    listener.shutdown().await.unwrap();
    assert_observed_session(&journal);
    let mut store = Store::open(&journal).unwrap();
    let batch = store.claim_notification_batch().unwrap();
    assert_eq!(batch.stops, 1);
    assert_eq!(batch.input, 0);
    assert_eq!(batch.errors, 0);
    drop(store);
    let bytes = fs::read(&journal).unwrap();
    assert!(!bytes
        .windows(PRIVATE_MARKER.len())
        .any(|part| part == PRIVATE_MARKER.as_bytes()));
    assert_eq!(
        model.finish(),
        3,
        "each vendor run used the local fixed response"
    );
}

const PRIVATE_MARKER: &str = "fixture-private-prompt-must-not-enter-agentbell-journal";

async fn diagnose_runtime(executable: &Path, installation: &Installation, url: &str) {
    let (executable, profile, project, url) = (
        executable.to_owned(),
        installation.profile.clone(),
        installation.project.clone(),
        url.to_owned(),
    );
    tokio::task::spawn_blocking(move || {
        let mut rpc = Rpc::start(&executable, &profile, &project);
        let thread = rpc.call("thread/start", json!({"cwd":project,"approvalPolicy":"never","sandbox":"read-only","config":{
            "model_provider":"agentbell_fixture","model":"mock-model","model_providers":{"agentbell_fixture":{
                "name":"AgentBell fixture","base_url":url,"wire_api":"responses","supports_websockets":false,"requires_openai_auth":false,"request_max_retries":0,"stream_max_retries":0
            }}
        }}));
        let id = &thread["thread"]["id"];
        let listed = rpc.call("hooks/list", json!({"threadId":id}));
        let hooks = listed["data"][0]["hooks"].as_array().unwrap();
        eprintln!("diagnostic runtime hooks: count={}, all_trusted={}", hooks.len(), hooks.iter().all(|h| h["trustStatus"] == "trusted"));
        rpc.call("turn/start", json!({"threadId":id,"input":[{"type":"text","text":PRIVATE_MARKER,"text_elements":[]}]}));
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        for _ in 0..128 {
            let message = rpc.messages.recv_timeout(deadline.saturating_duration_since(std::time::Instant::now())).expect("bounded diagnostic turn");
            hook_diagnostic(&message);
            assert!(message.get("id").is_none(), "unexpected diagnostic vendor request");
            if message["method"] == "turn/completed" { return; }
        }
        panic!("diagnostic notification limit");
    }).await.unwrap();
}

fn hook_diagnostic(message: &Value) {
    if message["method"] != "hook/completed" {
        return;
    }
    let run = &message["params"]["run"];
    let status = match run["status"].as_str() {
        Some("completed") => "completed",
        Some("failed") => "failed",
        Some("blocked") => "blocked",
        Some("stopped") => "stopped",
        _ => "other",
    };
    let entries = run["entries"].to_string().to_ascii_lowercase();
    eprintln!("diagnostic hook: status={status}, entries={}, missing={}, denied={}, invalid={}, timeout={}, pipe={}", run["entries"].as_array().map_or(0, Vec::len),
        entries.contains("not found") || entries.contains("not recognized") || entries.contains("cannot find"), entries.contains("denied"), entries.contains("invalid"), entries.contains("timed out"), entries.contains("pipe"));
}

async fn bridge_preflight(installation: &Installation) {
    let journal = installation._directory.0.join("preflight.sqlite3");
    let listener = Listener::start(
        Integration::CodexCli,
        installation.instance.clone(),
        journal.clone(),
    )
    .await
    .unwrap();
    let mut command = vendor_command(
        Path::new("cmd.exe"),
        &installation.profile,
        &installation.project,
    );
    command.arg("/C").raw_arg(format!(
        "\"{} codex-cli Stop {}\"",
        installation.bridge.to_str().unwrap().replace('\\', "/"),
        installation.instance
    ));
    let worker = tokio::task::spawn_blocking(move || {
        let mut process = VendorProcess(
            command
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        process
            .0
            .stdin
            .take()
            .unwrap()
            .write_all(br#"{"session_id":"preflight","hook_event_name":"Stop"}"#)
            .unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(status) = process.0.try_wait().unwrap() {
                assert!(status.success());
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "bridge preflight deadline"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    worker.await.unwrap();
    listener.shutdown().await.unwrap();
    assert_eq!(
        Store::open(&journal).unwrap().sessions().unwrap().len(),
        1,
        "copied bridge must deliver with the isolated vendor environment"
    );
}

fn assert_observed_session(journal: &Path) {
    let sessions = Store::open(journal).unwrap().sessions().unwrap();
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].key().agent, Agent::Codex);
    assert_eq!(sessions[0].key().source, Source::Cli);
    assert_eq!(sessions[0].status(), Status::Ended);
    assert_eq!(
        sessions[0].sequence(),
        4,
        "four real vendor lifecycle observations"
    );
}

async fn run_vendor(executable: &Path, installation: &Installation, url: &str) {
    let mut command = vendor_command(executable, &installation.profile, &installation.project);
    command.args([
        "exec",
        "--skip-git-repo-check",
        "-c",
        "model_provider=\"agentbell_fixture\"",
        "-c",
        "model_providers.agentbell_fixture.name=\"AgentBell fixture\"",
        "-c",
        &format!("model_providers.agentbell_fixture.base_url={}", json!(url)),
        "-c",
        "model_providers.agentbell_fixture.wire_api=\"responses\"",
        "-c",
        "model_providers.agentbell_fixture.supports_websockets=false",
        "-c",
        "model_providers.agentbell_fixture.requires_openai_auth=false",
        "-c",
        "model_providers.agentbell_fixture.request_max_retries=0",
        "-c",
        "model_providers.agentbell_fixture.stream_max_retries=0",
        "-c",
        "model=\"mock-model\"",
        PRIVATE_MARKER,
    ]);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    tokio::task::spawn_blocking(move || {
        let mut process = VendorProcess(command.spawn().unwrap());
        let diagnostic = process.0.stderr.take().unwrap();
        let reader = std::thread::spawn(move || {
            let mut bytes = Vec::new();
            diagnostic.take(65537).read_to_end(&mut bytes).unwrap();
            assert!(bytes.len() <= 65536, "bounded vendor diagnostic");
            let text = String::from_utf8_lossy(&bytes).to_ascii_lowercase();
            // Only categories from this synthetic profile enter test output.
            eprintln!(
                "vendor fixture categories: trust_review={}, hook_error={}, command_missing={}",
                text.contains("untrusted") || text.contains("review"),
                text.contains("hook") && (text.contains("failed") || text.contains("error")),
                text.contains("not recognized")
                    || text.contains("not found")
                    || text.contains("cannot find")
            );
        });
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        loop {
            if let Some(status) = process.0.try_wait().unwrap() {
                assert!(
                    status.success(),
                    "vendor fixture execution failed: {status}"
                );
                reader.join().expect("vendor diagnostic worker");
                break;
            }
            if std::time::Instant::now() >= deadline {
                panic!("vendor execution deadline");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    })
    .await
    .unwrap();
}

struct VendorProcess(Child);
impl Drop for VendorProcess {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn vendor_command(executable: &Path, profile: &Path, project: &Path) -> Command {
    let mut command = Command::new(executable);
    command.current_dir(project).env_clear();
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
    command
        .env("CODEX_HOME", profile)
        .env("CODEX_SQLITE_HOME", profile)
        .env("TOKIO_WORKER_THREADS", "2");
    command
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
        let mut command = vendor_command(executable, profile, project);
        command
            .arg("app-server")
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
            hook_diagnostic(&message);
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
