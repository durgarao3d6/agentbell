# SQL schemas, constraints and migration
## Foundations and history
Relational databases describe tables, keys and constraints independently of application code. SQL grew from IBM System R research in the 1970s. Learn DDL versus DML, NULL, uniqueness, integer affinity and indexes.
## Implementation
events stores sequence as INTEGER PRIMARY KEY AUTOINCREMENT, a rowid alias with a non-reuse policy for previously committed automatically generated IDs. Gaps are possible. agent, source and kind are bounded integer codes; session_id and event_id are non-null text with length 1–128. UNIQUE across agent, source, session_id and event_id enforces scoped delivery identity. STRICT constrains stored types. user_version=1 is application migration metadata. SQL length counts characters, whereas Rust validation restricts ASCII bytes; the application remains responsible for allowed characters.
## Alternatives and production concerns
Natural keys, UUIDs and composite primary keys have different indexing and ordering trade-offs. AUTOINCREMENT has overhead; ordinary rowid may suffice under different requirements. Constraints are defense in depth, not authentication or encryption. Future migrations must preserve stable enum codes and transactionally update version.
## Exercises and self-assessment
Create a temporary database, insert valid and duplicate rows, inspect indexes and query plans, and test invalid codes. Compare STRICT with ordinary tables. Explain why uniqueness includes agent and source and why schema version alone does not validate existing data. Existing persistence tests exercise schema initialization; dedicated schema tests are pending.
## Suggested references (unchecked)
https://sqlite.org/stricttables.html (typing); https://sqlite.org/autoinc.html (rowids); https://sqlite.org/lang_createtable.html (constraints); Codd's 1970 relational model paper.
