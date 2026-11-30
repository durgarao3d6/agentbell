# Baseline validation

The reviewed upstream revision was `935dd0ec3a8d5ee82c38281a9184a234766fc5eb`. [All five workflows succeeded for that revision](https://github.com/durgarao3d6/agentbell/actions?query=branch%3Amain). The new dependency graph needs its own CI evidence.

| Local command | Result |
| --- | --- |
| `cargo test --workspace --locked` | 44 Rust tests passed under Linux with Rust 1.100.1. The Windows-only pipe test was excluded. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed. |
| `cargo check --locked --manifest-path apps/desktop/src-tauri/Cargo.toml` and corresponding `cargo test` | Both exited 101 before compiling the shell because Linux GLib development libraries were unavailable. The desktop workflows run on Windows. |
| `npm ci --ignore-scripts`, `npm run check`, `npm test`, `npm run demo` in the root | Passed with Node 24.22.3 and npm 11.19.1. The JavaScript demo uses synthetic data. |
| `npm ci --ignore-scripts`, `npm run build`, and `npm audit` in Academy and the desktop frontend | Both builds passed. npm reported zero known vulnerabilities in both graphs. |
| `cargo-audit audit --file Cargo.lock` and corresponding audit of the desktop lockfile | No known vulnerabilities after the SQLite and curve arithmetic updates. The desktop audit reports an unmaintained chrono lockfile entry ([RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543)). The active Windows dependency tree did not report a chrono path. |
| Academy artifact fixture and relative-link scan | Visible text and escaped code remained searchable. Hidden comments, stripped script content and link attributes were excluded from search. All rendered relative file targets resolved. |

The guide inventory mapped 72 handwritten source, test and config files to 72 guides, including the two added ignore-file guides. Matching guides exist, and many still need curriculum expansion. The existing public Academy endpoint returned HTTP 200 with the configured CSP. Browser acceptance and deployment verification for this revision are pending.

Windows runtime still requires the [manual acceptance plan](../testing/manual-acceptance.md). Production IPC, protected credentials, Codex and Antigravity hook installation, native notifications, voice, performance targets, installer and additional integrations remain open. The Windows pipe integration test covers a test endpoint. It does not establish production DACL or peer authorization.

## Desktop development checkpoint

The lifecycle implementation in dba2147 passed all five workflows, including real Windows pipe/credential fixtures on Windows Server 2025. Backend capabilities now include explicit pipe authorization, typed protected credentials, serialized lifecycle transitions and pure vendor-specific installation previews. The next commit's expanded shell test also passed through cmd.exe and Windows PowerShell; its concurrent lifecycle fixtures exposed a vault lost-update bug, addressed by the named-mutex change and thread/process regressions. Consult the current commit's workflows for the final result rather than extrapolating the older baseline above.

Still open: durable atomic configuration installation with protected backup, desktop opt-in orchestration, real Codex/Antigravity version acceptance, remote and different-account pipe tests, native notification delivery, voice isolation, performance targets and signed installer acceptance. Pure plans and synthetic CI do not complete those gates.
