# Native desktop shells, WebViews and asynchronous commands
## Foundations and history
Desktop applications traditionally use native widgets; embedded browser engines later enabled HTML interfaces in native shells. Electron popularized bundled Chromium desktop apps; Tauri uses platform WebViews and a Rust host. Learn processes, UI threads, async executors, filesystem paths, Rust closures and IPC.
## Walkthrough
cfg_attr sets Windows GUI subsystem outside debug builds. dashboard_snapshot is an async Tauri command taking AppHandle, resolves app_local_data_dir and maps failure to coarse text. spawn_blocking moves directory creation, Store::open and snapshot to a blocking worker. move transfers directory ownership. await handles worker failure separately from inner Result; final question mark unwraps outer result. main builds Tauri, registers only dashboard_snapshot, generates context from configuration and starts event loop; expect treats startup failure as fatal.
## Perspectives and production concerns
Compare WinUI, Qt, Electron and Tauri on portability, native integration and deployment. Async is not automatically nonblocking; SQLite work belongs off the executor. UI command is read-oriented but Store::open can create/migrate data. No arbitrary path input, shell command or live hooks. App-data path alone is not proof of secure ACLs or reparse-point safety. Command rate limits, native authorization review and runtime testing remain necessary.
## Exercises and debugging
Build a tiny native notes viewer using a temporary journal. Compare blocking and worker-thread behavior under slow storage. Test unavailable directory, invalid schema and empty journal. Explain nested Result, move capture and why WebView IPC is a trust boundary. Run cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml; actual Windows behavior requires manual verification.
## Suggested references (unchecked)
https://v2.tauri.app/ (architecture); https://learn.microsoft.com/en-us/microsoft-edge/webview2/ (Windows WebView); https://rust-lang.github.io/async-book/ (async); https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html (blocking work).

## Tray setup
The setup callback installs the native tray before the event loop begins. Failure propagates instead of silently starting without the expected controls.

## Glance command scope
The main snapshot command checks the invoking window label. A shared private snapshot reader supports the summary-only Glance command.

## Current implementation

with_store centralizes the local journal path and worker boundary. It opens SQLite on the blocking pool, then runs the supplied typed operation. The Tauri handler registers the two Workspace settings commands beside the existing dashboard handlers.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
