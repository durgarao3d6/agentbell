# Cargo workspace

Domain owns business rules; adapters normalize JSON; ingestion is an in-memory reference; persistence stores durable events; protocol authenticates bounded frames. Dependencies point toward the domain where needed. Protocol is independent of storage. Run cargo test --workspace and cargo clippy --workspace --all-targets -- -D warnings.
