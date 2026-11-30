# Mutual credential authentication

## 1. Introduction
Challenge-response authentication demonstrates possession of a secret without transmitting the secret. Examples include authenticated device protocols and service connections.

## 2. History
Challenge-response predates modern network protocols; HMAC was standardized in RFC 2104 in 1997. See suggested primary references below.

## 3. Prerequisites
Study async streams, fixed-size arrays, HMAC, random challenges, timeouts and the keys chapter.

## 4. Mental model
Client sends version and nonce; server returns its nonce and server proof; client verifies and returns client proof. Server verifies before accepting events. Each proof binds both nonces and a distinct role.

## 5. Broader perspectives
TLS and Windows SSPI offer established authentication mechanisms. This small pre-shared-key protocol is not a replacement for either and has no forward secrecy or encryption.

## 6. AgentBell context
The transport module uses an already selected integration root. OS identity, ACLs, root storage and selection are external prerequisites.

## 7. Walkthrough
proof constructs a domain-separated HMAC over the version, ordered fixed-width nonces and role. verify uses the library's constant-time tag verification. client and server exchange fixed-size messages under a single three-second deadline. Both derive keys, but return them only after verifying the other role's proof. The client does not know whether the server accepted its final proof until a subsequent authenticated receipt. On any error the caller must discard the stream.

## 8. Alternatives
Prefer a reviewed standard protocol if feasible. SSPI can bind Windows identities; TLS can provide encryption and forward secrecy. This primitive requires independent security review before deployment.

## 9. Production engineering
No arbitrary lengths, no credential logging, no remote listener. A shared root proves possession, not executable identity. Relay attacks and same-user credential theft remain concerns. Limit concurrent handshakes and provision distinct roots through a protected OS boundary. Do not use this module as a standalone authorization system.

## 10. Testing and debugging
cargo test -p agentbell-transport. Duplex tests cover matching keys, wrong credentials, stale transcript proof, reflected proof and stalled peer. Additional stream-level tests reject unsupported versions before the peer callback, incomplete hello/proof bytes at EOF, a reflected server proof, and a client proof from an old server nonce. These assertions execute the full receive path rather than only the MAC helper. Windows lifecycle tests separately exercise actual pipes and durable event storage.

## 11. Independent exercises
Draw the message sequence; predict what happens when a role changes; implement a toy challenge-response with test keys; explain how a relay differs from replay.

## 12. References
RFC 2104 https://www.rfc-editor.org/rfc/rfc2104 (HMAC); RFC 8446 https://www.rfc-editor.org/rfc/rfc8446 (comparison with TLS). Suggested reading, not independently verified.

## 13. Self-assessment
Explain why a nonce is not an identity, why role separation matters, and why the final authenticated receipt is necessary.

## Current implementation

server_checked reads the version and nonce, invokes a synchronous peer authorization callback, then continues the original handshake only on success. The generic server supplies a no-op callback for callers that authorize the stream externally.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.

The final-proof helper first verifies a real server proof, then sends a reflected, replayed or truncated response. Exact PermissionDenied versus UnexpectedEof assertions distinguish authentication failure from framing failure. No event is sent during these negative handshakes. See ADR 0009 for the reviewed alternatives and remaining deployment gate.
