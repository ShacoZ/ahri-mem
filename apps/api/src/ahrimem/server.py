"""Ahri-Mem MCP 服务：通过 fastmcp 暴露 6 个工具。"""

import json

from fastmcp import FastMCP

from . import db, embed, recall, scenario

mcp = FastMCP("ahri-mem")


@mcp.tool()
async def ahri_add_message(session_id: str, role: str, content: str) -> dict:
    """采集原始对话，写入 messages 表（无 LLM 调用，<10ms）。

    参数：session_id 会话 id；role user/assistant/tool；content 消息内容。
    返回：{"status": "ok", "turn": int}。
    副作用：插入 messages。
    """
    user_count = await db.fetchval(
        "SELECT count(*) FROM messages WHERE session_id = ? AND role = 'user'",
        (session_id,),
    )
    if role == "user":
        turn = user_count + 1
    else:
        turn = user_count if user_count > 0 else 1

    await db.execute(
        "INSERT INTO messages (session_id, turn, role, content) VALUES (?, ?, ?, ?)",
        (session_id, turn, role, content),
    )
    await db.commit()
    return {"status": "ok", "turn": turn}


@mcp.tool()
async def ahri_remember(
    session_id: str, content: str, scenarios: list[str] | None = None
) -> dict:
    """显式写入一条记忆（embedding + 去重 + 情景匹配，不做 LLM 抽取）。

    参数：scenarios 可选，调用方给出的情景描述列表。
    返回：{"status": "stored"|"exists", "memory_id": int, "scenarios": [str]}。
    """
    return await scenario.store_memory(session_id, content, scenarios or ())


@mcp.tool()
async def ahri_ingest(
    session_id: str, facts: list[str], scenarios: list[str] | None = None
) -> dict:
    """写入调用方（如 dsh 插件）已抽取好的事实与情景，不做服务端 LLM 抽取。

    参数：facts 事实列表；scenarios 情景描述列表（同一批事实共用）。
    返回：{"stored": int, "exists": int}。
    """
    stored = 0
    exists = 0
    for fact in facts:
        content = fact.strip()
        if not content:
            continue
        r = await scenario.store_memory(session_id, content, scenarios or ())
        if r["status"] == "stored":
            stored += 1
        else:
            exists += 1
    return {"stored": stored, "exists": exists}


@mcp.tool()
async def ahri_recall(session_id: str, query: str = "", top_k: int = 5) -> dict:
    """双路召回记忆，融合打分取 top_k。

    返回：{"memories": [{"id","content","score"}], "scenarios": [str],
           "path": {"A": n, "B": m}}。
    """
    return await recall.recall(session_id, query, top_k)


@mcp.tool()
async def ahri_forget(session_id: str, memory_id: int = 0, text: str = "") -> dict:
    """删除记忆：memory_id>0 按 ID 删；否则按 text 相似度>0.9 删（最多 5 条）。

    返回：{"deleted": int}。
    """
    if memory_id > 0:
        deleted = await db.execute("DELETE FROM memories WHERE id = ?", (memory_id,))
    elif text:
        qemb = await embed.aembed(text)
        rows = await db.search_vectors("memories", (), qemb, 5)
        ids = [r[0] for r in rows if r[1] > 0.9]
        if ids:
            marks = ",".join("?" * len(ids))
            deleted = await db.execute(
                f"DELETE FROM memories WHERE id IN ({marks})", ids
            )
        else:
            deleted = 0
    else:
        deleted = 0
    await db.commit()
    return {"deleted": deleted}


@mcp.tool()
async def ahri_list_scenarios(session_id: str) -> dict:
    """返回会话活跃情景 + 全局 top-10 情景。

    返回：{"scenarios": [{"id","description","weight"}]}。
    """
    active: list[dict] = []
    row = await db.fetchone(
        "SELECT active_scenario_ids FROM sessions WHERE id = ?", (session_id,)
    )
    active_ids = list(json.loads(row[0])) if row and row[0] else []
    if active_ids:
        marks = ",".join("?" * len(active_ids))
        rows = await db.fetchall(
            f"SELECT id, description, weight FROM scenarios WHERE id IN ({marks})",
            active_ids,
        )
        active = [{"id": r[0], "description": r[1], "weight": r[2]} for r in rows]

    rows = await db.fetchall(
        "SELECT id, description, weight FROM scenarios ORDER BY weight DESC LIMIT 10"
    )
    seen = {s["id"] for s in active}
    top = [
        {"id": r[0], "description": r[1], "weight": r[2]}
        for r in rows
        if r[0] not in seen
    ]
    return {"scenarios": active + top}


if __name__ == "__main__":
    mcp.run()
