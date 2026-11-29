# Cargo workspace

Cargo groups domain, adapters, ingestion and persistence crates. Domain owns business rules; adapters normalize vendor JSON; ingestion is the in-memory reference; persistence provides the durable journal. Dependencies point toward domain. Run cargo test --workspace and cargo clippy --workspace --all-targets -- -D warnings. Recreate the manifest and explain why domain must not depend on SQLite.
