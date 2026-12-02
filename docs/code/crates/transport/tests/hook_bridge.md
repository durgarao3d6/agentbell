# Windows hook executable integration tests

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
The positive test creates a unique vault entry containing a user-scoped DPAPI blob and starts the actual Windows executable for each vendor. The server authenticates the child, accepts its framed data, and checks one session under the configured identity. The child checks cover silent exit. The negative test rejects an unprovisioned credential and confirms silence and a successful exit. No actual hook configuration is accessed.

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

The current fixture provisions uniquely named Credential Manager entries and uses a drop guard to remove them. It checks root replacement, source isolation, repeated revocation, refusal to start an unprovisioned listener, and real child process delivery for each vendor.

## Planned Windows command execution

planned_commands_deliver_through_windows_shells constructs a pure vendor plan, verifies its exact Stop command is present, and runs that command through cmd.exe and Windows PowerShell. For each shell it exercises Codex CLI and Antigravity CLI with random vault entries and temporary SQLite journals. It checks silent successful exit, drains the lifecycle controller and verifies one persisted session. This verifies shell invocation and synthetic transport; it does not load a real vendor hooks.json. Paths requiring quoting are deliberately outside the planner's currently supported subset.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.


The planned-command test now retains the stdin writer until the actual bridge process exits, for both cmd and PowerShell and both vendor schemas. This reproduces launchers that do not provide EOF while waiting for a hook. A silent process exit alone is insufficient: the test still drains the listener and verifies persisted observations. The old read-to-EOF behavior would hit the passive watchdog and fail the journal assertion.
