use crate::graph::Graph;
use std::collections::VecDeque;

fn bfs_components(node_count: usize, adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut visited = vec![false; node_count];
    let mut components = Vec::new();
    for start in 0..node_count {
        if visited[start] {
            continue;
        }
        let mut members = Vec::new();
        let mut queue = VecDeque::new();
        queue.push_back(start);
        visited[start] = true;
        while let Some(node) = queue.pop_front() {
            members.push(node);
            for &neighbor in &adj[node] {
                if !visited[neighbor] {
                    visited[neighbor] = true;
                    queue.push_back(neighbor);
                }
            }
        }
        components.push(members);
    }
    components
}

/// 弱连通分量：返回每个分量内的节点 id 列表。
pub fn connected_components(graph: &Graph) -> Vec<Vec<String>> {
    bfs_components(graph.nodes().len(), &graph.adjacency())
        .into_iter()
        .map(|component| {
            component
                .into_iter()
                .map(|index| graph.nodes()[index].id.clone())
                .collect()
        })
        .collect()
}

/// 孤岛：与任何其它节点都没有边的单节点分量。
pub fn islands(graph: &Graph) -> Vec<String> {
    connected_components(graph)
        .into_iter()
        .filter(|component| component.len() == 1)
        .map(|component| component.into_iter().next().unwrap_or_default())
        .collect()
}

/// 桥接边：删除后会使连通分量数量增加的边。
pub fn bridges(graph: &Graph) -> Vec<String> {
    let baseline = bfs_components(graph.nodes().len(), &graph.adjacency()).len();
    let mut result = Vec::new();
    for skip in 0..graph.edges().len() {
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); graph.nodes().len()];
        for (index, edge) in graph.edges().iter().enumerate() {
            if index == skip {
                continue;
            }
            if let (Some(source), Some(target)) =
                (graph.node_index(&edge.source), graph.node_index(&edge.target))
            {
                adj[source].push(target);
                adj[target].push(source);
            }
        }
        let count = bfs_components(graph.nodes().len(), &adj).len();
        if count > baseline {
            result.push(graph.edges()[skip].id.clone());
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use crate::graph::{Edge, Graph, Node};
    use crate::metrics::{bridges, connected_components, islands};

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
    fn path_graph_is_single_component_with_all_bridges() {
        let graph = Graph::new(
            vec![node("a"), node("b"), node("c")],
            vec![edge("e1", "a", "b"), edge("e2", "b", "c")],
        )
        .unwrap();
        assert_eq!(connected_components(&graph).len(), 1);
        let mut bridge_ids = bridges(&graph);
        bridge_ids.sort();
        assert_eq!(bridge_ids, vec!["e1".to_string(), "e2".to_string()]);
    }

    #[test]
    fn isolated_node_is_an_island() {
        let graph = Graph::new(
            vec![node("a"), node("b")],
            vec![edge("e1", "a", "b")],
        )
        .unwrap();
        assert!(islands(&graph).is_empty());
        let graph = Graph::new(vec![node("a"), node("b")], vec![]).unwrap();
        let mut island_ids = islands(&graph);
        island_ids.sort();
        assert_eq!(island_ids, vec!["a".to_string(), "b".to_string()]);
    }
}
