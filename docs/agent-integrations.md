# Agent integration capability matrix

Documentation-based normalization only; not live-tested or installed.

| Signal | Codex | Antigravity |
|---|---|---|
| Discovery | SessionStart | SessionStart |
| Activity | UserPromptSubmit | PreInvocation |
| Stop observed | Stop | Stop |
| Permission requested | PermissionRequest | Not mapped |
| Session end | SessionEnd | Not mapped |

Stop is provisional: another hook may continue execution. Do not present it as verified success. PreInvocation is model activity, not a distinct user turn. Codex subagent payloads with agent_id are ignored. Same conversation across clients may appear separately until identity reconciliation exists.

Sources: https://learn.chatgpt.com/docs/hooks and https://antigravity.google/docs/hooks (reviewed 2026-11-29). Antigravity documents desktop, CLI and standalone IDE. Generic VS Code compatibility and Codex desktop hook coverage require installed-version smoke tests.

Next: authenticated receiver, bounded streaming input, neutral hook responses, installation preview/backup/rollback, persistent ordering/deduplication. No current hook config changes.
