# Application services and orchestration

## Introduction and history
Application services coordinate use cases without embedding transport or storage details in the domain. Fowler's Patterns of Enterprise Application Architecture (2002) describes Service Layer; hexagonal architecture emphasizes boundaries. Learn dependency direction, borrowed versus owned strings, JSON, error mapping and authentication.

## Mental model and broader perspectives
A request travels through authentication, decoding, semantic validation, normalization and persistence. Each gate answers a different question. MVC controllers, command handlers and use-case interactors are related approaches. A service layer need not be a network service or a microservice.

## Walkthrough
Request borrows delivery_id, hook and payload; OwnedRequest owns strings because escaped JSON may need allocation, and deny_unknown_fields rejects identity overrides. Reply has Recorded, Duplicate, Ignored, Rejected and Unavailable. Handler owns Channel and trusted agent/source. new binds these values; it does not itself authorize a peer. handle decodes authenticated frame first, rejects failures, parses the owned envelope and calls record with borrowed views. record validates delivery ID and hook length (64 bytes), calls normalize, maps ignored and invalid observations separately, then maps Store outcomes to coarse replies. Conflict is Rejected; other storage failures are Unavailable. An authenticated malformed envelope consumes its channel sequence because decode already succeeded.

## Trade-offs and security
Nested JSON strings are simple but add escaping and allocation; a typed binary envelope is an alternative. Detailed errors help debugging but may leak internals. No arbitrary commands or approval actions. HMAC alone does not establish OS identity. This handler has no listener, key provisioning or response authentication of its own. The outer transport must enforce deadlines and authorization.

## Tests and exercises
authenticates_normalizes_and_persists tests valid recording, frame replay rejection and duplicate delivery on a fresh sequence. rejects_wrong_key_and_identity_override checks wrong key and extra agent field with an empty journal. Run cargo test -p agentbell-application. Add malformed authenticated envelope, ignored hook and unavailable-store tests. Implement a fictional order service with a pure domain and storage adapter. Explain why transport replay and business duplication are different.

## Suggested reading (not independently verified)
Fowler, Patterns of Enterprise Application Architecture (Service Layer); https://serde.rs/container-attrs.html (strict decoding); https://owasp.org/www-project-application-security-verification-standard/ (boundary security); Robert C. Martin, Clean Architecture (dependency direction, compare critically).

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.
