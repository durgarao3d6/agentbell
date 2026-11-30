# Asynchronous authenticated exchange

## 1. Introduction
This module teaches bounded asynchronous streams. Local applications use IPC to communicate across process boundaries, for example when a tray utility reads the state of a background service.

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
The prefix reader checks the length before allocation. The writer bounds prefix, body and flush. Exchange authenticates the server, builds the framed request with directional keys, and verifies the one-use receipt. It is compiled for Windows and in tests. Serve owns the stream, connection and store, and runs the verified request through a blocking SQLite worker. It returns the store after writing the receipt. A lost receipt can follow a commit, so retry with the same delivery ID.

## 8. Alternatives and trade-offs
Passing arbitrary prebuilt frames offers flexibility but allows sending before server authentication. Owning the exchange in one function makes ordering explicit. An authenticated service with multiplexing would require different limits and lifecycle rules.

## 9. Production engineering
Use a production listener with an explicit Windows DACL and peer authorization. The test pipe uses its default ACL for synthetic data only. Proof of possession authenticates the configured root. It gives neither encryption nor an OS identity assertion. Keep credentials and event bodies out of logs.

## 10. Testing and debugging
Run the transport tests for wrong root, framing limits, stalls and retry after a lost receipt. Reimplement a whole-message timeout and compare it to a timeout per byte. Distinguish an open error from a proof failure and a response timeout.

## 11. Independent exercises
Trace bytes exchanged before a wrong-root failure. Implement a disposable authenticated echo protocol, then change its size limit and diagnose a truncated frame. Explain the equivalent stages for a local service on another OS.

## 12. References
Suggested reading, link unchecked: [Asynchronous authenticated exchange reference](https://tokio.rs/tokio/tutorial) for intermediate systems developers studying the API and platform behavior.

## 13. Self-assessment
Explain which caller establishes OS authorization, what permits the event to be sent, and why a receipt timeout cannot establish whether an event persisted.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
