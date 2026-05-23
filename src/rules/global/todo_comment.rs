use crate::report::issue::{Issue, Severity};
use crate::rules::global::GlobalRule;
use crate::scanner::source_file::SourceFile;

pub(crate) struct TodoCommentRule {
    pub(crate) markers: Vec<String>,
}

impl GlobalRule for TodoCommentRule {
    fn check(&self, file: &SourceFile) -> Vec<Issue> {
        file.content
            .lines()
            .enumerate()
            .filter(|(_, line)| self.markers.iter().any(|marker| line.contains(marker)))
            .map(|(index, _)| {
                Issue::new(
                    "todo-comment",
                    "Found TODO marker",
                    Severity::Info,
                    file.path.clone(),
                    index + 1,
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner::source_file::{Language, SourceFile};
    use std::path::PathBuf;

    #[test]
    fn flags_configured_todo_markers() {
        let rule = TodoCommentRule {
            markers: vec!["TODO".into()],
        };
        let file = source("src/app.ts", "// TODO clean up\n");

        let issues = rule.check(&file);

        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].rule_id, "todo-comment");
    }

    fn source(path: &str, content: &str) -> SourceFile {
        SourceFile {
            path: PathBuf::from(path),
            content: content.to_string(),
            language: Language::TypeScript,
        }
    }
}
