# Message authentication, binary protocols and replay protection

## Introduction and history
A message authentication code lets parties sharing a secret check integrity and authenticity. Encryption hides contents; a hash alone detects accidental changes but cannot authenticate an adversarial sender; a digital signature uses asymmetric keys. HMAC was formalized in the 1990s by Bellare, Canetti and Krawczyk and published as RFC 2104 in 1997. SHA-256 belongs to the SHA-2 family standardized by NIST. Network protocols commonly combine authentication with freshness and framing.

## Prerequisites and mental model
Learn bytes, endian order, fixed-width integers, slices, Result, mutable state, cryptographic hashes and shared secrets. HMAC computes H((K' xor opad) || H((K' xor ipad) || message)), where K' is the block-sized normalized key. Use a vetted library, not a homemade production implementation. Authentication establishes possession of a key, not OS process identity. A sequence number prevents replay only within the lifetime of a correctly provisioned channel.

## Broader perspectives
TLS provides authenticated encrypted channels; AEAD combines encryption and authentication; signatures support public verification; OS named-pipe ACLs authorize local principals. Python hmac, Go crypto/hmac and .NET HMACSHA256 expose equivalent primitives. A custom local protocol has lower conceptual overhead only if its key provisioning and threat model are sound; established protocols are generally preferable when available.

## AgentBell frame
Version (1 byte) | sequence (8 bytes big endian) | body length (4 bytes big endian) | body (0–262144 bytes) | HMAC tag (32 bytes). Header is 13 bytes; minimum frame 45 bytes. The fixed context string is included in the MAC before frame bytes for domain separation. It is not a secret.

## Function-by-function walkthrough
Auth aliases Hmac<Sha256>. Constants bound memory and specify format. Error distinguishes Size, Version, Authentication and Sequence. Channel owns a Zeroizing 32-byte key and last accepted sequence. new initializes last to zero; caller must provide fresh independent keys per connection and direction. mac creates a keyed HMAC and updates it with the context. encode rejects oversized bodies and zero sequence, reserves bounded capacity, appends version, big-endian sequence and length, body, then computed tag. It does not maintain sender sequence; caller must do so. decode first checks total bounds, splits tag from message, verifies tag using library verification, checks version, parses sequence and declared length, verifies length matches actual body, checks last.checked_add(1), advances only after all checks and returns a slice borrowed from the frame. Explicit lifetime ties result to frame rather than channel. Work is O(body length); encoding allocates, decoding returns a borrowed view.

## Alternatives and production security
Do not reuse keys across connections or directions; otherwise a captured first frame could be replayed on a fresh channel. Zeroizing reduces some residual key exposure but cannot guarantee erasure of all copies, registers or library internals. HMAC does not encrypt payloads, provision keys, authorize agent identity, prevent denial of service or protect compromised same-user processes. A verified OS transport and bounded deadlines remain required. Use CSPRNG-generated keys and reviewed key derivation where appropriate. Never log secrets or raw payloads. Protocol changes need explicit versioning and interoperability tests.

## Tests and debugging
authenticates_and_rejects_replay checks first frame, replay and next frame. rejects_tampering_and_wrong_key_without_advancing flips a body byte, tests wrong key and confirms valid frame remains accepted. rejects_gaps_and_size_violations checks sequence gap, short frame and oversized body. Run cargo test -p agentbell-protocol. Add empty/max body, authenticated invalid version/length, overflow and RFC test-vector coverage. Debug using synthetic data only; inspect offsets and lengths, not real keys.

## Independent exercises and self-assessment
Encode a toy frame with a standard HMAC library in Python and verify it in Rust. Draw the byte layout by hand. Simulate lost acknowledgements and explain why stable delivery IDs differ from channel sequences. Compare HMAC with Ed25519 and AEAD. Explain why a fresh key is essential, why a valid MAC is not authorization and why verification must precede state changes. Do not deploy exercise protocols.

## Further reading (suggested, not independently checked)
- RFC 2104: https://www.rfc-editor.org/rfc/rfc2104 — foundational HMAC construction.
- RFC 4231: https://www.rfc-editor.org/rfc/rfc4231 — interoperability test vectors.
- NIST FIPS 180-4: https://csrc.nist.gov/pubs/fips/180-4/upd1/final — secure hash standard.
- RFC 8446: https://www.rfc-editor.org/rfc/rfc8446 — TLS 1.3, established channel security.
- David Wong, Real-World Cryptography (2021) — practical cryptographic engineering.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
