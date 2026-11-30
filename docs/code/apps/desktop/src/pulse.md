# Pulse: keyboard-first attention

## Introduction and prerequisites
Attention queues reduce the need to inspect every session. Study React props, state, refs, effects, native HTML dialog, accessible keyboard navigation and immutable array transformations.

## Background and broader perspective
Priority queues are a classic scheduling abstraction. Command palettes popularized keyboard-first navigation in editors; native dialog provides browser-managed modal focus rather than requiring a custom focus trap. Compare a Rust priority queue with JavaScript sorting over a bounded snapshot.

## Walkthrough
priority maps waiting, error and stop observations to ordered categories. attentionSessions filters without mutating the input, sorts by priority and descending canonical decimal sequence strings, uses a deterministic tie-breaker and caps results at 100. Sequence strings avoid JavaScript integer precision loss; ordering assumes the Rust DTO emits canonical unsigned decimals.
Pulse uses showModal in an effect, focuses search, closes on Escape and allows Enter to inspect the first match. Native buttons support Tab and Enter. Workspace owns visibility and selection; selecting clears the workspace filter and returns focus to the Pulse trigger.

## Alternatives and production concerns
A global hotkey or independent Tauri window would need additional OS integration and permissions. This initial modal is deliberately in-app only. Historical signals are not live state, and stop is not task success. No agent commands or approvals are sent. Stale data is explicitly labeled. Native dialog support must be checked in WebView2.

## Tests and debugging
Frontend CI compiles TypeScript. Manual acceptance: Ctrl+K, search, Enter, Escape, Tab focus containment, empty/stale snapshots, ordering, 100-item cap, dark and forced colors. Automated UI interaction tests remain pending.

## Rewrite exercise
Implement the priority ordering independently. Explain why converting a u64 sequence to Number can lose precision. Compare native dialog with a custom ARIA modal.

## Suggested references
https://developer.mozilla.org/en-US/docs/Web/HTML/Element/dialog
https://react.dev/reference/react/useEffect
References not independently verified.

## Self-assessment
Why does Pulse not call agent APIs? How does the modal preserve the distinction between an observed stop and task success?

## Current implementation

The close and select callbacks first close the native dialog, removing modal inertness, then let Workspace restore focus to its Pulse button. Escape routes through the same close action.
