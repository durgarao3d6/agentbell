# Model integrity verification

The verify function bounds inputs, authenticates exact manifest bytes with a domain-separated Ed25519 signature, parses a strict schema, checks model policy and minimum release, then compares size and SHA-256 digest. A signature authenticates the manifest relative to a trusted public key; a digest binds the model bytes to that manifest. Recreate these steps and test modified bytes, wrong key and downgrade. The deterministic test key is public and must never be used in production.

This is not an ONNX parser or sandbox. No production key, approved revision, revocation store, secure download, protected staging or inference is provided. The caller must cap streaming reads before allocating, provision a trusted key and persistent minimum release, and load the exact verified immutable bytes only after structural validation and worker isolation. The model ID is a provisional policy choice, not evidence of a reviewed ONNX export.
