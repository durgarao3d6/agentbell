# Passive hook bridge executable

## 1. Introduction
A passive hook forwards a lifecycle observation to a local application. Similar processes can forward editor task status without changing the task's result.

## 2. History and evolution
Shell tools have long combined standard input, process status and local IPC. Agent hooks use these primitives to extend an agent at configured lifecycle points.

## 3. Prerequisites
Read about child processes, standard streams, Windows credentials, timeouts and idempotency.

## 4. Mental model
Input → minimize → authenticate → deliver → verify receipt. The hook process stays silent.

## 5. Broader perspectives
A native plugin could avoid subprocess launch overhead. A small hook subprocess works with the documented command-hook interface.

## 6. AgentBell context
This code targets the Windows Codex CLI and Antigravity CLI or desktop fixture paths. Each configured pipe and root is selected outside the payload.

## 7. Walkthrough
A Windows worker parses exactly three configured arguments, creates one random delivery ID, minimizes the bounded input through the vendor adapter, then opens the vault credential and a current-thread Tokio runtime. It attempts an authenticated exchange and retries a transient failure once with the same request. A shared transport deadline bounds retry work. The main thread independently exits after three seconds to cover stalled synchronous operations. Every ordinary result exits silently with status zero. On other platforms the executable exits immediately.

## 8. Alternatives and trade-offs
A persistent retry queue could survive process exit but would need retention and protected storage. This bridge allows one bounded retry during a single invocation.

## 9. Production engineering
Keep blob provisioning and ACL validation under a trusted installer. A receipt lost after commit can cause a retry, so reuse the delivery ID and let the journal deduplicate.

## 10. Testing and debugging
Run cargo test -p agentbell-transport --locked --test hook_bridge on Windows. Diagnose credential and pipe behavior with disposable fixtures, without logging payloads or credentials.

## 11. Independent exercises
Design a neutral hook for another local event source. Simulate a receiver that disconnects after recording and explain which component prevents a duplicate.

## 12. References
Suggested reading, links unchecked. [Rust process documentation](https://doc.rust-lang.org/std/process/) covers standard stream ownership. [Tokio time](https://docs.rs/tokio/latest/tokio/time/) covers deadlines.

## 13. Self-assessment
Explain the process and transport deadlines, where the delivery ID is chosen, and why one neutral outcome can accompany several different transport outcomes.

## Windows Credential Manager

The current command accepts exactly three configured arguments: integration, hook and pipe instance. It selects the vault entry from the typed integration and instance, with no file fallback.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
