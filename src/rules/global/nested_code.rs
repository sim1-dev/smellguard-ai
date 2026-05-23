use crate::report::issue::{Issue, Severity};
use crate::rules::global::GlobalRule;
use crate::scanner::source_file::SourceFile;

pub(crate) struct NestedCodeRule {
    pub(crate) max_depth: usize,
}

impl GlobalRule for NestedCodeRule {
    fn check(&self, file: &SourceFile) -> Vec<Issue> {
        let mut depth = 0usize;
        let mut issues = Vec::new();
        let mut reported = false;

        for (index, line) in file.content.lines().enumerate() {
            for character in line.chars() {
                match character {
                    '{' => {
                        depth += 1;
                        if depth > self.max_depth && !reported {
                            issues.push(Issue::new(
                                "nested-code",
                                format!(
                                    "Code is nested {depth} levels deep, max is {}",
                                    self.max_depth
                                ),
                                Severity::Warning,
                                file.path.clone(),
                                index + 1,
                            ));
                            reported = true;
                        }
                    }
                    '}' => depth = depth.saturating_sub(1),
                    _ => {}
                }
            }
        }

        issues
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner::source_file::{Language, SourceFile};
    use std::path::PathBuf;

    #[test]
    fn flags_code_nested_deeper_than_configured_limit() {
        let rule = NestedCodeRule { max_depth: 3 };
        let file = source(
            "src/app.ts",
            "if (a) {\n  if (b) {\n    if (c) {\n      if (d) {\n        run();\n      }\n    }\n  }\n}\n",
        );

        let issues = rule.check(&file);

        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].rule_id, "nested-code");
        assert_eq!(issues[0].line, 4);
    }

    fn source(path: &str, content: &str) -> SourceFile {
        SourceFile {
            path: PathBuf::from(path),
            content: content.to_string(),
            language: Language::TypeScript,
        }
    }
}
