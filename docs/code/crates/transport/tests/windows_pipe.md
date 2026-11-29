# Windows named-pipe integration test

## Introduction
A named pipe is an OS-managed communication endpoint. Unlike an in-memory duplex stream, it exercises the Windows kernel and Tokio's Windows I/O integration.

## History
Named pipes have long existed in Windows NT and Unix-like systems, but their security and connection semantics differ. Suggested references below.

## Prerequisites
Rust integration tests, async I/O, Windows named pipes, HMAC challenge-response.

## Mental model
Create server instance, open client handle, await connection, exchange authenticated challenges, compare directional keys.

## Broader perspectives
Unix domain sockets offer similar local IPC but different peer credential and permission APIs. Windows named pipes support remote access unless restricted.

## AgentBell context
This test bridges the existing handshake to real Windows handles. It is not a production listener.

## Walkthrough
The test generates a random endpoint suffix and root, requests first-instance creation and rejects remote clients. The client requests anonymous impersonation level. Both peers run concurrently under a five-second outer deadline. Matching keys demonstrate successful handshake over this transport.

## Alternatives
A Windows-specific test harness is preferable to exposing an unfinished listener. Future tests should exercise explicit security descriptors and unauthorized accounts.

## Production engineering
Default ACLs are deliberately confined to this test. No event payloads or production credentials are used. First-instance creation is not identity authentication. Random names are not access control. A production endpoint needs explicit ACL, authenticated OS identity and protected provisioning.

## Testing and debugging
Run cargo test -p agentbell-transport --test windows_pipe on Windows. Check endpoint creation, connection errors and deadline failures. Non-Windows builds skip this test.

## Independent exercises
Add wrong-root and truncated-handshake tests; explain why a remote-client rejection flag does not exclude other local users.

## References
https://docs.rs/tokio/latest/tokio/net/windows/named_pipe/ ; https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipes . Suggested, not independently verified.

## Self-assessment
Explain what this test proves and what it does not prove about production authorization.
