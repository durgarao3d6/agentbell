# attention.rs — read model

A read model derives a view without mutating domain state. A slice borrows a collection; Vec<&Session> owns references rather than copies. Rust infers the returned references' lifetime from the input slice.

## Algorithm
Reject limit above 100 or more than 10,000 input sessions. Map waiting/error/ready to 0/1/2; other states to None. Filter actionable sessions, sort by priority then trusted sequence then composite key, truncate and return.

## Trade-offs
Sorting is O(n log n), bounded by the input cap. The sequence represents ingestion order, not guaranteed real-world occurrence time. No permission or execution follows from an attention item.

## Practice
Reimplement priority and queue; run cargo test --workspace ranks_and_bounds. Add an equal-priority ordering test and zero-limit test. Later consider indexed database queries rather than loading all sessions.
