use crate::args::{ReachArgs, ReachParseError};

type Run = Box<dyn FnOnce(ReachArgs) -> Result<String, String>>;

pub struct Cli {
    run_impl: Run,
}

impl Default for Cli {
    fn default() -> Self {
        Self {
            run_impl: Box::new(ReachArgs::run),
        }
    }
}

impl Cli {
    pub fn run(self, args: Vec<std::ffi::OsString>) -> Outcome {
        match ReachArgs::try_from(args) {
            Ok(args) => match (self.run_impl)(args) {
                Ok(text) => Outcome::Success { stdout: text },
                Err(text) => Outcome::Failure {
                    stderr: text,
                    exit_code: 1,
                },
            },
            Err(e) => match e {
                ReachParseError::Clap(text) => Outcome::Failure {
                    stderr: text,
                    exit_code: 2,
                },
                ReachParseError::Info(text) => Outcome::Failure {
                    stderr: text,
                    exit_code: 126,
                },
            },
        }
    }
}

/// Outcomes at this level must be successful and write to stdout, or unsuccessful and write to stderr
pub enum Outcome {
    Success { stdout: String },
    Failure { stderr: String, exit_code: u8 },
}

impl Outcome {
    pub fn finalize(
        &self,
        stdout: &mut impl std::io::Write,
        stderr: &mut impl std::io::Write,
    ) -> Result<i32, std::io::Error> {
        match self {
            Outcome::Success { stdout: text } => stdout.write_all(text.as_bytes()).map(|_| 0),
            Outcome::Failure {
                stderr: text,
                exit_code,
            } => stderr
                .write_all(text.as_bytes())
                .map(|_| i32::from(*exit_code)),
        }
    }
}

// Unit tests for the CLI layer.
//
// Each test builds the argument list in memory, runs it through the same path `main` uses,
// and checks the resulting outcome: which stream the text goes to, what the text contains,
// and the exit code. No process is started; end-to-end behavior is covered by `e2e/`.
#[cfg(test)]
mod tests {
    use crate::cli::Cli;
    use std::os::unix::ffi::OsStringExt;

    fn args<T: AsRef<[S]>, S: AsRef<std::ffi::OsStr>>(args: T) -> Vec<std::ffi::OsString> {
        let mut vec: Vec<std::ffi::OsString> = vec!["/bin/reach".into()];

        vec.extend(args.as_ref().iter().map(|e| e.into()));

        vec
    }

    fn assert_collection_contains<T: std::fmt::Debug + PartialEq>(
        collection: &[T],
        expected: &[T],
    ) {
        assertables::assert_any!(collection.windows(expected.len()), |w| w == expected);
    }

    // `--help` produces the help text on stderr, nothing on stdout, and the help exit code.
    #[test]
    fn help_writes_to_stderr() {
        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        let args = args(["--help"]);

        let exit_code = Cli::default().run(args).finalize(&mut stdout, &mut stderr);

        assert_collection_contains(&stderr, "Usage: reach".as_bytes());
        assertables::assert_bag_eq!(stdout, vec![]);
        assertables::assert_ok_eq!(exit_code, Ok::<i32, std::io::Error>(126));
    }

    // `--version` produces the version text, including the version number, on stderr.
    #[test]
    fn version_flag_writes_version_to_stderr() {
        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        let args = args(["--version"]);

        let exit_code = Cli::default().run(args).finalize(&mut stdout, &mut stderr);

        assert_collection_contains(&stderr, "reach 0.1.0".as_bytes());
        assertables::assert_bag_eq!(stdout, vec![]);
        assertables::assert_ok_eq!(exit_code, Ok::<i32, std::io::Error>(126));
    }

    // An unknown flag is a parse error: the message goes to stderr with the parse error exit code.
    #[test]
    fn unknown_flag_is_a_parse_error() {
        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        let args = args(["--unknown_flag_is_a_parse_error"]);

        let exit_code = Cli::default().run(args).finalize(&mut stdout, &mut stderr);

        assert_collection_contains(&stderr, "unexpected argument".as_bytes());
        assertables::assert_bag_eq!(stdout, vec![]);
        assertables::assert_ok_eq!(exit_code, Ok::<i32, std::io::Error>(2));
    }

    // A successful run writes its result to stdout and exits with 0.
    #[test]
    fn successful_run_writes_to_stdout() {
        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        let args = args(["./path.rs"]);

        let outcome = Cli {
            run_impl: Box::new(|_| Ok("OK".to_string())),
        }
        .run(args);

        assertables::assert_ok_eq!(
            outcome.finalize(&mut stdout, &mut stderr),
            Ok::<i32, std::io::Error>(0)
        );
        assert_collection_contains(&stdout, "OK".as_bytes());
        assertables::assert_is_empty!(stderr);
    }

    // A run that fails writes its message to stderr and exits with the run error exit code.
    #[test]
    fn failed_run_writes_to_stderr() {
        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        let args = args(["./path.rs"]);

        let outcome = Cli {
            run_impl: Box::new(|_| Err("ERR".to_string())),
        }
        .run(args);

        assertables::assert_ok_eq!(
            outcome.finalize(&mut stdout, &mut stderr),
            Ok::<i32, std::io::Error>(1)
        );
        assert_collection_contains(&stderr, "ERR".as_bytes());
        assertables::assert_is_empty!(stdout);
    }

    // An argument that is not valid UTF-8 is handled without a panic.
    #[test]
    fn non_utf8_argument_does_not_panic() {
        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        let args = args([std::ffi::OsString::from_vec(vec![0xFF])]);

        let outcome = Cli::default().run(args);

        assertables::assert_matches!(outcome.finalize(&mut stdout, &mut stderr), Ok(_) | Err(_));
    }
}
