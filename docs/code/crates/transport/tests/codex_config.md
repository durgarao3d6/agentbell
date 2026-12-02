# Checking configuration against a real vendor runtime

## Why this fixture exists
A JSON fixture can prove what our code generates while missing a vendor schema change. This test starts the pinned Windows Codex app-server and asks it which hooks it discovers after AgentBell installs a disposable configuration. It then rolls the installation back and requires the hooks to disappear. The configuration-only test does not start an agent thread, call a model, trust hooks or execute a task. A separate lifecycle test uses the actual vendor runtime with a fixed local response, as described below.

Learn Rust integration tests, child processes, JSON-RPC IDs, bounded channels and the installation-plan/transaction guides first. An independent toy exercise is a child process that reads one JSON request and returns the same ID with a fixed result.

## Mental model and broader context
The actual vendor binary is the compatibility oracle. Our planner writes a file; the vendor reads it through its normal configuration loader; structured metadata establishes what it understood. This is stronger than testing two copies of our own schema assumptions. Such compatibility tests complement unit tests and have the maintenance cost of a pinned external executable. Other platforms could use their own package/artifact runner; this test deliberately targets Windows.

The broader evolution from fixture-only tests to executable contract tests motivates this design; no historical priority claim is made. Downloading a binary is not itself a compatibility or security pass.

## Walkthrough
`Fixture` owns a randomly named temporary root and removes it on drop. The main test requires an explicit executable path and exact version 0.172.0. It creates separate disposable profile and project directories, enables only the vendor hook feature and disables analytics. The actual built AgentBell bridge is copied into that fixture. Its path still obeys the planner's conservative ASCII/no-space token contract.

`InstallPlan` generates all five Codex event definitions. `Transaction` prepares protected artifacts and explicitly commits to the fixture profile's hooks.json. A real app-server must report exactly one handler for each event, with the exact bridge command, three-second timeout, enabled non-managed status and **untrusted** trust status. The configuration-only fixture never bypasses or modifies vendor hook trust. Metadata names are checked against the pinned vendor JSON schema.

Dropping the first RPC owner kills and waits for its app-server before rollback. The transaction restores the originally absent hooks.json. A newly launched app-server must then discover no hooks, establishing reload behavior rather than relying on a stale process cache.

`Rpc::start` starts with an empty environment and copies only OS launch variables. The documented CODEX_HOME and CODEX_SQLITE_HOME settings are supplied only to this child for their intended temporary-profile purpose; the parent workspace environment is unchanged. No inherited API token or real Codex profile is passed. Stderr is discarded; no raw vendor logs are published.

A reader thread bounds each JSON line to one MiB and sends parsed messages through a bounded channel of sixteen. `call` correlates the numeric request ID, enforces a thirty-second response deadline and a sixty-four-notification limit, rejects errors and unexpected server requests, and returns only the result. It performs the initialization handshake before hooks/list. `list_hooks` requires one result entry and no configuration errors. Drop always kills/waits for the child, including assertion failures. The disposable CI job timeout bounds failures outside the RPC loop.

## Trade-offs and production concerns
Using a mock config loader would be faster but could preserve the same mistaken schema assumption as our code. Downloading latest would introduce silent compatibility drift. CI instead pins both release version and SHA-256 of the official archive, checks the digest before extraction/execution and verifies the binary version. This identifies the tested artifact; it is not an independent binary audit or code-signing guarantee.

The fixture is ignored in ordinary tests and explicitly selected by CI after native security tests pass. It uses no real user configuration, real model credential or tool-approval response. The five-hook discovery check does not prove those hooks fire in every client or that a running agent's events reach SQLite. Real event, desktop/IDE and interactive trust acceptance remain separate.

## Testing and diagnosis
Run the explicit ignored test with `AGENTBELL_CODEX_EXE` pointing to the verified Windows release. Cross-target clippy only type-checks it on Linux. A missing executable, digest/version mismatch, schema error, unexpected RPC request, timeout or changed trust state fails the test. Do not turn any of those into a skip. Avoid dumping full RPC messages to diagnose failures; they may later contain fields beyond this fixture's synthetic data.

## Exercises and self-assessment
Predict which assertion catches a renamed vendor event. Build a small child-process contract test from scratch. Introduce an extra generated handler and diagnose the resulting count failure. Change rollback to leave the file and explain why a fresh process is needed to prove that defect. Transfer this approach to a database migration client. Explain the difference between discovered, trusted and actually executed hooks without referring to code.

## References
Reviewed 2026-12-01: [Codex hook documentation](https://learn.chatgpt.com/docs/hooks), configuration discovery and exact-definition trust; [0.172.0 hooks/list schema](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/app-server-protocol/schema/json/v2/HooksListResponse.json), event and metadata field names; [vendor hooks/list tests](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/app-server/tests/suite/v2/hooks_list.rs), the initialized app-server flow; [official release](https://github.com/openai/codex/releases/tag/rust-v0.172.0), archive identity. Suggested unchecked reading: Rust std::process and sync_channel references for child ownership and backpressure.


## Real lifecycle fixture
`Installation` now shares the disposable profile/project, copied bridge, random instance and committed transaction between the two tests. `pinned_executable` checks the exact vendor version for each independently selected test. `vendor_command` supplies only OS launch inputs and the child-specific temporary profile settings. `VendorProcess` kills/waits on every exit path; run_vendor imposes a thirty-second process deadline and moves blocking waits off the listener runtime.

The lifecycle test creates a synthetic protected root, starts the actual AgentBell listener and baselines the durable notification cursor. Its first real CLI run leaves all hooks untrusted and must produce no AgentBell sessions. The test then lists the definitions, checks their exact fixture source path, commands, timeout and unmanaged/untrusted status, and records only those current hashes through the vendor's normal config/batchWrite API in the disposable profile. No trust-bypass flag, unknown hook, tool approval or production profile is involved.

The second CLI run consumes a fixed loopback SSE response and must create exactly one Codex CLI session ending at journal sequence four, with one stop aggregate and no input/error aggregates. The four observations are the actual vendor's SessionStart, UserPromptSubmit, Stop and SessionEnd lifecycle. The test rolls back hooks.json and performs a third CLI run; the journal must remain unchanged. It drains/shuts down the listener, verifies the synthetic private prompt marker is absent from the journal, checks exactly three local response requests, revokes the synthetic root and removes the fixture directory.

This is real CLI/bridge/OS IPC/SQLite runtime coverage with deterministic model responses. It is not a live external-model test, PermissionRequest execution test, desktop/IDE capability claim or independent security audit. No production setting is enabled. The workflow selects both ignored tests serially using the pinned verified archive. See the model helper guide for request bounds and cleanup.

The Windows release tried an additional route when using the built-in OpenAI provider against the HTTP fixture. The test now selects an explicit custom Responses provider with WebSockets disabled, no authentication requirement, and zero request/stream retries. Only that provider's endpoint is loopback; no OpenAI key, login, model catalog or account-dependent behavior is needed. This is test configuration, not a change to user providers or AgentBell production transport.

Native lifecycle diagnosis now checks that fixture trust survives a fresh app-server process and that the synthetic credential remains readable before and after execution. CLI stderr is bounded to 64 KiB in memory and reduced to three Boolean categories (trust review, hook error, command missing); no raw stderr, prompt, payload or credential is printed. Oversized diagnostic output fails instead of growing memory unboundedly. These checks distinguish fixture trust, vault loss and command execution failures without weakening the SQLite assertions.

The copied bridge is also preflighted through the pinned vendor's exact Windows `cmd.exe /C` raw outer-quote convention. Empty stdin makes the observer a passive no-op, so a successful silent exit proves command resolution without inserting a synthetic journal event. This differs from Rust's default argument quoting and catches shell failures before model/trust assertions.

Profile and project paths are canonicalized after creation. Windows temp directories may arrive as 8.3 aliases; the same canonical identity is now passed to both app-server trust registration and CLI execution. The copied executable remains a validated ordinary drive path for the shell. This avoids fixture ambiguity between filesystem identity and path spelling; it does not relax vendor trust or change production configuration discovery.

A separate preflight journal now verifies the copied executable with the isolated vendor environment, a real protected root, the exact cmd wrapping and one synthetic Stop input. The listener is drained before the real vendor fixture starts against its untouched journal. This checks inherited-environment credential/IPC behavior without treating a synthetic observation as a real vendor event. Listener status is also checked after the trusted vendor run. The subprocess has a ten-second deadline and an owner that kills/waits on failure.

If the CLI produces no observations, a failure-only diagnostic starts a vendor app-server thread against the same fixed provider and checks runtime hook trust plus structured hook completion categories. It uses read-only tool policy and never supplies approval, logs no IDs/paths/messages/payloads, and bounds messages and deadlines. Even if this comparison produces events, the CLI test still explicitly fails: diagnostic observations cannot satisfy acceptance. This distinguishes vendor dispatch errors from a silent passive observer, using the vendor's own protocol rather than changing bridge behavior.

After a missing-event failure, the fixture may replace only its disposable copied executable with the explicitly built hook_probe example and run the vendor once more. The report contains static phase names, counts, encoding flags and OS error numbers, capped at sixteen KiB by the reader. No raw input is saved. The original failed acceptance remains a failure regardless of probe results; the production observer remains silent and unchanged.

The phase-report reader takes at most sixteen KiB plus one before allocating the complete report; the size assertion rejects overflow. The limit therefore applies during reading, not only after reading the whole file.

A vendor may still be retiring a hook child when its app-server exits. Failure-only replacement of the disposable bridge retries Windows sharing/lock violations for at most five seconds on a blocking worker, leaving the listener runtime free to drain. Other errors fail immediately. This is diagnostic cleanup, not an acceptance delay or a production executable-update policy.
