# ADR-0001: Documented functional core before desktop UI

**Status:** Accepted for foundation branch.

## Context

Antigravity and Codex variants expose different lifecycle signals. A pretty UI that guesses state is worse than no UI.

## Decision

Start with pure JS on Node 24: strict event contract, session reducer, attention queue, synthetic demo and Windows tests; no dependencies or network.

## Consequences

Easy to learn, test and review, with minimal supply-chain surface. No monitoring, voice, UI or storage yet. Rust/Tauri can be introduced after verifying actual event contracts and transport needs.
