# Adapters, serialization and boundary validation

## Introduction and history
Integration code translates between systems with different vocabularies. The Adapter pattern was catalogued in Design Patterns (1994); ports-and-adapters architecture was articulated by Alistair Cockburn in the 2000s. JSON emerged as a lightweight interchange format in the early 2000s. Learn UTF-8, JSON objects, Rust enums, Serde derives and Result<Option<T>, E>.

## Mental model and perspectives
Treat an adapter as a translator at a trust boundary, not an authority. Python Pydantic, Java Jackson and TypeScript runtime schema libraries offer comparable typed decoding. A canonical internal event model prevents vendor-specific fields from spreading throughout the application. Schema validation and semantic validation are separate.

## Walkthrough
MAX_PAYLOAD_BYTES bounds accepted slices to 256 KiB. AdapterError distinguishes size, JSON and identifier failures. Observation retains only SessionKey and EventKind. CodexInput requires session_id and hook_event_name and optionally agent_id; AntigravityInput renames conversationId. normalize checks size before decoding. Codex parses typed JSON, ignores mismatched hook or any non-null agent_id, maps SessionStart, UserPromptSubmit, Stop, PermissionRequest and SessionEnd; unknown hooks are ignored. Antigravity maps SessionStart, PreInvocation and Stop; PostInvocation is ignored. Claude is unsupported. Id::parse validates the chosen ID and constructs an observation with caller-supplied agent and source. Ok(None) means ignored, not failure. Unknown vendor fields are discarded by deserialization; raw payload is not retained in the observation.

## Alternatives and production concerns
A generic JSON map is flexible but weaker than typed decoding. Strict unknown-field rejection would break forward compatibility at vendor boundaries. Size checks occur after caller allocation; streaming bounds remain necessary. Payload parsing does not authenticate the caller. Vendor schema documentation has been reviewed; live hook coverage remains unverified. Never infer success from Stop or expose prompts in diagnostics.

## Tests and exercises
Tests cover discarded private fields, PostInvocation versus Stop, mismatched/subagent hooks, malformed/oversized input and unsafe IDs. Run cargo test -p agentbell-adapters. Add missing-field, null-agent and unsupported-hook fixtures. Independently normalize two fictional payment-provider formats into one event type. Explain why an ignored event differs from an invalid one and why authentication belongs elsewhere.

## Suggested reading (not independently verified)
GoF, Design Patterns (Adapter); https://alistair.cockburn.us/hexagonal-architecture/ (architecture); https://serde.rs/ (Rust serialization); https://www.rfc-editor.org/rfc/rfc8259 (JSON standard).

## Current implementation

codex_cli_request reads one complete JSON object through a Take adapter capped at the payload limit and reuses the Codex normalizer for configured CLI hooks. It returns None for ignored events and serializes only the validated session ID, configured hook and caller-selected delivery ID. Keep the same generated delivery ID across retries. The test checks minimal JSON, hook mismatch and oversized streams. Run cargo test -p agentbell-adapters --locked. Exercise: implement an independent reader that distinguishes an exactly full payload from an oversized stream.

## Current implementation

antigravity_request admits documented Desktop and CLI sources selected by its caller. hook_request caps the read, applies the existing vendor-specific schema, and emits a minimal envelope with the stable delivery ID. Antigravity sends only conversationId inside payload. The fixture verifies ignored PostInvocation and VS Code, oversized input, and removal of private fields. See the suggested [official hooks reference](https://antigravity.google/docs/hooks), fetched successfully and checked for event and field names. Live versions still need verification.

## Installation planning module

The install_plan export adds pure vendor-specific previews and guarded rollback data. It neither mutates files nor enables an integration. Its separate guide covers the configuration schema, ownership, bounds and conflict rules. Normalization and command generation remain distinct trust boundaries.

## AgentBell context and learning order
Start with JSON and Rust Result/Option, then the domain event model, normalization, bounded streaming reads and finally installation planning. The adapter protects the internal model from vendor-specific payloads; transport supplies authentication and persistence supplies delivery identity.

## Alternatives and trade-offs
Discarding unknown payload fields supports compatible vendor extensions. Editing configuration instead preserves unrelated fields and rejects duplicate member ambiguity. These are different uses of JSON and intentionally use different decoders.

## Self-assessment
Explain each supported event without claiming task success. Implement a normalizer independently, justify its input limits, and distinguish a documentation-based configuration preview from a verified live integration.

Formatting baseline: this file follows standard rustfmt layout. Run `cargo fmt --all -- --check` for workspace files or `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` for the separate shell. This formatting-only update changes no behavior; functional assertions remain in the existing tests.


## One-object stream framing
The native vendor fixture exposed a lifecycle mismatch: a launcher can keep stdin's writer alive until the observer exits. Reading to EOF waits for that writer, while the vendor waits for the observer. The hook protocol supplies one JSON object, so `read_hook_object` now finishes at that object's closing delimiter. It first consumes only JSON whitespace and requires an opening brace, then uses Serde's RawValue decoder to parse exactly one complete value. The prefix is replayed into the decoder without increasing the underlying byte budget. Leading whitespace counts toward the 256 KiB limit; incomplete, malformed, scalar and array roots fail. Normalization still validates the complete captured object and produces only minimal metadata.

The decoder intentionally does not call `end()`: a trailing byte or second value is outside the one-event frame and is neither consumed nor ingested. This is a framing contract, not validation of the entire lifetime of stdin. Strict `normalize` on already-delimited slices still rejects trailing garbage. Waiting for EOF or attempting to validate future bytes would reintroduce the deadlock. The executable's outer deadline still bounds a writer that never completes its first object. No payload byte is executed or logged.

Regression tests use a fragmented reader that returns WouldBlock if code asks for bytes after the object, verify a second object remains unread, and exercise escaped delimiters, exact size including whitespace, overflow and incomplete/invalid roots. Windows shell tests keep their writer open until the real observer exits, then verify the journal. Explain why a one-object frame can be complete while its stream remains open; implement a length-framed alternative and compare the required changes at the vendor boundary. RawValue avoids a handwritten JSON delimiter parser; unlike parsing an unrestricted Value first, the bounded reader limits allocation before normalization.
