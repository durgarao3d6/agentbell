# Dashboard dependencies

The dashboard crate reads persistence and domain types and uses Serde for serialization. It does not depend on Tauri or mutate the store. Run cargo test -p agentbell-dashboard.
