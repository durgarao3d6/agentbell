# schema.sql

A table is a collection of rows. INTEGER PRIMARY KEY AUTOINCREMENT allocates increasing durable sequence numbers. NOT NULL and CHECK constrain fields; UNIQUE prevents duplicate composite delivery identities. STRICT enforces SQLite types. user_version identifies the migration version. Rewrite the table and try inserting invalid enum codes and duplicate IDs in a scratch database. No raw payload or project path is stored. Future migrations must be transactional and tested against old databases.
