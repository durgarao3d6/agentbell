# Asynchronous connection processing

## Introduction
A slow peer must not monopolize the event loop. This module handles one authenticated request over an already authorized byte stream with separate read and write deadlines.

## Background and prerequisites
Study futures, async/await, ownership, length-prefixed framing, Tokio and SQLite transactions. Event-driven I/O has roots in multiplexed operating-system I/O; compare Windows IOCP, Linux epoll and JavaScript promises. Unlike JavaScript promises, Rust futures are polled by an executor.

## Mental model and walkthrough
read_request wraps the entire prefix and body read in one timeout, checking the size before allocation. write_response similarly bounds the entire write. serve owns the stream, connection and store; it moves synchronous SQLite work to spawn_blocking and returns the store only after successful receipt transmission. The shared respond function avoids duplicating authentication and receipt mapping.

## Alternatives and production implications
A dedicated bounded database actor could retain the store across connections and avoid repeated opening. A mutex around SQLite is simpler but must never block the async reactor. The current API requires callers to limit concurrent tasks and authorize peers before invocation. Read and write deadlines do not bound database execution; cancellation of spawn_blocking cannot guarantee rollback. A lost receipt may follow a committed transaction. Retry with the same delivery ID. This is not a named-pipe listener and does not implement ACLs or key provisioning.

## Testing and debugging
cargo test -p agentbell-transport. In-memory duplex streams test real framing, authenticated receipts and persistence without OS privileges. Other tests reject oversized prefixes, truncated bodies and stalled peers. Avoid logging raw frames or keys. Windows ACL tests remain future work.

## Rewrite exercises
Implement a bounded async frame reader from scratch. Explain why a timeout per byte would permit a slow peer to extend the total deadline. Design a bounded database actor and compare its failure semantics.

## Suggested references
https://tokio.rs/tokio/tutorial ; https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html ; https://www.sqlite.org/lang_transaction.html . Links not independently verified.

## Self-assessment
What happens if a database commit succeeds but the response times out? Which trust guarantees must the caller establish?

## Durable retry regression
The new test uses a disposable on-disk SQLite journal and an in-memory duplex stream. It sends an authenticated request, disconnects before the receipt, reopens the journal and retries with fresh directional keys and the same delivery ID. The expected authenticated receipt is Duplicate and the session sequence remains one. This exercises the ambiguous-commit failure mode without exposing a Windows listener. A temporary directory is created exclusively and removed after success; a failed test can leave a diagnostic directory. Fixed test keys are never production credentials. Compare idempotency keys in payment APIs and at-least-once messaging. Exercise: inject a disconnect before the complete request and explain why no record should be committed.
