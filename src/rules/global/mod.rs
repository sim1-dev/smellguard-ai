mod line_too_long;
mod nested_code;
mod todo_comment;

use crate::config::ScanConfig;
use crate::report::issue::Issue;
use crate::rules::global::line_too_long::LineTooLongRule;
use crate::rules::global::nested_code::NestedCodeRule;
use crate::rules::global::todo_comment::TodoCommentRule;
use crate::scanner::source_file::SourceFile;

pub(crate) trait GlobalRule {
    fn check(&self, file: &SourceFile) -> Vec<Issue>;
}

pub(crate) fn default_rules(config: &ScanConfig) -> Vec<Box<dyn GlobalRule>> {
    vec![
        Box::new(LineTooLongRule {
            max_length: config.max_line_length,
        }),
        Box::new(TodoCommentRule {
            markers: config.todo_markers.clone(),
        }),
        Box::new(NestedCodeRule {
            max_depth: config.max_nesting_depth,
        }),
    ]
}
