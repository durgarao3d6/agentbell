# Windows pipe creation boundary

The listener primitive binds one local pipe instance with a protected DACL for the primary process token's user SID. First-instance creation fails if the name already exists, including when a different process owns it. Remote clients are rejected by Windows. The handle is non-inheritable. Tokio exposes the security attributes through its raw Windows constructor, so the Win32 calls are isolated in one module with explicit pointer and allocation ownership. The rest of transport denies unsafe code.

The DACL grants generic read and write for compatibility with Tokio clients. Windows maps generic write to a bit also used for creating instances. The single-instance cap prevents an additional instance while the original is held. The primary token SID authorizes a Windows account across its logon sessions. It does not distinguish same-user processes. The client uses identification-only QoS. The server checks the token level and SID after reading the bounded hello. It refuses threads already impersonating, performs no await while impersonating, and aborts the process if RevertToSelf fails.

The primitive is unwired from the desktop. The shutdown-aware sequential loop and protected credential selection are implemented; desktop activation and manual boundary acceptance remain pending. Connection authentication must precede event transmission. The Windows CI fixture covers same-user exchange, duplicate bind rejection and rebinding after both handles are dropped. Cross-account and remote acceptance require separate runtime evidence.

Microsoft API references for review include [named pipe security](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights) and [GetTokenInformation](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-gettokeninformation).

The single-connection accept helper can cancel pending connection or handshake I/O by dropping the endpoint. Successful authentication transfers ownership to the caller. The production loop must still choose how to drain active storage and receipt work during shutdown.

The sequential listener now preserves one exclusive handle, rejects unauthenticated clients, and starts draining at most one authenticated request before honoring shutdown. An authenticated request can finish its bounded read and write and the SQLite worker. Interruption after commit may still lose the receipt, so the same delivery ID can be retried. Desktop startup and protected provisioning remain separate.

## Serialized credential transitions

The optional lifecycle controller retains its exclusive endpoint while draining and rotating. Its bounded command queue owns accepted requests even when the caller stops awaiting the reply. It drops the old root only after the serving epoch has completed, performs vault work on a blocking worker, and acknowledges rotation after loading the new root. Restart reloads without rotating. Revoke and shutdown are terminal; failures close the endpoint rather than reuse an old root. Dropping the controller requests a drain, but the application must await explicit shutdown before stopping its runtime. External same-user credential mutations remain outside this ordering contract. Windows lifecycle fixtures cover these semantics; real vendor, multi-account, remote and desktop acceptance remain separate.

## Vault concurrency correction

The Windows Rust run for 59ce6ce passed the shell-command fixtures but failed two lifecycle starts with missing credentials during concurrent write/delete activity. A documented Windows vault lost-update behavior motivated a named, account-scoped mutex around all AgentBell native credential calls. The mutex is non-inheritable, uses an explicit user DACL, has a bounded wait and a thread-affine release guard. Independent thread/process regression fixtures preserve concurrency; tests are not serialized to conceal the issue. Third-party programs outside this coordination protocol remain a limitation. See the Windows boundary guide for reviewed API references and failure handling.

## Native boundary evidence — 2026-12-01

The [Windows run for 16f483b](https://github.com/durgarao3d6/agentbell/actions/runs/46486728500) passed the explicit second-account and SMB fixtures. A temporary ordinary account verified its real OS identity, received pipe access denied, could not read the original account's vault entry, and could not unwrap an intentionally shared encrypted root. The SMB fixture first connected to a remote-enabled control, then required access denied on the listening production endpoint; local same-user access also succeeded. The routine workspace fixtures cover squatting, anonymous QoS rejection, deadlines, frame bounds, drain/restart, concurrency and handle release. These supersede the earlier pending account/remote statements. They do not establish real vendor, interactive desktop or independent-review acceptance.
