# Typed events and validated identifiers

## Introduction and history
Programs need names for entities and representations for facts. A bank transaction, compiler diagnostic and operating-system event all have identity and meaning. Algebraic data types grew out of mathematical work on sums and products and became prominent in ML-family languages in the 1970s and later Haskell. Rust combines these ideas with ownership and systems programming. Domain-driven design (Eric Evans, 2003) emphasizes a vocabulary shared by domain experts and programmers.

## Prerequisites and mental model
Learn bytes versus Unicode characters, structs, enums, pattern matching, borrowing, Result and derived traits. A struct is a product: all fields coexist. An enum is a sum: exactly one variant is present. A validated type is a gate: construction checks the invariant once and downstream code can rely on it. It does not establish the truth of the external observation.

## Broader perspectives
Java records and sealed interfaces model products and sums; TypeScript discriminated unions provide compile-time narrowing but need runtime validation for JSON; Python dataclasses need explicit validation. A UUID offers probabilistic uniqueness, whereas a composite business key scopes identity to a namespace. Database unique constraints provide another independent enforcement layer.

## AgentBell walkthrough
Agent enumerates Antigravity, Codex and Claude; Source distinguishes Desktop, Cli, VsCode and Unknown. These are vocabulary, not evidence of integration support. Copy permits inexpensive value copying; Ord enables deterministic sorting. Id wraps a private String so callers cannot directly construct invalid values. InvalidId is a unit error type. Id::parse borrows a string, obtains bytes, rejects empty or over-128-byte values, requires an ASCII alphanumeric first byte, and allows only ASCII alphanumerics plus dot, underscore, colon and hyphen thereafter. Short-circuit evaluation protects bytes[0]. On success to_owned allocates an owned string. as_str returns a borrowed view without copying. Parsing is O(n) time and O(n) owned storage. SessionKey combines agent, source and ID to avoid collisions across clients. EventKind expresses six observations. Event contains key, delivery ID, trusted ingestion sequence and kind; public fields mean trusted construction is still required.

## Alternatives and production concerns
Raw strings are convenient but spread validation everywhere. UUID-only IDs would reject some vendor identifiers. Unicode identifiers need normalization and confusable-character policies. ASCII validation is not SQL escaping, path authorization or authentication. Never use an ID directly as a filesystem path. Derived ordering is deterministic but variant order is not a business priority. Sequence represents ingestion order, not occurrence time.

## Tests and debugging
validates_ids accepts abc-123 and rejects empty, traversal-like, slash, newline, non-ASCII and 129-byte strings. Run cargo test -p agentbell-domain validates_ids. Add tests for exactly 128 bytes, punctuation at first position and identical IDs across sources. Inspect byte lengths rather than character counts.

## Independent exercises and self-assessment
Implement a validated OrderId without copying this file. Model payment events with a sum type. Port to TypeScript with runtime parsing. Explain why a private field helps, why a valid ID is not authenticated, and how changing enum declaration order affects sorting.

## Further reading (suggested, links not checked in this pass)
- The Rust Book, enums and error handling: https://doc.rust-lang.org/book/ — beginner, language foundations.
- Eric Evans, Domain-Driven Design (2003) — intermediate, ubiquitous language and value objects.
- Benjamin Pierce, Types and Programming Languages (2002) — advanced, type theory.
- Unicode security mechanisms: https://www.unicode.org/reports/tr39/ — advanced, identifier risks.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
