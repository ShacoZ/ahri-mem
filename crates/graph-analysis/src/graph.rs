use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edge {
    pub id: String,
    pub source: String,
    pub target: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Graph {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
}

#[derive(Debug, Error)]
pub enum GraphError {
    #[error("节点 id 重复: {0}")]
    DuplicateNode(String),
    #[error("边 id 重复: {0}")]
    DuplicateEdge(String),
    #[error("边 {edge} 引用了不存在的节点 {node}")]
    UnknownEndpoint { edge: String, node: String },
}

impl Graph {
    /// 构造并校验：节点/边 id 唯一，边的端点必须存在。
    pub fn new(nodes: Vec<Node>, edges: Vec<Edge>) -> Result<Self, GraphError> {
        let mut node_ids = HashSet::with_capacity(nodes.len());
        for node in &nodes {
            if !node_ids.insert(node.id.as_str()) {
                return Err(GraphError::DuplicateNode(node.id.clone()));
            }
        }
        let mut edge_ids = HashSet::with_capacity(edges.len());
        for edge in &edges {
            if !edge_ids.insert(edge.id.as_str()) {
                return Err(GraphError::DuplicateEdge(edge.id.clone()));
            }
            if !node_ids.contains(edge.source.as_str()) {
                return Err(GraphError::UnknownEndpoint {
                    edge: edge.id.clone(),
                    node: edge.source.clone(),
                });
            }
            if !node_ids.contains(edge.target.as_str()) {
                return Err(GraphError::UnknownEndpoint {
                    edge: edge.id.clone(),
                    node: edge.target.clone(),
                });
            }
        }
        Ok(Self { nodes, edges })
    }

    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }

    pub fn node_index(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|node| node.id == id)
    }

    /// 无向邻接表：节点下标 → 邻居节点下标列表。
    pub fn adjacency(&self) -> Vec<Vec<usize>> {
        let mut adj = vec![Vec::new(); self.nodes.len()];
        for edge in &self.edges {
            if let (Some(source), Some(target)) =
                (self.node_index(&edge.source), self.node_index(&edge.target))
            {
                adj[source].push(target);
                adj[target].push(source);
            }
        }
        adj
    }
}

#[cfg(test)]
mod tests {
    use crate::graph::{Edge, Graph, GraphError, Node};

    fn node(id: &str) -> Node {
        Node { id: id.to_string() }
    }

    #[test]
    fn rejects_duplicate_node() {
        let err = Graph::new(vec![node("a"), node("a")], vec![]).unwrap_err();
        assert!(matches!(err, GraphError::DuplicateNode(id) if id == "a"));
    }

    #[test]
    fn rejects_unknown_endpoint() {
        let err = Graph::new(
            vec![node("a")],
            vec![Edge {
                id: "e1".into(),
                source: "a".into(),
                target: "b".into(),
            }],
        )
        .unwrap_err();
        assert!(matches!(err, GraphError::UnknownEndpoint { .. }));
    }

    #[test]
    fn builds_undirected_adjacency() {
        let graph = Graph::new(
            vec![node("a"), node("b"), node("c")],
            vec![
                Edge {
                    id: "e1".into(),
                    source: "a".into(),
                    target: "b".into(),
                },
                Edge {
                    id: "e2".into(),
                    source: "b".into(),
                    target: "c".into(),
                },
            ],
        )
        .unwrap();
        let adj = graph.adjacency();
        assert_eq!(adj[0], vec![1]);
        assert_eq!(adj[1].len(), 2);
        assert_eq!(adj[2], vec![1]);
    }
}
