use crate::graph::Graph;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// 标签传播的最大迭代次数。
pub const MAX_LPA_ITERATIONS: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Community {
    pub id: String,
    pub members: Vec<String>,
}

/// 简单标签传播（确定性实现：按节点顺序同步更新，同票取最小标签）。
pub fn label_propagation(graph: &Graph, max_iterations: usize) -> Vec<Community> {
    let adj = graph.adjacency();
    let mut labels: Vec<usize> = (0..graph.nodes().len()).collect();
    for _ in 0..max_iterations {
        let mut changed = false;
        let mut next = labels.clone();
        for (node, label) in next.iter_mut().enumerate() {
            let mut counts: BTreeMap<usize, usize> = BTreeMap::new();
            for &neighbor in &adj[node] {
                *counts.entry(labels[neighbor]).or_default() += 1;
            }
            if counts.is_empty() {
                continue;
            }
            let best = counts
                .into_iter()
                .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
                .map_or(*label, |(label, _)| label);
            if best != *label {
                *label = best;
                changed = true;
            }
        }
        labels = next;
        if !changed {
            break;
        }
    }
    let mut groups: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for (index, label) in labels.iter().enumerate() {
        groups
            .entry(*label)
            .or_default()
            .push(graph.nodes()[index].id.clone());
    }
    groups
        .into_iter()
        .enumerate()
        .map(|(index, (_, mut members))| {
            members.sort();
            Community {
                id: format!("c{index}"),
                members,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::community::label_propagation;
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
    fn splits_two_cliques_connected_by_bridge() {
        // 三角形 {a,b,c} 与三角形 {d,e,f} 之间仅靠边 b-d 相连。
        let graph = Graph::new(
            vec![node("a"), node("b"), node("c"), node("d"), node("e"), node("f")],
            vec![
                edge("e1", "a", "b"),
                edge("e2", "b", "c"),
                edge("e3", "c", "a"),
                edge("e4", "d", "e"),
                edge("e5", "e", "f"),
                edge("e6", "f", "d"),
                edge("e7", "b", "d"),
            ],
        )
        .unwrap();
        let communities = label_propagation(&graph, crate::community::MAX_LPA_ITERATIONS);
        assert_eq!(communities.len(), 2);
        for community in &communities {
            assert_eq!(community.members.len(), 3);
        }
    }
}
