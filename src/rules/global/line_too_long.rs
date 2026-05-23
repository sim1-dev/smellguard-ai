use crate::report::issue::{Issue, Severity};
use crate::rules::global::GlobalRule;
use crate::scanner::source_file::SourceFile;

pub(crate) struct LineTooLongRule {
    pub(crate) max_length: usize,
}

impl GlobalRule for LineTooLongRule {
    fn check(&self, file: &SourceFile) -> Vec<Issue> {
        file.content
            .lines()
            .enumerate()
            .filter_map(|(index, line)| {
                let length = line.chars().count();
                (length > self.max_length).then(|| {
                    Issue::new(
                        "line-too-long",
                        format!("Line has {length} characters, max is {}", self.max_length),
                        Severity::Warning,
                        file.path.clone(),
                        index + 1,
                    )
                })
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
    fn flags_lines_over_configured_limit() {
        let rule = LineTooLongRule { max_length: 10 };
        let file = source("src/app.ts", "short\nthis line is too long\n");

        let issues = rule.check(&file);

        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].rule_id, "line-too-long");
        assert_eq!(issues[0].line, 2);
    }

    fn source(path: &str, content: &str) -> SourceFile {
        SourceFile {
            path: PathBuf::from(path),
            content: content.to_string(),
            language: Language::TypeScript,
        }
    }
}
