# Regression tests for reversible hook plans

## 1. Introduction
An installer can appear successful while deleting unrelated hooks or making undo destructive. These tests validate the proposed data transformation before any filesystem integration exists.

## 2. History and evolution
Round-trip properties and conflict injection complement example-based tests. They are broadly useful in migration and configuration editors; no historical priority claim is made here.

## 3. Prerequisites
Read the install_plan guide. Understand JSON structural equality, exact byte equality, immutable inputs and the distinction between None and an empty file.

## 4. Mental model
Give the planner a synthetic original, inspect its preview, run it again, and restore the original. Introduce an intervening edit and require rejection. Every test stays in memory.

## 5. Broader perspectives
A snapshot test can notice formatting changes but may miss an unsafe semantic overwrite. Focused assertions protect unrelated settings, event lists and rollback ownership. Real filesystem and vendor tests are still needed.

## 6. AgentBell context
Fixtures contain no real paths or credentials. The fake executable path exists only to test safe command generation. The instance is a public installation identifier, not a credential. No hook runs in this test file.

## 7. Code walkthrough
The Codex test preserves an existing Stop handler and other fields, adds the supported event groups, checks fixed three-second timeouts and verifies that a repeated installation is byte-identical. It also verifies that rollback from the initial plan restores the original formatting, while rollback of the no-op plan preserves the already-installed state.

The Antigravity test exercises both CLI and desktop target names, retains an unrelated disabled definition, checks supported commands and excludes PostInvocation. The stale-state test distinguishes absence from an existing empty object, rejects later edits and rejects even a formatting-only rollback mismatch.

The conflict test changes a managed Codex timeout or Antigravity enabled flag, then expects Conflict. A duplicated Codex registration also fails rather than adding a third copy. The parser test covers malformed documents, duplicate members at two depths, unexpected structures, excessive nesting and oversized input. The command test covers relative paths, UNC paths, whitespace, expansion syntax, shell operators, traversal, device names and the wrong executable; ordinary Windows backslashes normalize successfully.

## 8. Alternatives and trade-offs
Testing only an initially empty configuration misses the highest-risk preservation cases. Exact snapshot rollback is stricter than a merge and can inconvenience users after harmless edits, but it avoids discarding those edits.

## 9. Production engineering
Passing these tests is evidence for a pure transformation. It is not evidence of atomic writes, protected backups, installed vendor compatibility or hook execution. Do not use these fixtures to bypass those later gates.

## 10. Testing and debugging
Run cargo test -p agentbell-adapters --test install_plan --locked, then workspace tests and clippy after changing the shared adapter module. When a test fails, distinguish invalid input, incompatible schema, conflicting ownership and stale bytes before changing the expectation.

## 11. Independent exercises
Predict a rollback after the user deletes the file. Add a test for partially installed event groups, implement the transformation for a toy vendor, and debug a planner that restores a backup over newer user edits. Transfer the snapshot rule to an editor settings migration. Keep solutions in a separate document.

## 12. References
The source guide links the official vendor schemas checked during implementation. Suggested unchecked reading: [Rust test organization](https://doc.rust-lang.org/book/ch11-03-test-organization.html), integration tests; [Serde JSON](https://docs.rs/serde_json/latest/serde_json/), value representation and parsing limits.

## 13. Self-assessment
Explain which assertion detects lost unrelated hooks, why duplicate JSON members are rejected, and why a no-op installation must not uninstall somebody else's existing configuration.

The raw-token regression uses a decimal beyond f64 precision, an integer beyond u64, negative zero, escaped text and an existing hook group containing a high-precision field. For all three targets it requires the original unrelated object and group text to appear unchanged, then checks exact rollback and idempotence. Comparing parsed floats on both sides would miss the original rounding bug; literal-token assertions detect it.

The executable-path test also accepts a Windows short-name component RUNNER~1, as returned by the actual vendor CI fixture. The path remains drive-absolute; shell expansion inputs and quoted/space-containing paths remain separate rejected cases.
