# Transport manifest

## 1. Introduction
A local service uses OS-managed access to restrict which accounts may connect. The same pattern applies to a desktop utility talking to a privileged local service.

## 2. History and evolution
Named pipes extended process streams with endpoints independently launched processes can find. Windows associates security descriptors with those endpoints.

## 3. Prerequisites
Learn access tokens, SIDs, DACLs, Rust ownership and native pointer alignment.

## 4. Mental model
The process token identifies the account. The DACL restricts pipe opens. Credential proof separately authenticates messages.

## 5. Broader perspectives
Unix-domain sockets can use filesystem permissions and peer credentials. Windows uses a separate object namespace and security descriptors.

## 6. AgentBell context
The Windows transport uses a single local pipe with no network fallback. The desktop has no active listener.

## 7. Walkthrough
The package declares local crate dependencies and Tokio, cryptography and randomness support. The Windows-only windows-sys dependency exposes token and descriptor APIs. The crate lint denies unsafe except in its explicitly annotated Windows FFI module.

## 8. Alternatives and trade-offs
A default DACL is simpler but does not explicitly scope the allowed account. A logon SID could narrow scope further at the cost of changing which local sessions can connect.

## 9. Production engineering
Never log credentials or raw frames. An exclusive bind protects the live endpoint and a fresh handshake authenticates its peer before event data. Same-account access and OS peer verification remain separate considerations.

## 10. Testing and debugging
Run the Windows transport tests. A bind collision should fail while the first handle is open, and an authenticated synthetic event should persist once.

## 11. Independent exercises
Sketch a lifetime diagram for both Win32 allocations. Predict which guard releases each resource after a failed call. Design a cross-account test in a disposable Windows VM.

## 12. References
Suggested reading, link unchecked: [Microsoft named pipe security](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights) for intermediate systems programmers studying access masks.

## 13. Self-assessment
Explain why the DACL and handshake solve different problems and how the handle lifetime enforces the instance limit.

## Current implementation

Windows API feature flags expose named-pipe peer impersonation and DPAPI through the existing windows-sys dependency.

## Hook executable dependencies

The direct adapter dependency lets the hook binary minimize bounded input before building an authenticated request. Cargo auto-discovers the `agentbell-hook` binary under src/bin.

Tokio's sync feature supplies the one-shot shutdown signal used by the sequential listener's Windows integration test.

## Windows Credential Manager

The Windows dependency enables the Credential Manager API surface through Win32_Security_Credentials.

## Windows file transactions

Win32_Storage_FileSystem exposes CreateFileW, ReplaceFileW and MoveFileExW through the existing locked windows-sys package. This adds an API feature, not a new package or an automatic install action. The unsafe calls remain isolated in windows_boundary; safe code owns bounded snapshots and recovery policy. Run Windows transaction fixtures and the full workspace checks after changing this feature set.

The serde_json development dependency supports structured RPC requests/responses in the real Codex configuration fixture. It is already present in the resolved graph; the root lockfile records the new direct development edge. Production transport adds no JSON-RPC service or vendor executable dependency. The pinned vendor binary is downloaded and checked only by the explicitly selected CI fixture.
