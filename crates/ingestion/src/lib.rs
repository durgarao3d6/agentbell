//! In-memory ingestion reference. Not an authenticated transport or durable store.
use agentbell_adapters::Observation;
use agentbell_domain::{
    event::{Event, EventKind, Id, SessionKey},
    session::{reduce, Session, TransitionError},
};
use std::collections::BTreeMap;

const MAX_EVENTS: usize = 10_000;
const MAX_SESSIONS: usize = 1_000;

#[derive(Debug, PartialEq, Eq)]
pub enum IngestError {
    ConflictingId,
    Capacity,
    SequenceExhausted,
    Transition(TransitionError),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Applied,
    Duplicate,
}

/// One mutable owner serializes updates. No eviction: fail closed at capacity.
#[derive(Default)]
pub struct Ledger {
    sequence: u64,
    events: BTreeMap<(SessionKey, Id), EventKind>,
    sessions: BTreeMap<SessionKey, Session>,
}

impl Ledger {
    /// The caller must authenticate the source and provide a stable delivery ID.
    pub fn ingest(&mut self, id: Id, observation: Observation) -> Result<Outcome, IngestError> {
        let identity = (observation.key.clone(), id.clone());
        if let Some(kind) = self.events.get(&identity) {
            return if *kind == observation.kind {
                Ok(Outcome::Duplicate)
            } else {
                Err(IngestError::ConflictingId)
            };
        }
        if self.events.len() >= MAX_EVENTS
            || (!self.sessions.contains_key(&observation.key)
                && self.sessions.len() >= MAX_SESSIONS)
        {
            return Err(IngestError::Capacity);
        }
        let sequence = self
            .sequence
            .checked_add(1)
            .ok_or(IngestError::SequenceExhausted)?;
        let event = Event {
            key: observation.key,
            id,
            sequence,
            kind: observation.kind,
        };
        let next =
            reduce(self.sessions.get(&event.key), &event).map_err(IngestError::Transition)?;
        self.sessions.insert(event.key, next);
        self.events.insert(identity, event.kind);
        self.sequence = sequence;
        Ok(Outcome::Applied)
    }

    pub fn sessions(&self) -> impl Iterator<Item = &Session> {
        self.sessions.values()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agentbell_domain::{
        event::{Agent, Source},
        session::Status,
    };

    fn observation(agent: Agent, kind: EventKind) -> Observation {
        Observation {
            key: SessionKey {
                agent,
                source: Source::Cli,
                id: Id::parse("session").unwrap(),
            },
            kind,
        }
    }

    #[test]
    fn deduplicates_even_after_newer_events() {
        let mut ledger = Ledger::default();
        let id = Id::parse("first").unwrap();
        assert_eq!(
            ledger.ingest(
                id.clone(),
                observation(Agent::Codex, EventKind::TurnStarted)
            ),
            Ok(Outcome::Applied)
        );
        ledger
            .ingest(
                Id::parse("second").unwrap(),
                observation(Agent::Codex, EventKind::TurnFinished),
            )
            .unwrap();
        assert_eq!(
            ledger.ingest(
                id.clone(),
                observation(Agent::Codex, EventKind::TurnStarted)
            ),
            Ok(Outcome::Duplicate)
        );
        assert_eq!(
            ledger.ingest(id, observation(Agent::Codex, EventKind::Ended)),
            Err(IngestError::ConflictingId)
        );
        assert_eq!(ledger.sessions().next().unwrap().status(), Status::Ready);
    }

    #[test]
    fn namespaces_vendor_identity() {
        let mut ledger = Ledger::default();
        for agent in [Agent::Codex, Agent::Antigravity] {
            ledger
                .ingest(
                    Id::parse("same").unwrap(),
                    observation(agent, EventKind::Discovered),
                )
                .unwrap();
        }
        assert_eq!(ledger.sessions().count(), 2);
    }

    #[test]
    fn capacity_rejects_without_mutation() {
        let mut ledger = Ledger::default();
        for n in 0..MAX_EVENTS {
            ledger
                .ingest(
                    Id::parse(&format!("e{n}")).unwrap(),
                    observation(Agent::Codex, EventKind::Discovered),
                )
                .unwrap();
        }
        assert_eq!(
            ledger.ingest(
                Id::parse("overflow").unwrap(),
                observation(Agent::Codex, EventKind::Ended)
            ),
            Err(IngestError::Capacity)
        );
        assert_eq!(
            ledger.sessions().next().unwrap().status(),
            Status::Discovered
        );
    }
}
