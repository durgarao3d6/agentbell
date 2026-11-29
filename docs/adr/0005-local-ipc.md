# ADR-0005: Local IPC trust boundary

Use Windows Named Pipes with explicit local-only access controls and authenticated connection identity. A bounded HMAC frame protocol is a separate testable primitive, not a complete transport. Fresh per-connection keys, secure provisioning, sender authorization, timeouts, connection limits and stable delivery IDs must be designed and verified before accepting real hooks. Never place secrets in command arguments or logs. Same-user malicious processes remain a threat; do not claim HMAC alone prevents them. No listener is enabled by this commit.
