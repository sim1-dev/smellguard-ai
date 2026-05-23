use crate::config::ScanConfig;
use crate::report::issue::Issue;
use crate::rules::{global, language};
use crate::scanner::source_file::SourceFile;

pub(crate) struct Scanner {
    global_rules: Vec<Box<dyn global::GlobalRule>>,
    language_rules: Vec<Box<dyn language::LanguageRule>>,
}

impl Scanner {
    pub(crate) fn new(config: &ScanConfig) -> Self {
        Self {
            global_rules: global::default_rules(config),
            language_rules: language::default_rules(),
        }
    }

    pub(crate) fn scan(&self, files: Vec<SourceFile>) -> Vec<Issue> {
        let mut issues = Vec::new();

        for file in &files {
            for rule in &self.global_rules {
                issues.extend(rule.check(file))
            }

            for rule in &self.language_rules {
                if rule.languages().contains(&file.language) {
                    issues.extend(rule.check(file))
                }
            }
        }

        issues
    }
}
