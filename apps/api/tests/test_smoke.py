"""冒烟测试：add_message → remember / ingest → recall → forget 全链路。

依赖：fastembed 本地模型（首次运行需下载权重）；数据库使用临时 SQLite 文件或临时 PostgreSQL 库。
服务端不做 LLM 抽取，事实与情景由调用方直接传入。
"""

import urllib.parse
import uuid

import pytest

from ahrimem import config, db, server


@pytest.fixture(autouse=True)
async def _isolate_db(monkeypatch, tmp_path):
    """SQLite 用临时库文件，PostgreSQL 用临时库，测试结束后清理。"""
    if not db.is_postgres():
        monkeypatch.setattr(config, "DATABASE_URL", f"sqlite:///{tmp_path}/test.db")
        yield
        await db.close()
        return

    import psycopg

    parts = urllib.parse.urlsplit(db._pg_dsn())
    admin_dsn = urllib.parse.urlunsplit(
        (parts.scheme, parts.netloc, "/postgres", "", "")
    )
    test_db = f"ahrimem_test_{uuid.uuid4().hex[:8]}"
    async with await psycopg.AsyncConnection.connect(
        admin_dsn, autocommit=True
    ) as admin:
        await admin.execute(f'CREATE DATABASE "{test_db}"')
    test_dsn = urllib.parse.urlunsplit(
        (parts.scheme, parts.netloc, f"/{test_db}", parts.query, "")
    )
    monkeypatch.setattr(config, "DATABASE_URL", test_dsn)
    try:
        yield
    finally:
        await db.close()
        async with await psycopg.AsyncConnection.connect(
            admin_dsn, autocommit=True
        ) as admin:
            await admin.execute(f'DROP DATABASE IF EXISTS "{test_db}"')


@pytest.mark.asyncio
async def test_smoke():
    session_id = f"test-{uuid.uuid4().hex[:8]}"
    content = "我喜欢靠窗的座位"

    # 1. add_message
    r = await server.ahri_add_message(session_id, "user", content)
    assert r["status"] == "ok"

    # 2. remember（带情景）
    r = await server.ahri_remember(session_id, content, ["旅行规划"])
    assert r["status"] == "stored"
    memory_id = r["memory_id"]
    assert "旅行规划" in r["scenarios"]

    # 3. 重复 remember → 已存在
    r = await server.ahri_remember(session_id, content)
    assert r["status"] == "exists"

    # 4. ingest 批量写入抽取结果
    r = await server.ahri_ingest(
        session_id, ["用户偏好靠窗座位", "用户计划下月去杭州"], ["旅行规划"]
    )
    assert r == {"stored": 2, "exists": 0}

    # 4.1 重复 ingest → 去重
    r = await server.ahri_ingest(session_id, ["用户偏好靠窗座位"], ["旅行规划"])
    assert r == {"stored": 0, "exists": 1}

    # 5. recall 能返回记忆
    r = await server.ahri_recall(session_id, content, top_k=5)
    assert len(r["memories"]) >= 1
    assert any(m["id"] == memory_id for m in r["memories"])

    # 5.1 list_scenarios 返回情景
    r = await server.ahri_list_scenarios(session_id)
    assert len(r["scenarios"]) >= 1
    assert any(s["description"] == "旅行规划" for s in r["scenarios"])

    # 6. forget 能删除
    r = await server.ahri_forget(session_id, memory_id=memory_id)
    assert r["deleted"] == 1

    await db.close()
