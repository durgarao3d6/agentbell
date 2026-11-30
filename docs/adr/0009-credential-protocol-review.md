# Integration credentials and protocol review

Status: implementation review, 2026-11-30. This is not an independent security audit or permission to activate production monitoring. The desktop still does not start ingress. The independent review requirement in the handshake guide remains a deployment gate.

## Decision and alternatives

Retain the existing bounded local PSK handshake for the currently disabled backend while documenting its obligations and negative tests. OS account authorization and per-installation proof of possession serve separate purposes. The root is selected locally from the typed integration and installation ID; an incoming event cannot choose or override its authenticated agent/source.

| Alternative | What it offers | Additional obligations |
| --- | --- | --- |
| Windows SSPI | Established provider interface and Windows authentication packages | Select/restrict the provider, validate context attributes and target identity, manage context/token lifetimes, and still authorize the intended installation. Windows account authentication alone does not distinguish two integrations owned by that account. |
| TLS 1.3 through a maintained implementation | Standard authenticated confidential stream | Define identity verification, credential provisioning/revocation and library configuration; choose certificate or PSK support actually offered by the implementation. Do not build a custom TLS layer or assume forward secrecy for every PSK mode. |
| Existing HMAC PSK exchange | Small fixed-message local proof-of-possession path using existing dependencies | Custom composition needs independent review. No encryption, forward secrecy, executable attestation or relay resistance is claimed. Unique roots and explicit OS authorization are mandatory. |

Small code size is not evidence that a custom protocol is safer. A future replacement should use a versioned migration with explicit rejection of legacy credentials, not a silent downgrade or unauthenticated fallback. A standard library is preferable if its identity and credential model meets these requirements; this review does not claim that SSPI or TLS is infeasible.

## Reviewed invariants

The client hello is one version byte and a 32-byte OS nonce. The server rejects all versions except one before peer authorization. After receiving the complete hello, the Windows path verifies identification-level impersonation and the intended process user SID; the thread reverts before any await or privileged work. Failure to revert terminates the process.

Both proofs authenticate the protocol domain, version, ordered client/server nonces and distinct role labels. HMAC tag verification uses the library's verification API. All-zero roots/nonces and equal nonces are rejected. The server returns connection keys only after the client proof verifies; the client sends no event until it verifies the server proof. An authenticated receipt is needed to know the server accepted and processed the event.

Key derivation uses a separate domain and distinct request/response labels over the root and both nonces. Frame authentication includes its version, direction-specific key, sequence and bounded body. One authenticated request is consumed per connection. A stable delivery ID makes a lost receipt safely retryable through SQLite's durable uniqueness checks; it does not turn a Stop observation into successful task completion.

Identity is bound through the uniquely provisioned root, rather than an agent/source string carried in the handshake. Reusing a root across identities would break this assumption. The typed credential layer generates a fresh 32-byte root for each integration/instance and selects the handler identity outside the payload. Low-level APIs remain unsuitable for arbitrary caller-provided identity/root combinations. Same-user malicious software can access the user's vault and remains outside the isolation claim.

## Storage and lifecycle

Credentials are DPAPI-protected and stored in the current user's Windows Credential Manager. No root enters hook configuration, process arguments, environment variables or diagnostics. OS-owned buffers are released, root wrappers zeroize on drop, and the implementation does not claim that every transient cryptographic-library copy can be erased.

Credential writes/reads/deletes use the account-scoped OS mutex to prevent observed Windows vault lost updates across AgentBell processes. The mutex has a bounded wait, explicit DACL and thread-affine guard. It cannot coordinate unrelated third-party vault software. Native thread and process fixtures exercise concurrent distinct entries.

The listener controller preserves exclusive endpoint ownership while draining accepted SQLite work and its bounded receipt before a credential transition. Accepted control commands survive cancellation of the caller's future. Rotation drops the old serving root, writes a fresh credential, reloads and acknowledges the new running state. Restart reloads without rotation. Revoke and shutdown are terminal. Failure closes the listener instead of silently reusing stale material. External low-level mutations while a listener is active are prohibited by the caller contract; the runtime must remain alive until explicit shutdown completes.

## Abuse and residual risks

One exclusive pipe instance bounds connection concurrency; handshake and frame operations have deadlines and length limits. The system has no network fallback. This bounds concurrent resource use but does not guarantee fairness: repeated permitted-user connections can deny availability. Same-user malware, an administrator, a compromised hook binary, process memory inspection and transparent relays remain risks. A root proves credential possession, not that Codex or Antigravity actually generated the event. Live client capability acceptance remains separate.

Configuration installation uses exact snapshots, protected artifacts and conflict-aware rollback. Its cooperative lock is not a content CAS against arbitrary editors; close external editors before applying a reviewed plan. It does not solve malicious same-user path races or establish tested power-loss durability.

## Evidence and release gate

Portable tests cover wrong root, directional separation, replay/reflection, invalid versions, truncated hello/proof and timeout. Windows fixtures cover protected storage, identity separation, rotate/revoke/restart, accepted-command cancellation, rejected frames, stalled clients, endpoint cleanup, concurrent vault access and exactly-once synthetic event persistence after lost receipts. The separate cross-account and SMB fixtures require their own successful native run before claiming those properties. Consult the exact commit's workflow; a test present in source is not a passed test.

Before activation: independent review of this composition and unsafe Windows boundary; passing actual account/remote isolation tests; opt-in desktop orchestration; real supported vendor/version acceptance. No secrets/raw payloads may be retained in acceptance logs.

## References reviewed

Checked 2026-11-30: [Microsoft SSPI model](https://learn.microsoft.com/en-us/windows/win32/secauthn/sspi-model), provider abstraction and OS logon relationship; [RFC 2104](https://www.rfc-editor.org/info/rfc2104/), keyed message authentication (the construction is standardized; AgentBell's composition is not); [RFC 9846](https://www.rfc-editor.org/info/rfc9846/), current TLS 1.3 authentication, confidentiality and integration obligations, superseding RFC 8446. These references explain alternatives, not an audit of this code.
