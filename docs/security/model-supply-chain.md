# Model supply-chain policy

Status: approved design requirements; enforcement not implemented. Voice must not be enabled until release gates pass.

## Threats and boundaries
An upstream account, model artifact, converter, dependency or release channel may be compromised. Model metadata may contain instructions or executable templates; parsers may have memory safety bugs. A local attacker may replace files between verification and loading. Developer repositories, tokens and agent configuration are sensitive assets.

## Acquisition and provenance
Review Mithi's license, source, immutable revision and exact artifact inventory. Do not run downloaded Python or enable trust_remote_code. If conversion is needed, use a disposable isolated build environment with no credentials. Pin converter and runtime dependencies. Record input and output SHA-256 digests and build provenance. Review model operators and reject custom operators and external tensor references for the initial ONNX policy. No GGUF support is needed for the initial TTS product.

## Release and loading
Authenticate the manifest using a release trust root independent of the model host. Include schema version, model ID, upstream revision, format, artifact sizes and digests, runtime compatibility and release version. Reject unknown schema, unsupported model, downgrade, invalid signature, unexpected files or size mismatch. Define key rotation and revocation before release. A hash does not authenticate provenance on its own.
Use a private staging directory; reject symlinks/reparse points and path escapes. Verify and load the same immutable bytes or protected file handle, not a mutable path reopened after verification. Use bounded structural validation in isolation; scanning is supplemental. Do not implement a new cryptographic primitive.

## Worker
Use a dedicated restricted Windows process. Evaluate AppContainer and explicit ACLs; deny network, child process creation and access to user credentials, repositories and agent configuration. Use Job Objects for memory, CPU and process lifetime limits, not as the isolation boundary. Pass only bounded notification text and approved voice/language identifiers. Return bounded PCM with validated sample rate, channels and duration. No command or tool execution. On timeout or crash, terminate worker and fall back to normal notifications.

## Acceptance gates
1. Verify authentic manifest and exact model bytes; reject tampering, wrong keys, unsupported revisions and downgrade.
2. Reject malformed, oversized and unexpected model structures; test external references and path escapes.
3. Demonstrate worker cannot access test credential canaries, network or spawn child processes.
4. Demonstrate resource limits, crash recovery and audio bounds.
5. Audit locked dependencies and release provenance; document scanner coverage and residual risks.
6. Verify on supported Windows versions. If any gate fails, ship without model inference.

No model is approved yet. No artifact hashes or signatures have been independently verified.
