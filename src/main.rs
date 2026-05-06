mod app;
mod cli;
mod config;
mod errors;
mod excel;
mod logging;
mod summary;
mod transform;
mod writers;

use clap::Parser;

use crate::cli::Cli;
use crate::errors::ExitCode;

fn main() {
    let cli = Cli::parse();
    if cli.version {
        println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        std::process::exit(ExitCode::Success as i32);
    }

    let code = match app::run(cli) {
        Ok(()) => ExitCode::Success,
        Err(err) => {
            tracing::error!(error = %err);
            eprintln!("error: {err}");
            ExitCode::from(&err)
        }
    };

    std::process::exit(code as i32);
}
