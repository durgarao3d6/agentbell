# AgentBell

Local-first attention management for AI coding agents.

**Current state:** documented foundation with strict agent-event validation, deterministic session states, an attention queue and tests. **Not yet a Windows desktop application.** Live Antigravity/Codex monitoring, Tauri, SQLite and Mithi voice are planned but not yet implemented.

## Run

Requires Node.js 24 or newer.

```sh
npm test
npm run check
npm run demo
```

The demo is **synthetic**. It does not read installed agents, project files or credentials.

## Learn and own the code

Start at [docs/README.md](docs/README.md), continue through [docs/learning-path.md](docs/learning-path.md), and open the matching page in `docs/code/` for every hand-written code file. Source changes must update their documentation in the same PR.

Read [architecture](docs/architecture.md), [threat model](docs/security/threat-model.md), and [project rules](AGENTS.md).

## Planned milestones

1. Verify Antigravity and Codex event coverage using documented hook contracts and fixtures.
2. Authenticated local event transport, reliable deduplication and SQLite.
3. Tauri desktop dashboard and Windows tray.
4. Mithi offline voice integration and Windows benchmarks.
5. Signed distribution and optional Engineering Hub integration.

We explicitly avoid invented agent statuses, automatic permission approvals, raw transcript collection or hidden telemetry.
