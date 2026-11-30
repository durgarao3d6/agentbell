# Windows release acceptance

Status: blocked on the desktop P0 acceptance gate. The normal Tauri bundle is disabled. No signing credential, signed installer or updater feed was verified for this checkpoint.

## Build and provenance

- Use a single reviewed main commit with all five workflows green. Record the Windows image, WebView2, Rust, Node and exact locked dependency builds. Capture the release source SHA and target architecture.
- Review application version, publisher, icon and per-user installer capabilities before enabling the bundle in a release candidate. Preserve the application identifier and data path across upgrades.
- Produce a release-specific SBOM for the actual desktop bundle. Use locked npm and Cargo dependency inventories as inputs. Account separately for bundled native code, WebView2 deployment mode and installer tooling. Record advisory and license review results.
- Sign the installer and app with a verified release identity on a restricted release system. Verify Authenticode and the expected publisher on a clean Windows VM. If distributing updates, require a separate reviewed updater signing key and signed update metadata. Keep keys outside the repository.
- Hash the final signed artifacts with SHA-256. Tie the hashes, support matrix, known limitations, data handling and rollback instructions to the release tag. Publish only after acceptance.

## Clean VM acceptance

1. Install as a standard Windows user. Verify the signature, install location, startup, tray exit, keyboard accessibility and offline operation. Record WebView2 availability and installation prompts.
2. Seed a prior version with disposable history and user configuration. Upgrade while preserving data and checking schema migration. Verify hooks remain opt-in and user-added hooks survive.
3. Back up data before testing rollback. Older software may refuse a newer database schema. Restore the matching old application and backup together. Block automatic downgrade when migrations are incompatible.
4. Uninstall with the desktop stopped. Preserve user data by default. Offer separate consent for removal of AgentBell-owned hook entries and use conflict-aware rollback. Keep user-modified configuration and document any manual recovery steps.
5. Test failure and recovery with no network, unavailable signing/update service and interrupted upgrade. Collect version numbers and redacted errors. Exclude credentials, raw hook input and SQLite data from support diagnostics.

Record pass/fail and evidence per case in the release notes. Manual acceptance and automated compilation are separate gates.

## Inventory smoke check

The desktop frontend command `npm sbom --package-lock-only --omit=dev --sbom-format=cyclonedx` emitted a CycloneDX document with four components. The repository command `cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-msvc --manifest-path apps/desktop/src-tauri/Cargo.toml` resolved 256 graph nodes. These are inputs to a release SBOM. The resolved Cargo graph includes build dependencies and is broader than shipped runtime files.
