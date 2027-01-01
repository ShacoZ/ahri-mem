-- SQLite 建表（首次连接时自动执行；库文件默认位于运行目录 ahrimem.db）
-- 时间字段统一存 Unix 时间戳（秒，浮点）；向量以 float32 BLOB 存储。

CREATE TABLE IF NOT EXISTS messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    turn INTEGER NOT NULL,
    role TEXT NOT NULL,              -- user / assistant / tool
    content TEXT NOT NULL,
    created_at REAL NOT NULL DEFAULT ((julianday('now') - 2440587.5) * 86400.0)
);

CREATE TABLE IF NOT EXISTS memories (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    content TEXT NOT NULL,
    embedding BLOB NOT NULL,
    content_hash TEXT UNIQUE,
    source_session_id TEXT,
    importance REAL DEFAULT 1.0,
    last_accessed_at REAL NOT NULL DEFAULT ((julianday('now') - 2440587.5) * 86400.0),
    created_at REAL NOT NULL DEFAULT ((julianday('now') - 2440587.5) * 86400.0)
);

CREATE TABLE IF NOT EXISTS scenarios (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    description TEXT NOT NULL,
    embedding BLOB NOT NULL,
    weight REAL DEFAULT 1.0,
    created_at REAL NOT NULL DEFAULT ((julianday('now') - 2440587.5) * 86400.0),
    last_active_at REAL NOT NULL DEFAULT ((julianday('now') - 2440587.5) * 86400.0)
);

CREATE TABLE IF NOT EXISTS memory_scenarios (
    memory_id INTEGER REFERENCES memories(id) ON DELETE CASCADE,
    scenario_id INTEGER REFERENCES scenarios(id) ON DELETE CASCADE,
    PRIMARY KEY (memory_id, scenario_id)
);

CREATE TABLE IF NOT EXISTS sessions (
    id TEXT PRIMARY KEY,
    active_scenario_ids TEXT DEFAULT '[]',
    updated_at REAL NOT NULL DEFAULT ((julianday('now') - 2440587.5) * 86400.0)
);

CREATE TABLE IF NOT EXISTS meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_messages_session_turn ON messages (session_id, turn);
