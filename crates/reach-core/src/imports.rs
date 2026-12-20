use crate::GraphError;

pub trait Imports {
    fn imports(&self, file: &std::path::Path) -> Result<Vec<std::path::PathBuf>, GraphError>;
}
