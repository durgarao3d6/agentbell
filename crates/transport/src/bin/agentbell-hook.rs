#![forbid(unsafe_code)]

// A passive hook observer. Every outcome leaves the agent workflow alone.
#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    let (finished, done) = std::sync::mpsc::sync_channel(1);
    if std::thread::Builder::new()
        .spawn(move || {
            let _ = run();
            let _ = finished.send(());
        })
        .is_ok()
    {
        // Covers stalled stdin and synchronous filesystem/open calls as well.
        let _ = done.recv_timeout(std::time::Duration::from_secs(3));
    }
}

#[cfg(windows)]
fn run() -> std::io::Result<()> {
    use agentbell_adapters::{antigravity_request, codex_cli_request};
    use agentbell_domain::event::{Id, Source};
    use agentbell_transport::{
        client::Receipt, keys::nonce, windows, windows_credentials::Integration,
    };
    use std::{fmt::Write, io, time::Duration};

    let mut args = std::env::args_os().skip(1);
    let Some(vendor) = args.next() else {
        return Ok(());
    };
    let Some(hook) = args.next() else {
        return Ok(());
    };
    let Some(instance) = args.next() else {
        return Ok(());
    };
    if args.next().is_some() {
        return Ok(());
    }
    let (Some(vendor), Some(hook), Some(instance)) =
        (vendor.to_str(), hook.to_str(), instance.to_str())
    else {
        return Ok(());
    };

    let Some(integration) = Integration::parse(vendor) else {
        return Ok(());
    };

    let mut delivery = String::with_capacity(64);
    for byte in nonce()? {
        write!(&mut delivery, "{byte:02x}").expect("writing into String");
    }
    let delivery = Id::parse(&delivery).expect("valid generated event ID");
    let input = io::stdin().lock();
    let request = match integration {
        Integration::CodexCli => codex_cli_request(input, hook, &delivery)?,
        Integration::AntigravityCli => antigravity_request(input, Source::Cli, hook, &delivery)?,
        Integration::AntigravityDesktop => {
            antigravity_request(input, Source::Desktop, hook, &delivery)?
        }
    };
    let Some(request) = request else {
        return Ok(());
    };
    let root = integration.load(instance)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let _ = tokio::time::timeout(Duration::from_millis(2_500), async {
            let first = windows::exchange(instance, &root, &request).await;
            let retry = match first {
                Ok(Receipt::Unavailable) => true,
                Err(error) => {
                    matches!(
                        error.kind(),
                        io::ErrorKind::NotFound
                            | io::ErrorKind::TimedOut
                            | io::ErrorKind::BrokenPipe
                            | io::ErrorKind::UnexpectedEof
                            | io::ErrorKind::WouldBlock
                    ) || error.raw_os_error() == Some(231)
                } // ERROR_PIPE_BUSY
                _ => false,
            };
            if retry {
                tokio::time::sleep(Duration::from_millis(50)).await;
                let _ = windows::exchange(instance, &root, &request).await;
            }
        })
        .await;
    });
    Ok(())
}
