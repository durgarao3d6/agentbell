//! Test-only observer diagnostics. Never installed in a user profile.
#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        probe();
        let _ = sender.send(());
    });
    let _ = receiver.recv_timeout(std::time::Duration::from_secs(3));
}

#[cfg(windows)]
fn report(value: serde_json::Value) {
    use std::io::Write;
    let path = std::env::current_exe()
        .unwrap()
        .with_file_name("hook-probe.jsonl");
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    writeln!(file, "{value}").unwrap();
}

#[cfg(windows)]
fn probe() {
    use agentbell_adapters::{codex_cli_request, MAX_PAYLOAD_BYTES};
    use agentbell_domain::event::Id;
    use agentbell_transport::{keys::nonce, windows, windows_credentials::Integration};
    use std::io::Read;
    let args: Vec<_> = std::env::args().skip(1).collect();
    report(serde_json::json!({"phase":"started","args":args.len(),"stdin_type":stdin_type()}));
    if args.len() != 3 || args[0] != "codex-cli" {
        return;
    }
    let mut input = Vec::new();
    let stdin = std::io::stdin();
    let mut bounded = stdin.lock().take((MAX_PAYLOAD_BYTES + 1) as u64);
    let mut prefix = [0];
    match bounded.read(&mut prefix) {
        Ok(count) => {
            report(
                serde_json::json!({"phase":"prefix","length":count,"object":count == 1 && prefix[0] == b'{'}),
            );
            input.extend_from_slice(&prefix[..count]);
        }
        Err(error) => {
            report(serde_json::json!({"phase":"stdin_error","os":error.raw_os_error()}));
            return;
        }
    }
    if let Err(error) = bounded.read_to_end(&mut input) {
        report(serde_json::json!({"phase":"stdin_error","os":error.raw_os_error()}));
        return;
    }
    report(
        serde_json::json!({"phase":"input","length":input.len(),"bom":input.starts_with(&[239,187,191]),"nul":input.contains(&0)}),
    );
    let delivery: String = nonce()
        .unwrap()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let request =
        match codex_cli_request(input.as_slice(), &args[1], &Id::parse(&delivery).unwrap()) {
            Ok(Some(request)) => request,
            Ok(None) => {
                report(serde_json::json!({"phase":"ignored"}));
                return;
            }
            Err(_) => {
                report(serde_json::json!({"phase":"invalid_payload"}));
                return;
            }
        };
    let root = match Integration::CodexCli.load(&args[2]) {
        Ok(root) => root,
        Err(error) => {
            report(serde_json::json!({"phase":"credential_error","os":error.raw_os_error()}));
            return;
        }
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        match tokio::time::timeout(
            std::time::Duration::from_secs(2),
            windows::exchange(&args[2], &root, &request),
        )
        .await
        {
            Ok(Ok(_)) => report(serde_json::json!({"phase":"receipt"})),
            Ok(Err(error)) => {
                report(serde_json::json!({"phase":"exchange_error","os":error.raw_os_error()}))
            }
            Err(_) => report(serde_json::json!({"phase":"timeout"})),
        }
    });
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn stdin_type() -> u32 {
    use std::os::windows::io::AsRawHandle;
    // Borrow the process's standard handle only to query its OS type. No
    // ownership transfer, mutation, buffer access or raw handle logging.
    unsafe {
        windows_sys::Win32::Storage::FileSystem::GetFileType(std::io::stdin().as_raw_handle())
    }
}
