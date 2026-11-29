# src/domain/sessions.js — code companion

## Goal and prerequisites

Pure state machine converting old session plus event into a new frozen session, without mutating input Map. Begin with the [learning path](../../../learning-path.md). You need only basic JS functions and objects; see the actual source imports for dependencies.

## Inputs, outputs and algorithm

Open `src/domain/sessions.js`. For each exported function or configuration key, write down its input, result, and failure case. Trace a sample value step by step. Draw a data-flow line: caller -> this module -> caller. Compare the code to the domain diagram in `docs/architecture.md`.

## Design decisions and security

Identity cannot change, ended sessions cannot restart, old events cannot rewind state; `turn.finished` is ready for review, never verified task success. In-memory dedupe is incomplete.

## How to verify

Run `npm test`, `npm run check`, and `npm run demo` where applicable. Inspect error paths and intentionally break a condition **in a scratch copy** to observe which test catches it.

## Rewrite exercise

Draw the six statuses, recreate `reduceSession()`, add a test for waiting -> running.

## Extensions and ownership questions

How could this file be modified without changing unrelated modules? What should never be its responsibility? What security boundary does it cross? What test should you write first before extending it? Keep this guide updated whenever its code changes.
