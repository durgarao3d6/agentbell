# Digital signatures and model supply-chain security

## Introduction and history
A checksum identifies bytes; a digital signature binds bytes to a signing key. Public-key cryptography emerged in the 1970s; Ed25519 was introduced in the early 2010s as an Edwards-curve signature scheme. Software supply-chain security applies these primitives to provenance, updates and rollback protection. ML artifacts add parser, operator and resource-exhaustion risks. Learn hashes, public/private keys, trust roots, manifests and threat modeling.

## Mental model and perspectives
A signed manifest is a trusted statement about an artifact, not a safety certificate. Compare package signing, code signing, TUF update metadata and container provenance. HMAC requires a shared secret; public-key signatures allow verification without signing authority. ONNX is a model representation, not a sandbox.

## Walkthrough
MAX_MANIFEST is 4096 bytes and MAX_MODEL is 64 MiB. CONTEXT domain-separates signed bytes. Error separates size, signature, manifest, policy and integrity. Manifest denies unknown fields and contains schema, model, revision, release, bytes and sha256. verify rejects oversized or empty model bytes, builds context plus exact manifest bytes, calls Ed25519 verify_strict before parsing, then checks schema 1, provisional model name mithi-tiny-onnx, nonzero release at least trusted minimum and 40 ASCII hexadecimal revision characters. It checks declared size, computes SHA-256 and compares lowercase hexadecimal digest. Success verifies the supplied bytes under supplied trust configuration only. Hashing is linear in model size.

## Production considerations and alternatives
Trusted key and minimum release must come from protected configuration, not the artifact host. No production key, approved model, structural ONNX validation, revocation, sandbox or secure staging is implemented. The revision syntax does not independently prove provenance. Size limits are applied to already loaded slices. Verify and load the same protected bytes to avoid replacement races. Prefer reviewed update frameworks rather than inventing key rotation and expiry protocols.

## Tests and exercises
fixture uses a public deterministic test key and four fake model bytes. verifies_exact_bytes_and_rejects_tampering checks success, changed artifact, downgrade, wrong key and changed manifest whitespace. Run cargo test -p agentbell-model-security. Add malformed signed manifests and size boundaries. Sign a harmless text artifact with a standard library, verify it, then change one byte. Design a rollback and revocation policy. Explain why valid signatures cannot guarantee safe inference.

## Suggested reading (not independently verified)
https://www.rfc-editor.org/rfc/rfc8032 (EdDSA); https://theupdateframework.io/ (secure updates); https://slsa.dev/ (provenance); https://onnx.ai/onnx/ (model format); David Wong, Real-World Cryptography (signatures).

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
