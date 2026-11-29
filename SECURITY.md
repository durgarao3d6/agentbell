# Security policy

**Early prototype:** no real agent hooks or sensitive input supported yet.

The current foundation uses no network service, shell execution or filesystem scanning, and rejects extra event fields including transcripts. Future event receivers MUST authenticate their senders, limit raw input size before JSON decoding, rate-limit requests, protect configuration and avoid storing source code or secrets.

Do not disclose vulnerabilities or credentials in public issues. See [threat model](docs/security/threat-model.md).
