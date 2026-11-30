# Windows named pipe integration tests

## 1. Introduction
This module teaches real local IPC testing. Local applications use IPC to communicate across process boundaries, for example when a tray utility reads the state of a background service.

## 2. History and evolution
Pipes began as stream-oriented process communication. Named endpoints allow independently launched processes to find one another. Asynchronous APIs let a runtime handle streams without allocating a waiting thread per peer.

## 3. Prerequisites
Learn process separation, handles, byte streams, length prefixes, async cancellation and proof of possession. Read the handshake and protocol guides before working with credentials.

## 4. Mental model
Local connect → prove possession → frame event → persist → verify receipt. Each stage establishes a property needed by the next stage.

## 5. Broader perspectives
Unix-domain sockets use different naming and identity APIs. An in-memory duplex stream exercises protocol behavior without depending on the operating system.

## 6. AgentBell context
The Windows pipe client uses the transport's existing handshake, framing and receipt code. The caller must select the credential for the expected integration. The IPC listener and protected provisioning have separate acceptance gates.

## 7. Code walkthrough
The handshake test creates a random test-only pipe, rejects remote clients, and verifies matching request and response keys from both roles. The exchange test uses the actual client entry point. Its server selects the synthetic root, completes the handshake, serves the framed event against SQLite, and returns the store. The test checks a verified Recorded receipt and a single sequence-one session. Both concurrent exchanges have outer deadlines.

## 8. Alternatives and trade-offs
Passing arbitrary prebuilt frames offers flexibility but allows sending before server authentication. Owning the exchange in one function makes ordering explicit. An authenticated service with multiplexing would require different limits and lifecycle rules.

## 9. Production engineering
Use a production listener with an explicit Windows DACL and peer authorization. The test pipe uses its default ACL for synthetic data only. Proof of possession authenticates the configured root. It gives neither encryption nor an OS identity assertion. Keep credentials and event bodies out of logs.

## 10. Testing and debugging
Run cargo test -p agentbell-transport --locked --test windows_pipe on Windows. Change the synthetic credential on one peer and predict what reaches SQLite. Distinguish an open error from a proof failure and a response timeout.

## 11. Independent exercises
Trace bytes exchanged before a wrong-root failure. Implement a disposable authenticated echo protocol, then change its size limit and diagnose a truncated frame. Explain the equivalent stages for a local service on another OS.

## 12. References
Suggested reading, link unchecked: [Windows named pipe integration tests reference](https://docs.rs/tokio/latest/tokio/net/windows/named_pipe/) for intermediate systems developers studying the API and platform behavior.

## 13. Self-assessment
Explain which caller establishes OS authorization, what permits the event to be sent, and why a receipt timeout cannot establish whether an event persisted.

## Windows creation boundary

The authenticated exchange uses the explicit current-user DACL. A second bind must fail while the first handle is open. A bind after the client and server are dropped checks cleanup.

## Current implementation

The same-user exchange now uses authenticate_peer. The anonymous client case exercises rejection against a real pipe. The DPAPI test decrypts a synthetic random root and rejects a truncated blob and a zero root.

## Acceptance cancellation

The existing real-pipe exchange now enters through `accept_authenticated`. A second test lets the accept start without a client, signals shutdown, and binds the same name to verify the pending endpoint was released.

The rebind check allows a five-second window for Windows to finish cancelling pending overlapped I/O. It retries only access-denied results and fails on unexpected errors or a persistent endpoint.

## Sequential listener regression

The test keeps one named pipe open across a rejected root and two valid connections. The valid connections use the same delivery ID. It checks Recorded and Duplicate receipts, signals shutdown, and reopens the journal to verify one persisted session and sequence. The client waits briefly when Windows reports a busy instance and the complete fixture has a ten-second deadline.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
