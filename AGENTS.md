# Engineering rules

1. For every handwritten code/test file, create/update matching `docs/code/<path without extension>.md` in the same commit.
2. Write understandable, small, well-tested functions; no speculative abstractions.
3. Treat agent hooks as untrusted. No execution of event data, raw transcripts, automatic approvals or hidden telemetry.
4. Do not pretend a finished agent turn means successful coding task completion.
5. Prefer accurate integration capability labels to guessed statuses.
6. Add behavioural tests for invalid, duplicate, out-of-order and conflicting events.
7. Do not claim integrations or benchmarks without verifying them.
8. All real hook installation must be opt-in, backed up and reversible.

## Initial development workflow

The owner authorizes direct commits to `main` during initial development. Do not create pull requests unless requested. Keep commits small and coherent; preserve existing changes, never force-push, and verify CI before building dependent features. Report failed or pending checks explicitly. Update matching learning guides and tests in the same commit as implementation.
