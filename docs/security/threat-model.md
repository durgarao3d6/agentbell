# AgentBell threat model

Assets include local credentials, agent-session metadata, hook configuration, journal integrity and developer attention. This describes the implemented backend primitives and their limits; production desktop ingress, real vendor acceptance, native delivery, voice and release activation remain gated.

| Boundary | Risk | Implemented control and remaining limit |
| --- | --- | --- |
| Vendor hook to adapter | Malicious input or false capability claims | Bounded input, allowlisted metadata, passive neutral hook response. No payload execution or automatic permission decisions. Synthetic fixtures do not establish real vendor support. |
| Process to Windows pipe | Unauthorized local or remote caller, squatting | Explicit account DACL, one first instance, remote-rejection flag, identification-only peer check and guaranteed revert. Actual cross-account/SMB tests must pass separately; same-user malware is not isolated. |
| Credential to connection | Forgery, stale credentials, reflection, replay | Distinct protected roots, mutual role-separated proofs, fresh directional keys, deadlines and serialized lifecycle. Custom composition is not independently audited and offers neither encryption nor forward secrecy. |
| Frame to storage | Oversized payload, forged sequence, retry duplication | Length check before allocation, MAC/sequence validation, fixed integration identity, transactional durable delivery IDs. A lost receipt can be retried without duplicating a committed event. |
| Storage to UI | Private transcript exposure or invented status | Metadata-only event normalization, bounded snapshots and text rendering. Unknown signals remain unknown; Stop is not task success. Local user/admin compromise remains outside this boundary. |
| Installer to configuration | Lost edits, broad backup permissions, unsafe rollback | Pure preview, exact original bytes, private snapshots/stages, exclusive cooperative lock, same-volume replacement, stale-edit refusal and recovery receipt. Arbitrary concurrent editors, malicious same-user path races and power loss are not solved. |
| Event to notification | Startup flood, lost intermediate transitions, sensitive text | Durable cursor and opt-in policy primitives; native delivery is gated on verified monitoring and Windows acceptance. Default off. |
| Model to worker | Untrusted executable/model artifacts, credential or network escape | No model loading until immutable authenticated artifacts and actual restricted-worker isolation pass the model supply-chain gates. Resource limits alone are insufficient. |

The [credential protocol review](../adr/0009-credential-protocol-review.md) compares SSPI/TLS with the current disabled PSK backend, maps implementation invariants and records residual risks. The [Windows boundary ADR](../adr/0007-windows-pipe-boundary.md) covers OS handle and impersonation ownership. Neither is an independent audit.

Never retain raw prompts, transcripts, tool arguments, credentials or private configuration in logs. Diagnostics use bounded fixed categories. Never infer executable identity from credential possession or claim a live integration merely because a synthetic authenticated event was accepted. The [manual acceptance plan](../testing/manual-acceptance.md) remains the release evidence checklist.
