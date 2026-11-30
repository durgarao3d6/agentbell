# Glance native window

## Purpose and prerequisites
A compact opt-in always-on-top window provides peripheral awareness. Study Tauri window builders, IPC command identity, Rust arrays and data minimization. Desktop widgets and notification areas are historical examples of peripheral UI.

## Walkthrough
show reuses an existing window or creates a small non-focused window with native close controls. glance_summary checks the invoking window label, reads the local snapshot and returns only three aggregate counts. The main snapshot command now rejects other window labels.

## Alternatives and security
A separate process could isolate the widget further but increases resource cost. Window labels restrict command scope, not OS identity. The URL fragment selects presentation only, never authorizes access. Always-on-top is explicitly requested via the tray. No automatic launch or agent commands. Counts describe history, not current activity.

## Tests and exercises
Verify tray launch, native close, no focus theft, no duplicate windows, summary-only IPC and rejection of cross-window calls on Windows. Explain why frontend routing is not an authorization boundary. Compare a shared snapshot cache with independent polling.

## Reference
https://v2.tauri.app/learn/ (not independently verified).

## Current implementation

show loads the shared index.html for a new Glance window. The React entry point selects the view by the native label. Existing windows are shown again. The glance_summary label check continues to guard the aggregate-only command.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
