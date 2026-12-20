use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about)]
pub struct ReachArgs {
    /// Entrypoint path for the AST
    path: std::path::PathBuf,
}

#[derive(Debug)]
pub enum ReachParseError {
    Clap(String),
    Info(String),
}

const EQ_BYTE: u8 = b'=';
const NEWLINE_BYTE: u8 = b'\n';

fn format_key_value_pairs(graph: &reach_core::Graph) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();

    for (a, b) in graph.into_iter() {
        let [a, b] = [a, b].map(|node| node.as_path().as_os_str().as_encoded_bytes());

        bytes.extend_from_slice(a);
        bytes.push(EQ_BYTE);
        bytes.extend_from_slice(b);
        bytes.push(NEWLINE_BYTE);
    }

    bytes
}

impl ReachArgs {
    pub fn run(self) -> Result<Vec<u8>, String> {
        let graph =
            reach_core::Graph::walk(self.path, &reach_core::test_utils::StaticImports::default())
                .map_err(|e| match e {
                reach_core::GraphError::ReadError(path_buf, error) => {
                    format!("Unable to read file '{}': {}", path_buf.display(), error)
                }
            })?;

        Ok(format_key_value_pairs(&graph))
    }
}

impl TryFrom<Vec<std::ffi::OsString>> for ReachArgs {
    type Error = ReachParseError;

    fn try_from(value: Vec<std::ffi::OsString>) -> Result<Self, Self::Error> {
        ReachArgs::try_parse_from(value).map_err(|e| {
            let text = e.render().to_string();

            match e.kind() {
                clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion => {
                    ReachParseError::Info(text)
                }
                _ => ReachParseError::Clap(text),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use reach_core::{Graph, test_utils::StaticImports};

    use crate::args::format_key_value_pairs;

    // Each edge is one `from=to` line.
    #[test]
    fn kvp_writes_one_from_to_line_per_edge() {
        let graph = Graph::walk(
            std::path::PathBuf::from("src/main.rs"),
            &StaticImports::new(std::collections::HashMap::from([(
                StaticImports::path("src/main.rs"),
                vec![
                    StaticImports::path("src/graph/node.rs"),
                    StaticImports::path("src/graph.rs"),
                ],
            )])),
        )
        .unwrap();

        let actual = format_key_value_pairs(&graph);

        let expected = [
            b"src/main.rs=src/graph.rs\n".as_slice(),
            b"src/main.rs=src/graph/node.rs\n".as_slice(),
        ]
        .join("".as_bytes());

        assert_eq!(
            actual,
            expected,
            "actual: {} \\\\ expected: {}",
            actual.escape_ascii(),
            expected.escape_ascii(),
        );
    }

    // Empty graph - nothing to write!
    #[test]
    fn kvp_empty_graph_writes_nothing() {
        let graph = Graph::walk(
            std::path::PathBuf::from("src/main.rs"),
            &StaticImports::new(std::collections::HashMap::from([(
                StaticImports::path("src/main.rs"),
                vec![],
            )])),
        )
        .unwrap();

        let actual = format_key_value_pairs(&graph);

        let expected = b"";

        assert_eq!(
            actual,
            expected,
            "actual: {} \\\\ expected: {}",
            actual.escape_ascii(),
            expected.escape_ascii(),
        );
    }

    // A non-UTF-8 path is written without replacement characters.
    #[test]
    fn kvp_non_utf8_path_is_not_lossy() {
        let graph = Graph::walk(
            std::path::PathBuf::from("src/main.rs"),
            &StaticImports::new(std::collections::HashMap::from([(
                StaticImports::path("src/main.rs"),
                vec![
                    StaticImports::non_utf8(b"src/\xff.rs"),
                    StaticImports::non_utf8(b"lib/\xff.rs"),
                ],
            )])),
        )
        .unwrap();

        let actual = format_key_value_pairs(&graph);

        let expected = [
            b"src/main.rs=lib/\xff.rs\n".as_slice(),
            b"src/main.rs=src/\xff.rs\n".as_slice(),
        ]
        .join("".as_bytes());

        assert_eq!(
            actual,
            expected,
            "actual: {} \\\\ expected: {}",
            actual.escape_ascii(),
            expected.escape_ascii(),
        );
    }
}
