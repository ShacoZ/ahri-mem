//! 图结构计算：社区检测、桥接节点、孤岛识别、跨快照演化分析。
//! 供“主动发现”流水线（cron）使用：候选产出后交 LLM 评审，经 SSE 推送前端。
#![forbid(unsafe_code)]

pub mod community;
pub mod evolution;
pub mod graph;
pub mod metrics;

pub use community::{label_propagation, Community, MAX_LPA_ITERATIONS};
pub use evolution::{diff, CommunityMove, EvolutionReport};
pub use graph::{Edge, Graph, GraphError, Node};
pub use metrics::{bridges, connected_components, islands};
