# Desktop shell CI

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
This workflow verifies one part of the release baseline on Windows. The shell consumes the frontend dist directory and uses its own Cargo lockfile.

## 7. Configuration walkthrough
Main pushes and pull requests start the job. The workflow grants repository read access. Its single job uses checkout and then follows this sequence: install frontend dependencies, build frontend assets, then check and test the separate Tauri workspace. The lockfile gates reject dependency drift. GitHub records each step against the tested revision.

## 8. Alternatives and trade-offs
Paths filters reduce execution cost but can leave a commit without all baseline checks. Scheduled builds can spot environmental drift between commits.

## 9. Production engineering
A lockfile freezes the dependency graph. Runner images and toolchains still evolve. Review dependency updates and verify the workflow SHA before relying on its result.

## 10. Testing and debugging
Open the run for the exact commit and find the first failed step. Re-run its command from the step's working directory with the same OS and toolchain when possible.

## 11. Independent exercises
Remove dist before checking Tauri and explain the build-order dependency. Design an equivalent pipeline for a small library, then list what evidence it gives you and what requires a runtime test.

## 12. References
Suggested reading, links unchecked: [GitHub Actions workflow syntax](https://docs.github.com/actions/writing-workflows/workflow-syntax-for-github-actions) for beginners defining job triggers and permissions. See the [npm ci reference](https://docs.npmjs.com/cli/v11/commands/npm-ci) and the [Cargo command reference](https://doc.rust-lang.org/cargo/commands/) for dependency-install flags.

## 13. Self-assessment
Explain which revision and dependency graph a passing run validates. Name a runtime claim that requires separate evidence.

The separate shell now updates stable Rust, installs rustfmt and checks its manifest before compile/test. The source baseline was formatted in a preceding dedicated commit. Root-workspace formatting does not include this excluded Tauri workspace, so it needs its own check. Formatting success is not native UI acceptance.
