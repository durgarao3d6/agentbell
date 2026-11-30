# Windows pipe creation boundary

The listener primitive binds one local pipe instance with a protected DACL for the primary process token's user SID. First-instance creation fails if the name already exists, including when a different process owns it. Remote clients are rejected by Windows. The handle is non-inheritable. Tokio exposes the security attributes through its raw Windows constructor, so the Win32 calls are isolated in one module with explicit pointer and allocation ownership. The rest of transport denies unsafe code.

The DACL grants generic read and write for compatibility with Tokio clients. Windows maps generic write to a bit also used for creating instances. The single-instance cap prevents an additional instance while the original is held. The primary token SID authorizes a Windows account across its logon sessions. It does not distinguish same-user processes. The client keeps anonymous impersonation QoS. A future explicit peer-token check needs a reviewed identification-only design and an impersonation revert guarantee where applicable.

The primitive is unwired from the desktop. The production path still needs explicit peer verification, a shutdown-aware accept loop and protected credential selection. Connection authentication must precede event transmission. The Windows CI fixture covers same-user exchange, duplicate bind rejection and rebinding after both handles are dropped. Cross-account and remote acceptance require separate runtime evidence.

Microsoft API references for review include [named pipe security](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights) and [GetTokenInformation](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-gettokeninformation).
