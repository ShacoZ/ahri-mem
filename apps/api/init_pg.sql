-- PostgreSQL + pgvector 建表（DATABASE_URL 为 postgresql:// 时首次连接自动执行）
-- 时间字段统一存 Unix 时间戳（秒，浮点）；向量存 vector({EMBED_DIM})。

CREATE EXTENSION IF NOT EXISTS vector;

CREATE TABLE IF NOT EXISTS messages (
    id BIGSERIAL PRIMARY KEY,
    session_id TEXT NOT NULL,
    turn INTEGER NOT NULL,
    role TEXT NOT NULL,              -- user / assistant / tool
    content TEXT NOT NULL,
    created_at DOUBLE PRECISION NOT NULL DEFAULT EXTRACT(EPOCH FROM now())
);

CREATE TABLE IF NOT EXISTS memories (
    id BIGSERIAL PRIMARY KEY,
    content TEXT NOT NULL,
    embedding vector({EMBED_DIM}) NOT NULL,
    content_hash TEXT UNIQUE,
    source_session_id TEXT,
    importance REAL DEFAULT 1.0,
    last_accessed_at DOUBLE PRECISION NOT NULL DEFAULT EXTRACT(EPOCH FROM now()),
    created_at DOUBLE PRECISION NOT NULL DEFAULT EXTRACT(EPOCH FROM now())
);

CREATE TABLE IF NOT EXISTS scenarios (
    id BIGSERIAL PRIMARY KEY,
    description TEXT NOT NULL,
    embedding vector({EMBED_DIM}) NOT NULL,
    weight REAL DEFAULT 1.0,
    created_at DOUBLE PRECISION NOT NULL DEFAULT EXTRACT(EPOCH FROM now()),
    last_active_at DOUBLE PRECISION NOT NULL DEFAULT EXTRACT(EPOCH FROM now())
);

CREATE TABLE IF NOT EXISTS memory_scenarios (
    memory_id BIGINT REFERENCES memories(id) ON DELETE CASCADE,
    scenario_id BIGINT REFERENCES scenarios(id) ON DELETE CASCADE,
    PRIMARY KEY (memory_id, scenario_id)
);

CREATE TABLE IF NOT EXISTS sessions (
    id TEXT PRIMARY KEY,
    active_scenario_ids TEXT DEFAULT '[]',
    updated_at DOUBLE PRECISION NOT NULL DEFAULT EXTRACT(EPOCH FROM now())
);

CREATE TABLE IF NOT EXISTS meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_messages_session_turn ON messages (session_id, turn);
CREATE INDEX IF NOT EXISTS idx_memories_hnsw ON memories USING hnsw (embedding vector_cosine_ops);
CREATE INDEX IF NOT EXISTS idx_scenarios_hnsw ON scenarios USING hnsw (embedding vector_cosine_ops);
