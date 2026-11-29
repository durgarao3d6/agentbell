# Windows client impersonation protection

## Introduction
A named-pipe server can potentially impersonate its client. A client should explicitly restrict the impersonation level rather than rely on defaults.

## Prerequisites and context
Understand Windows access tokens, impersonation levels, named pipes, and the distinction between authentication and authorization. Windows NT introduced token-based access control; Unix-domain sockets instead commonly expose peer credentials through operating-system-specific socket options.

## Implementation
ClientOptions::security_qos_flags sets SECURITY_SQOS_PRESENT (0x00100000) with SECURITY_ANONYMOUS (zero). This requests anonymous impersonation, limiting the server's ability to obtain the client's identity through impersonation. The local pipe path and bounded exchange remain unchanged.

## Tradeoffs
Anonymous impersonation is intentionally restrictive. A future server that requires identification through impersonation must revisit this policy explicitly, or use a separately reviewed peer identity mechanism. This flag does not authenticate the server, establish an ACL, or protect against same-user malware. Do not send secrets over the raw exchange.

## Testing and debugging
Windows CI must compile the API call. A Windows integration test must verify the effective impersonation level and confirm the intended identity mechanism works. Compilation alone does not establish these properties.

## Exercise
Compare anonymous, identification, impersonation and delegation levels. Explain why a client should not grant more privilege than its server needs.

## Suggested references
https://learn.microsoft.com/en-us/windows/win32/secauthz/impersonation-levels
https://docs.rs/tokio/latest/tokio/net/windows/named_pipe/struct.ClientOptions.html
References not independently verified in this change.
