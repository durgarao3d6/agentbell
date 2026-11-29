# Model security dependencies

Ed25519-dalek verifies signatures; sha2 computes artifact digests; Serde parses a strict manifest. Use reviewed library primitives rather than implementing cryptography. Audit and lock dependencies before release. Run cargo test -p agentbell-model-security.
