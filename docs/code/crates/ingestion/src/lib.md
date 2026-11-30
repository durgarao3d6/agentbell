# Idempotency, ordered ingestion and in-memory indexes

## Introduction and history
Retries are unavoidable when acknowledgements can be lost. Idempotence is a mathematical property adopted in computing to describe repeated operations with the same effect. Transaction processing and distributed messaging made deduplication a practical necessity. B-trees were introduced by Bayer and McCreight in the early 1970s. Learn ordered maps, composite keys, ownership, integer overflow and event reducers.

## Mental model and alternatives
Separate delivery identity, ingestion order and business state. An at-least-once delivery system may send the same event repeatedly; a stable ID lets a consumer recognize it. Hash maps offer expected constant-time lookup, ordered maps deterministic traversal, SQL unique constraints durable deduplication. Exactly-once effects require carefully scoped guarantees, not merely a sequence counter.

## Walkthrough
Ledger defaults to sequence zero and empty BTreeMaps. events maps (SessionKey, Id) to EventKind; sessions maps SessionKey to Session. ingest clones the composite identity, checks prior kind and returns Duplicate or ConflictingId before capacity checks. It rejects a new event at 10,000 events or a new session at 1,000 sessions. checked_add prevents overflow. It constructs an Event, calls reduce before mutating maps, inserts the new snapshot and event identity, advances sequence and returns Applied. sessions exposes a borrowed iterator over values. IngestError separates conflicts, capacity, exhausted sequence and transition errors. One mutable owner serializes updates. Map operations are logarithmic in entry count, with key-comparison costs.

## Production considerations
No eviction, restart persistence or authentication. A process crash loses state; allocation failure is not a recoverable transaction here. Arrival order is not occurrence order. Stable IDs must come from a trusted integration policy. Duplicate checking precedes capacity so legitimate retries can still succeed at the cap. A durable transaction is needed for production; see persistence.

## Tests and exercises
deduplicates_even_after_newer_events tests historical retry and conflict; namespaces_vendor_identity checks separate agents; capacity_rejects_without_mutation fills the ledger and verifies rejection preserves state. Run cargo test -p agentbell-ingestion. Add sequence-overflow and session-cap tests. Build an idempotent inventory consumer, simulate lost acknowledgements and compare hash-map versus ordered-map performance. Explain why retrying with a new ID defeats deduplication.

## Suggested reading (not independently verified)
https://www.rfc-editor.org/rfc/rfc9110 (HTTP idempotence); https://doc.rust-lang.org/std/collections/struct.BTreeMap.html (ordered maps); Kleppmann, Designing Data-Intensive Applications (delivery and consistency); Enterprise Integration Patterns, Hohpe and Woolf (idempotent receiver).

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
