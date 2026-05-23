use crate::config::ScanConfig;
use crate::scanner::source_file::{Language, SourceFile};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

pub(crate) fn load_source_files(
    root: &Path,
    extensions: &[String],
    config: &ScanConfig,
) -> Result<Vec<SourceFile>, String> {
    let extensions = extensions.iter().map(String::as_str).collect();
    let ignored_dirs = config.ignored_dirs.iter().map(String::as_str).collect();
    let mut files = Vec::new();
    visit_dir(root, &extensions, &ignored_dirs, &mut files)?;
    files.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(files)
}

fn visit_dir(
    path: &Path,
    extensions: &BTreeSet<&str>,
    ignored_dirs: &BTreeSet<&str>,
    files: &mut Vec<SourceFile>,
) -> Result<(), String> {
    let entries = fs::read_dir(path).map_err(|error| format!("cannot read path: {error}"))?;

    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read directory entry: {error}"))?;
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|error| format!("cannot read file type: {error}"))?;

        if file_type.is_dir() {
            if should_skip_dir(&path, ignored_dirs) {
                continue;
            }

            visit_dir(&path, extensions, ignored_dirs, files)?;
        } else if file_type.is_file() && matches_extension(&path, extensions) {
            let content =
                fs::read_to_string(&path).map_err(|error| format!("cannot read file: {error}"))?;
            let extension = normalized_extension(&path).unwrap_or_default();
            files.push(SourceFile {
                path,
                content,
                language: Language::from_extension(&extension),
            });
        }
    }

    Ok(())
}

fn should_skip_dir(path: &Path, ignored_dirs: &BTreeSet<&str>) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| ignored_dirs.contains(name))
}

fn matches_extension(path: &Path, extensions: &BTreeSet<&str>) -> bool {
    normalized_extension(path)
        .as_deref()
        .is_some_and(|extension| extensions.contains(extension))
}

fn normalized_extension(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner::source_file::Language;
    use std::path::PathBuf;

    #[test]
    fn loads_matching_files_and_skips_ignored_dirs() {
        let root = test_root("loads_matching_files_and_skips_ignored_dirs");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::create_dir_all(root.join("node_modules/pkg")).unwrap();
        std::fs::write(root.join("src/app.ts"), "console.log('x');\n").unwrap();
        std::fs::write(root.join("src/app.txt"), "ignored\n").unwrap();
        std::fs::write(root.join("node_modules/pkg/app.ts"), "ignored\n").unwrap();

        let config = crate::config::ScanConfig::default();
        let files = load_source_files(&root, &["ts".to_string()], &config).unwrap();

        assert_eq!(files.len(), 1);
        assert_eq!(files[0].language, Language::TypeScript);
        assert_eq!(files[0].content, "console.log('x');\n");

        std::fs::remove_dir_all(root).unwrap();
    }

    fn test_root(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("smellguard-{name}-{}", std::process::id()))
    }
}
