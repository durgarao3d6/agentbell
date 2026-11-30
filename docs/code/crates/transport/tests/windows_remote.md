# Verifying named-pipe remote rejection

## Purpose and prerequisites
Named pipes can be reached through SMB as well as a local device path. A desktop utility that promises local-only ingestion must test that distinction. This fixture needs Windows, Tokio's named-pipe types and a disposable VM with working SMB loopback. Read the production boundary guide and learn the difference between a local `\\.\pipe` name and a `\\localhost\pipe` UNC name before running it.

## Mental model and broader context
A negative network result proves little by itself: a stopped service, broken authentication or wrong path can all prevent connection. The test first establishes a working remote-enabled control, then compares the production endpoint. This is the same experimental control principle used in firewall and service authorization tests. Windows exposes remote pipe connections through SMB; Unix-domain sockets have a different address model. No claim about the historical origin of controlled experiments is made here.

## Walkthrough
The test generates a random public suffix and reserves a test-only control pipe with remote clients explicitly allowed. A blocking task opens its SMB loopback name; a fifteen-second timeout bounds observation. The helper polls ConnectNamedPipe before starting the open so a disconnected instance is listening again. Failure here is a failed fixture, never evidence of successful remote rejection.

Next it creates the production user-scoped pipe and connects locally from the same account. This confirms the endpoint exists and admits the intended caller. After disconnecting, a separate blocking task opens the production name over SMB loopback. It must return exactly Windows `ERROR_ACCESS_DENIED`; busy, unavailable, missing path and timeout errors do not pass.

The blocking tasks keep synchronous Windows opens off the asynchronous executor. Dropping the client and server releases their handles. Tokio timeouts bound the test's wait but cannot forcibly cancel an already running blocking Windows call; the disposable runner and job deadline are the outer process boundary. No payload, root credential or user configuration is transmitted.

## Trade-offs and production limits
The test uses actual SMB loopback, not a socket mock or a second machine. It establishes the Windows remote-transport flag on this VM; routed-network firewall configuration and external host authentication are separate concerns. The control deliberately uses Tokio's default ACL and is test-only. Production uses its explicit user DACL. Both endpoints have unpredictable fixture names, and no fallback network listener is added.

The test is ignored by ordinary workspace runs because many developer systems disable SMB. CI explicitly selects it on its disposable Windows VM. A service or authentication failure remains visible and must be diagnosed rather than skipped. This fixture does not verify cryptographic authentication, remote confidentiality, or same-user malware resistance.

## Testing, debugging and exercises
Run `cargo test -p agentbell-transport --test windows_remote --locked -- --ignored --exact remote_transport_is_available_but_production_pipe_rejects_it` only on an appropriate disposable Windows VM. Inspect which positive control failed before interpreting the final assertion. Linux excludes this file.

Predict the result if the control's remote flag is accidentally enabled for production. Build a small independent service test with both allowed and denied clients. Diagnose a stopped SMB service without treating it as a security pass. Adapt the pattern to a firewall rule test and identify the necessary positive control. Explain why a successful compile cannot replace this native execution.

## References and self-assessment
The Windows boundary guide links the reviewed Microsoft named-pipe security and Tokio APIs. Suggested unchecked reading: Microsoft's named-pipe client documentation for UNC naming and remote authentication, and Tokio's `spawn_blocking` documentation for cancellation limits. Explain separately what the control, local client and remote rejection establish, and name a threat outside this fixture's evidence.

The first SMB run connected to the remote-enabled control but returned PIPE_BUSY for the production instance after its local disconnect. `open_smb` now uses a biased select to arm ConnectNamedPipe before launching the blocking open, for both endpoints. It still requires exactly ACCESS_DENIED for production; busy, unavailable and timeout errors cannot pass.
