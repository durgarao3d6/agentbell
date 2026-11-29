# lib.rs — vendor adapters

## Purpose
Translate vendor-specific hook input into a minimal Observation. The domain never needs to understand JSON or vendor key names.

## Concepts
Deserialize derives a parser. A private struct describes only fields we need; unknown fields are discarded. Result<Option<T>, E> distinguishes a recognized signal, ignored signal and malformed input. Borrowed byte slices avoid copying the whole payload.

## Functions and algorithm
normalize takes a configured agent, source and hook name plus bytes. Reject more than 256 KiB before decoding. For Codex decode session_id, hook_event_name and optional agent_id. Ignore mismatches and subagents. Match supported lifecycle names. For Antigravity decode conversationId and match the configured hook name. Validate ID through the domain constructor. Return only key and kind.

## Security
Never log input or parser diagnostics containing input. Do not read transcript paths or execute tool arguments. No hook output, commands or permission decisions are generated. A caller still must authenticate, cap streaming reads, assign event IDs and trusted sequences, and deduplicate. The source is configured, not discovered. Stop is a provisional observation, not verified task completion or proof other hooks allow stopping.

## Rewrite exercise
Create Observation and AdapterError. Write a size check, then one typed JSON input structure. Map SessionStart and add Stop. Run cargo test -p agentbell-adapters. Add malformed UTF-8 and missing field tests. Explain why PostInvocation is ignored. Compare with an alternative generic JSON map and explain the trade-off.

## Sources
https://learn.chatgpt.com/docs/hooks
https://antigravity.google/docs/hooks
