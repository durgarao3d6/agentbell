# Windows credential lifecycle

## 1. Introduction
A local credential store protects persistent secrets managed by an operating system. Desktop sync clients use an equivalent facility for authentication tokens.

## 2. History and evolution
Operating systems introduced managed credential stores to let applications avoid implementing their own encrypted files and key custody.

## 3. Prerequisites
Learn user-scoped credential storage, DPAPI, random keys, stable identifiers and authentication.

## 4. Mental model
Configured installation → validated target name → vault ciphertext → zeroizing root → fresh connection keys.

## 5. Broader perspectives
Other platforms offer user keyrings. A private file requires independent ACL, atomic replacement and symlink review.

## 6. AgentBell context
A separate vault target exists for each supported integration and pipe instance. The listener selects its agent and source from that integration.

## 7. Walkthrough
parse maps exact configured integration names. target validates the pipe instance and encodes a canonical, NUL-terminated vault name. identity returns the fixed agent and source and is crate-visible so the lifecycle controller uses the same binding. rotate generates a random root, wraps it and replaces the vault entry in one call. load unwraps the selected entry and revoke deletes it. serve loads on a blocking worker before binding the pipe and passes the selected identity into the listener.

## 8. Alternatives and trade-offs
Loading once lets an active listener use one root consistently. Rotation and revocation therefore require stopping and draining that listener first.

## 9. Production engineering
The vault uses the current user's credentials on this machine. Same-user software can access that account's secrets. Keep provisioning opt-in. The windows_lifecycle controller now serializes restart, rotation, revocation and shutdown while retaining the exclusive endpoint. An eventual desktop owner must use this controller and await shutdown before exiting. Do not mutate the low-level credential directly while a controller is active. No plaintext root is written to a file or passed in command arguments.

## 10. Testing and debugging
Run the Windows hook_bridge tests. Verify two integration targets remain independent and a revoked credential cannot start a listener.

## 11. Independent exercises
Draw the transition order for safe rotation. Design a test where the client holds a stale root after restart and identify the expected handshake error.

## 12. References
Suggested reading, link unchecked. [Microsoft CredWriteW](https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew) describes replacement and persistence behavior.

## 13. Self-assessment
Explain why the target name, process user's identity and proof of possession answer different questions.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
