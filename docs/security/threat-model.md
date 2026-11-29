# AgentBell threat model

**Assets:** source code, local credentials, agent sessions, hook configuration and developer attention.

| Boundary | Risk | Rule |
|---|---|---|
| Vendor hook to adapter | malicious payload | strict allowlist; no code execution |
| Adapter to local receiver | forged requests | future authenticated OS-local IPC |
| JSON transport | memory exhaustion | future raw-byte limits before parsing |
| Storage | transcript exposure | metadata-only by default, retention and permissions |
| Desktop UI | injection | render labels as text, never HTML |
| Hook installer | break other tools | explicit consent, backup, rollback |

**Already implemented:** strict decoded-object metadata validation, limited fields and no network or exec. **Not implemented:** sender authentication, durable deduplication, rate limiting, safe hook installation, disk permissions, process discovery, voice and Windows installer.

Unknown or unavailable agent signals must produce **unknown**, not fabricated working/completed states. Never automatically grant permissions.
