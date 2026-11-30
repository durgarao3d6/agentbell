# Notification preference migration

## 1. Introduction
A settings table can persist an explicit opt-in. A calendar reminder application can use the same pattern to save quiet hours.

## 2. History and evolution
Versioned migrations let installed applications evolve their data model while retaining existing user records.

## 3. Prerequisites
Learn SQLite STRICT tables, CHECK constraints, SQL NULL behavior and transactions.

## 4. Mental model
One database, one settings row, three category switches and an optional pair of local clock minutes.

## 5. Broader perspectives
A configuration file can store preferences too. A shared SQLite transaction gives the notification cursor and settings a consistent view.

## 6. AgentBell context
Schema 3 adds notification policy and preserves the prior event journal and notification cursor.

## 7. Configuration walkthrough
The CHECK constraints limit category columns to 0 or 1 and require two valid unequal time endpoints or two NULLs. Explicit NULL checks prevent SQLite from accepting a half-specified pair as unknown. The inserted row disables all categories and has no quiet window. The final pragma advances the schema version in the migration transaction.

## 8. Alternatives and trade-offs
Storing a timezone identifier can pin policy to a region. Storing local clock minutes follows the machine's current timezone.

## 9. Production engineering
Apply preferences at claim time. The cursor still advances during suppressed intervals. Storage alone does not enable delivery.

## 10. Testing and debugging
Run cargo test -p agentbell-persistence --locked. Verify preference persistence, the default row, and a quiet period crossing midnight.

## 11. Independent exercises
Try a half-NULL time pair in a disposable database. Explain how the CHECK evaluates. Design a migration that adds a fourth opt-in category.

## 12. References
Suggested reading, link unchecked. [SQLite CREATE TABLE](https://sqlite.org/lang_createtable.html) explains STRICT table and CHECK semantics.

## 13. Self-assessment
Explain how the migration protects old data and why both the database and Rust validate the time window.
