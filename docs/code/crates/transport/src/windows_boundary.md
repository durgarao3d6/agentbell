# Windows creation boundary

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
LocalAllocation releases Win32-owned output through LocalFree. process_user_sid opens the primary process token with query access, owns the handle, queries the required length, allocates aligned storage and converts the returned SID into bounded UTF-16. bind creates a protected DACL for that SID, wraps the descriptor allocation, initializes non-inheritable attributes and passes the live descriptor into synchronous Tokio pipe creation. Win32 allocation and handle owners clean up on success and error.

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

authorize_peer snapshots the process SID before checking that the current thread has no impersonation token. It impersonates the pipe client synchronously, reads an identification-level token and compares its SID. Revert runs on each exit and aborts on failure to prevent continued work under an unknown token. protect_root and unprotect_root call user-scoped DPAPI without UI, bound the blob size, free native outputs, and zeroize native plaintext. They do not persist or select credentials.

## Windows Credential Manager

write_credential calls CredWriteW with a user-local persistence setting and DPAPI ciphertext. read_credential owns the CredReadW allocation with a CredFree guard, validates the reported blob size, then unwraps it. delete_credential treats a missing entry as already revoked. The FFI functions only receive the typed module's NUL-terminated names.
