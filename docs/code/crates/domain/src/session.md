# State machines, reducers and lifecycle modeling

## Introduction and history
A state machine models a system by its current state and inputs that change it. Traffic lights, payment lifecycles and network protocols use this idea. Finite automata were formalized in mid-twentieth-century work including Kleene and Moore; Harel's 1987 statecharts extended state-machine notation for complex reactive systems. Functional folds and modern Redux-style reducers express transitions as functions.

## Prerequisites and mental model
Learn enums, Option, Result, references, cloning and pattern matching. Think of a reducer as (previous snapshot, event) -> next snapshot or error. Replaying an ordered journal reconstructs a projection. This resembles event sourcing, but does not by itself establish a complete event-sourced architecture. A finite status set is combined here with identifiers and sequence metadata.

## Broader perspectives
A mutable object with methods is natural in OOP; a pure reducer makes replay and tests straightforward. Statecharts add hierarchy and parallel states. SQL updates can enforce transitions transactionally. Distributed workflows require explicit ordering and conflict policies rather than assuming a universal clock.

## AgentBell walkthrough
Status has Discovered, Running, Waiting, Ready, Error and Ended. Ready means a stop was observed, not success. Session owns private key, status, sequence and last_event. key borrows identity; status and sequence copy small values. TransitionError distinguishes wrong session and conflicting sequence. reduce accepts optional prior state and borrowed event. First reject mismatched key. Next reject same sequence with a different ID, even for an ended session. Then return a clone for terminal state, older/equal sequence or repeated last event ID. Otherwise match kind: discovery preserves existing status, start -> Running, finish -> Ready, input -> Waiting, error -> Error, end -> Ended. Construct a new owned snapshot. With no previous snapshot any kind can initialize state. Cloning identifiers costs O(identifier length); there is no journal scan.

## Alternatives and trade-offs
An explicit transition matrix could prohibit more transitions, but incomplete vendor observations may arrive without a start. A typestate API can enforce compile-time transitions for locally controlled workflows, less useful for untrusted external signals. This reducer does not detect all historical duplicate IDs, enforce sequence continuity, or establish actual event time. Persistent ingestion owns those concerns. Ended is terminal for this key; a reused vendor session ID needs a defined identity policy.

## Tests and debugging
discovery_does_not_reset_running verifies repeated discovery. terminal_and_old_events_are_ignored verifies terminal state, stale events and Ready semantics. conflicting_sequence_is_rejected verifies ambiguity handling. Run cargo test -p agentbell-domain session. Add wrong-key, repeated-ID and no-prior-state tests. Trace a table of prior status, event, sequence and result before debugging code.

## Exercises and self-assessment
Draw the lifecycle, then implement a reducer for parcel delivery. Compare mutable and immutable versions. Generate random event sequences and check terminal-state invariants. Explain why a stop is not success and why arrival order is not occurrence order. Design a policy for late events without silently rewriting history.

## Further reading (suggested, not independently checked)
- David Harel, Statecharts: A Visual Formalism for Complex Systems (1987) — advanced, hierarchical state models.
- Martin Fowler, Event Sourcing: https://martinfowler.com/eaaDev/EventSourcing.html — intermediate, replay and projections.
- Redux fundamentals: https://redux.js.org/tutorials/fundamentals/part-3-state-actions-reducers — beginner, reducer mental model.
- Leslie Lamport, Time, Clocks, and the Ordering of Events in a Distributed System (1978) — advanced, ordering.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
