# Connection key derivation

## Introduction
A long-lived credential should not directly authenticate every message across every connection. Derive separate connection keys using fresh challenges, as in many authenticated network protocols.

## History
HMAC was standardized in RFC 2104 in 1997; later protocols use domain-separated derivation to isolate cryptographic purposes. Suggested primary references below are not independently checked.

## Prerequisites
Study byte arrays, OS random generators, message authentication, nonces, Rust ownership and zeroization.

## Mental model
Root credential + ordered client and server challenges + direction label → HMAC → one directional key. The nonce is public, not a password.

## Broader perspectives
TLS uses a more elaborate authenticated key schedule; HKDF supports extract-and-expand for input key material. Here the root is assumed uniformly random and already authenticated.

## AgentBell context
This module supplies key derivation to transport only. It neither provisions credentials nor opens pipes.

## Walkthrough
nonce fills a fixed buffer from the OS and propagates failure. derive uses a fixed domain label and two fixed-width nonces followed by a direction label. connection_keys rejects obvious invalid material and returns separate zeroizing buffers. It does not prove freshness or peer identity.

## Alternatives
A reviewed full handshake protocol or OS-authenticated channel may be preferable to custom handshake composition. Do not treat this primitive as a complete protocol.

## Production engineering
Require unique high-entropy per-integration roots, authenticated transcript, replay resistance, secure provisioning and revocation. Zeroizing wrappers reduce residual copies but do not guarantee complete memory erasure. No production listener uses this module yet.

## Testing and debugging
cargo test -p agentbell-transport. Tests verify deterministic derivation, direction separation, transcript order, root binding and invalid input rejection. No randomness statistical test can establish cryptographic security.

## Independent exercises
Draw the transcript, predict which keys change when a nonce changes, implement domain separation independently, and explain how a malicious peer could exploit an unauthenticated handshake.

## References
RFC 2104 https://www.rfc-editor.org/rfc/rfc2104 (HMAC); RFC 5869 https://www.rfc-editor.org/rfc/rfc5869 (HKDF comparison). Suggested, not independently verified.

## Self-assessment
Explain why nonces alone do not authenticate a peer, why roots must be random, and why directional keys must differ.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
