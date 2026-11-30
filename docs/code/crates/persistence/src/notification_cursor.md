# Notification cursor migration

## 1. Introduction
A durable cursor remembers which work has already been claimed. A reader of an email digest queue can use the same idea.

## 2. History and evolution
Database migrations let installed software load data from earlier versions. Durable consumers use sequence markers to resume after restart.

## 3. Prerequisites
Learn SQLite transactions, primary keys, aggregates and monotonically increasing journal sequences.

## 4. Mental model
Existing journal → silent baseline → bounded aggregate claim → committed cursor → future OS delivery.

## 5. Broader perspectives
A queue broker can maintain an offset for each consumer. A local SQLite application can store a singleton offset beside the journal.

## 6. AgentBell context
The migration adds a separate table while preserving event rows. The desktop does not yet call the claim API.

## 7. Configuration walkthrough
The table allows only primary key 1 and a nonnegative sequence. An empty table signals that the caller has never established a baseline. The schema version advances to 2 in the same initialization transaction.

## 8. Alternatives and trade-offs
An outbox with acknowledgement can retry delivery. Claiming first prevents duplicate claims and can lose a notification if the process exits before delivery.

## 9. Production engineering
Call the claim API only as part of a verified monitoring lifecycle. Keep policy and OS delivery outside journal transactions.

## 10. Testing and debugging
Run the persistence tests. Check an upgraded journal for unchanged event data, a silent first claim and persistent progression after reopening.

## 11. Independent exercises
Sketch the crash windows before and after commit. Implement a cursor against a disposable message journal and test competing consumers.

## 12. References
Suggested reading, link unchecked. The [SQLite transaction reference](https://www.sqlite.org/lang_transaction.html) explains immediate transactions and concurrent writers.

## 13. Self-assessment
Explain why the cursor must commit in the same transaction that selects the batch and what failure can still lose a notification.
