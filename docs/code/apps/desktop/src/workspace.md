# Reactive UI, state and interaction design
## Foundations and history
Graphical interfaces evolved from early interactive systems such as Sketchpad to desktop widgets and web applications. React, publicly released in 2013, popularized declarative component rendering. Learn DOM, JSX, closures, promises, state, effects, refs and accessible HTML.
## Mental model and alternatives
Render is a function of state; effects synchronize external systems. Compare imperative DOM updates, React reconciliation, Vue reactivity and native WinUI bindings. Derived values should not become redundant state. Master/detail interfaces support browsing without losing context.
## Walkthrough
Workspace holds snapshot, query, selected key, busy and error in state. pending ref guards overlapping refreshes without triggering render; search ref points to input. refresh returns if pending, marks busy, clears error, awaits loadSnapshot, stores success or sets error, and clears pending/busy in finally. Failure retains previous data. useEffect requests initial refresh and installs Ctrl/Cmd+F focus shortcut, removing listener on cleanup. sessions defaults to empty; filtered searches agent, source, ID and status label case-insensitively; current resolves selected key or first filtered item. Summary counts derive from all sessions, showing dashes before snapshot. JSX renders toolbar, status region, summary, search, list buttons with aria-pressed, inspector and footer. React keys use composite identity. Empty messages distinguish loading, error and search.
## Production considerations
No polling or fabricated production data. Stale snapshots are warned about but counts remain visible. Selection fallback is derived, not persisted to selected state. No cancellation on unmount, runtime schema validation or dedicated interaction tests. Native buttons provide Tab/Enter behavior, not custom arrow-key list navigation. Test contrast, screen readers and scaling; do not rely on color alone.
## Exercises and debugging
Rebuild a book catalog with master/detail and search. Simulate delayed success, rejection, rapid refresh and filtering selected item. Inspect state with React DevTools. Explain state versus ref, effect cleanup, derived counts and why unknown is not zero.
## Suggested references (unchecked)
https://react.dev/learn (reactivity); https://www.w3.org/WAI/ARIA/apg/ (accessibility patterns); Norman, The Design of Everyday Things (interaction); Nielsen, Usability Engineering (evaluation).


## Automatic refresh
Workspace now polls the local snapshot every five seconds while the document is visible and refreshes on visibility restoration. The pending ref prevents overlapping requests. Effect cleanup removes the interval and both event listeners, including during React StrictMode effect replay. Errors remain visible until a successful refresh. This is polling stored observations, not proof of live agent connectivity. Polling trades latency for simplicity; a future Tauri event subscription can reduce repeated SQLite replay. Test hidden windows, slow requests, recovery after failure and effect cleanup. The five-second interval is provisional and has not been benchmarked.

## Pulse integration
Ctrl+K opens an in-app native modal. Workspace owns selection and clears the search filter when inspecting a Pulse item. The trigger receives focus on dismissal. This is not a system-wide shortcut.

## Current implementation

Workspace mounts the native notification preference section after the session panes. It remains independent of snapshot state and does not imply delivery is enabled.
