# Cargo workspace

Domain defines rules, adapters normalize JSON, ingestion is a reference, persistence stores events, protocol authenticates frames, application composes them, and transport handles bounded stream I/O. Windows-specific dependencies stay in transport. Run cargo test --workspace and cargo clippy --workspace --all-targets -- -D warnings.
