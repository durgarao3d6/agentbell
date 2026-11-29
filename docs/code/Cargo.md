# Cargo workspace

Domain defines rules; adapters normalize JSON; ingestion is a reference; persistence stores events; protocol authenticates frames; application composes them; transport handles bounded I/O; model-security verifies signatures and digests; dashboard projects stored state for the UI. Run cargo test --workspace and cargo clippy --workspace --all-targets -- -D warnings.
