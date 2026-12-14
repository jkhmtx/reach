//! Core graph and traversal types for reach.

#[derive(Debug)]
pub struct Node {
    path: std::path::PathBuf,
}

impl std::fmt::Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.path.display().to_string())
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Edge {
    from: usize,
    to: usize,
}

impl std::fmt::Display for Edge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&format!("({}, {})", self.from, self.to))
    }
}

#[derive(Debug)]
pub struct Graph {
    edges: Vec<Edge>,
    nodes: Vec<Node>,
}

#[derive(Debug)]
pub enum GraphError {}

impl TryFrom<std::path::PathBuf> for Graph {
    type Error = GraphError;

    fn try_from(entrypoint: std::path::PathBuf) -> Result<Self, Self::Error> {
        // TODO
        // Hardcoded stub for now
        Ok(Graph {
            edges: vec![
                Edge { from: 0, to: 1 },
                Edge { from: 0, to: 2 },
                Edge { from: 1, to: 2 },
            ],
            nodes: vec![
                Node {
                    path: std::path::PathBuf::from("./foo.rs"),
                },
                Node {
                    path: std::path::PathBuf::from("./bar.rs"),
                },
                Node {
                    path: std::path::PathBuf::from("./baz.rs"),
                },
            ],
        })
    }
}

pub struct GraphIterator<'a> {
    edge_iter: EdgesIterator<'a>,
    graph: &'a Graph,
}

impl<'a> Iterator for GraphIterator<'a> {
    type Item = (&'a Node, &'a Node);

    fn next(&mut self) -> Option<Self::Item> {
        self.edge_iter
            .next()
            .map(|edge| self.graph.get_edge_nodes(edge))
    }
}

impl Graph {
    /// Sorts edges of the graph alphabetically, by path.
    ///
    /// 'from' nodes are sorted alphabetically, and edges of each 'from' node are further sorted.
    ///
    /// Yields a stable ordering for the edges regardless of insertion order.
    pub fn sort_edges(&mut self) {
        // TODO
    }

    pub fn normalize_nodes(&mut self) {
        // TODO
    }

    fn edges(&self) -> EdgesIterator<'_> {
        EdgesIterator {
            edges: &self.edges,
            current: 0,
        }
    }

    fn get_edge_nodes(&self, edge: Edge) -> (&Node, &Node) {
        let from = &self.nodes[edge.from];
        let to = &self.nodes[edge.to];

        (from, to)
    }
}

pub struct EdgesIterator<'a> {
    edges: &'a Vec<Edge>,
    current: usize,
}

impl<'a> Iterator for EdgesIterator<'a> {
    type Item = Edge;

    fn next(&mut self) -> Option<Self::Item> {
        self.current += 1;
        self.edges.get(self.current - 1).copied()
    }
}

impl<'a> IntoIterator for &'a Graph {
    type Item = <Self::IntoIter as IntoIterator>::Item;

    type IntoIter = GraphIterator<'a>;

    fn into_iter(self) -> Self::IntoIter {
        GraphIterator {
            edge_iter: self.edges(),
            graph: self,
        }
    }
}
