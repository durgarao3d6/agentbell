//! Passive normalization and pure installation previews. No execution or approval.
pub mod install_plan;
use agentbell_domain::event::{Agent, EventKind, Id, SessionKey, Source};
use serde::Deserialize;
use std::io::{self, Read};

pub const MAX_PAYLOAD_BYTES: usize = 256 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum AdapterError {
    Oversized,
    InvalidJson,
    InvalidSessionId,
}

/// No raw payload, paths, prompts or tool arguments leave this boundary.
#[derive(Debug, PartialEq, Eq)]
pub struct Observation {
    pub key: SessionKey,
    pub kind: EventKind,
}

#[derive(Deserialize)]
struct CodexInput {
    session_id: String,
    hook_event_name: String,
    agent_id: Option<String>,
}

#[derive(Deserialize)]
struct AntigravityInput {
    #[serde(rename = "conversationId")]
    conversation_id: String,
}

/// Source and hook selection come from the configured caller, not payload paths.
/// Caller authentication and bounded streaming reads remain transport responsibilities.
pub fn normalize(
    agent: Agent,
    source: Source,
    hook: &str,
    bytes: &[u8],
) -> Result<Option<Observation>, AdapterError> {
    if bytes.len() > MAX_PAYLOAD_BYTES {
        return Err(AdapterError::Oversized);
    }
    let (id, kind) = match agent {
        Agent::Codex => {
            let input: CodexInput =
                serde_json::from_slice(bytes).map_err(|_| AdapterError::InvalidJson)?;
            if input.hook_event_name != hook || input.agent_id.is_some() {
                return Ok(None);
            }
            let kind = match hook {
                "SessionStart" => EventKind::Discovered,
                "UserPromptSubmit" => EventKind::TurnStarted,
                "Stop" => EventKind::TurnFinished,
                "PermissionRequest" => EventKind::InputRequested,
                "SessionEnd" => EventKind::Ended,
                _ => return Ok(None),
            };
            (input.session_id, kind)
        }
        Agent::Antigravity => {
            let input: AntigravityInput =
                serde_json::from_slice(bytes).map_err(|_| AdapterError::InvalidJson)?;
            let kind = match hook {
                "SessionStart" => EventKind::Discovered,
                "PreInvocation" => EventKind::TurnStarted,
                "Stop" => EventKind::TurnFinished,
                _ => return Ok(None),
            };
            (input.conversation_id, kind)
        }
        Agent::Claude => return Ok(None),
    };
    let id = Id::parse(&id).map_err(|_| AdapterError::InvalidSessionId)?;
    Ok(Some(Observation {
        key: SessionKey { agent, source, id },
        kind,
    }))
}

/// Read a bounded Codex CLI hook and serialize only fields accepted by the receiver.
pub fn codex_cli_request(
    input: impl Read,
    hook: &str,
    delivery: &Id,
) -> io::Result<Option<Vec<u8>>> {
    hook_request(input, Agent::Codex, Source::Cli, hook, delivery)
}

/// Read an Antigravity hook using the configured source and hook name.
pub fn antigravity_request(
    input: impl Read,
    source: Source,
    hook: &str,
    delivery: &Id,
) -> io::Result<Option<Vec<u8>>> {
    if !matches!(source, Source::Desktop | Source::Cli) {
        return Ok(None);
    }
    hook_request(input, Agent::Antigravity, source, hook, delivery)
}

fn hook_request(
    input: impl Read,
    agent: Agent,
    source: Source,
    hook: &str,
    delivery: &Id,
) -> io::Result<Option<Vec<u8>>> {
    // A hook is one JSON object, not an EOF-delimited stream. Some Windows
    // launchers retain a writer until the observer exits, so waiting for EOF
    // deadlocks even when the entire event has already arrived.
    let payload = read_hook_object(input)?;
    let observation = normalize(agent, source, hook, payload.get().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid hook payload"))?;
    let Some(observation) = observation else {
        return Ok(None);
    };
    let session_id = observation.key.id.as_str();
    let minimal = match agent {
        Agent::Codex => serde_json::json!({"session_id": session_id, "hook_event_name": hook}),
        Agent::Antigravity => serde_json::json!({"conversationId": session_id}),
        Agent::Claude => return Ok(None),
    };
    Ok(Some(serde_json::to_vec(&serde_json::json!({
        "delivery_id": delivery.as_str(),
        "hook": hook,
        "payload": minimal.to_string()
    }))?))
}

fn read_hook_object(input: impl Read) -> io::Result<Box<serde_json::value::RawValue>> {
    // Count leading whitespace as well as JSON against the input limit.
    let mut bounded = input.take(MAX_PAYLOAD_BYTES as u64);
    let mut byte = [0];
    loop {
        bounded.read_exact(&mut byte)?;
        match byte[0] {
            b' ' | b'\n' | b'\r' | b'\t' => continue,
            b'{' => break,
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "expected hook object",
                ))
            }
        }
    }
    let reader = b"{".as_slice().chain(bounded);
    let mut decoder = serde_json::Deserializer::from_reader(reader);
    // Deliberately do not call end(): bytes after this complete object are
    // outside this one-event frame and must never produce another event.
    Box::<serde_json::value::RawValue>::deserialize(&mut decoder)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid hook object"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hook_object_does_not_wait_for_eof_or_consume_a_second_event() {
        struct OpenWriter<'a>(&'a [u8]);
        impl Read for OpenWriter<'_> {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                if self.0.is_empty() {
                    return Err(io::ErrorKind::WouldBlock.into());
                }
                // Fragment every byte, including escaped quotes/braces.
                self.0.read(&mut buffer[..1])
            }
        }
        let input = br#" {"session_id":"s1","hook_event_name":"Stop","prompt":"}\"{"}"#;
        let delivery = Id::parse("framed-event").unwrap();
        assert!(codex_cli_request(OpenWriter(input), "Stop", &delivery)
            .unwrap()
            .is_some());
        let mut stream = br#"{"conversationId":"first"}{"conversationId":"second"}"#.as_slice();
        let request = antigravity_request(&mut stream, Source::Cli, "Stop", &delivery)
            .unwrap()
            .unwrap();
        assert!(String::from_utf8(request).unwrap().contains("first"));
        assert_eq!(stream, br#"{"conversationId":"second"}"#);
    }

    #[test]
    fn framed_hook_limits_include_whitespace_and_reject_incomplete_objects() {
        let delivery = Id::parse("bounded-event").unwrap();
        let object = br#"{"session_id":"s1","hook_event_name":"Stop"}"#;
        let mut exact = vec![b' '; MAX_PAYLOAD_BYTES - object.len()];
        exact.extend_from_slice(object);
        assert!(codex_cli_request(exact.as_slice(), "Stop", &delivery)
            .unwrap()
            .is_some());
        exact.insert(0, b' ');
        assert!(codex_cli_request(exact.as_slice(), "Stop", &delivery).is_err());
        for malformed in [b"[]".as_slice(), b"1", b"{", br#"{"session_id":] }"#] {
            assert!(codex_cli_request(malformed, "Stop", &delivery).is_err());
        }
    }

    #[test]
    fn antigravity_request_is_minimal_and_ignores_unmapped_hooks() {
        let delivery = Id::parse("event-2").unwrap();
        let raw = br#"{"conversationId":"c1","prompt":"private","cwd":"private"}"#;
        let request = antigravity_request(&raw[..], Source::Desktop, "Stop", &delivery)
            .unwrap()
            .unwrap();
        let decoded: serde_json::Value = serde_json::from_slice(&request).unwrap();
        assert_eq!(decoded["delivery_id"], "event-2");
        let payload: serde_json::Value =
            serde_json::from_str(decoded["payload"].as_str().unwrap()).unwrap();
        assert_eq!(payload, serde_json::json!({"conversationId":"c1"}));
        assert!(
            antigravity_request(&raw[..], Source::Cli, "PostInvocation", &delivery)
                .unwrap()
                .is_none()
        );
        assert!(
            antigravity_request(&raw[..], Source::VsCode, "Stop", &delivery)
                .unwrap()
                .is_none()
        );
        assert!(antigravity_request(io::repeat(b'x'), Source::Desktop, "Stop", &delivery).is_err());
    }

    #[test]
    fn codex_request_excludes_private_fields_and_bounds_input() {
        let delivery = Id::parse("event-1").unwrap();
        let input = br#"{"session_id":"s1","hook_event_name":"Stop","prompt":"private"}"#;
        let request = codex_cli_request(&input[..], "Stop", &delivery)
            .unwrap()
            .unwrap();
        let decoded: serde_json::Value = serde_json::from_slice(&request).unwrap();
        assert_eq!(decoded["delivery_id"], "event-1");
        let payload: serde_json::Value =
            serde_json::from_str(decoded["payload"].as_str().unwrap()).unwrap();
        assert_eq!(
            payload,
            serde_json::json!({"session_id":"s1","hook_event_name":"Stop"})
        );
        assert!(codex_cli_request(io::repeat(b'x'), "Stop", &delivery).is_err());
        assert!(codex_cli_request(&input[..], "SessionEnd", &delivery)
            .unwrap()
            .is_none());
    }

    #[test]
    fn codex_discards_private_fields() {
        let data = br#"{"session_id":"s1","hook_event_name":"Stop","last_assistant_message":"private","cwd":"private"}"#;
        let item = normalize(Agent::Codex, Source::Cli, "Stop", data)
            .unwrap()
            .unwrap();
        assert_eq!(item.kind, EventKind::TurnFinished);
        assert_eq!(item.key.id.as_str(), "s1");
        assert!(!format!("{item:?}").contains("private"));
    }

    #[test]
    fn antigravity_does_not_confuse_model_response_with_stop() {
        let data = br#"{"conversationId":"s1","lastUserInput":"private"}"#;
        assert_eq!(
            normalize(Agent::Antigravity, Source::Desktop, "PostInvocation", data),
            Ok(None)
        );
        assert_eq!(
            normalize(Agent::Antigravity, Source::Desktop, "Stop", data)
                .unwrap()
                .unwrap()
                .kind,
            EventKind::TurnFinished
        );
    }

    #[test]
    fn ignores_mismatched_and_subagent_hooks() {
        let data =
            br#"{"session_id":"s1","hook_event_name":"UserPromptSubmit","agent_id":"child"}"#;
        assert_eq!(
            normalize(Agent::Codex, Source::Cli, "UserPromptSubmit", data),
            Ok(None)
        );
        assert_eq!(normalize(Agent::Codex, Source::Cli, "Stop", data), Ok(None));
    }

    #[test]
    fn rejects_malformed_oversized_and_unsafe_inputs() {
        assert_eq!(
            normalize(Agent::Codex, Source::Cli, "Stop", b"bad"),
            Err(AdapterError::InvalidJson)
        );
        assert_eq!(
            normalize(
                Agent::Codex,
                Source::Cli,
                "Stop",
                &vec![0; MAX_PAYLOAD_BYTES + 1]
            ),
            Err(AdapterError::Oversized)
        );
        assert_eq!(
            normalize(
                Agent::Antigravity,
                Source::Desktop,
                "Stop",
                br#"{"conversationId":"../bad"}"#
            ),
            Err(AdapterError::InvalidSessionId)
        );
    }
}
