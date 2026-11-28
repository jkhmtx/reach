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

impl ReachArgs {
    pub fn run(self) -> Result<String, String> {
        // TODO
        Ok("OK".to_string())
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
