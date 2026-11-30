# Desktop performance baseline

## SQLite journal replay

Run `cargo run --locked --release -p agentbell-persistence --example journal_replay` in the repository. The benchmark uses 100 synthetic sessions, one warm-up per journal size and 25 timed samples. It measures `Store::sessions` against in-memory SQLite. It excludes seeding, opening the database and rendering.

Measured on 30 November 2026 with Rust 1.100.1 on the managed Linux x86-64 host, which reported an AMD EPYC 9V74. These are single-run observations in a shared virtual environment.

| Journal events | Median | p95 |
| ---: | ---: | ---: |
| 100 | 47 µs | 69 µs |
| 1,000 | 369 µs | 404 µs |
| 10,000 | 3,668 µs | 3,995 µs |

The replay time grows roughly with journal length in this fixture. Repeat the run on the same machine and build settings when comparing changes.

## Windows measurement plan

Use a clean Windows VM with recorded CPU, RAM, OS build, power profile and WebView2 version. Document whether the database is new, warm, or seeded on disk. For startup, measure launch to the first usable Workspace frame and record separate cold and warm runs. For idle and active operation, record a fixed interval and aggregate the desktop and owned WebView2 processes. Report CPU as a percentage of machine capacity and preserve per-process readings for attribution. Measure the optional voice worker separately when it passes its acceptance gate.

Measure repeated Workspace and Glance reads before comparing a shared snapshot design. Track refreshes, journal sizes and stale-state behavior across app restart and writes. The 150 MB idle RAM, 400 MB active voice RAM, 1% idle CPU and 2 s startup values are targets. No Windows performance numbers or before/after optimization results were collected for this checkpoint.
