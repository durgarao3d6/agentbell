# AgentBell experience specification

Approved direction: Swiss typographic discipline, native engineering-tool density and keyboard-first productivity. References: https://nova.app/ and https://www.raycast.com/blog/a-fresh-look-and-feel and https://manual.raycast.com/keyboard-shortcuts. Borrow interaction principles, not assets or layouts.

## Three surfaces
Glance: opt-in compact status strip; never takes focus automatically. Show observed attention count and connection freshness, not guessed live activity.
Pulse: compact searchable list, attention first, keyboard and mouse navigation, Escape dismisses and restores focus. No automatic permission approval. Opening an agent is offered only when a verified navigation capability exists.
Workspace: resizable master/detail view with session list, inspector, connection diagnostics and preferences. No KPI card grid. Show historical observations explicitly; stop is not success. Start with a read-only snapshot and explicit refresh.

## Visual language
Neutral ink and paper, subtle hairline separators, one restrained blue accent, semantic amber and red only for attention and failure. Segoe UI Variable with system fallback, tabular numbers and monospace only for identifiers. Use 4px spacing increments, compact rows with comfortable targets, aligned columns and native window chrome. System light/dark and high contrast; no gradients, glass, decorative animations or generic AI illustrations. Exact tokens may evolve after Windows usability testing.

## Interaction and acceptance
First run explains local monitoring is not connected and offers only implemented actions. Empty, loading, error and stale states are distinct. Preserve selected row across refresh where possible. Keyboard focus visible, logical tab order, screen reader labels, text plus color for status, reduced motion, 200 percent scaling and contrast testing. Avoid background polling until needed; suspend when hidden. No telemetry, remote fonts or external assets by default. No raw prompts or credentials in UI. Voice remains disabled until security gates pass.

Build order: Workspace read-only snapshot, Pulse, Glance, verified agent navigation, notification preferences. Do not ship placeholder controls as functional. Test on Windows with genuine session fixtures and empty state. This specification is not evidence of an implemented UI.

## Approved visual refinement
The later user-approved reference direction supersedes the earlier blanket gradient prohibition: allow a restrained signature gradient, abstract low-contrast geometry, subtle elevation and short interaction-driven transitions. No continuous decorative motion, flashing or animation that delays interaction. Respect reduced motion and forced colors. See reference-refresh.md.
