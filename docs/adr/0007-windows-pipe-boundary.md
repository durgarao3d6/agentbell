# Windows pipe creation boundary

The listener primitive binds one local pipe instance with a protected DACL for the primary process token's user SID. First-instance creation fails if the name already exists, including when a different process owns it. Remote clients are rejected by Windows. The handle is non-inheritable. Tokio exposes the security attributes through its raw Windows constructor, so the Win32 calls are isolated in one module with explicit pointer and allocation ownership. The rest of transport denies unsafe code.

The DACL grants generic read and write for compatibility with Tokio clients. Windows maps generic write to a bit also used for creating instances. The single-instance cap prevents an additional instance while the original is held. The primary token SID authorizes a Windows account across its logon sessions. It does not distinguish same-user processes. The client uses identification-only QoS. The server checks the token level and SID after reading the bounded hello. It refuses threads already impersonating, performs no await while impersonating, and aborts the process if RevertToSelf fails.

The primitive is unwired from the desktop. The production path still needs a shutdown-aware accept loop and protected credential selection. Connection authentication must precede event transmission. The Windows CI fixture covers same-user exchange, duplicate bind rejection and rebinding after both handles are dropped. Cross-account and remote acceptance require separate runtime evidence.

Microsoft API references for review include [named pipe security](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights) and [GetTokenInformation](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-gettokeninformation).

The single-connection accept helper can cancel pending connection or handshake I/O by dropping the endpoint. Successful authentication transfers ownership to the caller. The production loop must still choose how to drain active storage and receipt work during shutdown.

The sequential listener now preserves one exclusive handle, rejects unauthenticated clients, and starts draining at most one authenticated request before honoring shutdown. An authenticated request can finish its bounded read and write and the SQLite worker. Interruption after commit may still lose the receipt, so the same delivery ID can be retried. Desktop startup and protected provisioning remain separate.
