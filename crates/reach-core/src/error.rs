// TODO: Add a 'Display' impl
#[derive(Debug)]
pub enum GraphError {
    ReadError(std::path::PathBuf, std::io::Error),
}
