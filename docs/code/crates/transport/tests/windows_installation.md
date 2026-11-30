# Exercising reversible installation on Windows files

## 1. Introduction
Configuration changes need tests that observe real files and ACLs, not just JSON values. These fixtures exercise explicit preparation, commit, recovery and rollback inside disposable directories.

## 2. History and evolution
Fault injection and recovery testing extend normal functional tests by interrupting a multi-step operation. Native sharing and permission behavior require tests on the target operating system. No historical priority claim is made here.

## 3. Prerequisites
Read the transaction and pure-plan guides. Understand temporary fixtures, exact bytes, file sharing, ACL protection and process restart versus power loss.

## 4. Mental model
Create a private scenario, prepare a transaction, inspect artifacts, mutate or lock something, then check whether commit/rollback correctly succeeds or refuses. The final file bytes and ACL are the evidence.

## 5. Broader perspectives
In-memory plans can prove JSON preservation but cannot prove ReplaceFileW behavior. A VM power-off test is stronger crash evidence than dropping and reopening a Rust object. The suite keeps those claims separate.

## 6. AgentBell context
The synthetic configuration uses a fictional executable token; no hooks are executed and no real profile configuration is read. Fixture directory names include spaces to exercise native path handling independently of the planner's conservative command-token restriction.

## 7. Code walkthrough
Fixture creates a randomly named temporary directory, derives hooks.json and receipt-artifact paths, and removes it on drop. plan creates a fixed passive Codex configuration. acl executes a fixed PowerShell script with the path passed as data in an environment variable. For the inherited allow-only fixture it compares unique SID/right pairs and the protection flag; it refuses deny rules instead of incorrectly normalizing their order. It also checks a protected, single-current-user FullControl rule. The script never reads configuration contents.

The existing-file test verifies preparation leaves the original untouched, snapshots are private, repeated commit is idempotent, the target ACL is preserved, and reopening then rolling back restores exact whitespace and line endings. The new-file test verifies rollback restores absence while retaining the installed bytes in a recovery artifact, including another apply/rollback cycle.

The later-edit test rejects stale commit and stale undo. The competing-install test rejects a stale preview and prevents a second different plan from overwriting the first. The tampering test changes each snapshot, receipt or staging file and requires the configuration to remain unchanged; it also checks corruption before rollback. The receipt/path test rejects copied receipts at another target, traversal IDs, relative paths and other filenames.

The lock test holds an exclusive target handle and then the writer lock, confirming failures preserve contents and a subsequent normal operation succeeds. The staged-recovery test leaves a complete staging file, reopens the receipt and finishes successfully. The junction test creates a real directory junction through a fixed PowerShell script, refuses installation through it and confirms the destination stayed untouched.

## 8. Alternatives and trade-offs
Mocking sharing failures cannot establish Windows behavior. Sleeping before retry can hide a stale-state bug. These tests release the actual held handle, then retry the explicit operation. They do not weaken conflict checks or write over user edits.

## 9. Production engineering
All paths are generated temporary fixtures, and subprocess scripts are fixed strings. Paths cross into PowerShell only as environment data. ACL comparison contains account identifiers but no credentials or file contents. Fixture cleanup is best-effort after a failed test; no production data cleanup is performed.

## 10. Testing and debugging
Run cargo test -p agentbell-transport --test windows_installation --locked on Windows. Distinguish an ACL check failure, a sharing error, InvalidData from corrupt evidence, and a configuration conflict. Do not bypass reparse or ACL checks to make tests pass. Linux excludes this test file.

## 11. Independent exercises
Add an oversized-receipt fixture, predict a rollback after manual deletion, implement a toy exclusive-lock test, and diagnose a version that ignores the receipt's target digest. Transfer the fixture design to an editor settings updater. Keep solutions separate.

## 12. References
The implementation guide links the Windows API pages reviewed for this change. Suggested unchecked reading: [Rust OpenOptionsExt](https://doc.rust-lang.org/std/os/windows/fs/trait.OpenOptionsExt.html), native sharing flags; Microsoft PowerShell Get-Acl and New-Item references for independent ACL/junction inspection.

## 13. Self-assessment
Explain which tests establish native file behavior and which acceptance gaps remain: non-cooperating editor races, power loss, full desktop consent flow and actual vendor hook loading.

ACL assertions use explicit SecurityIdentifier.Equals and typed access/right enums. Fixed exit stages distinguish protection, rule count, identity, allow/deny and rights mismatches. Bounded stderr from this fixed metadata-only script is included for test diagnosis; configuration contents are never read by the script.

The Windows PowerShell subprocess clears inherited PSModulePath. CI starts under PowerShell 7; carrying that module search path into Windows PowerShell 5 can select incompatible Security modules and prevent Get-Acl from loading. This isolates the fixture interpreter while preserving every ACL assertion.

Windows ReplaceFileW can materialize inherited allow entries as explicit entries and retain duplicate inherited rules. The inherited fixture compares effective grants rather than raw SDDL text, with a guard rejecting deny-rule fixtures. A separate protected-existing-file fixture requires exactly one current-user FullControl entry before replacement, after commit, and after rollback; it detects broadened access and lost protection. Exact original file bytes remain independently asserted.

The staged-recovery fixture deliberately creates its leftover stage with ordinary inherited permissions, then requires the committed new configuration to have the protected single-user DACL. This catches accepting matching bytes while accidentally carrying broader staging permissions into a new configuration.
