use clap::Parser;

use crate::commands::Commands;

#[derive(Parser)]
#[command(name = "smellguard", bin_name = "smellguard")]
#[command(version = "0.1.0")]
#[command(about = "Deterministic code smell scanner with AI refactor advice")]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Commands,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_scan_without_arguments() {
        let cli = Cli::parse_from(["smellguard", "scan"]);

        match cli.command {
            Commands::Scan {
                path,
                config,
                ext,
                exts,
            } => {
                assert_eq!(path, ".");
                assert_eq!(config, None);
                assert!(ext.is_empty());
                assert!(exts.is_empty());
            }
            Commands::Init { .. } => panic!("expected scan command"),
        }
    }

    #[test]
    fn parses_init_without_arguments() {
        let cli = Cli::parse_from(["smellguard", "init"]);

        match cli.command {
            Commands::Init { path } => assert_eq!(path, "."),
            Commands::Scan { .. } => panic!("expected init command"),
        }
    }

    #[test]
    fn parses_sg_alias_scan_without_arguments() {
        let cli = Cli::parse_from(["sg", "scan"]);

        match cli.command {
            Commands::Scan { path, .. } => assert_eq!(path, "."),
            Commands::Init { .. } => panic!("expected scan command"),
        }
    }
}
