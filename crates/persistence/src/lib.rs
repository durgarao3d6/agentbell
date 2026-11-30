//! Durable bounded event journal. The caller owns path security and authentication.
use agentbell_adapters::Observation;
use agentbell_domain::{
    event::{Agent, Event, EventKind, Id, SessionKey, Source},
    session::{reduce, Session},
};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use std::{collections::BTreeMap, path::Path, time::Duration};

const MAX_EVENTS: i64 = 10_000;
const MAX_SESSIONS: usize = 1_000;

#[derive(Debug)]
pub enum StoreError {
    Database(rusqlite::Error),
    UnsupportedSchema,
    CorruptJournal,
    Conflict,
    Capacity,
    InvalidNotificationSettings,
}
impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(error)
    }
}
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Recorded,
    Duplicate,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct NotificationBatch {
    pub input: u32,
    pub errors: u32,
    pub stops: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NotificationSettings {
    pub input: bool,
    pub errors: bool,
    pub stops: bool,
    pub quiet_hours: Option<QuietHours>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuietHours {
    start: u16,
    end: u16,
}

impl QuietHours {
    pub fn new(start: u16, end: u16) -> Result<Self, StoreError> {
        if start >= 1440 || end >= 1440 || start == end {
            return Err(StoreError::InvalidNotificationSettings);
        }
        Ok(Self { start, end })
    }

    pub fn minutes(self) -> (u16, u16) {
        (self.start, self.end)
    }

    fn contains(self, minute: u16) -> bool {
        if self.start < self.end {
            (self.start..self.end).contains(&minute)
        } else {
            minute >= self.start || minute < self.end
        }
    }
}

pub struct Store {
    connection: Connection,
}

fn agent_code(a: Agent) -> i64 {
    match a {
        Agent::Antigravity => 1,
        Agent::Codex => 2,
        Agent::Claude => 3,
    }
}
fn source_code(s: Source) -> i64 {
    match s {
        Source::Desktop => 1,
        Source::Cli => 2,
        Source::VsCode => 3,
        Source::Unknown => 4,
    }
}
fn kind_code(k: EventKind) -> i64 {
    match k {
        EventKind::Discovered => 1,
        EventKind::TurnStarted => 2,
        EventKind::TurnFinished => 3,
        EventKind::InputRequested => 4,
        EventKind::ErrorReported => 5,
        EventKind::Ended => 6,
    }
}
fn decode(
    a: i64,
    s: i64,
    k: i64,
    session: String,
    id: String,
    seq: i64,
) -> Result<Event, StoreError> {
    let agent = match a {
        1 => Agent::Antigravity,
        2 => Agent::Codex,
        3 => Agent::Claude,
        _ => return Err(StoreError::CorruptJournal),
    };
    let source = match s {
        1 => Source::Desktop,
        2 => Source::Cli,
        3 => Source::VsCode,
        4 => Source::Unknown,
        _ => return Err(StoreError::CorruptJournal),
    };
    let kind = match k {
        1 => EventKind::Discovered,
        2 => EventKind::TurnStarted,
        3 => EventKind::TurnFinished,
        4 => EventKind::InputRequested,
        5 => EventKind::ErrorReported,
        6 => EventKind::Ended,
        _ => return Err(StoreError::CorruptJournal),
    };
    Ok(Event {
        key: SessionKey {
            agent,
            source,
            id: Id::parse(&session).map_err(|_| StoreError::CorruptJournal)?,
        },
        id: Id::parse(&id).map_err(|_| StoreError::CorruptJournal)?,
        sequence: u64::try_from(seq).map_err(|_| StoreError::CorruptJournal)?,
        kind,
    })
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
        if !(0..=3).contains(&version) {
            return Err(StoreError::UnsupportedSchema);
        }
        if version == 0 {
            tx.execute_batch(include_str!("schema.sql"))?;
        }
        if version < 2 {
            tx.execute_batch(include_str!("notification_cursor.sql"))?;
        }
        if version < 3 {
            tx.execute_batch(include_str!("notification_preferences.sql"))?;
        }
        tx.commit()?;
        Ok(Self { connection })
    }

    /// One transaction serializes duplicate checks, capacity checks and insertion.
    pub fn record(&mut self, id: &Id, observation: &Observation) -> Result<Outcome, StoreError> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let a = agent_code(observation.key.agent);
        let s = source_code(observation.key.source);
        let session = observation.key.id.as_str();
        let k = kind_code(observation.kind);
        let existing: Option<i64> = tx.query_row(
            "SELECT kind FROM events WHERE agent=?1 AND source=?2 AND session_id=?3 AND event_id=?4",
            params![a,s,session,id.as_str()], |r| r.get(0)).optional()?;
        if let Some(old) = existing {
            return if old == k {
                Ok(Outcome::Duplicate)
            } else {
                Err(StoreError::Conflict)
            };
        }
        let count: i64 = tx.query_row("SELECT count(*) FROM events", [], |r| r.get(0))?;
        if count >= MAX_EVENTS {
            return Err(StoreError::Capacity);
        }
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM events WHERE agent=?1 AND source=?2 AND session_id=?3)",
            params![a, s, session],
            |r| r.get(0),
        )?;
        if !exists {
            let count: i64 = tx.query_row(
                "SELECT count(*) FROM (SELECT DISTINCT agent,source,session_id FROM events)",
                [],
                |r| r.get(0),
            )?;
            if count >= MAX_SESSIONS as i64 {
                return Err(StoreError::Capacity);
            }
        }
        tx.execute(
            "INSERT INTO events(agent,source,session_id,event_id,kind) VALUES (?1,?2,?3,?4,?5)",
            params![a, s, session, id.as_str(), k],
        )?;
        tx.commit()?;
        Ok(Outcome::Recorded)
    }

    pub fn notification_settings(&self) -> Result<NotificationSettings, StoreError> {
        Self::read_notification_settings(&self.connection)
    }

    fn read_notification_settings(
        connection: &Connection,
    ) -> Result<NotificationSettings, StoreError> {
        let (input, errors, stops, start, end) = connection.query_row(
            "SELECT input_enabled, errors_enabled, stops_enabled, quiet_start, quiet_end
             FROM notification_preferences WHERE id=1",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )?;
        let quiet_hours = match (start, end) {
            (None, None) => None,
            (Some(start), Some(end)) => Some(QuietHours::new(start, end)?),
            _ => return Err(StoreError::InvalidNotificationSettings),
        };
        Ok(NotificationSettings {
            input,
            errors,
            stops,
            quiet_hours,
        })
    }

    pub fn save_notification_settings(
        &self,
        settings: NotificationSettings,
    ) -> Result<(), StoreError> {
        let (start, end) = settings
            .quiet_hours
            .map_or((None, None), |quiet| (Some(quiet.start), Some(quiet.end)));
        let changed = self.connection.execute(
            "UPDATE notification_preferences SET input_enabled=?1, errors_enabled=?2,
             stops_enabled=?3, quiet_start=?4, quiet_end=?5 WHERE id=1",
            params![settings.input, settings.errors, settings.stops, start, end],
        )?;
        if changed != 1 {
            return Err(StoreError::CorruptJournal);
        }
        Ok(())
    }

    /// Consume a verified batch according to preferences and the caller's current
    /// local wall-clock minute. Quiet or disabled events are not replayed.
    pub fn claim_enabled_notifications(
        &mut self,
        verified: bool,
        local_minute: u16,
    ) -> Result<NotificationBatch, StoreError> {
        if local_minute >= 1440 {
            return Err(StoreError::InvalidNotificationSettings);
        }
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let settings = Self::read_notification_settings(&tx)?;
        let batch = Self::claim_batch(&tx)?;
        tx.commit()?;
        if !verified
            || settings
                .quiet_hours
                .is_some_and(|quiet| quiet.contains(local_minute))
        {
            return Ok(NotificationBatch::default());
        }
        Ok(NotificationBatch {
            input: if settings.input { batch.input } else { 0 },
            errors: if settings.errors { batch.errors } else { 0 },
            stops: if settings.stops { batch.stops } else { 0 },
        })
    }

    /// Claim one aggregate batch before delivery. A crash after commit may lose
    /// the batch. The first claim silently baselines the existing journal.
    pub fn claim_notification_batch(&mut self) -> Result<NotificationBatch, StoreError> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let batch = Self::claim_batch(&tx)?;
        tx.commit()?;
        Ok(batch)
    }

    fn claim_batch(tx: &rusqlite::Transaction<'_>) -> Result<NotificationBatch, StoreError> {
        let cursor = tx
            .query_row(
                "SELECT sequence FROM notification_cursor WHERE id=1",
                [],
                |row| row.get::<_, i64>(0),
            )
            .optional()?;
        let Some(cursor) = cursor else {
            tx.execute(
                "INSERT INTO notification_cursor(id, sequence) SELECT 1, COALESCE(MAX(sequence), 0) FROM events", [],
            )?;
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
            tx.execute(
                "UPDATE notification_cursor SET sequence=?1 WHERE id=1",
                [last],
            )?;
        }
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
            if count > MAX_EVENTS {
                return Err(StoreError::Capacity);
            }
            let event = decode(
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
            )?;
            let next =
                reduce(sessions.get(&event.key), &event).map_err(|_| StoreError::CorruptJournal)?;
            sessions.insert(event.key, next);
            if sessions.len() > MAX_SESSIONS {
                return Err(StoreError::Capacity);
            }
        }
        Ok(sessions.into_values().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agentbell_domain::session::Status;
    fn observation(kind: EventKind) -> Observation {
        Observation {
            key: SessionKey {
                agent: Agent::Codex,
                source: Source::Cli,
                id: Id::parse("s1").unwrap(),
            },
            kind,
        }
    }
    #[test]
    fn settings_persist_and_quiet_hours_do_not_replay() {
        let store = Store::initialize(Connection::open_in_memory().unwrap()).unwrap();
        assert_eq!(
            store.notification_settings().unwrap(),
            NotificationSettings::default()
        );
        let settings = NotificationSettings {
            input: true,
            quiet_hours: Some(QuietHours::new(22 * 60, 7 * 60).unwrap()),
            ..NotificationSettings::default()
        };
        store.save_notification_settings(settings).unwrap();
        let mut store = Store::initialize(store.connection).unwrap();
        assert_eq!(store.notification_settings().unwrap(), settings);
        store.claim_enabled_notifications(true, 22 * 60).unwrap();
        for (index, minute, verified, expected) in [
            (0, 22 * 60, true, 0),
            (1, 0, true, 0),
            (2, 7 * 60, false, 0),
            (3, 7 * 60, true, 1),
            (4, 12 * 60, true, 1),
        ] {
            store
                .record(
                    &Id::parse(&format!("input-{index}")).unwrap(),
                    &observation(EventKind::InputRequested),
                )
                .unwrap();
            store
                .record(
                    &Id::parse(&format!("stop-{index}")).unwrap(),
                    &observation(EventKind::TurnFinished),
                )
                .unwrap();
            let batch = store.claim_enabled_notifications(verified, minute).unwrap();
            assert_eq!(batch.input, expected);
            assert_eq!(batch.stops, 0);
        }
        assert_eq!(
            store.claim_enabled_notifications(true, 7 * 60).unwrap(),
            NotificationBatch::default()
        );
        assert!(QuietHours::new(90, 90).is_err());
        assert!(QuietHours::new(0, 1440).is_err());
        let daytime = QuietHours::new(60, 120).unwrap();
        assert!(daytime.contains(60));
        assert!(!daytime.contains(120));
    }

    #[test]
    fn notification_cursor_migrates_baselines_and_survives_reopen() {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .execute_batch(include_str!("schema.sql"))
            .unwrap();
        connection.execute("INSERT INTO events(agent,source,session_id,event_id,kind) VALUES (2,2,'s1','historical',4)", []).unwrap();
        let mut store = Store::initialize(connection).unwrap();
        assert_eq!(
            store.claim_notification_batch().unwrap(),
            NotificationBatch::default()
        );
        for (id, kind) in [
            ("input", EventKind::InputRequested),
            ("stop", EventKind::TurnFinished),
            ("start", EventKind::TurnStarted),
        ] {
            store
                .record(&Id::parse(id).unwrap(), &observation(kind))
                .unwrap();
        }
        assert_eq!(
            store.claim_notification_batch().unwrap(),
            NotificationBatch {
                input: 1,
                stops: 1,
                errors: 0
            }
        );
        let mut reopened = Store::initialize(store.connection).unwrap();
        assert_eq!(
            reopened.claim_notification_batch().unwrap(),
            NotificationBatch::default()
        );
    }

    #[test]
    fn notification_claim_is_bounded_and_deduplicates_retries() {
        let mut store = Store::initialize(Connection::open_in_memory().unwrap()).unwrap();
        assert_eq!(
            store.claim_notification_batch().unwrap(),
            NotificationBatch::default()
        );
        let item = observation(EventKind::ErrorReported);
        for index in 0..129 {
            let id = Id::parse(&format!("error-{index}")).unwrap();
            assert_eq!(store.record(&id, &item).unwrap(), Outcome::Recorded);
            assert_eq!(store.record(&id, &item).unwrap(), Outcome::Duplicate);
        }
        assert_eq!(store.claim_notification_batch().unwrap().errors, 128);
        assert_eq!(store.claim_notification_batch().unwrap().errors, 1);
        assert_eq!(
            store.claim_notification_batch().unwrap(),
            NotificationBatch::default()
        );
    }

    #[test]
    fn records_deduplicates_and_replays() {
        let mut store = Store::initialize(Connection::open_in_memory().unwrap()).unwrap();
        let id = Id::parse("e1").unwrap();
        let started = observation(EventKind::TurnStarted);
        assert_eq!(store.record(&id, &started).unwrap(), Outcome::Recorded);
        assert_eq!(store.record(&id, &started).unwrap(), Outcome::Duplicate);
        assert!(matches!(
            store.record(&id, &observation(EventKind::Ended)),
            Err(StoreError::Conflict)
        ));
        store
            .record(
                &Id::parse("e2").unwrap(),
                &observation(EventKind::TurnFinished),
            )
            .unwrap();
        assert_eq!(store.sessions().unwrap()[0].status(), Status::Ready);
    }
    #[test]
    fn rejects_unknown_schema() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch("PRAGMA user_version=99").unwrap();
        assert!(matches!(
            Store::initialize(connection),
            Err(StoreError::UnsupportedSchema)
        ));
    }
    #[test]
    fn reopens_existing_journal() {
        let connection = Connection::open_in_memory().unwrap();
        let mut store = Store::initialize(connection).unwrap();
        let id = Id::parse("e1").unwrap();
        let item = observation(EventKind::InputRequested);
        store.record(&id, &item).unwrap();
        let mut reopened = Store::initialize(store.connection).unwrap();
        assert_eq!(reopened.record(&id, &item).unwrap(), Outcome::Duplicate);
        assert_eq!(reopened.sessions().unwrap()[0].status(), Status::Waiting);
    }
}
