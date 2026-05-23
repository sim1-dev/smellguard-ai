mod ts;

use crate::report::issue::Issue;
use crate::rules::language::ts::TypeScriptConsoleLogRule;
use crate::scanner::source_file::{Language, SourceFile};

pub(crate) trait LanguageRule {
    fn languages(&self) -> &'static [Language];
    fn check(&self, file: &SourceFile) -> Vec<Issue>;
}

pub(crate) fn default_rules() -> Vec<Box<dyn LanguageRule>> {
    vec![Box::new(TypeScriptConsoleLogRule)]
}
