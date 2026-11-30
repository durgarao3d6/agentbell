# Reproducing lost credential updates

## 1. Introduction
A credential store can accept one write yet lose it when another mutation overlaps. Testing distinct keys matters: a race need not involve two callers replacing the same password. These fixtures check that AgentBell coordinates its native calls across threads and processes.

## 2. History and evolution
Mutual exclusion protects shared state by admitting one participant at a time. An in-process lock protects one address space; an OS named mutex can coordinate independent programs. No historical priority claim is made here.

## 3. Prerequisites
Learn thread/process boundaries, OS mutex ownership, temporary fixtures, child process cleanup and exact vault target selection. Read the Windows boundary guide before modifying these tests.

## 4. Mental model
Four workers repeatedly create, read and delete separate targets, then each leaves one final entry. The parent must find all final entries. A missing entry is a failure rather than a reason to retry or relax the assertion.

## 5. Broader perspectives
Mock stores normally serialize through their own data structure and cannot reproduce a native vault implementation race. A thread-only test cannot prove that two hook executables share a lock. Both forms are required.

## 6. AgentBell context
A real Windows lifecycle CI run failed with ERROR_NOT_FOUND immediately after independent credential provisioning. The fix protects all AgentBell native vault calls with a user-scoped named mutex. Fixtures use only random temporary target names and remove their entries afterward; no real user hook configuration is touched.

## 7. Code walkthrough
Fixture::new generates a random public instance identifier; Drop revokes that target. mutations performs twelve write/read/delete cycles and then a final write. It checks immediate read success and post-delete absence without printing any credential bytes.

interleaved_threads_preserve_distinct_vault_entries starts four scoped threads, joins them, and reads all final targets. Scoped threads cannot outlive the borrowed fixture list. Worker owns a child process and kills/waits during cleanup, including panic paths.

interleaved_processes_preserve_distinct_vault_entries starts four copies of this test executable, selecting only the ignored vault_process_worker helper. The environment carries an instance identifier, never a root. The parent bounds all child completion to a shared thirty-second deadline and requires successful exit before checking the final entries. vault_process_worker is ignored during ordinary test enumeration and is explicitly executed by the parent test; it runs the same mutation sequence. Children stay silent to avoid accidental credential diagnostics.

## 8. Alternatives and trade-offs
Running all tests serially could hide the production bug. Randomly retrying missing reads could conceal lost writes or revocation. A named mutex supplies coordination; these parallel tests keep exercising it.

## 9. Production engineering
Cleanup ordering matters: workers are dropped before fixtures, so a child cannot recreate a target after its parent deletes it. An OS process crash can still bypass ordinary cleanup. The tests establish coordination among AgentBell participants, not among arbitrary third-party credential applications.

## 10. Testing and debugging
Run cargo test -p agentbell-transport --test windows_vault_concurrency --locked on Windows. Expect two parent tests to run and one helper to be listed as ignored in the top-level harness. The process test invokes that helper four times. Inspect only fixed failure stages and exit status; never add root values to assertion output. Preserve concurrency when diagnosing failures.

## 11. Independent exercises
Predict why distinct keys may still need a shared lock. Implement an in-memory lossy store to reproduce the failure. Replace a named mutex with a process-local lock and explain which test can detect the defect. Design an abandoned-owner test and transfer the fixture pattern to a shared metadata cache. Keep solutions separate.

## 12. References
Checked 2026-11-30: [Windows native keyring store](https://github.com/open-source-cooperative/windows-native-keyring-store#warning) documents concurrent mutation losses and the named-mutex approach. Suggested unchecked reading: [Rust scoped threads](https://doc.rust-lang.org/std/thread/fn.scope.html), borrowed worker lifetimes; [Rust Child](https://doc.rust-lang.org/std/process/struct.Child.html), explicit process cleanup.

## 13. Self-assessment
Explain why test serialization would hide the defect, how the helper is actually executed, and which guarantees end when a non-cooperating application accesses the same Windows credential store.
