use crate::config::{ScanConfig, load_config_for_path, scaffold_config};
use crate::report::text::format_text_report;
use crate::scanner::engine::Scanner;
use crate::scanner::files::load_source_files;
use clap::Subcommand;
use std::collections::BTreeSet;
use std::path::Path;

#[derive(Subcommand)]
pub(crate) enum Commands {
    Scan {
        #[arg(long, short = 'p', default_value = ".")]
        path: String,
        #[arg(long = "config")]
        config: Option<String>,
        #[arg(long = "ext")]
        ext: Vec<String>,
        #[arg(long = "exts")]
        exts: Vec<String>,
    },
    Init {
        #[arg(long, short = 'p', default_value = ".")]
        path: String,
    },
}

pub(crate) fn normalize_extensions(ext: &[String], exts: &[String]) -> Result<Vec<String>, String> {
    let mut normalized = BTreeSet::new();

    let values = ext
        .iter()
        .map(String::as_str)
        .chain(exts.iter().flat_map(|value| value.split(',')));

    for value in values {
        let extension = value.trim().trim_start_matches('.').to_ascii_lowercase();
        if extension.is_empty() {
            return Err("extension cannot be empty".to_string());
        }
        normalized.insert(extension);
    }

    Ok(normalized.into_iter().collect())
}

pub(crate) fn scan_extensions(
    ext: &[String],
    exts: &[String],
    config: &ScanConfig,
) -> Result<Vec<String>, String> {
    let normalized = normalize_extensions(ext, exts)?;
    if normalized.is_empty() {
        Ok(config.default_extensions.clone())
    } else {
        Ok(normalized)
    }
}

pub(crate) fn run(command: Commands) -> Result<String, String> {
    match command {
        Commands::Scan {
            path,
            config,
            ext,
            exts,
        } => run_scan(&path, config.as_deref(), &ext, &exts),
        Commands::Init { path } => {
            let config_path = scaffold_config(Path::new(&path))?;
            Ok(format!("Created {}\n", config_path.display()))
        }
    }
}

pub(crate) fn run_scan(
    path: &str,
    config_path: Option<&str>,
    ext: &[String],
    exts: &[String],
) -> Result<String, String> {
    let config_path = config_path.map(Path::new);
    let config = load_config_for_path(Path::new(path), config_path)?;
    let extensions = scan_extensions(ext, exts, &config)?;
    let files = load_source_files(Path::new(path), &extensions, &config)?;
    let issues = Scanner::new(&config).scan(files);
    Ok(format_text_report(issues))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_single_and_comma_separated_extensions() {
        let extensions = normalize_extensions(&["ts".into(), ".tsx".into()], &["js, jsx".into()])
            .expect("valid extensions");

        assert_eq!(extensions, vec!["js", "jsx", "ts", "tsx"]);
    }

    #[test]
    fn rejects_empty_extensions() {
        let error = normalize_extensions(&["".into()], &[]).expect_err("empty extension rejected");
        assert_eq!(error, "extension cannot be empty");
    }

    #[test]
    fn scan_command_analyzes_real_files() {
        let root = test_root("scan_command_analyzes_real_files");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(
            root.join("src/app.ts"),
            "console.log('debug');\n// TODO clean up\n",
        )
        .unwrap();
        std::fs::write(root.join("src/view.tsx"), "console.log('render');\n").unwrap();
        std::fs::write(root.join("src/readme.md"), "// TODO ignored\n").unwrap();

        let output = run_scan(root.to_str().unwrap(), None, &[], &["ts,tsx".to_string()])
            .expect("scan succeeds");

        assert!(output.contains("todo-comment"));
        assert!(output.contains("ts-console-log"));
        assert!(!output.contains("readme.md"));

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn init_scaffolds_default_config_file() {
        let root = test_root("init_scaffolds_default_config_file");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();

        let output = run(Commands::Init {
            path: root.to_str().unwrap().to_string(),
        })
        .expect("init succeeds");

        assert!(output.contains("Created"));
        assert!(root.join("smellguard.toml").exists());

        std::fs::remove_dir_all(root).unwrap();
    }

    fn test_root(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("smellguard-{name}-{}", std::process::id()))
    }
}
