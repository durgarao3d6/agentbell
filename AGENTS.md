# Engineering rules

1. For every handwritten code/test file, create/update matching `docs/code/<path without extension>.md` in the same PR.
2. Write understandable, small, well-tested functions; no speculative abstractions.
3. Treat agent hooks as untrusted. No execution of event data, raw transcripts, automatic approvals or hidden telemetry.
4. Do not pretend a finished agent turn means successful coding task completion.
5. Prefer accurate integration capability labels to guessed statuses.
6. Add behavioural tests for invalid, duplicate, out-of-order and conflicting events.
7. Do not claim integrations or benchmarks without verifying them.
8. All real hook installation must be opt-in, backed up and reversible.
