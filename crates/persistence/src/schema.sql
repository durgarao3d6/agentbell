CREATE TABLE events (
    sequence INTEGER PRIMARY KEY AUTOINCREMENT,
    agent INTEGER NOT NULL CHECK(agent BETWEEN 1 AND 3),
    source INTEGER NOT NULL CHECK(source BETWEEN 1 AND 4),
    session_id TEXT NOT NULL CHECK(length(session_id) BETWEEN 1 AND 128),
    event_id TEXT NOT NULL CHECK(length(event_id) BETWEEN 1 AND 128),
    kind INTEGER NOT NULL CHECK(kind BETWEEN 1 AND 6),
    UNIQUE(agent, source, session_id, event_id)
) STRICT;
PRAGMA user_version=1;
