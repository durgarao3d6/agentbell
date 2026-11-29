# Learn by rebuilding

## 1. Functions and objects

Functions accept input and return output; objects group named values. Read `src/domain/events.js`. Rewrite `id()` and test safe/unsafe IDs.

## 2. Trust boundaries

Untrusted data arrives from future agent hooks. An **allowlist** names permitted fields. Learn why raw prompts and transcripts are deliberately rejected. A real receiver must cap bytes *before* decoding JSON.

## 3. State machines

A **state machine** changes named states on known events. A **reducer** calculates a new state without modifying previous input. Draw the states in `src/domain/sessions.js`; rewrite its reducer and test terminal sessions.

## 4. Pure functions and read models

A **pure function** has no hidden network/disk effects. A **read model** derives a display view. Rewrite the priority comparator in `attention.js`.

## 5. Testing

Learn `node:test` and `node:assert/strict`. Introduce a deliberate bug in a scratch copy, watch a test fail, fix it.

## 6. Architecture

A **modular monolith** is one deployable program made of independent modules. An **adapter** translates a vendor format to the domain contract. Draw where Antigravity and Codex adapters will connect, without inventing event types.

## 7. Production

Only after tests and vendor contract verification: authenticated IPC, durable SQLite, Tauri UI, notifications and Mithi. Update mirrored docs each time.

**Ownership check:** Explain a file's responsibility, inputs, outputs, failure modes, security assumptions and rewrite steps without viewing its implementation.
