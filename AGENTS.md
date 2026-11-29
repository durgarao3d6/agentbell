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

## Model supply-chain security

- Treat models and inference runtimes as untrusted artifacts. No arbitrary imports, remote code, custom operators or executable model templates in the initial release.
- Require a reviewed immutable upstream revision, authenticated release manifest, verified artifact digest and bounded format validation before loading a model.
- Keep inference in a restricted worker with no network or developer credential access. Resource limits alone are not sandboxing.
- Fail closed: disable voice if integrity or isolation cannot be established; ordinary notifications must remain available.
- Never claim a model is safe solely because a scanner or checksum passes. Follow docs/security/model-supply-chain.md and its acceptance gates.

## Product experience

Follow docs/design/experience.md. Prefer native utility patterns and progressive disclosure (Glance, Pulse, Workspace), keyboard accessibility, truthful states and restrained visual hierarchy. No fictional production data, ornamental dashboards or inactive controls presented as working features.

## Learning curriculum standard
Follow docs/learning/documentation-standard.md for every handwritten source and test file. Existing short guides are preliminary and must be expanded incrementally. Teach transferable concepts, history, alternative paradigms, references and independent exercises, not merely code narration. Distinguish verified references from suggested reading. Never claim a guide is complete if required sections are missing.
