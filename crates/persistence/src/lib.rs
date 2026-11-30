//! Durable bounded event journal. The caller owns path security and authentication.
use std::{collections::BTreeMap, path::Path, time::Duration};
use agentbell_adapters::Observation;
use agentbell_domain::{
    event::{Agent, Event, EventKind, Id, SessionKey, Source},
    session::{reduce, Session},
};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

const MAX_EVENTS: i64 = 10_000;
const MAX_SESSIONS: usize = 1_000;

#[derive(Debug)]
pub enum StoreError {
    Database(rusqlite::Error),
    UnsupportedSchema,
    CorruptJournal,
    Conflict,
    Capacity,
}
impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self { Self::Database(error) }
}
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome { Recorded, Duplicate }

#[derive(Debug, Default, PartialEq, Eq)]
pub struct NotificationBatch {
    pub input: u32,
    pub errors: u32,
    pub stops: u32,
}

pub struct Store { connection: Connection }

fn agent_code(a: Agent) -> i64 {
    match a { Agent::Antigravity => 1, Agent::Codex => 2, Agent::Claude => 3 }
}
fn source_code(s: Source) -> i64 {
    match s { Source::Desktop => 1, Source::Cli => 2, Source::VsCode => 3, Source::Unknown => 4 }
}
fn kind_code(k: EventKind) -> i64 {
    match k { EventKind::Discovered => 1, EventKind::TurnStarted => 2, EventKind::TurnFinished => 3,
        EventKind::InputRequested => 4, EventKind::ErrorReported => 5, EventKind::Ended => 6 }
}
fn decode(a: i64, s: i64, k: i64, session: String, id: String, seq: i64) -> Result<Event, StoreError> {
    let agent = match a { 1 => Agent::Antigravity, 2 => Agent::Codex, 3 => Agent::Claude, _ => return Err(StoreError::CorruptJournal) };
    let source = match s { 1 => Source::Desktop, 2 => Source::Cli, 3 => Source::VsCode, 4 => Source::Unknown, _ => return Err(StoreError::CorruptJournal) };
    let kind = match k { 1 => EventKind::Discovered, 2 => EventKind::TurnStarted, 3 => EventKind::TurnFinished,
        4 => EventKind::InputRequested, 5 => EventKind::ErrorReported, 6 => EventKind::Ended, _ => return Err(StoreError::CorruptJournal) };
    Ok(Event { key: SessionKey { agent, source, id: Id::parse(&session).map_err(|_| StoreError::CorruptJournal)? },
        id: Id::parse(&id).map_err(|_| StoreError::CorruptJournal)?,
        sequence: u64::try_from(seq).map_err(|_| StoreError::CorruptJournal)?, kind })
}

impl Store {
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        Self::initialize(Connection::open(path)?)
    }

    fn initialize(mut connection: Connection) -> Result<Self, StoreError> {
        connection.busy_timeout(Duration::from_secs(2))?;
        connection.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA foreign_keys=ON;")?;
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version: i64 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        match version {
            0 => {
                tx.execute_batch(include_str!("schema.sql"))?;
                tx.execute_batch(include_str!("notification_cursor.sql"))?;
            }
            1 => tx.execute_batch(include_str!("notification_cursor.sql"))?,
            2 => (),
            _ => return Err(StoreError::UnsupportedSchema),
        }
        tx.commit()?;
        Ok(Self { connection })
    }

    /// One transaction serializes duplicate checks, capacity checks and insertion.
    pub fn record(&mut self, id: &Id, observation: &Observation) -> Result<Outcome, StoreError> {
        let tx = self.connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let a = agent_code(observation.key.agent);
        let s = source_code(observation.key.source);
        let session = observation.key.id.as_str();
        let k = kind_code(observation.kind);
        let existing: Option<i64> = tx.query_row(
            "SELECT kind FROM events WHERE agent=?1 AND source=?2 AND session_id=?3 AND event_id=?4",
            params![a,s,session,id.as_str()], |r| r.get(0)).optional()?;
        if let Some(old) = existing {
            return if old == k { Ok(Outcome::Duplicate) } else { Err(StoreError::Conflict) };
        }
        let count: i64 = tx.query_row("SELECT count(*) FROM events", [], |r| r.get(0))?;
        if count >= MAX_EVENTS { return Err(StoreError::Capacity); }
        let exists: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM events WHERE agent=?1 AND source=?2 AND session_id=?3)",
            params![a,s,session], |r| r.get(0))?;
        if !exists {
            let count: i64 = tx.query_row("SELECT count(*) FROM (SELECT DISTINCT agent,source,session_id FROM events)", [], |r| r.get(0))?;
            if count >= MAX_SESSIONS as i64 { return Err(StoreError::Capacity); }
        }
        tx.execute("INSERT INTO events(agent,source,session_id,event_id,kind) VALUES (?1,?2,?3,?4,?5)",
            params![a,s,session,id.as_str(),k])?;
        tx.commit()?;
        Ok(Outcome::Recorded)
    }

    /// Claim one aggregate batch before delivery. A crash after commit may lose
    /// the batch. The first claim silently baselines the existing journal.
    pub fn claim_notification_batch(&mut self) -> Result<NotificationBatch, StoreError> {
        let tx = self.connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let cursor = tx.query_row(
            "SELECT sequence FROM notification_cursor WHERE id=1", [], |row| row.get::<_, i64>(0),
        ).optional()?;
        let Some(cursor) = cursor else {
            tx.execute(
                "INSERT INTO notification_cursor(id, sequence) SELECT 1, COALESCE(MAX(sequence), 0) FROM events", [],
            )?;
            tx.commit()?;
            return Ok(NotificationBatch::default());
        };
        let (last, batch) = tx.query_row(
            "SELECT COALESCE(MAX(sequence), ?1), COUNT(CASE WHEN kind=4 THEN 1 END),
                    COUNT(CASE WHEN kind=5 THEN 1 END), COUNT(CASE WHEN kind=3 THEN 1 END)
             FROM (SELECT sequence, kind FROM events WHERE sequence>?1 ORDER BY sequence LIMIT 128)",
            [cursor],
            |row| Ok((row.get::<_, i64>(0)?, NotificationBatch {
                input: row.get(1)?, errors: row.get(2)?, stops: row.get(3)?,
            })),
        )?;
        if last != cursor {
            tx.execute("UPDATE notification_cursor SET sequence=?1 WHERE id=1", [last])?;
        }
        tx.commit()?;
        Ok(batch)
    }

    /// Replay a bounded journal using the same domain reducer as in-memory ingestion.
    pub fn sessions(&self) -> Result<Vec<Session>, StoreError> {
        let mut stmt = self.connection.prepare("SELECT agent,source,kind,session_id,event_id,sequence FROM events ORDER BY sequence LIMIT 10001")?;
        let mut rows = stmt.query([])?;
        let mut sessions = BTreeMap::new();
        let mut count = 0;
        while let Some(row) = rows.next()? {
            count += 1;
            if count > MAX_EVENTS { return Err(StoreError::Capacity); }
            let event = decode(row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?,row.get(4)?,row.get(5)?)?;
            let next = reduce(sessions.get(&event.key), &event).map_err(|_| StoreError::CorruptJournal)?;
            sessions.insert(event.key, next);
            if sessions.len() > MAX_SESSIONS { return Err(StoreError::Capacity); }
        }
        Ok(sessions.into_values().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agentbell_domain::session::Status;
    fn observation(kind: EventKind) -> Observation {
        Observation { key: SessionKey { agent: Agent::Codex, source: Source::Cli, id: Id::parse("s1").unwrap() }, kind }
    }
    #[test]
    fn notification_cursor_migrates_baselines_and_survives_reopen() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(include_str!("schema.sql")).unwrap();
        connection.execute("INSERT INTO events(agent,source,session_id,event_id,kind) VALUES (2,2,'s1','historical',4)", []).unwrap();
        let mut store = Store::initialize(connection).unwrap();
        assert_eq!(store.claim_notification_batch().unwrap(), NotificationBatch::default());
        for (id, kind) in [("input", EventKind::InputRequested), ("stop", EventKind::TurnFinished), ("start", EventKind::TurnStarted)] {
            store.record(&Id::parse(id).unwrap(), &observation(kind)).unwrap();
        }
        assert_eq!(store.claim_notification_batch().unwrap(), NotificationBatch { input: 1, stops: 1, errors: 0 });
        let mut reopened = Store::initialize(store.connection).unwrap();
        assert_eq!(reopened.claim_notification_batch().unwrap(), NotificationBatch::default());
    }

    #[test]
    fn notification_claim_is_bounded_and_deduplicates_retries() {
        let mut store = Store::initialize(Connection::open_in_memory().unwrap()).unwrap();
        assert_eq!(store.claim_notification_batch().unwrap(), NotificationBatch::default());
        let item = observation(EventKind::ErrorReported);
        for index in 0..129 {
            let id = Id::parse(&format!("error-{index}")).unwrap();
            assert_eq!(store.record(&id, &item).unwrap(), Outcome::Recorded);
            assert_eq!(store.record(&id, &item).unwrap(), Outcome::Duplicate);
        }
        assert_eq!(store.claim_notification_batch().unwrap().errors, 128);
        assert_eq!(store.claim_notification_batch().unwrap().errors, 1);
        assert_eq!(store.claim_notification_batch().unwrap(), NotificationBatch::default());
    }

    #[test]
    fn records_deduplicates_and_replays() {
        let mut store = Store::initialize(Connection::open_in_memory().unwrap()).unwrap();
        let id = Id::parse("e1").unwrap();
        let started = observation(EventKind::TurnStarted);
        assert_eq!(store.record(&id,&started).unwrap(), Outcome::Recorded);
        assert_eq!(store.record(&id,&started).unwrap(), Outcome::Duplicate);
        assert!(matches!(store.record(&id,&observation(EventKind::Ended)), Err(StoreError::Conflict)));
        store.record(&Id::parse("e2").unwrap(), &observation(EventKind::TurnFinished)).unwrap();
        assert_eq!(store.sessions().unwrap()[0].status(), Status::Ready);
    }
    #[test]
    fn rejects_unknown_schema() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch("PRAGMA user_version=99").unwrap();
        assert!(matches!(Store::initialize(connection), Err(StoreError::UnsupportedSchema)));
    }
    #[test]
    fn reopens_existing_journal() {
        let connection = Connection::open_in_memory().unwrap();
        let mut store = Store::initialize(connection).unwrap();
        let id = Id::parse("e1").unwrap();
        let item = observation(EventKind::InputRequested);
        store.record(&id,&item).unwrap();
        let mut reopened = Store::initialize(store.connection).unwrap();
        assert_eq!(reopened.record(&id,&item).unwrap(), Outcome::Duplicate);
        assert_eq!(reopened.sessions().unwrap()[0].status(), Status::Waiting);
    }
}
