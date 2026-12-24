use crate::types::{Chunk, InsertOutcome, Query, RetrievalError, RetrievalHit};
use crate::Retriever;
use async_trait::async_trait;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::sync::RwLock;

/// LightRAG server 的连接配置（服务只允许部署在内网/本机）。
#[derive(Debug, Clone)]
pub struct LightragConfig {
    pub endpoint: String,
    pub workspace: String,
}

/// LightRAG server 的 HTTP 封装。脚手架阶段只定义契约；
/// HTTP 调用待接入（保持 `Retriever` trait 不变，调用方无感）。
#[derive(Debug, Clone)]
pub struct LightragClient {
    config: LightragConfig,
}

impl LightragClient {
    pub fn new(config: LightragConfig) -> Self {
        Self { config }
    }
}

#[async_trait]
impl Retriever for LightragClient {
    async fn insert_chunk(&self, _chunk: &Chunk) -> Result<InsertOutcome, RetrievalError> {
        Err(RetrievalError::NotConfigured(format!(
            "LightRAG HTTP 客户端未接入（endpoint={}, workspace={}）",
            self.config.endpoint, self.config.workspace
        )))
    }

    async fn search(&self, _query: &Query) -> Result<Vec<RetrievalHit>, RetrievalError> {
        Err(RetrievalError::NotConfigured(format!(
            "LightRAG HTTP 客户端未接入（endpoint={}, workspace={}）",
            self.config.endpoint, self.config.workspace
        )))
    }
}

/// 内存 mock：开发/测试用（配合 `pnpm mock:llm`），禁止在测试里打真实模型 API（禁区 9）。
#[derive(Debug, Default)]
pub struct MockRetriever {
    chunks: RwLock<Vec<Chunk>>,
}

impl MockRetriever {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_chunks(chunks: Vec<Chunk>) -> Self {
        Self {
            chunks: RwLock::new(chunks),
        }
    }

    /// 脚手架种子数据（含可被脱敏管道命中的示例敏感信息）。
    pub fn with_seed_chunks() -> Self {
        Self::with_chunks(vec![
            Chunk {
                id: "seed-001".into(),
                text: "知识图谱的社区检测常用标签传播算法，可用于发现资料簇。".into(),
                metadata: BTreeMap::new(),
            },
            Chunk {
                id: "seed-002".into(),
                text: "入库流水线：上传→解析→切块→脱敏→建图；问题反馈至 alice@example.com".into(),
                metadata: BTreeMap::new(),
            },
        ])
    }
}

#[async_trait]
impl Retriever for MockRetriever {
    async fn insert_chunk(&self, chunk: &Chunk) -> Result<InsertOutcome, RetrievalError> {
        let mut chunks = self
            .chunks
            .write()
            .map_err(|err| RetrievalError::Storage(err.to_string()))?;
        match chunks.iter_mut().find(|item| item.id == chunk.id) {
            Some(existing) => {
                *existing = chunk.clone();
                Ok(InsertOutcome::Updated)
            }
            None => {
                chunks.push(chunk.clone());
                Ok(InsertOutcome::Inserted)
            }
        }
    }

    async fn search(&self, query: &Query) -> Result<Vec<RetrievalHit>, RetrievalError> {
        let chunks = self
            .chunks
            .read()
            .map_err(|err| RetrievalError::Storage(err.to_string()))?;
        let terms: Vec<&str> = query.text.split_whitespace().collect();
        let mut hits: Vec<RetrievalHit> = chunks
            .iter()
            .filter_map(|chunk| {
                let matched = terms.iter().filter(|term| chunk.text.contains(*term)).count();
                (matched > 0).then_some(RetrievalHit {
                    chunk_id: chunk.id.clone(),
                    score: matched as f32,
                    text: chunk.text.clone(),
                })
            })
            .collect();
        hits.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(Ordering::Equal)
                .then_with(|| a.chunk_id.cmp(&b.chunk_id))
        });
        hits.truncate(query.top_k.max(1));
        Ok(hits)
    }
}

#[cfg(test)]
mod tests {
    use crate::client::MockRetriever;
    use crate::types::{Chunk, InsertOutcome, Query, RetrievalError};
    use crate::Retriever;
    use std::collections::BTreeMap;

    fn chunk(id: &str, text: &str) -> Chunk {
        Chunk {
            id: id.to_string(),
            text: text.to_string(),
            metadata: BTreeMap::new(),
        }
    }

    #[tokio::test]
    async fn insert_then_update_deduplicates() {
        let retriever = MockRetriever::new();
        assert_eq!(
            retriever.insert_chunk(&chunk("c1", "第一版")).await.unwrap(),
            InsertOutcome::Inserted
        );
        assert_eq!(
            retriever.insert_chunk(&chunk("c1", "第二版")).await.unwrap(),
            InsertOutcome::Updated
        );
        let hits = retriever
            .search(&Query {
                text: "第二版".into(),
                top_k: 5,
                filters: BTreeMap::new(),
            })
            .await
            .unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].text, "第二版");
    }

    #[tokio::test]
    async fn search_orders_by_score() {
        let retriever = MockRetriever::with_chunks(vec![
            chunk("c1", "知识图谱 社区"),
            chunk("c2", "知识图谱 社区 演化"),
        ]);
        let hits = retriever
            .search(&Query {
                text: "知识图谱 社区 演化".into(),
                top_k: 2,
                filters: BTreeMap::new(),
            })
            .await
            .unwrap();
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].chunk_id, "c2");
        assert!(hits[0].score >= hits[1].score);
    }

    #[tokio::test]
    async fn lightrag_client_is_not_configured() {
        let client = crate::client::LightragClient::new(crate::client::LightragConfig {
            endpoint: "http://127.0.0.1:9621".into(),
            workspace: "kb".into(),
        });
        let err = client.search(&Query { text: "x".into(), top_k: 1, filters: BTreeMap::new() }).await.unwrap_err();
        assert!(matches!(err, RetrievalError::NotConfigured(message) if message.contains("127.0.0.1:9621")));
    }
}
