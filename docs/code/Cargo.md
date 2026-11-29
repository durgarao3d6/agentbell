# Cargo workspace

Domain defines rules, adapters normalize vendor data, ingestion is an in-memory reference, persistence stores events, protocol authenticates frames and application composes them. The application depends on infrastructure and domain; domain never depends on them. Run cargo test --workspace and cargo clippy --workspace --all-targets -- -D warnings.
