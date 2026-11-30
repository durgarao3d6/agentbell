# Recoverable hook configuration transactions

## 1. Introduction
A preview is useful only if applying it preserves existing data and undo remains possible after an application restart. This module prepares protected snapshots, checks the current file, and uses Windows replacement operations. Similar concerns arise when an editor migrates settings or a package manager updates a configuration file.

## 2. History and evolution
Atomic rename is a common building block for file updates. Journaling adds recovery evidence before mutation. These techniques are smaller than a general database transaction and have different crash guarantees; Windows file replacement is not an atomic content compare-and-swap.

## 3. Prerequisites
Read the pure install-plan guide, then learn file handles, sharing modes, ACLs, flushes, hashes and optimistic concurrency. First implement a toy editor that refuses to apply a stale preview and saves exact original bytes.

## 4. Mental model
Prepare private before/after snapshots and a receipt → explicitly commit → reopen by receipt ID → inspect or roll back. The file can be Original, Applied or Conflict. Original deliberately does not distinguish never applied from already restored: bytes alone cannot prove that history.

## 5. Broader perspectives
A database can atomically compare and update a row. Ordinary file APIs do not supply that transaction against every independent editor. A persistent, exclusively opened sibling lock coordinates AgentBell writers. External editors must be closed during commit/rollback; there remains a comparison-to-rename race with non-cooperating writers and malicious same-user directory changes.

## 6. AgentBell context
The backend accepts an explicit local hooks.json path and an already constructed InstallPlan. It does not discover user configurations, install a bridge executable, provision credentials, execute hooks or enable desktop monitoring. Preparation is distinct from commit, preserving an eventual explicit opt-in UI boundary. All tests use disposable files.

## 7. Code walkthrough
Transaction stores a canonical configuration path and random public receipt ID. Receipt stores the optional original digest, proposed digest and a digest binding it to the path. Neither snapshot contents nor transaction objects derive debug serialization. State exposes only three fixed labels.

prepare validates the local path, exclusively opens the persistent writer lock, checks the current bytes against the reviewed plan, rejects a no-op, then writes private before/after files and a fixed-size receipt. It flushes each artifact before returning. Failed preparation cleans up artifacts it successfully created and never changes hooks.json. open validates the identifier and receipt for that target. id returns the recovery identifier; state validates the receipt and snapshot digests before classifying the current file.

commit refuses Conflict, returns immediately if already Applied, stages the verified proposed bytes and compares again after staging. Existing targets use ReplaceFileW without ACL-error suppression. Initially absent targets use MoveFileExW without overwrite or cross-volume fallback. A final state check reports unexpected results. rollback similarly requires Applied, restores exact original bytes or moves a newly created configuration to a retained removed artifact. Repeating rollback after restoration is harmless. Backups remain available for inspection and recovery.

artifact derives sibling names from the bounded ID and fixed suffixes. receipt rejects changed, missing or wrong-target evidence; verified_blob checks a bounded snapshot against its SHA-256 digest. stage can reuse a complete matching file left by interruption, but never overwrites an unexpected staging file. Receipt::encode/decode implement a versioned 103-byte format with strict length, magic and absent-original checks. Receipt::state compares digests while retaining the difference between absence and an empty file.

checked_path accepts only absolute local drive paths named hooks.json, requires existing ordinary directories and rejects parent traversal and reparse points. lock opens a zero-content sibling exclusively; Windows releases the handle on process exit, so its persistent pathname is not a stale ownership claim. regular checks the opened handle's metadata. snapshot opens with no reparse following and no concurrent write/delete sharing, then reads only limit+1 bytes. create_blob creates a user-only artifact, writes and flushes it, and cleans up failed writes. digest, target_digest, invalid and conflict centralize hashing, path binding and privacy-safe error categories.

## 8. Alternatives and trade-offs
Writing in place can expose truncated JSON. Automatically restoring a backup over any current file destroys later edits. Blindly removing a newly created configuration loses recovery evidence. This design retains snapshots and rejects conflicts; a more sophisticated three-way merge would need a separate reviewed policy.

## 9. Production engineering
Creation gives artifacts a protected current-user DACL. Replacement preserves the existing target's ACL rather than suppressing merge errors. The writer lock serializes cooperating AgentBell processes, not arbitrary editors. Parent checks do not defeat malicious same-user path races. Hashes detect accidental changes, not an attacker who can rewrite both receipt and files. Native replacement errors can have partial OS outcomes: preserve artifacts, report failure, inspect state and never enable hooks on an assumed success. Flushes and same-volume replacement are not a claim of tested power-loss recovery or a cross-file filesystem transaction. Run these synchronous methods on a blocking worker when wiring the desktop.

## 10. Testing and debugging
Run cargo test -p agentbell-transport --test windows_installation --locked on Windows. Fixtures verify exact restoration after reopen, private ACLs, preserved target ACLs, absent-file rollback, stale edits, competing plans, corrupted artifacts, wrong-target receipts, sharing violations, staged recovery and junction rejection. Inspect only fixed states/errors in diagnostics; snapshots may contain unrelated private settings.

## 11. Independent exercises
Predict recovery after preparation but before commit. Reimplement the receipt parser with strict bounds. Inject a sharing violation, design a three-way rollback and explain its conflicts, then transfer the transaction pattern to editor settings. Keep solutions separate. Explain how power failure differs from ordinary process restart.

## 12. References
Checked 2026-11-30: [CreateFileW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew) for sharing and creation; [ReplaceFileW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew) for ACL preservation and failure outcomes; [MoveFileExW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-movefileexw) for move flags. The pure plan guide links the separately reviewed vendor schemas.

## 13. Self-assessment
Explain what is durable before commit, why hashes are not authentication, and exactly which writers the lock coordinates. Implement restart recovery independently and justify when an installer must report Conflict rather than attempt an automatic repair.

Recovery verifies a leftover stage against the immutable expected bytes, then deletes and recreates that disposable stage using the protected current-user DACL. Matching contents alone cannot establish private permissions. A mismatch remains a conflict and is not removed. Interruption during recreation leaves the immutable snapshots and receipt available for another attempt; configuration replacement still occurs only after staging and the second state check.
