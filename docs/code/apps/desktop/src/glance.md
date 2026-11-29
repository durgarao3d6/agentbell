# Glance React surface

## Purpose and concepts
Peripheral awareness uses a small number of readable signals. Study React effects, async IPC, visibility and stale-data semantics. Compare polling with event subscriptions.

## Walkthrough
Glance invokes the summary-only command, renders three counts, and marks failures as stale. The effect uses an active flag and pending guard, cleans up listeners and timers, and avoids polling hidden documents. Unknown counts use a dash rather than zero.

## Alternatives and production concerns
A native event subscription could reduce journal replay. The five-second interval is provisional. Counts are not live monitoring and stop is not task success. No identifiers or prompts are rendered.

## Tests and exercise
Test empty, unavailable and stale snapshots, visibility restoration and close during a request. Rewrite the effect using a cancellable subscription. Explain why a stale count must not be presented as current.

## Reference
https://react.dev/reference/react/useEffect (not independently verified).
