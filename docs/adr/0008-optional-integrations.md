# Optional agent integrations discovery

Status: discovery only. Checked the official hook references on 30 November 2026. No other agent config or Engineering Hub repository was changed.

| Surface | Documented path | AgentBell acceptance |
| --- | --- | --- |
| Claude Code | Command hooks read JSON from stdin. The reference documents SessionStart, UserPromptSubmit and Stop and common session_id and hook_event_name fields. | Installed Windows versions and reliable passive observation remain unverified. |
| VS Code | GitHub Copilot agent hooks are documented as preview. This is a VS Code/Copilot surface, with its own execution context and configuration. | Windows stable and Insiders versions, extension boundaries and remote workspace behavior remain unverified. |
| Engineering Hub | Repository and interface not established in this review. | Requires separately authorized repository access and a scoped interoperability design. |

Start with one fixture-backed integration at a time. Limit events to verified lifecycle observations, select the source and credential from installation state, and drop paths, tool inputs, transcripts and prompts prior to transport. Neutral hook behavior must be confirmed with each supported host. An observed Stop reports an observation only. Keep install and removal opt-in and conflict-aware. There is no supported Claude Code or VS Code version to advertise yet.

Any optional Engineering Hub connector needs a separate design after repository access is authorized. The initial candidate is a read-only opt-in export containing aggregate status and versioned schema metadata. AgentBell startup and its local journal must remain usable when Engineering Hub is absent.

[Claude Code hooks reference](https://code.claude.com/docs/en/hooks) · [VS Code Copilot hooks reference](https://code.visualstudio.com/docs/copilot/customization/hooks)
