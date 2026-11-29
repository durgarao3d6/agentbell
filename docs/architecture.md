# Foundation architecture

```
Future agent adapter (untrusted metadata)
   -> parseAgentEvent: validate / normalize
   -> reduceSession: pure state transition
   -> buildAttentionQueue: bounded display projection
   -> future tray / dashboard / voice
```

**Current code is a foundation, not a working desktop agent monitor.** It has no live adapter, authenticated transport, persistence or Mithi runtime. This separation prevents unsupported agent status claims.

Canonical events allow only agent, source, session ID, event ID, type, UTC time and optional project display label. **Turn finished** means a response stopped, not code succeeded.

Known limits: in-memory Map is not durable; event dedupe uses last ID and timestamp only; same-time event ordering and cross-vendor session-ID namespace need production rules. Future raw byte caps must happen before JSON decoding.

Read [ADR-0001](adr/0001-foundation.md) and [threat model](security/threat-model.md).
