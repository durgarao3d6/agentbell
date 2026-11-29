# ADR-0003: Model inference is a separate trust boundary

Decision: approved-model-only initial release, authenticated provenance, bounded validation and isolated worker. No arbitrary GGUF imports or downloaded executable code. Voice is optional and fails closed independently of monitoring.

Alternatives: loading models in the main process is simpler but exposes developer data to native parser compromise. Arbitrary imports improve flexibility but expand the trust and testing burden. A separate worker without OS isolation improves crash recovery but is insufficient for confidentiality.

Implementation order: verify artifacts and runtime compatibility, implement manifest verification and protected staging, implement and test Windows isolation, then enable Mithi. Do not add speculative crates until their contracts and dependencies are justified. See ../security/model-supply-chain.md.
