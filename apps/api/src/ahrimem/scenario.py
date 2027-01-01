"""情景匹配与记忆入库编排。

store_memory 是 ahri_remember 与 ahri_ingest 共用的入库路径：
去重 → embedding → 写 memories → 情景匹配挂关系。
事实与情景由调用方（dsh 插件）抽取后传入，服务端不再调用 LLM。
"""

import hashlib
import json
from collections.abc import Sequence

from . import config, db, embed


async def match_or_create(desc: str) -> tuple[int, str]:
    """匹配或新建一个情景。

    参数：desc 情景描述。
    返回：(scenario_id, description)。
    副作用：命中则 weight+1 并刷新 last_active_at；否则插入新情景。
    """
    emb = await embed.aembed(desc)
    rows = await db.search_vectors("scenarios", ("description",), emb, 1)
    if rows and rows[0][2] >= config.SCENARIO_MATCH_THRESHOLD:
        sid, existing_desc, _ = rows[0]
        await db.execute(
            f"UPDATE scenarios SET weight = weight + 1, last_active_at = {db.NOW_SQL} WHERE id = ?",
            (sid,),
        )
        return sid, existing_desc

    row = await db.fetchone(
        "INSERT INTO scenarios (description, embedding) VALUES (?, ?) RETURNING id",
        (desc, db.vec_value(emb)),
    )
    return row[0], desc


async def _touch_session_scenarios(session_id: str, scenario_ids: list[int]) -> None:
    """把新情景 id 合并进会话活跃情景列表（去重保序）。"""
    row = await db.fetchone(
        "SELECT active_scenario_ids FROM sessions WHERE id = ?", (session_id,)
    )
    existing = list(json.loads(row[0])) if row and row[0] else []
    merged = list(dict.fromkeys(existing + scenario_ids))
    await db.execute(
        f"""
        INSERT INTO sessions (id, active_scenario_ids, updated_at) VALUES (?, ?, {db.NOW_SQL})
        ON CONFLICT (id) DO UPDATE SET active_scenario_ids = excluded.active_scenario_ids,
                                       updated_at = {db.NOW_SQL}
        """,
        (session_id, json.dumps(merged)),
    )


async def store_memory(
    session_id: str,
    content: str,
    scenarios: Sequence[str] = (),
) -> dict:
    """存储一条记忆并做情景匹配（不做 LLM 抽取）。

    参数：
        session_id 会话 id；
        content 记忆内容；
        scenarios 调用方给出的情景描述列表。
    返回：{"status": "stored"|"exists", "memory_id": int, "scenarios": [str]}。
    副作用：写入 memories / scenarios / memory_scenarios / sessions。
    """
    h = hashlib.sha256(content.encode("utf-8")).hexdigest()

    row = await db.fetchone("SELECT id FROM memories WHERE content_hash = ?", (h,))
    if row is not None:
        return {"status": "exists", "memory_id": row[0], "scenarios": []}

    emb = await embed.aembed(content)
    row = await db.fetchone(
        """
        INSERT INTO memories (content, embedding, content_hash, source_session_id)
        VALUES (?, ?, ?, ?) RETURNING id
        """,
        (content, db.vec_value(emb), h, session_id),
    )
    memory_id = row[0]

    scenario_ids: list[int] = []
    scenario_descs: list[str] = []
    for desc in scenarios:
        sid, existing_desc = await match_or_create(desc)
        await db.execute(
            """
            INSERT INTO memory_scenarios (memory_id, scenario_id) VALUES (?, ?)
            ON CONFLICT DO NOTHING
            """,
            (memory_id, sid),
        )
        scenario_ids.append(sid)
        scenario_descs.append(existing_desc)

    if scenario_ids:
        await _touch_session_scenarios(session_id, scenario_ids)

    await db.commit()
    return {"status": "stored", "memory_id": memory_id, "scenarios": scenario_descs}
