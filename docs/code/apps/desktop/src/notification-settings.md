# Workspace notification settings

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
The Settings type matches the invoke payload. formatTime and readTime convert minute counts to and from native wall-clock fields. The effect loads settings on native hosts, retries on request and ignores stale completion after cleanup. The form keeps category state in React and uses native time inputs and FormData. Save validates distinct endpoints, disables controls while pending and presents a status message. Outside Tauri the component stays hidden.

## 8. Alternatives and trade-offs
Autosave can reduce clicks but advertises changes during partial time edits. An explicit save keeps incomplete edits local and provides a clear commit point.

## 9. Production engineering
Validate at the native boundary even when the UI checks input. Keep controls separate from permission to send native notifications.

## 10. Testing and debugging
Open the section in Windows, load defaults, save overnight quiet hours, then reopen the application. Try the same start and end, and check keyboard operation and announcements.

## 11. Independent exercises
Build a small preference form for a separate program. Inject a failed save, preserve the draft and explain how a retry reaches durable storage.

## 12. References
Suggested reading, link unchecked. [Tauri commands](https://v2.tauri.app/develop/calling-rust/) explains command payloads and native results.

## 13. Self-assessment
Explain how the draft, persisted value and delivery gate can differ and why each needs an independent check.
