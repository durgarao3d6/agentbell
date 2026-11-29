# Ingestion ledger

## Concepts
BTreeMap stores ordered key/value pairs. A composite key namespaces delivery IDs. &mut self requires exclusive mutable access; it is not a database transaction or cross-process lock. checked_add detects integer overflow.

## Rebuild
Define Ledger with sequence, event map and session map. In ingest, check the composite delivery ID first. Same kind means duplicate; different kind means conflict. Reject capacity overflow before mutation. Allocate a checked sequence, construct a domain Event and call reduce. Only after successful reduction update both maps and sequence. sessions exposes borrowed read-only snapshots.

## Security and limitations
This is a bounded in-memory reference, not an authenticated endpoint. The caller must supply authenticated identity and stable delivery IDs. Sequence orders arrivals, not vendor occurrence time; delayed unique events can still regress state. A restart loses all state. Capacity fails closed rather than silently evicting dedupe entries. Applied means recorded, not necessarily a changed session status. Durable storage must commit sequence, dedupe and projection atomically. No transcripts or raw payloads retained.

## Practice
Rewrite the maps and ingest method from the algorithm. Test duplicate after a newer event, conflicting ID, vendor namespace and capacity. Add a session-capacity test. Explain why dedupe must happen before assigning sequence and why a database transaction is needed later.
