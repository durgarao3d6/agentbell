# Preview a configuration change before applying it

## 1. Introduction
A configuration editor must preserve a user's existing choices and provide a trustworthy undo. An installation plan separates deciding what to change from writing files. The same technique helps package managers, editor extensions and database migration tools.

## 2. History and evolution
Optimistic concurrency compares the state originally read with the state about to be changed. It avoids silently treating a stale preview as current. Transactions and version-control patches apply related ideas at different boundaries. This guide does not claim a specific historical inventor.

## 3. Prerequisites
Learn JSON values, absent versus empty files, byte equality, immutable plans and Result errors. Implement a toy edit that changes one object member only if its input still matches a saved snapshot.

## 4. Mental model
Original bytes → validate → vendor-specific additions → preview bytes. Apply requires the original snapshot. Rollback requires the exact preview snapshot. A mismatch is a conflict, never permission to overwrite. The plan is data, not a filesystem transaction.

## 5. Broader perspectives
Text patches preserve formatting but struggle with arbitrary JSON layout. Parsing preserves unrelated JSON values while allowing formatting to change. Restoring a whole backup is conservative: any later edit blocks rollback, even if it touches another hook. A future three-way merge needs explicit conflict rules.

## 6. AgentBell context
Codex uses event matcher groups under a hooks object. Antigravity uses named top-level definitions. Target restricts plans to Codex CLI and Antigravity CLI/desktop. The planner never reads a home directory, changes credentials, writes configuration or changes vendor hook trust. Its output is a backend preview, not an installed or live-verified integration.

## 7. Code walkthrough
MAX_CONFIG_BYTES caps both input and rendered output at one MiB. Target::name chooses a fixed bridge argument; hooks returns the allowed passive observations. PlanError contains fixed categories and no user content. InstallPlan deliberately omits Debug and Serialize because its snapshots can contain unrelated private configuration.

new validates the instance and executable token, parses an existing document or starts an empty object, then adds only the selected vendor's entries. Codex retains existing groups, detects an exact managed group for idempotence, rejects duplicate groups and conflicting changes using the same command, and appends missing groups. Antigravity reserves a name containing the target and instance; differing content at that key is a conflict. Changed documents are pretty-printed and size-checked; unchanged ones retain byte-for-byte formatting.

original returns bytes for a future backup, preserving None for an absent file. preview returns the proposed contents. changes compares the two snapshots. apply_to rejects stale originals. rollback rejects any contents other than the applied snapshot and returns the original bytes or absence. A second no-op installation does not gain ownership of the first installation's entries.

has_command recognizes matching command and commandWindows handlers. executable_path accepts a deliberately limited drive-absolute path ending in agentbell-hook.exe, normalizes slashes, and rejects whitespace, shell expansion/metacharacters, relative components and Windows device names. Paths needing quoting remain unsupported until a reviewed launcher exists.

parse enforces the input cap. Unique and its visitor recursively decode JSON scalars, arrays and objects while rejecting duplicate members at every depth. Serde's nesting limit remains enabled. This Value representation is used for validation and shape inspection, not to re-emit untouched user values. preserve_existing_values reads the already-validated document into raw JSON subtrees. For Codex it appends generated groups while retaining the exact existing group tokens and other hook properties; for Antigravity it adds only the new named definition. Existing scalar precision and escaping survive. Changed object containers may be reformatted, so this is not a byte-for-byte text editor.

## 8. Alternatives and trade-offs
Blindly replacing hooks loses unrelated automation. Appending on every install creates duplicate delivery. A marker injected into undocumented vendor schema could be ignored or rejected. Exact structural matching avoids that assumption for Codex; Antigravity has a documented named-definition boundary.

## 9. Production engineering
The later filesystem layer must serialize writes, persist a protected exact backup, compare immediately before atomic replacement, and handle recovery. An in-memory comparison alone cannot prevent a concurrent writer race. Preview contents belong only in a trusted local UI, never logs or telemetry. A configured Antigravity source is not proof of which client loaded a shared file; installed-version/source acceptance remains required. No vendor trust bypass or automatic approval is generated.

## 10. Testing and debugging
Run cargo test -p agentbell-adapters --test install_plan --locked. Tests cover both schemas, idempotence, preservation, exact rollback, stale edits, duplicate registrations, ambiguous JSON, bounds and command injection inputs. The Windows hook_bridge suite additionally executes generated commands through cmd and PowerShell against synthetic credentials and a disposable listener.

## 11. Independent exercises
Predict rollback after a formatting-only user edit. Rebuild an immutable plan without consulting the code. Add a fictional vendor with a named hook list. Debug an implementation that accepts duplicate JSON keys. Design a safe three-way rollback and document which conflicts require manual resolution. Keep solutions separate.

## 12. References and further reading
Verified on 2026-11-30: [Codex hooks](https://learn.chatgpt.com/docs/hooks), configuration groups, handler timeouts and hook trust; [Antigravity hooks](https://antigravity.google/docs/hooks), named definitions, event lists and command fields. These sources establish schemas, not live product acceptance. Suggested unchecked reading: [Serde visitors](https://serde.rs/deserialize-struct.html), intermediate custom decoding; [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259), JSON interoperability and member uniqueness.

## 13. Self-assessment
Explain why an absent file differs from an empty object, why idempotence needs ownership rules, and what a pure plan cannot guarantee about disk writes. Implement conflict detection independently and justify every unsupported path case.

The preservation pass is bounded by the same one-megabyte input/output limits. The recursive duplicate-key and nesting checks run first; raw subtree decoding does not bypass them. Numeric values outside the validation parser's supported range fail closed instead of being silently rewritten. Existing groups are emitted from RawValue, while only newly generated groups use ordinary Value serialization.

Windows can return an existing short-name path such as Users/RUNNER~1 from GetTempPath. The token whitelist permits a literal tilde inside a drive-absolute path. It is not a home-directory expansion at that position; percent, dollar, backtick, whitespace and shell control characters remain rejected. This supports OS-provided short paths without claiming support for general quoted paths.
