//! 入库异步流水线（脚手架阶段仅定义类型，实现 TODO）：
//! 上传 → COS → 解析/OCR → 切块 → 脱敏 → LightRAG 建图（MQ 排队，前端查进度）。
//! 禁区 6：建图是逐 chunk 的 LLM 调用，只做增量插入，禁止重建索引。

/// 流水线阶段（顺序固定，供进度展示与状态机使用）。
pub const PIPELINE_STAGES: &[&str] = &["upload", "parse", "chunk", "sanitize", "index"];
