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

## Credential store synchronization

Windows CI exposed lost entries while independent fixtures wrote and deleted distinct credentials concurrently. The Windows native keyring store maintainers document this behavior and use a per-user named mutex. vault_lock applies that strategy to all AgentBell CredRead/CredWrite/CredDelete calls across processes and logon sessions. It rejects an impersonating thread, derives a Global namespace name from the process user's SID, and creates or opens a non-inheritable mutex with a protected DACL granting only that SID synchronize and release rights. A one-second wait bounds contention. Timeout, access failure, namespace collision and abandoned ownership fail closed. An abandoned wait still owns the mutex, so its guard releases it before returning the error.

VaultLock owns its handle and carries a PhantomData<Rc<()>> marker to make the guard neither Send nor Sync. Drop releases on the acquiring thread, then OwnedHandle closes it. Release failure aborts rather than continuing under an invalid ownership assumption. No lock spans an await. Credential operations run on blocking workers in the lifecycle controller. The guard serializes individual native calls, not an entire installation workflow; the listener controller still supplies drain/rotation ordering.

A malicious local process may squat on or hold the named mutex and cause a bounded failure. The lock carries no secret and does not authenticate clients. Unrelated credential applications that do not use this mutex can still race Windows vault writes. This is a reliability boundary, not a claim of protection from same-user malware.

References checked 2026-11-30: [Windows native keyring store warning](https://github.com/open-source-cooperative/windows-native-keyring-store#warning) explains concurrent lost updates; [CreateMutexExW](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-createmutexexw) describes name/access behavior; [WaitForSingleObject](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-waitforsingleobject) documents ownership on abandonment. Exercise: explain why an in-process Mutex cannot coordinate several hook executables, and why an abandoned wait must still release its handle's ownership.

## Protected installation files

file_name encodes a validated path as NUL-terminated UTF-16 and rejects interior NUL. private_file rejects impersonation, creates a protected current-user full-control DACL and returns a non-inheritable File with no sharing. CREATE_NEW is used for immutable artifacts; OPEN_ALWAYS is reserved for the persistent lock file. OPEN_REPARSE_POINT avoids following a substituted leaf, and the safe caller verifies the opened handle's metadata. replace_file uses ReplaceFileW for an existing target with no ignored ACL/merge errors, or MoveFileExW without overwrite/cross-volume fallback for a missing target. Names and descriptors remain live through synchronous FFI; successful raw handles move immediately into OwnedHandle and File. The caller supplies path validation, bounds, receipts, comparisons and recovery. See the installation guide for the checked Windows API references and documented partial-failure limits.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
