# Measuring SQLite journal replay

## 1. Introduction
A benchmark measures one operation under repeatable inputs. A mail client can use a similar benchmark to time reconstruction of an inbox from an event journal.

## 2. History and evolution
Microbenchmarks isolate a narrow operation to reduce unrelated variation. Report the environment and sample distribution so readers can compare runs.

## 3. Prerequisites
Learn SQLite replay, release builds, monotonic timers, medians and percentiles.

## 4. Mental model
Seed → warm up → measure replay → sort samples → report.

## 5. Broader perspectives
An on-disk database and a full UI benchmark capture different costs. This tool measures in-memory SQLite reads and Rust state replay.

## 6. AgentBell context
Workspace and Glance read projections from the journal. Replay timing helps estimate current backend cost independently of WebView2 rendering.

## 7. Walkthrough
main opens an in-memory Store and records unique synthetic events across 100 session IDs. It calls measure at three journal sizes. measure warms up the path, checks the session count and times 25 reads. It passes results to black_box after timing, sorts elapsed microseconds and prints the median and nearest-rank p95. Errors terminate the example.

## 8. Alternatives and trade-offs
A synthetic dataset is deterministic. A fixture made from real traffic could reproduce distribution effects but is harder to distribute safely.

## 9. Production engineering
This baseline excludes database opening, storage latency, UI startup, memory and background scheduling. Record those costs separately on Windows.

## 10. Testing and debugging
Run cargo run --locked --release -p agentbell-persistence --example journal_replay. Verify all three sizes print and that the count check holds.

## 11. Independent exercises
Predict the effects of more sessions at the same event count. Build a separate file-backed benchmark and compare cold and warm readings.

## 12. References
Suggested reading, link unchecked. [Rust Instant](https://doc.rust-lang.org/std/time/struct.Instant.html) explains monotonic elapsed time and platform behavior.

## 13. Self-assessment
Explain what work is inside the timed block and which product latency claims would need a different benchmark.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
