use crate::report::issue::{Issue, Severity};
use crate::rules::language::LanguageRule;
use crate::scanner::source_file::{Language, SourceFile};

pub(crate) struct TypeScriptConsoleLogRule;

impl LanguageRule for TypeScriptConsoleLogRule {
    fn languages(&self) -> &'static [Language] {
        &[Language::TypeScript, Language::Tsx]
    }

    fn check(&self, file: &SourceFile) -> Vec<Issue> {
        file.content
            .lines()
            .enumerate()
            .filter(|(_, line)| line.contains("console.log"))
            .map(|(index, _)| {
                Issue::new(
                    "ts-console-log",
                    "Avoid console.log in committed TypeScript code",
                    Severity::Warning,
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
    fn flags_console_log_in_typescript() {
        let rule = TypeScriptConsoleLogRule;
        let file = source(
            "src/app.ts",
            "console.log('debug');\n",
            Language::TypeScript,
        );

        let issues = rule.check(&file);

        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].rule_id, "ts-console-log");
    }

    fn source(path: &str, content: &str, language: Language) -> SourceFile {
        SourceFile {
            path: PathBuf::from(path),
            content: content.to_string(),
            language,
        }
    }
}
