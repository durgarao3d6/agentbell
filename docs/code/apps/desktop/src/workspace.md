# Workspace
React state tracks snapshot, search, selection and errors. A ref prevents concurrent refresh. Derived filtered rows avoid duplicated state. Native buttons provide keyboard focus and activation; Ctrl+F focuses search. Refresh failure retains old observations with a stale warning. No fake data. Rebuild the toolbar, list and inspector separately, then connect state. Test empty, failed, filtered and populated states once the native command exists. No Tauri shell, Pulse, Glance or live connection yet.

## Summary panels
Derive counts from the snapshot, never from the search filter. Unknown data renders a dash, not zero. Last-signal counts do not imply current activity. Recreate the three panels and test null, empty and populated snapshots.
