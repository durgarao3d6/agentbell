# AgentBell architecture

```text
Untrusted agent metadata
  → bounded transport and mutual authentication (tested primitives)
  → adapter and application ingestion
  → local SQLite event journal
  → session reduction and dashboard snapshot
  → Tauri Workspace, Pulse and Glance
```

Production Windows ingress and live Codex and Antigravity hook installation are pending. The Windows pipe integration test covers the existing transport round trip. The desktop shell reads local snapshots, and the JavaScript prototype has a separate synthetic demo.

Canonical events carry agent and source identity, session and delivery identifiers, event type, sequencing data and an optional project display label. Adapters discard raw prompt and tool data. The transport uses bounded frames and directional authentication, and SQLite deduplicates retried deliveries. An observed stop describes the agent turn. Task success requires separate evidence.

The desktop uses snapshot reads for presentation. Notification policy tests cover opt-in behavior and deduplication. Durable event-driven delivery, native notification acceptance, and polling performance measurement are open work. The model-security crate verifies artifacts but voice also requires a trusted model release and an isolated worker.

Academy is a separate React/Vite build that publishes sanitized learning chapters. The desktop does not depend on the site.

See [the foundation ADR](adr/0001-foundation.md), [threat model](security/threat-model.md), and [Windows runtime acceptance plan](testing/manual-acceptance.md).
