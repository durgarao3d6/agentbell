# src/domain/events.js — code companion

## Goal and prerequisites

Validates already-decoded unknown metadata into an immutable canonical event. Begin with the [learning path](../../../learning-path.md). You need only basic JS functions and objects; see the actual source imports for dependencies.

## Inputs, outputs and algorithm

Open `src/domain/events.js`. For each exported function or configuration key, write down its input, result, and failure case. Trace a sample value step by step. Draw a data-flow line: caller -> this module -> caller. Compare the code to the domain diagram in `docs/architecture.md`.

## Design decisions and security

Rejects unexpected keys/accessors, unknown vendors, unsafe IDs, invalid UTC timestamps and long labels. A future receiver must cap raw bytes before JSON parsing.

## How to verify

Run `npm test`, `npm run check`, and `npm run demo` where applicable. Inspect error paths and intentionally break a condition **in a scratch copy** to observe which test catches it.

## Rewrite exercise

Rewrite `id()`, `utc()`, then `parseAgentEvent()` and use event tests to compare.

## Extensions and ownership questions

How could this file be modified without changing unrelated modules? What should never be its responsibility? What security boundary does it cross? What test should you write first before extending it? Keep this guide updated whenever its code changes.
