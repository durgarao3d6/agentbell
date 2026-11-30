# lib.rs

The library root exposes three modules with pub mod. A module groups related names; pub makes it accessible to callers. The compiler loads matching .rs files. Recreate this file and explain why no UI or storage dependency belongs here. Run cargo test --workspace.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
