use std::env;

mod args;
mod cli;

fn main() {
    let args = env::args_os().collect::<Vec<_>>();

    let outcome = cli::Cli::default().run(args);

    let exit_code = outcome
        .finalize(&mut std::io::stdout(), &mut std::io::stderr())
        .expect("Failed to write!");

    std::process::exit(exit_code)
}
