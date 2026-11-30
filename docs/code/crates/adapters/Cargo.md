# Defining the adapter dependency boundary

## Purpose and learning order
A Cargo manifest defines a Rust package's identity, direct dependencies, optional dependency features and local compiler policy. Similar manifests appear in package managers for web applications and system services. Learn TOML tables, semantic versions, crates and the distinction between a manifest and a lockfile first. Create a small library with one dependency before changing a workspace manifest.

## History and mental model
Dependency managers evolved to automate library acquisition and compatible version resolution. Cargo combines those tasks with Rust's build/test tools; this is a general engineering perspective, not a historical priority claim. Think of this manifest as the requested graph and Cargo.lock as a resolved graph. A locked build refuses unexpected resolution changes, but does not establish that the selected code is secure.

## AgentBell configuration walkthrough
The package is `agentbell-adapters`, version 0.1.0, Rust edition 2021, and cannot be published through Cargo. It depends on the adjacent domain package by relative path, preserving the boundary between vendor payloads and domain observations.

Serde with `derive` generates deserialization code for the minimal payload structs. `serde_json` provides JSON parsing and serialization. Its `raw_value` feature retains validated JSON tokens without converting them through floating-point values. The installation planner uses that capability to preserve unrelated high-precision numeric settings and existing hook groups when adding entries. Input validation still rejects duplicate keys, oversized documents, invalid shapes and excessive nesting before emission. RawValue is a preservation tool, not an authorization or sanitization policy.

The crate forbids unsafe code locally. This does not forbid unsafe internals in every transitive dependency. The manifest grants no network, filesystem or process capabilities itself; those effects belong to executable code and runtime policy.

## Alternatives and trade-offs
Manual parsing adds maintenance and correctness risk. Parsing all settings into a generic Value is convenient but can round unrelated high-precision numbers during rewriting. Retaining validated raw subtrees preserves those values while allowing changed container formatting. A textual patcher could preserve every byte but must handle arbitrary JSON layout safely. Other ecosystems use similar version/feature declarations with different resolution rules.

## Production and debugging
Use locked dependency resolution, inspect the feature tree and review advisories for both root and desktop lockfiles. Cargo features can unify across a dependency graph, so adding raw_value may affect the compiled serde_json instance used by neighboring crates. It adds no new package here. Never infer security from version pinning or the local unsafe-code lint alone.

Run `cargo test -p agentbell-adapters --locked`, workspace clippy and the Windows hook bridge fixtures after changing planner behavior. If a feature appears missing, inspect the resolved feature tree rather than adding an unrelated dependency. The high-precision regression checks literal tokens in emitted JSON; parsing both expected and actual into floats would conceal the bug.

## Exercises, references and self-assessment
Recreate a toy manifest independently, predict whether a feature adds a package or changes an existing package's compilation, then inspect the resulting lockfile. Diagnose a build that passes locally but fails with --locked. Transfer raw-value preservation to a settings migration. Explain why preserving arbitrary text before validation would be unsafe and why a successful manifest build does not prove integration behavior.

Suggested unchecked references: [Cargo manifest reference](https://doc.rust-lang.org/cargo/reference/manifest.html), package fields and lints; [Cargo features](https://doc.rust-lang.org/cargo/reference/features.html), feature unification; [serde_json RawValue](https://docs.rs/serde_json/latest/serde_json/value/struct.RawValue.html), retaining JSON fragments. The install-plan guide links the separately reviewed vendor schemas.
