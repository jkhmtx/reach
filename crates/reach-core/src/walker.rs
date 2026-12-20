use crate::{Graph, GraphError, Imports, Node, edge::Edge};

#[derive(Default)]
pub(crate) struct OrderedEdgeHashSet {
    inner: Vec<Edge>,
    dedup: std::collections::HashSet<Edge>,
}

impl OrderedEdgeHashSet {
    fn insert(&mut self, edge: Edge) {
        let is_new = self.dedup.insert(edge);

        if is_new {
            self.inner.push(edge);
        }
    }
}

pub(crate) struct Walker<'a> {
    pub(crate) imports: &'a dyn Imports,
    pub(crate) nodes: Vec<Node>,
    pub(crate) edges: OrderedEdgeHashSet,
    pub(crate) index: std::collections::HashMap<std::path::PathBuf, usize>,
}

impl Walker<'_> {
    pub(crate) fn node(&mut self, path: std::path::PathBuf) -> (usize, bool) {
        if let Some(i) = self.index.get(&path) {
            (*i, false)
        } else {
            let len = self.nodes.len();

            self.index.insert(path.clone(), len);
            self.nodes.push(Node::from(path));

            (len, true)
        }
    }

    pub(crate) fn visit(
        &mut self,
        from: usize,
        path: std::path::PathBuf,
    ) -> Result<(), GraphError> {
        // TODO: implement path normalization as a Imports-specific strategy (it's different for e.g. tsconfig path normalization vs. "basic" filepath normalization)
        for import in self.imports.imports(&path)? {
            let (to, is_new) = self.node(import.clone());
            // TODO: dedup edges, ordered HashSet?
            self.edges.insert(Edge(from, to));

            if is_new && matches!(self.nodes[to], Node::Ok(_)) {
                self.visit(to, import)?;
            }
        }

        Ok(())
    }
}

impl From<Walker<'_>> for Graph {
    fn from(value: Walker<'_>) -> Self {
        Self {
            nodes: value.nodes,
            edges: value.edges.inner,
        }
    }
}
