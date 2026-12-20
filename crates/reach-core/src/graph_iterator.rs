use crate::{Graph, Node, edge::Edge};

pub struct GraphIterator<'a> {
    edges: std::slice::Iter<'a, Edge>,
    nodes: &'a Vec<Node>,
}

impl<'a> Iterator for GraphIterator<'a> {
    type Item = (&'a Node, &'a Node);

    fn next(&mut self) -> Option<Self::Item> {
        self.edges.next().map(|edge| {
            let from = &self.nodes[edge.0];
            let to = &self.nodes[edge.1];

            (from, to)
        })
    }
}

impl<'a> IntoIterator for &'a Graph {
    type Item = (&'a Node, &'a Node);

    type IntoIter = GraphIterator<'a>;

    fn into_iter(self) -> Self::IntoIter {
        GraphIterator {
            edges: self.edges.iter(),
            nodes: &self.nodes,
        }
    }
}
