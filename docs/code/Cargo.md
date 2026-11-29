# Cargo workspace

Cargo groups domain, adapters and ingestion crates under one workspace. Domain owns business rules, adapters normalize vendor JSON, ingestion coordinates deduplication and state transitions. Dependencies point toward the domain. Resolver 2 controls feature resolution. Run cargo test --workspace and cargo clippy --workspace --all-targets -- -D warnings. Recreate the manifest and explain why the domain must not depend on adapters or ingestion.
