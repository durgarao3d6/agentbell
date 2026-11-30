//! Explicit lifecycle transitions; no inference of task success.
use crate::event::{Event, EventKind, Id, SessionKey};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Discovered,
    Running,
    Waiting,
    Ready,
    Error,
    Ended,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    key: SessionKey,
    status: Status,
    sequence: u64,
    last_event: Id,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionError {
    WrongSession,
    SequenceConflict,
}

impl Session {
    pub fn key(&self) -> &SessionKey {
        &self.key
    }
    pub fn status(&self) -> Status {
        self.status
    }
    pub fn sequence(&self) -> u64 {
        self.sequence
    }
}

/// Returns a new snapshot. Repeated discovery cannot erase active state.
pub fn reduce(previous: Option<&Session>, event: &Event) -> Result<Session, TransitionError> {
    if let Some(old) = previous {
        if old.key != event.key {
            return Err(TransitionError::WrongSession);
        }
        if event.sequence == old.sequence && event.id != old.last_event {
            return Err(TransitionError::SequenceConflict);
        }
        if old.status == Status::Ended
            || event.sequence <= old.sequence
            || event.id == old.last_event
        {
            return Ok(old.clone());
        }
    }
    let status = match event.kind {
        EventKind::Discovered => previous.map_or(Status::Discovered, Session::status),
        EventKind::TurnStarted => Status::Running,
        EventKind::TurnFinished => Status::Ready,
        EventKind::InputRequested => Status::Waiting,
        EventKind::ErrorReported => Status::Error,
        EventKind::Ended => Status::Ended,
    };
    Ok(Session {
        key: event.key.clone(),
        status,
        sequence: event.sequence,
        last_event: event.id.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::{Agent, Source};
    fn event(sequence: u64, kind: EventKind) -> Event {
        Event {
            key: SessionKey {
                agent: Agent::Codex,
                source: Source::Cli,
                id: Id::parse("s1").unwrap(),
            },
            id: Id::parse(&format!("e{sequence}")).unwrap(),
            sequence,
            kind,
        }
    }
    #[test]
    fn discovery_does_not_reset_running() {
        let running = reduce(None, &event(1, EventKind::TurnStarted)).unwrap();
        assert_eq!(
            reduce(Some(&running), &event(2, EventKind::Discovered))
                .unwrap()
                .status(),
            Status::Running
        );
    }
    #[test]
    fn terminal_and_old_events_are_ignored() {
        let ended = reduce(None, &event(2, EventKind::Ended)).unwrap();
        assert_eq!(
            reduce(Some(&ended), &event(3, EventKind::TurnStarted)).unwrap(),
            ended
        );
        let ready = reduce(None, &event(2, EventKind::TurnFinished)).unwrap();
        assert_eq!(ready.status(), Status::Ready);
        assert_eq!(
            reduce(Some(&ready), &event(1, EventKind::InputRequested)).unwrap(),
            ready
        );
    }
    #[test]
    fn conflicting_sequence_is_rejected() {
        let first = event(1, EventKind::TurnStarted);
        let old = reduce(None, &first).unwrap();
        let mut conflict = first;
        conflict.id = Id::parse("different").unwrap();
        assert_eq!(
            reduce(Some(&old), &conflict),
            Err(TransitionError::SequenceConflict)
        );
    }
}
