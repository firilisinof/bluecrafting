CREATE TABLE IF NOT EXISTS builds (
    id TEXT PRIMARY KEY NOT NULL,
    token TEXT NOT NULL,
    revision TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    width INTEGER NOT NULL,
    height INTEGER NOT NULL,
    depth INTEGER NOT NULL,
    checksum INTEGER NOT NULL,
    updated INTEGER NOT NULL,
    thumbnail BLOB
);
