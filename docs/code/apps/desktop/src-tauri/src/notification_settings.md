# Native notification settings commands

## 1. Introduction
A preference screen saves how a utility should behave. Calendar apps use the same pattern for reminders and quiet hours.

## 2. History and evolution
Desktop preference dialogs evolved from direct file writes to typed settings services. Webview apps separate visible form state from native persistence.

## 3. Prerequisites
Learn controlled inputs, HTML forms, serialization, IPC commands and synchronous SQLite work.

## 4. Mental model
Read → edit a local draft → validate → save → announce the outcome. Delivery is separately gated.

## 5. Broader perspectives
A single-process widget toolkit can call a settings service directly. A WebView crosses an explicit boundary for native work.

## 6. AgentBell context
Workspace displays and edits the three opt-in categories and optional local quiet hours. Glance remains summary-only.

## 7. Walkthrough
Settings serializes just three booleans and an optional minute pair. Both commands accept only the main window. Load converts the persisted quiet-hours value into its endpoints. Save validates the optional pair, then passes the store operation to the blocking worker. Errors use fixed messages without database paths or native details.

## 8. Alternatives and trade-offs
Autosave can reduce clicks but advertises changes during partial time edits. An explicit save keeps incomplete edits local and provides a clear commit point.

## 9. Production engineering
Validate at the native boundary even when the UI checks input. Keep controls separate from permission to send native notifications.

## 10. Testing and debugging
Run Windows desktop CI and manually save and reload settings. Invoke from Glance and check that the command rejects the window before opening the store.

## 11. Independent exercises
Build a small preference form for a separate program. Inject a failed save, preserve the draft and explain how a retry reaches durable storage.

## 12. References
Suggested reading, link unchecked. [Tauri commands](https://v2.tauri.app/develop/calling-rust/) explains command payloads and native results.

## 13. Self-assessment
Explain how the draft, persisted value and delivery gate can differ and why each needs an independent check.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
