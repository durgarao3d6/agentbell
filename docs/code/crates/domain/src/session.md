# session.rs — state machine

## Concepts
Option means a previous snapshot may not exist. &Session is a shared borrow, not ownership transfer. match exhaustively handles enum variants. Result makes conflicts explicit.

## Algorithm
reduce accepts an optional old snapshot and a typed event. Reject a mismatched key and conflicting sequence. Ignore terminal, older and repeated latest events. Map event kind to status; discovery preserves existing status. Construct a new owned snapshot. TurnFinished means ready for review, not success.

## Invariants and limitations
Private fields prevent callers editing status directly. A trusted global sequence allocator and persistent dedupe are not implemented; old event IDs beyond the latest require storage-level protection. No timestamps or project labels are retained in this slice.

## Practice
Write the Status enum, getters, then reduce from the algorithm without copying. Run cargo test --workspace. Add a test for wrong session identity and a waiting-to-running transition. Explain why clone is used and how a database transaction would protect concurrent updates.
