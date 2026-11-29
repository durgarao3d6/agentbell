# ADR-0004: SQLite append-only event journal

Use SQLite transactions and a unique composite delivery identity to persist normalized observations. Derive session state by bounded replay rather than maintaining a second projection in this slice. Keep in-memory ingestion as a reference, not a second production store. No retention policy yet; fail closed at capacity. Private Windows app-data location, ACLs, authenticated transport, file restart tests, dependency locking and audit are prerequisites to production. No raw hook payloads stored.
