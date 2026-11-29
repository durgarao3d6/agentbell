# .github/workflows/rust.yml

Runs on pull requests and main pushes with read-only repository permission. Checkout retrieves code; rustup installs stable Rust; cargo test executes tests; clippy rejects warnings. Recreate the YAML and explain each command. Action tags and stable compiler are mutable: pin reviewed action SHAs and toolchain before production. This workflow is not proof of a passing run until GitHub reports success.
