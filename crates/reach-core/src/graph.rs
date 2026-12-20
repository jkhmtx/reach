use crate::{
    GraphError, Imports, Node,
    edge::Edge,
    walker::{OrderedEdgeHashSet, Walker},
};

pub struct Graph {
    pub(crate) edges: Vec<Edge>,
    pub(crate) nodes: Vec<Node>,
}

impl Graph {
    /// Traverses a directed file import graph, starting with the entrypoint file.
    /// New nodes are discovered in each visited file, per the implementation of [`Imports`].
    ///
    /// Returns an edge-sorted graph.
    ///
    /// Fails if there is an error reading the filesystem. Nodes that are not traversable (non-existent files, parse errors, etc.) are given a special node type and terminate as leaves, but otherwise, they don't stop the evaluation of the graph unless using '--strict'.
    ///
    /// For a list of known error cases, see: [`Node`]
    pub fn walk(entrypoint: std::path::PathBuf, imports: &dyn Imports) -> Result<Self, GraphError> {
        let nodes = Vec::new();
        let edges = OrderedEdgeHashSet::default();

        let mut walker = Walker {
            imports,
            nodes,
            edges,
            index: std::collections::HashMap::new(),
        };

        let (root, _) = walker.node(entrypoint.clone());

        walker.visit(root, entrypoint)?;

        let mut graph = Self::from(walker);

        graph.sort_edges();

        Ok(graph)
    }

    /// Sorts edges of the graph by node.
    ///
    /// 'from' nodes are sorted, and edges of each adjacent 'from' node are further sorted by their 'to' node.
    fn sort_edges(&mut self) {
        self.edges
            .sort_unstable_by(|a, b| match self.nodes[a.0].cmp(&self.nodes[b.0]) {
                std::cmp::Ordering::Equal => self.nodes[a.1].cmp(&self.nodes[b.1]),
                ord => ord,
            });
    }
}

impl std::fmt::Debug for Graph {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        struct Raw<'a>(&'a str);
        impl<'a> std::fmt::Debug for Raw<'a> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                std::fmt::Display::fmt(self.0, f)
            }
        }

        let edges = self
            .edges
            .iter()
            .map(|edge| {
                (
                    edge,
                    self.nodes
                        .get(edge.0)
                        .map(|node| format!("{node}"))
                        .unwrap_or("DNE".into()),
                    self.nodes
                        .get(edge.1)
                        .map(|node| format!("{node}"))
                        .unwrap_or("DNE".into()),
                )
            })
            .map(|(edge, from, to)| format!("\t{edge:?}: {from}={to}"))
            .collect::<Vec<_>>()
            .join("\n");

        f.debug_struct("Graph")
            .field("edges", &Raw(&format!("\n{edges}\n")))
            .field("nodes", &self.nodes)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use crate::{Graph, Node, test_utils::StaticImports};

    // Edges come out sorted by 'from' path, then by 'to' path.
    #[test]
    fn edges_iterate_sorted_by_from_then_to() {
        let edges = [
            (
                Node::Ok(StaticImports::path("src/graph.rs")),
                Node::Ok(StaticImports::path("src/graph/node.rs")),
            ),
            (
                Node::Ok(StaticImports::path("src/main.rs")),
                Node::Ok(StaticImports::path("src/cli.rs")),
            ),
            (
                Node::Ok(StaticImports::path("src/main.rs")),
                Node::Ok(StaticImports::path("src/graph.rs")),
            ),
            (
                Node::Ok(StaticImports::path("src/main.rs")),
                Node::Ok(StaticImports::path("src/graph/node.rs")),
            ),
        ];

        let expected = edges.iter().map(|(a, b)| (a, b)).collect::<Vec<_>>();
        let graph = Graph::walk(
            std::path::PathBuf::from("src/main.rs"),
            &StaticImports::new(std::collections::HashMap::from([
                (
                    StaticImports::path("src/main.rs"),
                    vec![
                        StaticImports::path("src/graph/node.rs"),
                        StaticImports::path("src/graph.rs"),
                        StaticImports::path("src/cli.rs"),
                    ],
                ),
                (
                    StaticImports::path("src/graph.rs"),
                    vec![StaticImports::path("src/graph/node.rs")],
                ),
            ])),
        )
        .unwrap();

        let actual = graph.into_iter().collect::<Vec<_>>();

        assert_eq!(expected, actual);
    }

    #[test]
    fn empty_graph_nothing_to_iterate() {
        let expected = vec![];

        let graph = Graph::walk(
            std::path::PathBuf::from("src/main.rs"),
            &StaticImports::new(std::collections::HashMap::from([
                (StaticImports::path("src/main.rs"), vec![]),
                (StaticImports::path("src/graph.rs"), vec![]),
            ])),
        )
        .unwrap();

        let actual = graph.into_iter().collect::<Vec<_>>();

        assert_eq!(actual, expected);
    }

    // A non-UTF-8 path is walked like any other path: its imports become edges with it as the `from`.
    #[test]
    fn non_utf8_path_is_walked_like_any_other() {
        let edges = [
            (
                Node::Ok(StaticImports::path("src/graph.rs")),
                Node::Ok(StaticImports::path("src/graph/node.rs")),
            ),
            (
                Node::Ok(StaticImports::non_utf8(b"src/\xff.rs")),
                Node::Ok(StaticImports::path("src/graph.rs")),
            ),
            (
                Node::Ok(StaticImports::non_utf8(b"src/\xff.rs")),
                Node::Ok(StaticImports::path("src/graph/node.rs")),
            ),
        ];

        let expected = edges.iter().map(|(a, b)| (a, b)).collect::<Vec<_>>();
        let graph = Graph::walk(
            StaticImports::non_utf8(b"src/\xff.rs"),
            &StaticImports::new(std::collections::HashMap::from([
                (
                    StaticImports::non_utf8(b"src/\xff.rs"),
                    vec![
                        StaticImports::path("src/graph/node.rs"),
                        StaticImports::path("src/graph.rs"),
                    ],
                ),
                (
                    StaticImports::path("src/graph.rs"),
                    vec![StaticImports::path("src/graph/node.rs")],
                ),
            ])),
        )
        .unwrap();

        let actual = graph.into_iter().collect::<Vec<_>>();

        assert_eq!(expected, actual);
    }

    #[test]
    fn edges_are_deduped() {
        let edges = [(
            Node::Ok(StaticImports::path("src/graph.rs")),
            Node::Ok(StaticImports::path("src/graph/node.rs")),
        )];

        let expected = edges.iter().map(|(a, b)| (a, b)).collect::<Vec<_>>();
        let graph = Graph::walk(
            StaticImports::path("src/graph.rs"),
            &StaticImports::new(std::collections::HashMap::from([
                (
                    StaticImports::path("src/graph.rs"),
                    vec![StaticImports::path("src/graph/node.rs")],
                ),
                (
                    StaticImports::path("src/graph.rs"),
                    vec![StaticImports::path("src/graph/node.rs")],
                ),
            ])),
        )
        .unwrap();

        let actual = graph.into_iter().collect::<Vec<_>>();

        assert_eq!(expected, actual);
    }
}
