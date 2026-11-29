# Read-only dashboard projection

A DTO is a data transfer object. SessionView converts domain enums into explicit stable strings, keeping UI semantics independent of Rust enum serialization. Sequence is a decimal string to avoid JavaScript integer precision loss. snapshot reads persisted sessions and maps them to DTOs. It explicitly reports live monitoring as unverified. Stop observed is not task success, and all statuses are historical observations, not current presence.

Rebuild the DTO and From implementation, then the snapshot function. Test empty storage and stop semantics. Add tests for every status and agent. Do not expose raw database errors or session identifiers outside the local trusted UI. No frontend, Tauri command, live freshness or notifications are implemented here.
