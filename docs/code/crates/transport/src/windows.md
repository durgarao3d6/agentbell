# Windows pipe client

## 1. Introduction
This module teaches named pipe endpoints. Local applications use IPC to communicate across process boundaries, for example when a tray utility reads the state of a background service.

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
Validate the instance and body length, build the fixed local pipe path, and open it with identification-only client impersonation QoS. Pass the owned pipe and caller-selected root to the authenticated exchange. Open errors propagate, and dropping the stream releases its handle. The synchronous open is outside Tokio I/O deadlines.

## 8. Alternatives and trade-offs
Passing arbitrary prebuilt frames offers flexibility but allows sending before server authentication. Owning the exchange in one function makes ordering explicit. An authenticated service with multiplexing would require different limits and lifecycle rules.

## 9. Production engineering
Use a production listener with an explicit Windows DACL and peer authorization. The test pipe uses its default ACL for synthetic data only. Proof of possession authenticates the configured root. It gives neither encryption nor an OS identity assertion. Keep credentials and event bodies out of logs.

## 10. Testing and debugging
Use a valid 32-character hexadecimal ID for a disposable pipe. Try a malformed ID or oversized body and predict which stage rejects it. Distinguish an open error from a proof failure and a response timeout.

## 11. Independent exercises
Trace bytes exchanged before a wrong-root failure. Implement a disposable authenticated echo protocol, then change its size limit and diagnose a truncated frame. Explain the equivalent stages for a local service on another OS.

## 12. References
Suggested reading, link unchecked: [Windows pipe client reference](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipes) for intermediate systems developers studying the API and platform behavior.

## 13. Self-assessment
Explain which caller establishes OS authorization, what permits the event to be sent, and why a receipt timeout cannot establish whether an event persisted.

## Windows creation boundary

pipe_path validates the 32-character instance once for both callers. bind_local passes the local path to the Win32 boundary. The exchange validates the request body, opens the pipe with identification-only client QoS and authenticates the event exchange.

## Current implementation

authenticate_peer verifies the OS user after the bounded client hello and before server proof. The client explicitly requests identification-only QoS. The DPAPI wrappers encrypt and decrypt a caller-owned root for the current account. Persistence and rotation remain a caller responsibility.

## Shutdown-aware accept

`accept_authenticated` owns the endpoint while it waits for a connection and performs the bounded handshake. The biased select gives a ready shutdown signal priority. Shutdown returns an empty result and releases the endpoint. On success the caller receives the pipe and fresh keys. This function tackles the accept and handshake phase. After handoff, the caller controls storage and receipt completion.

## Provisioned credential input

`load_protected_root` accepts a drive-absolute Windows path, checks the opened handle refers to a file, reads at most 4,097 bytes and hands the blob to the DPAPI size and format checks. The helper expects an installation-controlled directory. Drive-absolute syntax alone is not an ACL, local-media, or reparse-point check.

## Sequential listener

`serve_local` keeps the exclusive pipe handle alive across connections. It selects shutdown before connecting and during authentication, checks OS identity and root possession, and binds fresh keys to the installation's configured agent and source. The journal opens on a blocking worker. One authenticated request is drained once accepted. After a successful write, a bounded 250 ms read gives the client time to consume its receipt before disconnect clears pipe buffers. Rejected peers and failed frame exchanges are disconnected. Listener-level connection, storage-open, and disconnect errors return to the caller. The desktop does not start this loop yet.

## Windows Credential Manager

The Windows credential module shares pipe_path validation before deriving an installation target. The hook executable uses the vault-backed credential path.

## Reserved lifecycle epochs

`serve_local` owns and drops its pipe, while the crate-private `serve_reserved` borrows the controller-owned pipe for one serving epoch. Both share the same shutdown, authentication, framing and storage behavior. When a borrowed epoch stops during authentication, its owner must disconnect before reuse to discard the interrupted peer. The lifecycle controller retains exclusive ownership through rotation and awaits authenticated work before changing the vault.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
