# Persistence manifest

## 1. Introduction
This crate selects dependencies for journal storage. The same ideas apply to video editor undo history.

## 2. History and evolution
Library reuse moved from copying implementation files toward versioned package ecosystems. Lockfiles let applications review and repeat the resolved graph.

## 3. Prerequisites
Learn Cargo manifests, features, transitive dependencies and the difference between linking a library and calling its API.

## 4. Mental model
Cargo selects versions from the constraints, unifies enabled features and records the graph in the lockfile. The compiler builds that graph before compiling the crate.

## 5. Broader perspectives
A language with an OS package manager can use a shared native library. A source-based build can embed selected library code in each installed application.

## 6. AgentBell context
The workspace uses this internal crate for journal storage. Its path and version constraints are resolved with the rest of the workspace.

## 7. Configuration walkthrough
Package fields declare the crate name, version and Rust edition and disable registry publication. rusqlite wraps SQLite. The bundled feature compiles the native library selected by the lockfile. Domain and adapter path dependencies supply event types. The crate sets the unsafe-code lint to forbid for its own Rust code.

## 8. Alternatives and trade-offs
SQLite keeps the application local and transactional. A system SQLite build can share OS updates but relies on the installed library. Reviews must account for the dependencies either choice brings.

## 9. Production engineering
Check both Cargo lockfiles where the dependency appears. Review native or cryptographic updates for platform support, known advisories and backwards compatibility before release.

## 10. Testing and debugging
Run `cargo test -p agentbell-persistence --locked`. Use `cargo tree --locked` to trace a transitive dependency and cargo-audit to compare the graph with RustSec advisories.

## 11. Independent exercises
Design a migration and predict which tests prove that a prior database can reopen. Implement a small separate project using a variant of the same dependency strategy, then compare its dependency tree and deployment requirements.

## 12. References
Suggested reading, links unchecked: [rusqlite API and feature reference](https://docs.rs/rusqlite/) for intermediate library users and the [Cargo manifest reference](https://doc.rust-lang.org/cargo/reference/manifest.html) for package and dependency fields.

## 13. Self-assessment
Explain the effect of each dependency and feature. Show where its version is locked, and describe how to check an upgrade independently.
