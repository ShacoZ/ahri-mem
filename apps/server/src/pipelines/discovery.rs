//! 主动发现流水线（脚手架阶段仅定义类型，实现 TODO）：
//! cron → 图结构计算（社区/桥接/孤岛/演化）→ LLM 评审候选 → SSE 推送前端，反馈回流。
//! 候选与推送文案出库前必须过脱敏管道（禁区 3）。

/// 图结构计算产出的候选发现。
#[derive(Debug, Clone)]
pub struct DiscoveryCandidate {
    pub id: String,
    pub kind: DiscoveryKind,
    pub summary: String,
    pub source_chunk_ids: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscoveryKind {
    Community,
    Bridge,
    Island,
    Evolution,
}

/// LLM 评审结论（评审调用必须走 mock:llm 或受控通道，禁区 9）。
#[derive(Debug, Clone)]
pub struct ReviewVerdict {
    pub candidate_id: String,
    pub approved: bool,
    pub reason: String,
}
