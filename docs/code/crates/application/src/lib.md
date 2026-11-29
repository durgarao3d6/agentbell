# Authenticated request handler

Handler owns a channel and a trusted agent/source assignment. The caller must establish that assignment through OS authentication and authorization. handle authenticates the bounded frame, parses a strict JSON envelope, validates delivery ID and hook length, normalizes vendor JSON and records the observation. Replies are deliberately coarse so database and parser details are not disclosed. An authenticated malformed request consumes its transport sequence; retries require a new sequence and the same stable delivery ID.

Rebuild the handler by composing each existing crate in order. Test valid input, wrong key, replay, duplicate delivery and identity override. Explain why request fields cannot select the agent identity. The owned request handles escaped JSON; borrowed Request avoids additional copies. The body limit bounds the encoded envelope, so the usable vendor payload is smaller than the adapter limit.

No Named Pipe listener, secure key provisioning, OS identity verification, rate limiting or hook installation exists yet. Reply values are not serialized or authenticated on a return channel. The test uses an in-memory SQLite database, not a real Windows transport. Do not enable external input until the transport gates are satisfied.
