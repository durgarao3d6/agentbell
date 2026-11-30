# Read models, DTOs and truthful user interfaces

## Introduction and history
A data transfer object carries information across a boundary without exposing internal implementation. Fowler documented DTOs in 2002; CQRS later popularized separating read and write models. Learn serialization, Rust From, iterators, JSON and JavaScript number precision.

## Mental model and alternatives
Domain state -> projection -> serialized contract -> UI. A projection may rename concepts to avoid misleading users. Direct entity serialization is convenient but couples clients to internal fields. GraphQL, REST and native commands are alternative delivery mechanisms; none is necessary for the projection itself.

## Walkthrough
SessionView derives Serialize and contains owned id and sequence strings plus static agent, source and status labels. From<&Session> borrows the session, copies ID into an owned string, explicitly maps each enum and converts sequence to decimal text to preserve u64 precision across JavaScript's safe-integer boundary. Ready maps to stop_observed, not success. Dashboard contains a vector and live_monitoring_verified. snapshot calls store.sessions, propagates errors and maps every session; the live flag is always false. It performs no monitoring or mutation. Cost is linear in projected sessions after journal replay.

## Production considerations
Version contracts deliberately; TypeScript types alone cannot validate runtime data. IDs can be sensitive metadata. Historical status is not freshness; do not add fake timestamps or live claims. A separate materialized read model might help performance if replay becomes expensive. This module is not a complete CQRS system.

## Tests and exercises
stop_is_not_task_success checks mapping and sequence text; empty_store_does_not_claim_live_monitoring checks false and empty list. Run cargo test -p agentbell-dashboard. Add every enum mapping and large sequence tests. Design a DTO for a parcel tracker that distinguishes last observation from current location. Explain why decimal strings preserve precision and why read models should not expose raw prompts.

## Suggested reading (not independently verified)
Fowler, Patterns of Enterprise Application Architecture (DTO); https://martinfowler.com/bliki/CQRS.html (read/write separation); https://serde.rs/ (serialization); https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Number/MAX_SAFE_INTEGER (precision).

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
