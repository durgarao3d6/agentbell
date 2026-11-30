//! Read-only projection for a future desktop UI.
use agentbell_domain::{
    event::{Agent, Source},
    session::{Session, Status},
};
use agentbell_persistence::{Store, StoreError};
use serde::Serialize;
pub mod alerts;

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct SessionView {
    pub id: String,
    pub agent: &'static str,
    pub source: &'static str,
    pub last_observed_status: &'static str,
    pub sequence: String,
}

impl From<&Session> for SessionView {
    fn from(session: &Session) -> Self {
        let key = session.key();
        Self {
            id: key.id.as_str().to_owned(),
            agent: match key.agent {
                Agent::Codex => "codex",
                Agent::Antigravity => "antigravity",
                Agent::Claude => "claude",
            },
            source: match key.source {
                Source::Desktop => "desktop",
                Source::Cli => "cli",
                Source::VsCode => "vscode",
                Source::Unknown => "unknown",
            },
            last_observed_status: match session.status() {
                Status::Discovered => "discovered",
                Status::Running => "running",
                Status::Waiting => "waiting",
                Status::Ready => "stop_observed",
                Status::Error => "error_reported",
                Status::Ended => "ended",
            },
            sequence: session.sequence().to_string(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Dashboard {
    pub live_monitoring_verified: bool,
    pub sessions: Vec<SessionView>,
}

pub fn snapshot(store: &Store) -> Result<Dashboard, StoreError> {
    let sessions = store.sessions()?;
    Ok(Dashboard {
        live_monitoring_verified: false,
        sessions: sessions.iter().map(SessionView::from).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use agentbell_domain::{
        event::{Event, EventKind, Id, SessionKey},
        session::reduce,
    };
    #[test]
    fn stop_is_not_task_success() {
        let event = Event {
            key: SessionKey {
                agent: Agent::Codex,
                source: Source::Cli,
                id: Id::parse("s1").unwrap(),
            },
            id: Id::parse("e1").unwrap(),
            sequence: 1,
            kind: EventKind::TurnFinished,
        };
        let session = reduce(None, &event).unwrap();
        let view = SessionView::from(&session);
        assert_eq!(view.last_observed_status, "stop_observed");
        assert_eq!(view.sequence, "1");
    }
    #[test]
    fn empty_store_does_not_claim_live_monitoring() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let view = snapshot(&store).unwrap();
        assert!(!view.live_monitoring_verified);
        assert!(view.sessions.is_empty());
    }
}
