use std::path::PathBuf;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Severity {
    Info,
    Warning,
}

impl Severity {
    pub(crate) fn colored_label(&self) -> &'static str {
        match self {
            Self::Info => "\u{1b}[36m[INFO]\u{1b}[0m",
            Self::Warning => "\u{1b}[33m[WARN]\u{1b}[0m",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Issue {
    pub(crate) rule_id: &'static str,
    pub(crate) message: String,
    pub(crate) severity: Severity,
    pub(crate) file: PathBuf,
    pub(crate) line: usize,
}

impl Issue {
    pub(crate) fn new(
        rule_id: &'static str,
        message: impl Into<String>,
        severity: Severity,
        file: PathBuf,
        line: usize,
    ) -> Self {
        Self {
            rule_id,
            message: message.into(),
            severity,
            file,
            line,
        }
    }
}
