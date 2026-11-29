# Cargo workspace

Domain defines rules, adapters normalize JSON, ingestion is a reference, persistence stores events, protocol authenticates frames, application composes them, transport handles bounded I/O, and model-security verifies signed model manifests and exact artifact bytes. Model security is independent of agent data. Run cargo test --workspace and cargo clippy --workspace --all-targets -- -D warnings.
