# Proving an operating-system account boundary

## Purpose and prerequisites
A permission flag in source code does not prove that another account is rejected. This fixture starts a real process under a temporary Windows account and observes the production pipe, credential vault and DPAPI boundary. The same technique applies to local database services and credential helpers. Read the Windows boundary and credential guides first; learn SIDs, access tokens, protected storage and process exit statuses before running this privileged fixture.

## Context and mental model
Windows access checks use the process or impersonation token, not a caller-supplied username. A useful negative test therefore changes the actual execution identity. The parent proves that its own account can open the pipe, then the child proves its account changed before requiring access denied. Comparing a fake username in an in-memory object would not test this boundary.

The historical shift from configuration inspection to integration testing motivates this design; this is an engineering perspective, not a claim about who invented the technique. Unix could use separate UIDs and a Unix socket. Windows requires account/token and named-pipe semantics. Containers are not a substitute unless they demonstrably exercise the intended Windows account boundary.

## Implementation walkthrough
`Fixture` owns a random public installation ID and temporary directory. Drop revokes the synthetic credential and removes its encrypted blob. The parent provisions a synthetic root, writes only its DPAPI-protected representation, binds the production pipe, and completes a same-user connection. The pipe then remains available while a blocking worker runs the fixed PowerShell fixture. A concurrent accept is treated as an unexpected authorization failure; the parent also bounds the overall wait.

`ACCOUNT_PROBE` creates a random temporary local account with a generated password held only inside the script. It adds the account to the ordinary Users group by its stable SID, copies the test executable and encrypted blob into a temporary directory, and grants the account read/execute access to those files. Paths and the installation ID enter through environment variables as data. The password never enters arguments, environment variables or diagnostic output. Clearing inherited `PSModulePath` avoids selecting PowerShell 7 modules inside Windows PowerShell 5.

The script launches the renamed helper through System.Diagnostics.Process with explicit username, domain and SecureString password, no shell or profile load, and waits up to fifteen seconds. The Process object owns the native handle from launch so its exit code remains available even when a short-lived helper has already exited. Failures print a fixed stage/type and bounded assertion output, not credential data. Finally it terminates a lingering helper, removes the account and deletes the helper directory. Cleanup failure fails the test. A disposable CI VM remains the outer cleanup boundary if the runner itself crashes.

`other_account_pipe_probe` derives public fixture identifiers from the executable name. It runs the OS identity utility and verifies the expected account, then requires the production pipe to return `ERROR_ACCESS_DENIED`. It separately requires failure to read the parent's vault entry and to decrypt the intentionally shared DPAPI blob. These are distinct checks: possession of an encrypted file is not permission to unwrap it.

## Alternatives and limits
A mocked token is faster but cannot establish OS enforcement. Persistent test accounts risk leaving privileged fixtures on developer machines. Both tests are ignored by ordinary `cargo test`; the CI workflow explicitly selects only the parent on its elevated disposable Windows VM. Manually selecting it on a personal machine is inappropriate. The child helper is selected only by the parent script.

This verifies different-account isolation, not remote SMB rejection, same-user malware isolation, independent cryptographic review or live vendor integration. Passwords still exist transiently inside the local account creation API; the test makes no memory-forensics claim. Test output is bounded before inclusion in parent diagnostics. Production code does not create users.

## Testing and debugging
The workflow command is `cargo test -p agentbell-transport --test windows_peer_accounts --locked -- --ignored --exact different_account_cannot_open_pipe_or_unwrap_root`. A missing account module, insufficient elevation or inability to launch the helper is a fixture failure, never a successful rejection test. Inspect the stage and ensure the helper reached its identity assertion before interpreting denial results. Linux excludes the file entirely; cross-target type checking cannot execute it.

## Exercises and self-assessment
Predict why a same-user subprocess would be an inadequate negative fixture. Design a minimal two-UID socket test independently. Introduce a deliberately broad pipe ACL in a disposable exercise and explain which assertion should fail. Diagnose a helper that never launches without counting that as access denial. Transfer the pattern to an encrypted settings store and identify which privileges remain outside the test. Explain why synthetic credentials and automatic cleanup do not justify running privileged fixtures on production hosts.

## References
Checked 2026-11-30: [New-LocalUser](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.localaccounts/new-localuser?view=powershell-5.1), account creation and password input; [Start-Process](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.management/start-process?view=powershell-5.1), explicit credentials, environment inheritance and process lifetime. The Windows boundary guide supplies the pipe/token API references. Suggested unchecked further reading: Microsoft's Windows access-control overview, for SIDs, tokens and discretionary access checks.

The first native run showed the child's identity, pipe-denial, vault and DPAPI assertions passing, but Windows PowerShell Start-Process returned an unavailable exit status to the wrapper. The fixture now owns a .NET Process from creation and requires its actual exit code. It never substitutes matching log text for a successful process status. Redirected output is the fixed test harness output, read after termination; parent diagnostics remain bounded.
