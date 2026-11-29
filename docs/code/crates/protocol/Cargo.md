# Protocol dependencies

HMAC and SHA-256 provide message authentication using reviewed library primitives; zeroize clears the owned key on drop. These are not encryption. Audit and lock dependencies before release. Run cargo test -p agentbell-protocol.
