# Ingestion manifest

This crate depends only on the local adapter and domain crates. Cargo resolves their dependencies transitively. The direction is ingestion -> adapter/domain, never domain -> ingestion. Recreate the manifest and run cargo test -p agentbell-ingestion.
