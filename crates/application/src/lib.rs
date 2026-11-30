//! Request handling behind a future authenticated local transport.
use agentbell_domain::event::{Agent, Id, Source};
use agentbell_persistence::{Outcome, Store};
use agentbell_protocol::Channel;
use serde::Deserialize;

struct Request<'a> {
    delivery_id: &'a str,
    hook: &'a str,
    payload: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Reply {
    Recorded,
    Duplicate,
    Ignored,
    Rejected,
    Unavailable,
}

/// Construct only after transport authentication and authorization.
/// Agent and source are assigned by the trusted caller, never by the request.
pub struct Handler {
    channel: Channel,
    agent: Agent,
    source: Source,
}

impl Handler {
    pub fn new(channel: Channel, agent: Agent, source: Source) -> Self {
        Self {
            channel,
            agent,
            source,
        }
    }

    pub fn handle(&mut self, frame: &[u8], store: &mut Store) -> Reply {
        let Ok(body) = self.channel.decode(frame) else {
            return Reply::Rejected;
        };
        // JSON payload is a string containing vendor JSON. Decode owned strings
        // because escaped JSON cannot always be borrowed from the input.
        let Ok(request) = serde_json::from_slice::<OwnedRequest>(body) else {
            return Reply::Rejected;
        };
        self.record(
            Request {
                delivery_id: &request.delivery_id,
                hook: &request.hook,
                payload: &request.payload,
            },
            store,
        )
    }

    fn record(&self, request: Request<'_>, store: &mut Store) -> Reply {
        let Ok(id) = Id::parse(request.delivery_id) else {
            return Reply::Rejected;
        };
        if request.hook.len() > 64 {
            return Reply::Rejected;
        }
        let observation = match agentbell_adapters::normalize(
            self.agent,
            self.source,
            request.hook,
            request.payload.as_bytes(),
        ) {
            Ok(Some(item)) => item,
            Ok(None) => return Reply::Ignored,
            Err(_) => return Reply::Rejected,
        };
        match store.record(&id, &observation) {
            Ok(Outcome::Recorded) => Reply::Recorded,
            Ok(Outcome::Duplicate) => Reply::Duplicate,
            Err(agentbell_persistence::StoreError::Conflict) => Reply::Rejected,
            Err(_) => Reply::Unavailable,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OwnedRequest {
    delivery_id: String,
    hook: String,
    payload: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn body() -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "delivery_id":"e1", "hook":"Stop",
            "payload": r#"{"session_id":"s1","hook_event_name":"Stop"}"#
        }))
        .unwrap()
    }

    #[test]
    fn authenticates_normalizes_and_persists() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        let sender = Channel::new([1; 32]);
        let mut handler = Handler::new(Channel::new([1; 32]), Agent::Codex, Source::Cli);
        let frame = sender.encode(1, &body()).unwrap();
        assert_eq!(handler.handle(&frame, &mut store), Reply::Recorded);
        assert_eq!(handler.handle(&frame, &mut store), Reply::Rejected);
        assert_eq!(
            handler.handle(&sender.encode(2, &body()).unwrap(), &mut store),
            Reply::Duplicate
        );
        assert_eq!(store.sessions().unwrap().len(), 1);
    }

    #[test]
    fn rejects_wrong_key_and_identity_override() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        let mut handler = Handler::new(Channel::new([1; 32]), Agent::Codex, Source::Cli);
        assert_eq!(
            handler.handle(
                &Channel::new([2; 32]).encode(1, &body()).unwrap(),
                &mut store
            ),
            Reply::Rejected
        );
        let mut value: serde_json::Value = serde_json::from_slice(&body()).unwrap();
        value["agent"] = serde_json::json!("antigravity");
        let frame = Channel::new([1; 32])
            .encode(1, &serde_json::to_vec(&value).unwrap())
            .unwrap();
        assert_eq!(handler.handle(&frame, &mut store), Reply::Rejected);
        assert!(store.sessions().unwrap().is_empty());
    }
}
