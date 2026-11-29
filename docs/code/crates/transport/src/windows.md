# Windows named pipes and asynchronous IPC
## Foundations and history
Processes have separate address spaces; IPC exchanges information across them. Unix pipes date to early Unix; Windows named pipes provide named communication endpoints with Windows security semantics. Learn processes, handles, access tokens, ACLs, async futures, cancellation and timeouts.
## Implementation
exchange validates frame length and a 32-character hexadecimal instance identifier, constructs a fixed local Windows pipe path, opens it with Tokio ClientOptions, writes length and frame, reads and validates response prefix, allocates response and reads it. A three-second timeout wraps the exchange; timeout maps to TimedOut while inner I/O errors propagate. Opening is a synchronous call within the future, so the timeout is not a hard guarantee against blocking native operations. Returned bytes are not authenticated here.
## Perspectives and trade-offs
Unix-domain sockets, loopback TCP, shared memory and named pipes have different portability, copying and identity properties. A random endpoint name is not authentication. Windows server ACLs, remote-client rejection, server identity and impersonation controls need explicit design. No listener exists here; never send real secrets through this client until the trust boundary is implemented.
## Testing and independent work
No Windows exchange tests are present. Create a disposable local echo pipe using synthetic data, test malformed instance, missing endpoint, partial response and timeout. Compare blocking threads with async I/O. Explain why cancellation cannot undo a remote database commit and why local does not mean trusted.
## Suggested references (unchecked)
https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipes (Windows IPC); https://docs.rs/tokio/latest/tokio/net/windows/named_pipe/ (Rust API); https://pages.cs.wisc.edu/~remzi/OSTEP/ (OS foundations).
