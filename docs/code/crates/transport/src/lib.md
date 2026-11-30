# Framing a byte stream before interpreting messages

## 1. Introduction
A stream carries bytes without preserving application message boundaries. Length-prefixed framing tells a receiver how many bytes belong to the next message. Local services, file formats and network protocols all need an equivalent boundary.

## 2. History and evolution
Stream interfaces let applications reuse I/O abstractions across files and connections. Message boundaries then become an application responsibility. Suggested historical reading is Stevens, Unix Network Programming; historical details were not independently researched in this change.

## 3. Prerequisites
Learn byte arrays, big-endian integers, partial reads, EOF, Read/Write traits and fallible allocation limits. First encode a two-byte toy message as a four-byte length followed by its body.

## 4. Mental model
Read length → validate bounds → allocate → read exactly one frame. A parcel label is a useful analogy, but a malicious sender can lie about both the length and contents. Framing is not authentication.

## 5. Broader perspectives
Fixed records waste space; delimiters require escaping. TCP and named pipes can expose stream interfaces. HTTP and RPC frameworks offer more elaborate framing and negotiation, with larger implementation and compatibility costs.

## 6. AgentBell context
The protocol frame contains a bounded body plus 45 bytes of authenticated envelope overhead. Transport coordinates framing, authentication, OS authorization and persistence through separate modules. Windows-only modules are excluded from portable builds. Only windows_boundary is permitted unsafe FFI; lifecycle and credential orchestration remain safe Rust.

## 7. Code walkthrough
MIN_FRAME is 45; MAX_FRAME adds the protocol body limit. checked_length rejects sizes outside that inclusive interval. read_frame reads four bytes, decodes a big-endian u32, validates before allocation and uses read_exact for the body. write_frame validates before emitting the prefix and body with write_all. Both perform linear work in the frame size; errors propagate without interpreting partial content.

Module declarations expose connection, async_connection, client, keys and handshake. On Windows, windows provides pipe operations, windows_credentials provides typed vault access, and windows_lifecycle serializes drain/restart/rotate/revoke/shutdown. The private windows_boundary declaration isolates Win32 pointer/handle operations under the sole unsafe lint exception.

The unit tests round-trip an authenticated frame, reject zero/44/u32::MAX lengths before reading a body, and reject a truncated frame. These are framing tests, not proof that the Windows boundary works.

## 8. Alternatives and trade-offs
Allocating a maximum-size buffer avoids per-frame allocation but costs memory per client. Streaming authentication is possible but harder to integrate with validation before persistence. The small bounded frame supports the current one-event-per-connection design.

## 9. Production engineering
Length bounds do not stop a slow sender. Async connection code supplies deadlines; a controller limits concurrency and owns shutdown. Callers must never treat an arbitrary valid-sized frame as authorized. Keep raw payloads and credentials out of diagnostics.

## 10. Testing and debugging
Run cargo test -p agentbell-transport --locked. Simulate partial readers and verify that read_exact handles them. A truncated stream returns UnexpectedEof. Windows lifecycle tests must run on Windows; a portable success does not execute those tests.

## 11. Independent exercises
Predict the outcome of a prefix promising 44 bytes. Write a toy framed-file reader from scratch, impose a new maximum, debug an implementation using one read instead of read_exact, and transfer the design to a Unix-domain socket. Keep expected outputs and solutions separate.

## 12. References
Suggested external reading, links unchecked: [Rust Read](https://doc.rust-lang.org/std/io/trait.Read.html), beginner/intermediate partial-read behavior; [TCP specification](https://www.rfc-editor.org/rfc/rfc9293), advanced stream semantics; Stevens, Unix Network Programming, stream I/O models. Repository protocol and connection guides explain the local envelope and authentication rules.

## 13. Self-assessment
Explain why one read is not one message, why bounds precede allocation, and which layer supplies authorization and deadlines. Implement a framed reader independently and justify its behavior at every length boundary.

## Explicit installation backend

The Windows-only windows_installation module adds protected snapshot preparation, recoverable receipts, guarded native replacement and exact rollback. It does not automatically install hooks or enable monitoring. Its matching guide explains the separate consent and filesystem responsibilities.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
