# Embedded databases and durable event journals

## Introduction, history and prerequisites
A database manages structured information and coordinates access to it. Codd's 1970 relational model separated logical relations from physical storage. SQLite began in 2000 as an embedded database, avoiding a separate server process. Learn relations, primary and unique keys, SQL, B-trees, transactions, Rust Result and ownership before studying this module. ACID means atomicity, consistency, isolation and durability; actual durability depends on configuration, filesystem and hardware.

## Mental model and broader perspectives
An event journal is a chronological ledger; a projection is a derived view. Unlike an update-in-place table, replay can reconstruct a snapshot. PostgreSQL uses a server architecture; Redis emphasizes in-memory data structures; an append-only file requires custom locking, recovery and indexing. SQLite offers transactional SQL in-process, appropriate for modest local workloads. WAL and rollback journaling are alternative SQLite mechanisms; this code does not explicitly enable WAL.

## Walkthrough
StoreError separates database failures, unknown schema, corrupt journal, conflicts and capacity; From converts rusqlite errors for the question-mark operator. Outcome distinguishes recorded and duplicate. Store owns a Connection. agent_code, source_code and kind_code explicitly map enums to stable integers, independent of declaration order. decode reverses mappings, validates both IDs and converts signed sequence to unsigned; unknown codes fail closed. open opens the caller-selected path and delegates initialize. initialize sets a two-second busy timeout, disables trusted schema, enables foreign keys, starts an immediate transaction, reads user_version, creates schema for zero, accepts one and rejects others, then commits. record starts an immediate transaction before checking duplicates. Same composite ID and kind returns Duplicate; changed kind returns Conflict. It checks event cap 10,000 and distinct session cap 1,000, inserts using bound parameters, then commits. Early returns drop the transaction without committing. sessions reads at most 10,001 rows in sequence order, decodes and reduces into a BTreeMap, checks both caps and returns owned snapshots. Replay costs roughly O(n log s) map work for n events and s sessions, plus database and identifier costs.

## Trade-offs and production engineering
Immediate transactions serialize writers and can block competing work. Counting and replaying the journal repeatedly may become expensive; materialized projections or indexed counters are alternatives. Parameter binding prevents values becoming SQL syntax, not unauthorized filesystem access. No encryption, retention, compaction or explicit WAL policy exists. Schema version is not proof of integrity. A maliciously modified local database remains a threat. The path must be protected by the caller.

## Testing and debugging
records_deduplicates_and_replays checks insertion, duplicate, conflict and Ready projection. rejects_unknown_schema sets version 99. reopens_existing_journal reinitializes the same in-memory connection, not a disk restart. Run cargo test -p agentbell-persistence. Add temporary-file close/reopen, two-writer contention, corrupted row and cap tests. Inspect EXPLAIN QUERY PLAN on synthetic data.

## Independent exercises and self-assessment
Build a library-loan journal with SQLite and replay it in another language. Compare a snapshot table with a journal. Simulate a crash before commit. Explain why a unique constraint alone cannot distinguish a duplicate from a conflict, and why a transaction spans the checks and insertion.

## Suggested reading (not independently verified)
Codd, A Relational Model of Data for Large Shared Data Banks (1970); https://sqlite.org/lang_transaction.html (transactions); https://sqlite.org/atomiccommit.html (durability); Martin Kleppmann, Designing Data-Intensive Applications (architecture); Alex Petrov, Database Internals (storage engines).

## Current implementation

Store initialization upgrades schema 1 to 2 in the same transaction that creates or opens the journal. claim_notification_batch first baselines existing rows silently. Later calls scan up to 128 raw journal rows in sequence order, count categories, and advance the cursor atomically. Immediate transactions serialize competing claimers. The cursor commits before future OS delivery, choosing at-most-once claims. A crash after claim can lose a batch. Tests exercise existing database data, intermediate events, restart, duplicate delivery and the batch cap.

## Persisted notification policy

Schema 3 adds notification settings and preserves event and cursor rows from older journals. `QuietHours::new` validates unequal wall-clock endpoints. `minutes` exposes them for a future settings UI, while `contains` covers same-day and wrapping intervals. `notification_settings` reads the singleton through the shared decoder. `save_notification_settings` updates all fields atomically. The policy-aware claim reads settings and advances the cursor in one immediate transaction. It returns zero counts during quiet hours, when unverified, and for disabled categories. The cursor still advances, so suppressed events do not later replay. Local time comes from the delivery caller. Repeated daylight-saving minutes follow the same policy, and skipped minutes never occur. The desktop has no caller wired to this method yet.

Run the persistence tests to check defaults, settings persistence, start inclusion, end exclusion, midnight wrapping, and consumption without replay. As an exercise, trace how two processes claiming and changing preferences serialize through SQLite.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
