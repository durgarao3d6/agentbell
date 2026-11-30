# Notification policy

## Introduction
Attention alerts should report new observations, not repeatedly announce historical state. This pure policy separates deciding whether to alert from delivery through a native notification API.

## Prerequisites and background
Study Rust Option, structs, pattern matching, u64, snapshots and event journals. Watermarks are widely used in stream processing to track progress; this implementation uses a journal sequence, not wall-clock time or event-time watermarks.

## Walkthrough
Preferences defaults all categories off. AlertCounts contains only aggregates. AlertPolicy::observe validates canonical positive sequence strings, establishes a silent baseline, compares subsequent sequences against the previous high watermark and advances it only after successful validation. Unverified snapshots and disabled categories never emit alerts. A later enable does not replay suppressed observations.

## Alternatives and constraints
A per-event durable outbox could capture every transition and retry delivery, unlike a snapshot which can miss intermediate events. This in-memory policy assumes complete successive snapshots of one monotonic journal. Replacing the journal requires resetting the policy. Restart establishes a new baseline; no exactly-once delivery guarantee. The current dashboard always reports live monitoring unverified, so production alerts remain suppressed. No OS notification API is connected yet. Stop is not task success.

## Tests and debugging
cargo test -p agentbell-dashboard. Tests cover baseline, duplicate and out-of-order snapshots, disabled preferences, unverified observations and malformed sequences. Add multi-session and journal-reset tests. Never log raw prompts or identifiers in notification content.

## Rewrite exercise
Implement the watermark policy from scratch, then design a durable outbox. Explain why snapshots can miss intermediate signals and why a monotonic journal differs from a timestamp.

## Suggested references
https://doc.rust-lang.org/book/ch06-00-enums.html ; https://www.sqlite.org/autoinc.html . Links not independently verified.

## Self-assessment
Why advance the watermark when alerts are disabled? Why suppress unverified activity?

## Review hardening
A BTreeSet validates global sequence uniqueness within each snapshot. SQLite assigns one sequence per event, so repeated sequence values in a session projection violate the journal invariant. Reject the entire batch before advancing the watermark. Complexity is O(n log n) time and O(n) auxiliary memory; a hash set is an alternative with expected linear time. The multi-session test injects a duplicate, repairs it and confirms both new signals are counted once. This is a policy test, not native notification delivery.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
