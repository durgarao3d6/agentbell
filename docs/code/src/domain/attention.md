# src/domain/attention.js — code companion

## Goal and prerequisites

Calculates the actionable read model: waiting, then error, then ready; tie-break by time and ID. Begin with the [learning path](../../../learning-path.md). You need only basic JS functions and objects; see the actual source imports for dependencies.

## Inputs, outputs and algorithm

Open `src/domain/attention.js`. For each exported function or configuration key, write down its input, result, and failure case. Trace a sample value step by step. Draw a data-flow line: caller -> this module -> caller. Compare the code to the domain diagram in `docs/architecture.md`.

## Design decisions and security

Accept only normalized sessions, bound result to 100 and scan to 10,000 actionable items. The queue does not approve anything.

## How to verify

Run `npm test`, `npm run check`, and `npm run demo` where applicable. Inspect error paths and intentionally break a condition **in a scratch copy** to observe which test catches it.

## Rewrite exercise

Rewrite the comparator, then test two sessions with equal timestamps.

## Extensions and ownership questions

How could this file be modified without changing unrelated modules? What should never be its responsibility? What security boundary does it cross? What test should you write first before extending it? Keep this guide updated whenever its code changes.
