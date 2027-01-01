"""双路召回 + 融合排序。"""

import json
import time

from . import db, embed


async def _path_a(qemb: list[float], limit: int) -> list:
    """路径 A：query 向量直接对 memories 做余弦检索，返回候选行列表。"""
    return await db.search_vectors(
        "memories", ("content", "importance", "last_accessed_at"), qemb, limit
    )


async def _path_b(session_id: str, qemb: list[float]) -> tuple[dict, list[int]]:
    """路径 B：情景扩展圈出兄弟记忆。返回 (candidates, 命中情景 id 列表)。"""
    rows = await db.search_vectors("scenarios", (), qemb, 2)
    scenario_sim: dict[int, float] = {r[0]: r[1] for r in rows}

    row = await db.fetchone(
        "SELECT active_scenario_ids FROM sessions WHERE id = ?", (session_id,)
    )
    if row is not None and row[0]:
        for sid in json.loads(row[0]):
            scenario_sim.setdefault(sid, 0.0)

    if not scenario_sim:
        return {}, []

    candidates: dict[int, dict] = {}
    for sid in scenario_sim:
        mem_rows = await db.fetchall(
            """
            SELECT m.id, m.content, m.importance, m.last_accessed_at
            FROM memory_scenarios ms
            JOIN memories m ON m.id = ms.memory_id
            WHERE ms.scenario_id = ?
            ORDER BY m.importance DESC
            LIMIT 5
            """,
            (sid,),
        )
        for r in mem_rows:
            mid, content, importance, last_accessed = r
            # 路径 B 记忆的余弦相似度用所属情景的相似度近似（v0.1 简化决策）
            prev_sim = candidates.get(mid, {}).get("sim", 0.0)
            candidates[mid] = {
                "content": content,
                "importance": importance,
                "last_accessed_at": last_accessed,
                "sim": max(scenario_sim[sid], prev_sim),
            }
    return candidates, list(scenario_sim.keys())


async def recall(session_id: str, query: str, top_k: int) -> dict:
    """双路召回：路径 A 实时检索 + 路径 B 情景扩展，融合打分取 top_k。

    返回：{"memories": [{"id","content","score"}], "scenarios": [str],
           "path": {"A": n, "B": m}}。
    副作用：更新命中记忆的 last_accessed_at。
    """
    if not query:
        query = await db.fetchval(
            """
            SELECT content FROM messages
            WHERE session_id = ? AND role = 'user'
            ORDER BY turn DESC, id DESC LIMIT 1
            """,
            (session_id,),
        )
        if not query:
            return {"memories": [], "scenarios": [], "path": {"A": 0, "B": 0}}

    qemb = await embed.aembed(query)

    a_rows = await _path_a(qemb, top_k * 2)
    b_candidates, scenario_ids = await _path_b(session_id, qemb)

    merged: dict[int, dict] = {}
    for r in a_rows:
        mid, content, importance, last_accessed, sim = r
        merged[mid] = {
            "content": content,
            "importance": float(importance) if importance is not None else 1.0,
            "last_accessed_at": last_accessed,
            "sim": sim,
        }
    for mid, info in b_candidates.items():
        if mid in merged:
            merged[mid]["sim"] = max(merged[mid]["sim"], info["sim"])
        else:
            merged[mid] = {
                "content": info["content"],
                "importance": float(info["importance"])
                if info["importance"] is not None
                else 1.0,
                "last_accessed_at": info["last_accessed_at"],
                "sim": info["sim"],
            }

    now = time.time()
    scored = []
    for mid, info in merged.items():
        age = max(0.0, now - float(info["last_accessed_at"]))
        recency = 1.0 / (1.0 + age / 86400.0)  # 1 天内衰减到 0.5
        importance_norm = min(info["importance"], 2.0) / 2.0
        score = 0.6 * info["sim"] + 0.25 * recency + 0.15 * importance_norm
        scored.append({"id": mid, "content": info["content"], "score": round(score, 4)})

    scored.sort(key=lambda x: x["score"], reverse=True)
    top = scored[:top_k]

    hit_ids = [m["id"] for m in top]
    if hit_ids:
        marks = ",".join("?" * len(hit_ids))
        await db.execute(
            f"UPDATE memories SET last_accessed_at = {db.NOW_SQL} WHERE id IN ({marks})",
            hit_ids,
        )

    scenario_descs: list[str] = []
    if scenario_ids:
        marks = ",".join("?" * len(scenario_ids))
        rows = await db.fetchall(
            f"SELECT description FROM scenarios WHERE id IN ({marks})", scenario_ids
        )
        scenario_descs = [r[0] for r in rows]

    return {
        "memories": top,
        "scenarios": scenario_descs,
        "path": {"A": len(a_rows), "B": len(b_candidates)},
    }
