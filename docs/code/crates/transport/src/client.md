# Authenticated client receipts

## Why this matters
A successful write to a pipe does not prove that the intended receiver processed a request. A receipt must be authenticated and interpreted separately from transport success.

## Prerequisites and mental model
Study Rust ownership, Result, byte slices, HMAC and directional session keys. Think of the request and receipt as two separately authenticated envelopes. The single-use PendingReply owns the response channel, so Rust prevents verifying another reply through that value.

## History and broader perspective
Message authentication predates modern IPC; HMAC was standardized in RFC 2104 in 1997. HTTP over TLS normally delegates peer authentication to TLS; local IPC must explicitly establish its trust boundary. In TypeScript a consumed flag could emulate this ownership pattern, but Rust moves enforce it at compile time.

## Walkthrough
- prepare rejects equal directional keys, encodes sequence one, and returns a frame and pending verifier.
- PendingReply::verify consumes self, authenticates the response and maps only five known receipt values.
- Receipt distinguishes durable recording, duplication, ignoring, rejection and unavailability. None means the agent completed its task.

## Alternatives and production constraints
A multi-request channel would require persistent sequence tracking and lifecycle controls. This design deliberately permits one request per connection. Fresh independently provisioned keys, OS peer identity, deadlines and secure pipe ACLs are still required. Never transmit real credentials using the current raw exchange primitive. Authentication does not encrypt payloads.

## Tests and debugging
cargo test -p agentbell-transport. Tests cover every receipt, wrong direction key, unknown body, wrong sequence and equal keys. Add a tampered tag test and a complete duplex integration test. Do not log key material or raw payloads.

## Rewrite exercise
Implement the receipt mapping without looking at the source. Explain why consuming self is stronger than a mutable boolean, and why an authenticated rejected receipt is not a transport error.

## Suggested references
RFC 2104: https://www.rfc-editor.org/rfc/rfc2104 ; Rust ownership: https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html . Links not independently verified in this change.

## Self-assessment
Can you explain why this codec alone cannot authenticate a Windows pipe server? Can you distinguish a receipt from agent task success?

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
