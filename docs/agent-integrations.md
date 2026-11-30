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

Implemented backend pieces include authenticated ingress, bounded streaming input, neutral hook responses, protected credentials with serialized lifecycle, persistent ordering/deduplication and pure installation/rollback plans. A Windows transaction backend now prepares protected backups and recoverable receipts, compares before native replacement and refuses rollback over later edits. Desktop opt-in orchestration, executable installation and real vendor acceptance remain pending. No user hook config has been changed.

## Installation preview checkpoint — 2026-11-30

Rechecked the official links above. Codex configuration uses event groups under `hooks`; Antigravity uses named top-level definitions. `adapters::install_plan` generates each schema separately and preserves unrelated values. It rejects duplicate JSON members, conflicting managed entries and stale snapshots; rollback requires the exact applied bytes. It exposes the exact original bytes for a future backup layer and represents an originally absent file distinctly.

The current executable-path subset is a drive-absolute ASCII token ending in `agentbell-hook.exe`, without spaces or shell expansion. Quoted paths need a separately reviewed launcher. Windows fixtures exercise these generated commands through cmd and PowerShell, using synthetic inputs only. Vendor hook trust and actual installed-version behavior are not bypassed or claimed. Antigravity's shared configuration locations require source/client verification before installation; a configured source label alone cannot prove which client invoked a hook.

The file backend operates only on an explicit local hooks.json path. Preparing a transaction does not apply it. Native Windows fixtures cover backup privacy, ACL preservation, staged restart recovery and guarded undo; no real vendor configuration is modified in CI. Independent configuration editors must be closed during commit/rollback because the sibling lock coordinates AgentBell writers only. Power-loss and full installed-product acceptance remain open.
