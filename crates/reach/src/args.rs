use clap::Parser;
use std::io::Write;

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

fn format_key_value_pairs(graph: &reach_core::Graph) -> Result<String, String> {
    let mut buf: Vec<u8> = Vec::new();
    for (from, to) in graph.into_iter() {
        writeln!(&mut buf, "{}={}", from, to).map_err(|e| format!("Failed to write: {e}\n"))?;
    }

    Ok(String::from_utf8_lossy_owned(buf))
}

impl ReachArgs {
    pub fn run(self) -> Result<String, String> {
        let graph = reach_core::Graph::try_from(self.path).expect("Stub");
        format_key_value_pairs(&graph)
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
