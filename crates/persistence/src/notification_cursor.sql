CREATE TABLE notification_cursor (
    id INTEGER PRIMARY KEY CHECK(id = 1),
    sequence INTEGER NOT NULL CHECK(sequence >= 0)
) STRICT;
PRAGMA user_version=2;
