use crate::{GraphError, Imports};

pub struct StaticImports(std::collections::HashMap<std::path::PathBuf, Vec<std::path::PathBuf>>);

impl StaticImports {
    pub fn new(
        map: std::collections::HashMap<std::path::PathBuf, Vec<std::path::PathBuf>>,
    ) -> Self {
        Self(map)
    }

    pub fn path(path: &str) -> std::path::PathBuf {
        std::path::PathBuf::from(path)
    }

    pub fn non_utf8(path: &[u8]) -> std::path::PathBuf {
        use std::os::unix::ffi::OsStrExt;

        std::path::PathBuf::from(std::ffi::OsStr::from_bytes(path))
    }
}

impl Default for StaticImports {
    fn default() -> Self {
        use std::os::unix::ffi::OsStrExt;

        let p = std::path::PathBuf::from;
        let non_utf8 = std::path::PathBuf::from(std::ffi::OsStr::from_bytes(b"src/\xff.rs"));

        // Imports are unsorted. `src/cli.rs` is imported by two files.
        Self(std::collections::HashMap::from([
            (
                p("src/main.rs"),
                vec![
                    p("src/cli.rs"),
                    p("src/graph.rs"),
                    p("src/graph-util.rs"),
                    non_utf8,
                ],
            ),
            (p("src/graph.rs"), vec![p("src/graph/node.rs")]),
            (p("src/graph/node.rs"), vec![p("src/graph/edge.rs")]),
            (p("src/graph-util.rs"), vec![p("src/cli.rs")]),
        ]))
    }
}

impl Imports for StaticImports {
    fn imports(&self, file: &std::path::Path) -> Result<Vec<std::path::PathBuf>, GraphError> {
        Ok(self.0.get(file).cloned().unwrap_or_default())
    }
}
