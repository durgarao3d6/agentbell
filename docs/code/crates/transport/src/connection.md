# Request-response protocols and authenticated acknowledgements
## Foundations and history
Remote procedure call research in the 1980s highlighted partial failure: a caller may not know whether a remote operation happened. Learn duplex streams, ownership, HMAC, delivery IDs and transactional commits. An acknowledgement is evidence of a response, not proof that all future work succeeds.
## Implementation
AuthorizedConnection holds Handler and response Channel. new rejects equal directional keys and constructs both channels with caller-provided identity; inequality alone does not prove independence or freshness. serve consumes self, reads one bounded frame, delegates to Handler, maps Reply to fixed byte strings, signs sequence-one response, writes and flushes. Consuming ownership prevents reusing that object. A write failure can follow a successful journal commit.
## Perspectives and production concerns
HTTP status codes, RPC errors and message broker acknowledgements are comparable contracts. Separate directional keys prevent cross-direction confusion when properly provisioned. A persistent connection could amortize setup but needs lifecycle and sequencing rules. This blocking function does not authenticate OS peers, provision keys or enforce deadlines. Client verification remains missing in the Windows exchange path.
## Tests and exercises
Duplex uses Cursor for input and Vec for output; Read/Write delegate to those buffers. records_and_authenticates_reply verifies recorded response with correct key, rejects wrong response key and checks one session. rejects_equal_keys_and_wrong_request_key verifies rejection and no mutation. Run cargo test -p agentbell-transport. Add lost-acknowledgement and truncated-input tests. Design a retry protocol using stable IDs and fresh connection keys. Explain why exactly-once delivery cannot be inferred from a successful write.
## Suggested references (unchecked)
Birrell and Nelson, Implementing Remote Procedure Calls (1984); https://www.rfc-editor.org/rfc/rfc9110 (request semantics); Kleppmann, Designing Data-Intensive Applications (partial failure).

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
