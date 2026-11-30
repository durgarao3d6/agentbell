# Rotating a credential without abandoning work

## 1. Introduction
Changing a stored password does not remove copies already loaded by running services. A lifecycle controller coordinates the service and its credential store. The same problem occurs in database connection pools and local sync applications. The outcome here is precise: after rotation returns successfully, no serving task retains the old root, the pipe name remains exclusively owned, and subsequent connections use the new root.

## 2. History and evolution
Message-driven services serialize changes through an owner rather than letting every caller mutate shared state. This is an application of the actor approach; a historical starting point is Hewitt, Bishop and Steiger's 1973 actor paper (suggested reading, not independently checked here). This implementation uses a Tokio task and channels rather than a distributed actor framework.

## 3. Prerequisites and learning order
Read the Windows pipe, handshake and credential guides first. Understand an owned handle, a future, a bounded channel, a one-shot reply and cancellation. First implement a toy counter whose owner accepts Increment and Read messages. Notice that discarding a reply cannot undo an increment already accepted by the owner.

## 4. Mental model
Running → Draining → credential operation → Running or terminal Stopped/Failed. One task owns both the pipe and the root. The request queue holds at most eight requests. A caller's future only sends a request and waits for its reply; the serving task owns execution. Dropping a caller after enqueueing does not cancel the accepted operation.

## 5. Broader perspectives
A mutex can serialize callers, but cancellation can release the guard while a separately spawned blocking operation continues. An owner task makes that operation's lifetime independent of the requesting UI. Go channels and a dedicated service thread can implement the same ordering. A database transaction alone cannot atomically coordinate a Win32 credential and an active stream.

## 6. AgentBell context
`Listener` is an opt-in backend primitive. It does not expose a Tauri command, install vendor hooks or declare monitoring verified. Construction requires an existing typed integration credential. The same exclusive named-pipe handle remains reserved during restart and rotation. The desktop must eventually own this controller and await shutdown before exiting its runtime.

## 7. Code walkthrough
`Status` contains only fixed lifecycle labels; it never carries paths, payloads or credentials. `Action` and `Request` describe a bounded control message and one-use reply. `start` loads the credential on a blocking worker, binds the exclusive endpoint, creates the channels and spawns the owner. Failure before bind leaves no endpoint. Failure to bind does not mutate a credential.

`status` reports the latest state and converts an unexpectedly closed watch channel into Failed. `restart`, `rotate`, `revoke` and `shutdown` delegate to `request`. Terminal operations close the owner; subsequent requests return a generic BrokenPipe error through `stopped`.

`credential` performs optional rotation and loading in one blocking worker. `run` starts one serving epoch and selects between its completion and the next request. A request signals graceful shutdown and awaits the existing serving future. Only after that future completes is the zeroizing old root dropped. Restart/rotation disconnect interrupted unauthenticated peers, retain the reserved pipe and load the next root. Revoke deletes the vault target. Shutdown preserves it. Terminal paths drop the pipe before acknowledging. A failed load, disconnect or mutation terminates the controller rather than silently reusing an old root. Work is sequential; only one connection and one lifecycle operation can run at a time.

## 8. Alternatives and trade-offs
Dropping and rebinding the endpoint creates a name-squatting gap. Aborting the serving task can abandon a SQLite worker after it commits but before a reply. Retaining the handle and awaiting its drain avoids these problems. A terminal failure requires constructing a fresh controller after investigating its cause. There is no automatic restart loop that could hide repeated failures.

## 9. Production engineering
All application lifecycle mutations must go through this owner while it is active. Low-level vault functions remain available for initial provisioning and tests; external same-user software can still replace credentials, and this controller cannot stop that. Store operations and framing have their own time limits, but shutdown is not a hard real-time guarantee. Runtime/process termination can interrupt the drain. Callers needing confirmed cleanup must await `shutdown`, not merely drop the handle. A successful rotation acknowledges backend state, not a live vendor integration or native notification test.

## 10. Testing and debugging
Run `cargo test -p agentbell-transport --test windows_lifecycle --locked` on Windows. The fixtures use random pipe names and temporary credential targets. Test stale proofs, durable duplicate handling, cancellation after enqueueing, interrupted handshakes, unexpected vault deletion and owner drop. A status stuck in Draining means investigate outstanding storage or stream work; never log the root or event body to diagnose it.

## 11. Independent exercises
Predict what happens when a caller drops its rotation future before and after enqueueing. Reimplement the controller for an in-memory service. Add two simultaneous rotation requests and reason about their order. Debug a variant that drops the root before its serving future finishes. Transfer the design to reloading a TLS certificate in a local service. Keep solutions separate from the exercise code.

## 12. References and further reading
Tokio's installed named-pipe implementation was inspected during this change: `connect` documents cancellation safety; Mio's disconnect implementation cancels pending I/O after a successful disconnect. Suggested external reading, links not checked here: [Tokio mpsc](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html), intermediate queue/backpressure semantics; [Tokio select](https://docs.rs/tokio/latest/tokio/macro.select.html), cancellation and polling order; [Microsoft DisconnectNamedPipe](https://learn.microsoft.com/en-us/windows/win32/api/namedpipeapi/nf-namedpipeapi-disconnectnamedpipe), OS buffer behavior.

## 13. Self-assessment
Explain why credential replacement is not revocation of an in-memory root. Draw every failure transition. Implement the queue without consulting this file and justify when a lifecycle reply may be sent. Distinguish controller guarantees from same-user malware resistance and full Windows product acceptance.
