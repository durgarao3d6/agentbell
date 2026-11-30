CREATE TABLE notification_preferences (
    id INTEGER PRIMARY KEY CHECK(id = 1),
    input_enabled INTEGER NOT NULL CHECK(input_enabled IN (0, 1)),
    errors_enabled INTEGER NOT NULL CHECK(errors_enabled IN (0, 1)),
    stops_enabled INTEGER NOT NULL CHECK(stops_enabled IN (0, 1)),
    quiet_start INTEGER,
    quiet_end INTEGER,
    CHECK(
        (quiet_start IS NULL AND quiet_end IS NULL)
        OR (quiet_start IS NOT NULL AND quiet_end IS NOT NULL
            AND quiet_start BETWEEN 0 AND 1439 AND quiet_end BETWEEN 0 AND 1439
            AND quiet_start <> quiet_end)
    )
) STRICT;
INSERT INTO notification_preferences VALUES (1, 0, 0, 0, NULL, NULL);
PRAGMA user_version=3;
