# Native manifest
Prerequisites: Cargo, Tauri and Windows MSVC. The nested workspace isolates WebView dependencies from core tests. Path dependencies reuse the dashboard and persistence crates. Rewrite the manifest and explain build versus runtime dependencies. Verify with cargo check. Lockfiles and dependency audits remain release gates.

## Tray feature
The Tauri tray-icon feature enables native notification-area menus without adding frontend capabilities.

## Current implementation

Serde derives the typed boundary for notification commands. The desktop lockfile records the direct dependency already used by Tauri.
