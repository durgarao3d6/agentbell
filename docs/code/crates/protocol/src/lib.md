# Authenticated frame protocol

A frame contains version (1 byte), big-endian sequence (8), body length (4), body and HMAC-SHA256 tag (32). The fixed context separates this use of HMAC from other protocols. encode bounds body size and authenticates all fields. decode bounds total size, verifies the tag with the library, validates version and length, then accepts exactly the next sequence. Failed validation never advances state. The returned slice borrows the original frame without copying.

Rebuild the header and encode method, then decode in the same order. Test wrong keys, altered bytes, replay and sequence gaps. Explain why a plain hash cannot authenticate a sender and why sequence checks alone do not stop cross-connection replay.

Security limitations: Channel requires a fresh secret per connection and direction from a separately authenticated key provisioning mechanism. It does not generate keys, authenticate OS users, encrypt content, read bounded streams or protect against same-user malware. Zeroizing the owned key does not guarantee all copies are erased. Never expose this as a network service. A real transport must bound allocation before reading the body, enforce timeouts and ACLs, and bind sender identity to allowed agent/source. Transport sequence is not durable delivery identity.
