# Priority queues, sorting and bounded projections

## Introduction and history
Scheduling decides which work deserves attention first: operating systems schedule processes, hospitals triage patients and message brokers prioritize jobs. Binary heaps became a classic data structure through J. W. J. Williams's heapsort work in 1964. Priority queues abstract retrieval of the highest-priority item; this implementation instead sorts a bounded snapshot.

## Prerequisites and mental model
Learn slices, iterators, references, Option, vectors, comparators and Big-O notation. Imagine a lexicographic tuple (priority, sequence, key). Compare first component, then the next only on ties. A projection derives a view without changing its source.

## Broader perspectives
Python heapq and Java PriorityQueue support incremental priority retrieval; SQL ORDER BY with LIMIT can push selection into a database; JavaScript arrays support comparator sorting. A heap is useful for repeated insert/pop; sorting is simpler for a small snapshot. FIFO and aging address fairness differently.

## AgentBell walkthrough
QueueError distinguishes invalid limit and excessive input. priority maps Waiting to 0, Error to 1, Ready to 2 and everything else to None. queue borrows a slice, rejects limit above 100 and input above 10,000, filters eligible sessions into a vector of references, sorts by priority then ascending ingestion sequence then composite key, truncates to limit and returns borrowed references. A zero limit is valid. No session is mutated or cloned. Worst-case sorting time O(n log n), auxiliary storage O(n); the cap bounds resource use but does not eliminate cost. Lifetime elision ties returned references to the input slice.

## Alternatives and production concerns
A bounded heap could select k items in O(n log k), or an indexed database query could avoid loading all rows. Current priority is a product policy, not universal urgency. Persistent waiting items can starve lower priority items. Sequence is not elapsed waiting time. No notification deduplication, snooze or aging exists here. Avoid silently presenting Ready as successful completion.

## Tests and debugging
ranks_and_bounds builds sessions through the reducer, verifies waiting precedes ready and running is excluded, and rejects limit 101. Run cargo test -p agentbell-domain attention. Add zero-limit, tie-break, 10,001 input and error-priority tests. Benchmark sorting with 10,000 synthetic sessions.

## Exercises and self-assessment
Implement a support-ticket scheduler using a heap and compare results. Add aging as a separate policy with an injected clock. Explain why sorting references is cheaper than cloning sessions, why a deterministic tie-break matters and when a database index is preferable.

## Further reading (suggested, not independently checked)
- Cormen et al., Introduction to Algorithms — intermediate, heaps and sorting.
- Rust slice sorting: https://doc.rust-lang.org/std/primitive.slice.html — practical API.
- Python heapq: https://docs.python.org/3/library/heapq.html — alternative language.
- Operating Systems: Three Easy Pieces: https://pages.cs.wisc.edu/~remzi/OSTEP/ — scheduling and fairness.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
