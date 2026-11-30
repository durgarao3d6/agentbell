# Mithi Tiny upstream review

On 30 November 2026 the Hugging Face model API reported immutable revision `b56ed156bbcbd059bc70985542c01c16ed1d06ef` for `Oomni/mithi-tiny`. At that revision I fetched and inspected the model card, Apache 2.0 license file and browser demo inventory and configuration. This was a metadata review. No weights or upstream executable code were downloaded or run.

The upstream repository contains compressed SafeTensors weights and a Python reference path. The `onnx/` browser export is a collection of compressed graphs and companion files. It includes several graph stages, depth weights, tokenizer data, mappings and voices. AgentBell's current single-blob manifest fixture cannot attest to this complete layout. A release needs a signed inventory of every input, bounded decoding and parsing, and a pinned compatible native runtime. The exact operator set, external references, native compatibility and runtime requirements still need independent verification.

The card lists Satvik and Charvi and claims support for Hindi, English, Bengali, Gujarati, Kannada, Malayalam, Marathi, Odia, Punjabi, Tamil and Telugu. These are upstream claims. AgentBell has no verified voice or language support. The repository license is Apache 2.0. Redistribution still needs a review of required attributions, companion assets, runtime dependencies and their licenses.

The candidate has no trusted AgentBell release signature or approved worker. Voice remains disabled pending structural validation, revocation and rollback design, protected staging, Windows worker isolation and offline runtime acceptance.

[Upstream card and files at the inspected revision](https://huggingface.co/Oomni/mithi-tiny/tree/b56ed156bbcbd059bc70985542c01c16ed1d06ef)
