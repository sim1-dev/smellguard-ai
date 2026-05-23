use clap::Parser;

mod cli;
mod commands;
mod config;
mod report;
mod rules;
mod scanner;

use cli::Cli;

pub fn run_cli() {
    let cli = Cli::parse();

    match commands::run(cli.command) {
        Ok(output) => print!("{output}"),
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(2);
        }
    }
}
