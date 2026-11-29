# SQLite event journal

## Concepts
A transaction groups operations atomically. BEGIN IMMEDIATE obtains the writer reservation before reading duplicate state. Bound SQL parameters separate data from query syntax. OptionalExtension maps no row to None. Replay reconstructs state using the domain reducer.

## Rebuild
Define Store and typed errors. Map enums to stable integer codes explicitly, never rely on enum ordinal. initialize sets a busy timeout, disables trusted schema and checks user_version in a transaction. record checks composite identity, rejects conflicting kind and capacity, inserts with bound parameters, then commits. Dropping an uncommitted transaction rolls it back. sessions reads in sequence order, validates codes and IDs, reduces into a BTreeMap, and bounds the replay.

## Trade-offs and security
An append-only journal avoids storing a second mutable projection; replay is O(n log s), bounded at 10,000 events and 1,000 sessions. No retention or compaction yet; capacity requires explicit future maintenance. No encryption or ACL setup; caller must use a private app-data directory and reject reparse points. No sender authentication here. Arrival order is not vendor occurrence order. Database corruption or tampering is not cryptographically detected. The reopen test reinitializes the same in-memory connection; real file restart and concurrent writer tests are still required.

## Practice
Recreate schema and enum codecs, then implement record and replay. Run cargo test -p agentbell-persistence. Add file-backed restart, rollback and concurrent duplicate tests. Explain why SELECT followed by INSERT without a transaction is unsafe. Never expose database errors containing sensitive paths to the UI.
