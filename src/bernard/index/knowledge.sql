CREATE TABLE IF NOT EXISTS knowledge.revisions(
 revision INTEGER PRIMARY KEY,
 flow TEXT NOT NULL,
 parent INTEGER NOT NULL,
 checkout TEXT NOT NULL,
 author TEXT NOT NULL,
 head TEXT,
 payload TEXT NOT NULL,
 anchors TEXT NOT NULL,
 created INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE TABLE IF NOT EXISTS knowledge.pins(
 checkout TEXT NOT NULL,flow TEXT NOT NULL,revision INTEGER NOT NULL,
 PRIMARY KEY(checkout,flow)
);
CREATE TABLE IF NOT EXISTS knowledge.shared(flow TEXT PRIMARY KEY,revision INTEGER NOT NULL);
CREATE TEMP TABLE fingerprints(path TEXT PRIMARY KEY,digest TEXT NOT NULL);
