# Checking configuration against a real vendor runtime

## Why this fixture exists
A JSON fixture can prove what our code generates while missing a vendor schema change. This test starts the pinned Windows Codex app-server and asks it which hooks it discovers after AgentBell installs a disposable configuration. It then rolls the installation back and requires the hooks to disappear. It does not start an agent thread, call a model, trust hooks or execute a task.

Learn Rust integration tests, child processes, JSON-RPC IDs, bounded channels and the installation-plan/transaction guides first. An independent toy exercise is a child process that reads one JSON request and returns the same ID with a fixed result.

## Mental model and broader context
The actual vendor binary is the compatibility oracle. Our planner writes a file; the vendor reads it through its normal configuration loader; structured metadata establishes what it understood. This is stronger than testing two copies of our own schema assumptions. Such compatibility tests complement unit tests and have the maintenance cost of a pinned external executable. Other platforms could use their own package/artifact runner; this test deliberately targets Windows.

The broader evolution from fixture-only tests to executable contract tests motivates this design; no historical priority claim is made. Downloading a binary is not itself a compatibility or security pass.

## Walkthrough
`Fixture` owns a randomly named temporary root and removes it on drop. The main test requires an explicit executable path and exact version 0.172.0. It creates separate disposable profile and project directories, enables only the vendor hook feature and disables analytics. The actual built AgentBell bridge is copied into that fixture. Its path still obeys the planner's conservative ASCII/no-space token contract.

`InstallPlan` generates all five Codex event definitions. `Transaction` prepares protected artifacts and explicitly commits to the fixture profile's hooks.json. A real app-server must report exactly one handler for each event, with the exact bridge command, three-second timeout, enabled non-managed status and **untrusted** trust status. The fixture never bypasses or modifies vendor hook trust. Metadata names are checked against the pinned vendor JSON schema.

Dropping the first RPC owner kills and waits for its app-server before rollback. The transaction restores the originally absent hooks.json. A newly launched app-server must then discover no hooks, establishing reload behavior rather than relying on a stale process cache.

`Rpc::start` starts with an empty environment and copies only OS launch variables. The documented CODEX_HOME and CODEX_SQLITE_HOME settings are supplied only to this child for their intended temporary-profile purpose; the parent workspace environment is unchanged. No inherited API token or real Codex profile is passed. Stderr is discarded; no raw vendor logs are published.

A reader thread bounds each JSON line to one MiB and sends parsed messages through a bounded channel of sixteen. `call` correlates the numeric request ID, enforces a thirty-second response deadline and a sixty-four-notification limit, rejects errors and unexpected server requests, and returns only the result. It performs the initialization handshake before hooks/list. `list_hooks` requires one result entry and no configuration errors. Drop always kills/waits for the child, including assertion failures. The disposable CI job timeout bounds failures outside the RPC loop.

## Trade-offs and production concerns
Using a mock config loader would be faster but could preserve the same mistaken schema assumption as our code. Downloading latest would introduce silent compatibility drift. CI instead pins both release version and SHA-256 of the official archive, checks the digest before extraction/execution and verifies the binary version. This identifies the tested artifact; it is not an independent binary audit or code-signing guarantee.

The fixture is ignored in ordinary tests and explicitly selected by CI after native security tests pass. It uses no user configuration, credentials, model endpoint or approval response. The five-hook discovery check does not prove those hooks fire in every client or that a running agent's events reach SQLite. Real event, desktop/IDE and interactive trust acceptance remain separate.

## Testing and diagnosis
Run the explicit ignored test with `AGENTBELL_CODEX_EXE` pointing to the verified Windows release. Cross-target clippy only type-checks it on Linux. A missing executable, digest/version mismatch, schema error, unexpected RPC request, timeout or changed trust state fails the test. Do not turn any of those into a skip. Avoid dumping full RPC messages to diagnose failures; they may later contain fields beyond this fixture's synthetic data.

## Exercises and self-assessment
Predict which assertion catches a renamed vendor event. Build a small child-process contract test from scratch. Introduce an extra generated handler and diagnose the resulting count failure. Change rollback to leave the file and explain why a fresh process is needed to prove that defect. Transfer this approach to a database migration client. Explain the difference between discovered, trusted and actually executed hooks without referring to code.

## References
Reviewed 2026-12-01: [Codex hook documentation](https://learn.chatgpt.com/docs/hooks), configuration discovery and exact-definition trust; [0.172.0 hooks/list schema](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/app-server-protocol/schema/json/v2/HooksListResponse.json), event and metadata field names; [vendor hooks/list tests](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/app-server/tests/suite/v2/hooks_list.rs), the initialized app-server flow; [official release](https://github.com/openai/codex/releases/tag/rust-v0.172.0), archive identity. Suggested unchecked reading: Rust std::process and sync_channel references for child ownership and backpressure.
