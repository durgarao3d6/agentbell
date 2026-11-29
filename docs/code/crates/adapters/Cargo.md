# Adapter crate manifest

This crate depends on the local domain crate and Serde/serde_json for JSON decoding. Serde derives deserialization implementations from Rust structs. The manifest forbids unsafe code in this crate, not in its transitive dependencies. Recreate the manifest and run cargo test -p agentbell-adapters. Dependency lockfile and vulnerability review are required before release.
