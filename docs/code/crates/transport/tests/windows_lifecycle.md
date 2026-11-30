# Testing lifecycle boundaries on Windows

## 1. Introduction
Lifecycle tests ask what a service does while it is changing state. A happy-path startup test cannot show that a password rotation preserves an accepted transaction. These tests observe actual pipe handles, credentials and SQLite records.

## 2. History and evolution
State-machine testing complements request/response examples by testing transitions and failure points. Fault injection moves failures into reproducible scenarios. This guide makes no independently verified historical priority claim.

## 3. Prerequisites
Read the lifecycle controller guide, Rust async tests, named pipes and durable delivery IDs. Understand that a successful authentication is distinct from a successful SQLite commit.

## 4. Mental model
A fixture gives each test a private pipe instance, vault target and temporary journal. The test drives a transition, observes the external result, and then releases the resources. A duplicate receipt across restart demonstrates durable identity rather than in-memory caching.

## 5. Broader perspectives
Portable duplex-stream tests validate framing but cannot exercise Windows pipe reservation or Credential Manager. Mock clocks can improve timeout tests, but real Windows overlapped I/O still needs OS execution. These tests complement, rather than replace, the portable suite.

## 6. AgentBell context
The suite verifies backend lifecycle for synthetic Codex observations. It does not install hooks, use production credentials, exercise another Windows user or launch WebView2. It runs automatically through the existing Windows Rust workflow.

## 7. Code walkthrough
`Fixture::new` generates a random instance, creates a temporary directory and provisions a synthetic credential. `journal` derives its SQLite path; `start` constructs a controller. Drop removes the temporary vault entry and attempts directory cleanup. `exchange` retries only the documented pipe-busy condition under an outer deadline. `released` verifies a new exclusive bind is possible after Windows cancels pending I/O.

The rotation/restart/revoke test rejects a second owner, records one event, retries it across restart and rotation, rejects the stale root, and confirms that revocation closes the endpoint and deletes the credential. The SQLite sequence stays one.

The authenticated-drain test waits until the journal appears: the listener opens it only after verifying the final handshake proof. It queues rotation, observes Draining, then drops the waiting request future. The vault must still hold the old root while the request is incomplete. Sending the valid frame produces a recorded receipt; only then can rotation finish. The test checks exclusive bind failure during the transition and the new root afterward.

The stalled-handshake test opens a peer without completing authentication and expects shutdown to finish before the handshake deadline. The missing-credential test injects external vault deletion and requires restart to fail closed. The owner-drop test checks graceful endpoint release while retaining the installation credential.

## 8. Alternatives and trade-offs
Fixed sleeps cannot establish that authentication has completed. The journal's creation is an observable ordering point in this listener. A test-only callback could expose finer phases but would expand the production interface. Busy retries are bounded and narrowly classified; retrying every error could conceal a regression.

## 9. Production engineering
Never print roots in assertion failures; compare secrets through boolean assertions. Fixtures use only random disposable targets. Drop cleanup is best-effort after failure, so a crashed runner is not evidence of clean shutdown. Real vendor and multi-account acceptance remain separate tasks.

## 10. Testing and debugging
Use `cargo test -p agentbell-transport --test windows_lifecycle --locked` on Windows. A timeout fails the scenario rather than declaring cleanup complete. Check status ordering, pipe errors and journal sequence before adding waits. Run the full workspace suite and clippy after changing the shared listener.

## 11. Independent exercises
Predict whether the old credential can authenticate after rotation acknowledges. Add a failed journal-open case, construct two queued lifecycle requests, and diagnose a version that mutates before draining. Transfer this fixture pattern to a local database service. Keep a separate explanation of each expected failure.

## 12. References
Suggested resources, external links unchecked: [Tokio testing](https://tokio.rs/tokio/topics/testing), async fixtures and timing; [Microsoft named pipes](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipes), OS semantics. The local lifecycle implementation and installed Tokio/Mio source were inspected for the ordering assertions used here.

## 13. Self-assessment
Explain what each test observes, which assertion would catch premature rotation, and why passing these fixtures is not proof that real Codex or Antigravity hooks work on a user's desktop.

## Actual pipe failure recovery

Three additional scenarios exercise the real OS endpoint. malformed_authenticated_frames_do_not_persist_and_listener_recovers authenticates, then sends an oversized prefix, a forged frame or a truncated frame. The oversized prefix must disconnect; the forged frame must produce a verified Rejected receipt under the existing AuthorizedConnection contract. The truncated client closes its stream. Each scenario must leave no event behind; a subsequent valid retry records exactly one event. stalled_authenticated_client_times_out_and_cannot_exceed_capacity holds the only pipe instance after authentication, verifies ERROR_PIPE_BUSY for a second client, waits for the bounded frame-read timeout and checks recovery. restart_discards_a_peer_stalled_before_its_final_proof waits for the server's authenticated hello, withholds the client proof, then restarts before the handshake deadline; it verifies no journal was opened and that a fresh authenticated exchange succeeds. These tests still do not represent a remote or different-account client.
