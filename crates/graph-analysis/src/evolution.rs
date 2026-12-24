use crate::community::{label_propagation, MAX_LPA_ITERATIONS};
use crate::graph::Graph;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// 单个节点的社区归属变化。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunityMove {
    pub node: String,
    pub from: Option<String>,
    pub to: Option<String>,
}

/// 两个快照之间的演化报告。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct EvolutionReport {
    pub added_nodes: Vec<String>,
    pub removed_nodes: Vec<String>,
    pub added_edges: Vec<String>,
    pub removed_edges: Vec<String>,
    pub community_moves: Vec<CommunityMove>,
}

fn community_map(graph: &Graph) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for community in label_propagation(graph, MAX_LPA_ITERATIONS) {
        for member in community.members {
            map.insert(member, community.id.clone());
        }
    }
    map
}

fn ids_owned(items: BTreeSet<&str>) -> Vec<String> {
    items.into_iter().map(str::to_string).collect()
}

/// 对比两个快照：节点/边增减 + 节点社区归属变化。
pub fn diff(previous: &Graph, current: &Graph) -> EvolutionReport {
    let prev_node_ids = previous.nodes().iter().map(|node| node.id.as_str()).collect::<BTreeSet<_>>();
    let curr_node_ids = current.nodes().iter().map(|node| node.id.as_str()).collect::<BTreeSet<_>>();
    let prev_edge_ids = previous.edges().iter().map(|edge| edge.id.as_str()).collect::<BTreeSet<_>>();
    let curr_edge_ids = current.edges().iter().map(|edge| edge.id.as_str()).collect::<BTreeSet<_>>();

    let prev_communities = community_map(previous);
    let curr_communities = community_map(current);
    let mut community_moves = Vec::new();
    for node in &curr_node_ids {
        let from = prev_communities.get(*node).cloned();
        let to = curr_communities.get(*node).cloned();
        if from != to {
            community_moves.push(CommunityMove {
                node: (*node).to_string(),
                from,
                to,
            });
        }
    }
    community_moves.sort_by(|a, b| a.node.cmp(&b.node));

    EvolutionReport {
        added_nodes: ids_owned(curr_node_ids.difference(&prev_node_ids).copied().collect()),
        removed_nodes: ids_owned(prev_node_ids.difference(&curr_node_ids).copied().collect()),
        added_edges: ids_owned(curr_edge_ids.difference(&prev_edge_ids).copied().collect()),
        removed_edges: ids_owned(prev_edge_ids.difference(&curr_edge_ids).copied().collect()),
        community_moves,
    }
}

/// 判断社区是否发生了成员变化（供发现流水线做粗筛）。
pub fn community_changed(report: &EvolutionReport) -> bool {
    !report.community_moves.is_empty()
        || !report.added_nodes.is_empty()
        || !report.removed_nodes.is_empty()
        || !report.added_edges.is_empty()
        || !report.removed_edges.is_empty()
}

#[cfg(test)]
mod tests {
    use crate::evolution::{community_changed, diff};
    use crate::graph::{Edge, Graph, Node};

    fn node(id: &str) -> Node {
        Node { id: id.to_string() }
    }

    fn edge(id: &str, source: &str, target: &str) -> Edge {
        Edge {
            id: id.to_string(),
            source: source.to_string(),
            target: target.to_string(),
        }
    }

    #[test]
    fn detects_additions_and_removals() {
        let previous = Graph::new(
            vec![node("a"), node("b")],
            vec![edge("e1", "a", "b")],
        )
        .unwrap();
        let current = Graph::new(
            vec![node("a"), node("b"), node("c")],
            vec![edge("e1", "a", "b"), edge("e2", "b", "c")],
        )
        .unwrap();
        let report = diff(&previous, &current);
        assert_eq!(report.added_nodes, vec!["c".to_string()]);
        assert_eq!(report.added_edges, vec!["e2".to_string()]);
        assert!(report.removed_nodes.is_empty());
        assert!(report.removed_edges.is_empty());
        assert!(community_changed(&report));
    }

    #[test]
    fn unchanged_graphs_produce_empty_report() {
        let graph = Graph::new(
            vec![node("a"), node("b")],
            vec![edge("e1", "a", "b")],
        )
        .unwrap();
        assert!(!community_changed(&diff(&graph, &graph)));
    }
}
