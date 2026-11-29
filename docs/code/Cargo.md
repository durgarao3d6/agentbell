# Cargo.toml

Cargo is Rust's build tool. A workspace groups packages under one command. members points to the domain crate; resolver 2 controls feature resolution. Run cargo test --workspace. Recreate the manifest from memory and add a second crate only when needed. No external dependencies are currently required.
