use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) const CONFIG_FILE_NAME: &str = "smellguard.toml";

#[derive(Clone, Debug)]
pub(crate) struct ScanConfig {
    pub(crate) default_extensions: Vec<String>,
    pub(crate) ignored_dirs: Vec<String>,
    pub(crate) max_line_length: usize,
    pub(crate) max_nesting_depth: usize,
    pub(crate) todo_markers: Vec<String>,
}

impl Default for ScanConfig {
    fn default() -> Self {
        Self {
            default_extensions: vec!["rs", "ts", "tsx", "js", "jsx"]
                .into_iter()
                .map(String::from)
                .collect(),
            ignored_dirs: vec![".git", "node_modules", "target", "dist", "build"]
                .into_iter()
                .map(String::from)
                .collect(),
            max_line_length: 120,
            max_nesting_depth: 4,
            todo_markers: vec!["TODO", "FIXME"]
                .into_iter()
                .map(String::from)
                .collect(),
        }
    }
}

pub(crate) fn default_config_toml() -> &'static str {
    r#"[scan]
extensions = ["rs", "ts", "tsx", "js", "jsx"]
ignored_dirs = [".git", "node_modules", "target", "dist", "build"]

[rules.line-too-long]
max_length = 120

[rules.todo-comment]
markers = ["TODO", "FIXME"]

[rules.nested-code]
max_depth = 4
"#
}

pub(crate) fn scaffold_config(path: &Path) -> Result<PathBuf, String> {
    fs::create_dir_all(path).map_err(|error| format!("cannot create config directory: {error}"))?;
    let config_path = path.join(CONFIG_FILE_NAME);
    if config_path.exists() {
        return Err(format!(
            "config already exists at {}",
            config_path.display()
        ));
    }
    fs::write(&config_path, default_config_toml())
        .map_err(|error| format!("cannot write config: {error}"))?;
    Ok(config_path)
}

pub(crate) fn load_config_for_path(
    scan_path: &Path,
    main_config_path: Option<&Path>,
) -> Result<ScanConfig, String> {
    let mut config = ScanConfig::default();

    if let Some(path) = main_config_path {
        merge_config_file(&mut config, path)?;
    } else {
        let inferred_main = Path::new(CONFIG_FILE_NAME);
        if inferred_main.exists() {
            merge_config_file(&mut config, inferred_main)?;
        }
    }

    let target_config = scan_path.join(CONFIG_FILE_NAME);
    if target_config.exists() && Some(target_config.as_path()) != main_config_path {
        merge_config_file(&mut config, &target_config)?;
    }

    Ok(config)
}

fn merge_config_file(config: &mut ScanConfig, path: &Path) -> Result<(), String> {
    let content = fs::read_to_string(path)
        .map_err(|error| format!("cannot read config {}: {error}", path.display()))?;
    let file_config: FileConfig = toml::from_str(&content)
        .map_err(|error| format!("cannot parse config {}: {error}", path.display()))?;
    file_config.merge_into(config);
    Ok(())
}

#[derive(Debug, Deserialize)]
struct FileConfig {
    scan: Option<ScanSection>,
    rules: Option<RulesSection>,
}

impl FileConfig {
    fn merge_into(self, config: &mut ScanConfig) {
        if let Some(scan) = self.scan {
            if let Some(extensions) = scan.extensions {
                config.default_extensions = extensions;
            }
            if let Some(ignored_dirs) = scan.ignored_dirs {
                config.ignored_dirs = ignored_dirs;
            }
        }

        if let Some(rules) = self.rules {
            if let Some(rule) = rules.line_too_long
                && let Some(max_length) = rule.max_length
            {
                config.max_line_length = max_length;
            }
            if let Some(rule) = rules.todo_comment
                && let Some(markers) = rule.markers
            {
                config.todo_markers = markers;
            }
            if let Some(rule) = rules.nested_code
                && let Some(max_depth) = rule.max_depth
            {
                config.max_nesting_depth = max_depth;
            }
        }
    }
}

#[derive(Debug, Deserialize)]
struct ScanSection {
    extensions: Option<Vec<String>>,
    ignored_dirs: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct RulesSection {
    #[serde(rename = "line-too-long")]
    line_too_long: Option<LineTooLongSection>,
    #[serde(rename = "todo-comment")]
    todo_comment: Option<TodoCommentSection>,
    #[serde(rename = "nested-code")]
    nested_code: Option<NestedCodeSection>,
}

#[derive(Debug, Deserialize)]
struct LineTooLongSection {
    max_length: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct TodoCommentSection {
    markers: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct NestedCodeSection {
    max_depth: Option<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn loads_config_values_from_toml_file() {
        let root = test_root("loads_config_values_from_toml_file");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let config_path = root.join("smellguard.toml");
        std::fs::write(
            &config_path,
            r#"
[scan]
extensions = ["ts"]

[rules.nested-code]
max_depth = 3
"#,
        )
        .unwrap();

        let config = load_config_for_path(&root, Some(&config_path)).unwrap();

        assert_eq!(config.default_extensions, vec!["ts"]);
        assert_eq!(config.max_nesting_depth, 3);

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn target_root_config_overrides_main_config() {
        let root = test_root("target_root_config_overrides_main_config");
        let main = root.join("main");
        let target = root.join("target");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&main).unwrap();
        std::fs::create_dir_all(&target).unwrap();
        let main_config = main.join("smellguard.toml");
        std::fs::write(
            &main_config,
            r#"
[rules.nested-code]
max_depth = 5
"#,
        )
        .unwrap();
        std::fs::write(
            target.join("smellguard.toml"),
            r#"
[rules.nested-code]
max_depth = 3
"#,
        )
        .unwrap();

        let config = load_config_for_path(&target, Some(&main_config)).unwrap();

        assert_eq!(config.max_nesting_depth, 3);

        std::fs::remove_dir_all(root).unwrap();
    }

    fn test_root(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("smellguard-{name}-{}", std::process::id()))
    }
}
