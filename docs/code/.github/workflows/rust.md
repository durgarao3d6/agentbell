# Rust workspace CI

## 1. Introduction
Continuous integration builds or checks a revision on a clean runner. A compiler library can use it to verify every change before release.

## 2. History and evolution
Integration evolved from periodic team builds toward checks tied to each commit. Hosted runners move machine setup into versioned workflow definitions.

## 3. Prerequisites
Read YAML mappings and lists, then run the underlying package commands locally. Learn the difference between a manifest and a resolved dependency graph.

## 4. Mental model
Commit → checkout → tool setup → locked dependency resolution → validation. Each step depends on the preceding steps succeeding.

## 5. Broader perspectives
A self-hosted runner can provide specialized hardware. A managed runner gives the workflow a disposable machine with a standard image.

## 6. AgentBell context
This workflow verifies one part of the release baseline on Windows. The root lockfile covers the library workspace. The desktop shell uses a separate workflow.

## 7. Configuration walkthrough
Main pushes and pull requests start the job. The workflow grants repository read access. Its single job uses checkout and then follows this sequence: update stable Rust, test the root workspace, then lint all workspace targets with warnings denied. The lockfile gates reject dependency drift. GitHub records each step against the tested revision.

## 8. Alternatives and trade-offs
Paths filters reduce execution cost but can leave a commit without all baseline checks. Scheduled builds can spot environmental drift between commits.

## 9. Production engineering
A lockfile freezes the dependency graph. Runner images and toolchains still evolve. Review dependency updates and verify the workflow SHA before relying on its result.

## 10. Testing and debugging
Open the run for the exact commit and find the first failed step. Re-run its command from the step's working directory with the same OS and toolchain when possible.

## 11. Independent exercises
Change a dependency manifest without updating the lockfile and observe the locked command fail. Design an equivalent pipeline for a small library, then list what evidence it gives you and what requires a runtime test.

## 12. References
Suggested reading, links unchecked: [GitHub Actions workflow syntax](https://docs.github.com/actions/writing-workflows/workflow-syntax-for-github-actions) for beginners defining job triggers and permissions. See the [npm ci reference](https://docs.npmjs.com/cli/v11/commands/npm-ci) and the [Cargo command reference](https://doc.rust-lang.org/cargo/commands/) for dependency-install flags.

## 13. Self-assessment
Explain which revision and dependency graph a passing run validates. Name a runtime claim that requires separate evidence.

After the dedicated formatting baseline commit, CI installs rustfmt and checks the entire workspace before tests. Formatting drift fails without changing runner files; warnings remain errors in clippy. This is a style gate, not evidence of correct runtime behavior.

The cross-account isolation step explicitly selects the ignored parent fixture in `windows_peer_accounts`. It runs only on the disposable elevated Windows runner, creates a temporary ordinary account, checks actual pipe/vault/DPAPI denial and removes the account in a finally block. Ordinary workspace tests skip both privileged helpers. A fixture launch or cleanup failure fails CI rather than masquerading as a successful access-denial result. See the matching test guide for the script, boundaries and limitations.

The remote-isolation step explicitly selects the ignored SMB loopback fixture. It requires a successful remote-enabled control connection and same-user local production connection before asserting remote access denied. A disabled SMB service is a fixture failure, not a pass. Production gains no network fallback.

The final compatibility step downloads the official Codex 0.172.0 Windows archive into the disposable runner's temporary directory. It checks the exact SHA-256 published for that release before extraction and passes the executable path only to the ignored codex_config fixture. That test requires the exact reported version, verifies discovery of all generated hooks as untrusted, and verifies removal after rollback. It never starts a model/thread or bypasses hook trust. Download, checksum, version or fixture failures fail the workflow. The job has a twenty-minute outer timeout. This establishes configuration compatibility for one pinned CLI version, not live event or desktop/IDE acceptance.

The pinned vendor step now runs both ignored codex_config tests serially. The second checks real CLI lifecycle delivery with a fixed loopback response, explicit trust of only checked disposable-fixture definitions, no events before trust, and no events after rollback. It does not bypass hook trust or make tool approval decisions. No real model account or external inference is used. This extends runtime evidence only when the native job passes.

The vendor step explicitly builds the test-only hook_probe example and provides its path for failure diagnosis. It is never installed outside the disposable fixture and never used to satisfy an acceptance assertion. Its static phase report excludes payloads and secrets; production bridge behavior is unchanged.
