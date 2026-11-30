# Native system tray

## Introduction and background
Notification-area icons let desktop applications remain accessible while their main window is hidden. Windows introduced the taskbar notification area with Windows 95. Linux desktop environments and macOS menu extras provide related but distinct conventions.

## Prerequisites
Study Tauri App and Manager, Rust closures, native menu events and window lifecycle.

## Walkthrough
install creates three native menu items and registers a tray icon. The show action reveals, restores and focuses the existing main window. Hide explicitly hides it without closing. Quit exits the process. The icon reuses the bundled application icon. Unknown menu IDs do nothing.

## Alternatives and security
A close-to-tray policy can surprise users, so this implementation preserves normal close behavior. No new frontend IPC commands or permissions are granted. Focus changes occur only on explicit user action. Tray text does not claim live monitoring. Window action errors are currently ignored; future diagnostic handling should avoid sensitive data.

## Tests and debugging
Windows desktop CI checks compilation. Manually verify icon visibility, menu actions, hidden-window restoration, quit and normal close behavior. Test taskbar overflow and high contrast. No runtime tray test has been performed.

## Exercise
Explain why hide differs from close. Design an opt-in close-to-tray setting with an explicit quit path.

## References
https://v2.tauri.app/learn/system-tray/ (not independently verified).

## Glance action
The tray explicitly opens the optional summary window; it is not launched automatically.

## Bounded tray diagnostics

`show_workspace` performs show, unminimize and focus in sequence and returns the first failure. Menu actions report failures with fixed text through `report_failure`. Its atomic bitset limits each action to one diagnostic per process, even if callbacks overlap. Raw native errors, paths and event details stay out of the message. The release Windows subsystem may have no attached stderr. This is best-effort diagnostic output, not persistent logging.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
