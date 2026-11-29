# event.rs — types and trust boundaries

## Learn first
An enum is a finite set of alternatives. A struct groups fields. A private tuple field prevents outside code constructing invalid values directly. Result<T,E> represents success or failure explicitly.

## Rebuild
1. Define Agent and Source enums.
2. Define Id with a private String. In parse, reject empty/long IDs, require an ASCII alphanumeric first byte, and allow only alphanumeric or ._:- remaining bytes.
3. Return Result rather than panic. as_str borrows the existing text.
4. Compose SessionKey from agent, source and ID to avoid cross-provider collisions.
5. Define EventKind and Event. Sequence is trusted ingestion order, not a vendor timestamp.

## Security and tests
No raw JSON parsing, sender authentication or transcript handling here. An adapter must validate bytes and map only verified metadata. Run cargo test --workspace validates_ids. Add boundary tests for 128 bytes and punctuation. Explain why an enum is safer than arbitrary strings. Derive Ord enables stable sorting; Clone creates owned copies.
