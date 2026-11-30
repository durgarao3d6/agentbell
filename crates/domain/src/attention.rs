//! Bounded attention projection. Earlier ingestion sequence wins within priority.
use crate::session::{Session, Status};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueueError {
    InvalidLimit,
    TooManySessions,
}

fn priority(status: Status) -> Option<u8> {
    match status {
        Status::Waiting => Some(0),
        Status::Error => Some(1),
        Status::Ready => Some(2),
        _ => None,
    }
}

pub fn queue(sessions: &[Session], limit: usize) -> Result<Vec<&Session>, QueueError> {
    if limit > 100 {
        return Err(QueueError::InvalidLimit);
    }
    if sessions.len() > 10_000 {
        return Err(QueueError::TooManySessions);
    }
    let mut items: Vec<_> = sessions
        .iter()
        .filter(|s| priority(s.status()).is_some())
        .collect();
    items.sort_by(|a, b| {
        priority(a.status())
            .cmp(&priority(b.status()))
            .then_with(|| a.sequence().cmp(&b.sequence()))
            .then_with(|| a.key().cmp(b.key()))
    });
    items.truncate(limit);
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::{Agent, Event, EventKind, Id, SessionKey, Source};
    use crate::session::reduce;
    fn session(id: &str, kind: EventKind, sequence: u64) -> Session {
        reduce(
            None,
            &Event {
                key: SessionKey {
                    agent: Agent::Codex,
                    source: Source::Cli,
                    id: Id::parse(id).unwrap(),
                },
                id: Id::parse(id).unwrap(),
                sequence,
                kind,
            },
        )
        .unwrap()
    }
    #[test]
    fn ranks_and_bounds() {
        let sessions = [
            session("ready", EventKind::TurnFinished, 1),
            session("wait", EventKind::InputRequested, 2),
            session("running", EventKind::TurnStarted, 3),
        ];
        let result = queue(&sessions, 2).unwrap();
        assert_eq!(
            result.iter().map(|s| s.status()).collect::<Vec<_>>(),
            vec![Status::Waiting, Status::Ready]
        );
        assert_eq!(queue(&sessions, 101), Err(QueueError::InvalidLimit));
    }
}
