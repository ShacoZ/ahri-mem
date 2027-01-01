"""数据库连接、建表与向量检索（支持 SQLite 与 PostgreSQL + pgvector）。

由 DATABASE_URL 的协议自动区分后端：
- sqlite:///ahrimem.db（默认）：库文件建在当前运行目录，路径相对运行目录解析，
  向量以 float32 BLOB 存储，余弦相似度在进程内计算；
- postgresql://user:pass@host/db：连接 PostgreSQL，向量存 vector 列，余弦检索走 pgvector。

两套后端共用同一套 SQL：占位符统一写 ?（PG 侧自动转换为 %s），
时间戳统一为 Unix 秒浮点，单连接 + 进程内 asyncio.Lock 串行化。
"""

import asyncio
import math
import sqlite3
import struct
from pathlib import Path

from . import config

# 建表脚本位于项目根（apps/api/），从本文件向上三级定位。
_BASE = Path(__file__).resolve().parents[2]
_INIT_SQLITE = _BASE / "init.sql"
_INIT_POSTGRES = _BASE / "init_pg.sql"

_PG_PREFIXES = ("postgres://", "postgresql://", "postgresql+psycopg://")

if config.DATABASE_URL.startswith(_PG_PREFIXES):
    _postgres = True
elif config.DATABASE_URL.startswith("sqlite://"):
    _postgres = False
else:
    raise ValueError(
        f"不支持的 DATABASE_URL：{config.DATABASE_URL}（需以 sqlite:// 或 postgresql:// 开头）"
    )

# 当前 Unix 时间戳（秒，浮点）。
NOW_SQL = (
    "EXTRACT(EPOCH FROM now())"
    if _postgres
    else "(julianday('now') - 2440587.5) * 86400.0"
)

_conn = None
_lock = asyncio.Lock()


def is_postgres() -> bool:
    """当前是否使用 PostgreSQL 后端。"""
    return _postgres


def db_path() -> Path:
    """SQLite 库文件路径：sqlite:///相对路径（按运行目录解析）或 sqlite:////绝对路径。"""
    rest = config.DATABASE_URL[len("sqlite://") :]
    if not rest.startswith("/"):
        raise ValueError(
            f"SQLite 连接串需形如 sqlite:///ahrimem.db：{config.DATABASE_URL}"
        )
    p = Path(rest[1:])
    return p if p.is_absolute() else Path.cwd() / p


def _pg_dsn() -> str:
    """psycopg 可识别的连接串（去掉 +psycopg 驱动后缀）。"""
    return config.DATABASE_URL.replace("postgresql+psycopg://", "postgresql://")


def _sql(sql: str) -> str:
    """把通用 SQL 的 ? 占位符转换为当前后端的占位符。"""
    return sql.replace("?", "%s") if _postgres else sql


def vec_text(embedding: list[float]) -> str:
    """把 float 向量转成 pgvector 文本格式。"""
    return "[" + ",".join(map(str, embedding)) + "]"


def vec_value(embedding: list[float]):
    """把向量转成存储参数：SQLite 用 float32 BLOB，PG 用 pgvector 文本。"""
    if _postgres:
        return vec_text(embedding)
    return struct.pack(f"<{len(embedding)}f", *embedding)


def blob_vec(blob: bytes) -> tuple[float, ...]:
    """把 SQLite 中的 float32 BLOB 解包回向量。"""
    return struct.unpack(f"<{len(blob) // 4}f", blob)


def cosine(a, b) -> float:
    """余弦相似度；任一向量为零向量时返回 0。"""
    dot = sum(x * y for x, y in zip(a, b))
    na = math.sqrt(sum(x * x for x in a))
    nb = math.sqrt(sum(y * y for y in b))
    if na == 0 or nb == 0:
        return 0.0
    return dot / (na * nb)


def _dim_mismatch_error(stored: str) -> RuntimeError:
    """已存向量维度与当前 EMBED_DIM 不一致时的错误。"""
    return RuntimeError(
        f"数据库已存向量维度为 {stored}，当前 EMBED_DIM={config.EMBED_DIM} 不匹配；"
        "换模型后请删除旧库（SQLite 删 ahrimem.db / PG 重建向量表）再启动"
    )


async def get_conn():
    """获取惰性初始化的全局连接；首次调用时建表并校验向量维度。"""
    global _conn
    if _conn is None:
        if _postgres:
            import psycopg

            conn = await psycopg.AsyncConnection.connect(_pg_dsn(), autocommit=True)
            init_sql = _INIT_POSTGRES.read_text(encoding="utf-8").replace(
                "{EMBED_DIM}", str(config.EMBED_DIM)
            )
            await conn.execute(init_sql)
            cur = await conn.execute("SELECT value FROM meta WHERE key = %s", ("embed_dim",))
            row = await cur.fetchone()
            if row is not None and row[0] != str(config.EMBED_DIM):
                await conn.close()
                raise _dim_mismatch_error(row[0])
            if row is None:
                await conn.execute(
                    "INSERT INTO meta (key, value) VALUES (%s, %s)",
                    ("embed_dim", str(config.EMBED_DIM)),
                )
            _conn = conn
        else:
            path = db_path()
            path.parent.mkdir(parents=True, exist_ok=True)
            conn = sqlite3.connect(path, isolation_level=None)
            conn.execute("PRAGMA journal_mode=WAL")
            conn.execute("PRAGMA foreign_keys=ON")
            conn.executescript(_INIT_SQLITE.read_text(encoding="utf-8"))
            row = conn.execute(
                "SELECT value FROM meta WHERE key = 'embed_dim'"
            ).fetchone()
            if row is not None and row[0] != str(config.EMBED_DIM):
                conn.close()
                raise _dim_mismatch_error(row[0])
            if row is None:
                conn.execute(
                    "INSERT INTO meta (key, value) VALUES ('embed_dim', ?)",
                    (str(config.EMBED_DIM),),
                )
            _conn = conn
    return _conn


async def _run(sql: str, params):
    """在当前连接上执行一次 SQL（调用方需持有 _lock）。"""
    conn = await get_conn()
    if _postgres:
        return await conn.execute(_sql(sql), params if params is not None else None)
    return conn.execute(_sql(sql), params if params is not None else ())


async def execute(sql: str, params=None) -> int:
    """执行 SQL，返回影响行数。"""
    async with _lock:
        cur = await _run(sql, params)
        return cur.rowcount


async def fetchone(sql: str, params=None):
    """执行查询，返回单行（无结果则 None）。"""
    async with _lock:
        cur = await _run(sql, params)
        return await cur.fetchone() if _postgres else cur.fetchone()


async def fetchall(sql: str, params=None) -> list:
    """执行查询，返回全部行。"""
    async with _lock:
        cur = await _run(sql, params)
        return await cur.fetchall() if _postgres else cur.fetchall()


async def fetchval(sql: str, params=None):
    """执行查询，返回第一行第一列（无结果则 None）。"""
    row = await fetchone(sql, params)
    return row[0] if row is not None else None


async def search_vectors(
    table: str,
    columns: tuple[str, ...],
    qemb: list[float],
    limit: int,
    where: str = "",
    params: tuple | list = (),
) -> list:
    """对 table.embedding 做余弦检索。

    参数：table 表名；columns 需要一并返回的列；
          qemb 查询向量；limit 返回条数；where 可选的 SQL 过滤子句；params 过滤参数。
    返回：[(id, *columns, sim), ...]，按 sim 降序，最多 limit 条。
    """
    cols = f", {', '.join(columns)}" if columns else ""
    if _postgres:
        rows = await fetchall(
            f"""
            SELECT id{cols}, 1 - (embedding <=> ?::vector) AS sim
            FROM {table} {where}
            ORDER BY sim DESC
            LIMIT ?
            """,
            [vec_text(qemb), *params, limit],
        )
        return [tuple(r) for r in rows]

    rows = await fetchall(f"SELECT id, embedding{cols} FROM {table} {where}", params)
    scored = [(*r[:1], *r[2:], cosine(qemb, blob_vec(r[1]))) for r in rows]
    scored.sort(key=lambda r: r[-1], reverse=True)
    return scored[:limit]


async def commit() -> None:
    """兼容旧调用：连接为自动提交模式，无需显式提交。"""
    return None


async def close() -> None:
    """关闭全局连接（测试/退出时使用）。"""
    global _conn
    if _conn is not None:
        if _postgres:
            await _conn.close()
        else:
            _conn.close()
        _conn = None
