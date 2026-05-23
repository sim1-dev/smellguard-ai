use std::path::PathBuf;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Language {
    Rust,
    TypeScript,
    Tsx,
    JavaScript,
    Jsx,
    Unknown,
}

impl Language {
    pub(crate) fn from_extension(extension: &str) -> Self {
        match extension {
            "ts" => Self::TypeScript,
            "tsx" => Self::Tsx,
            "js" => Self::JavaScript,
            "jsx" => Self::Jsx,
            "rs" => Self::Rust,
            _ => Self::Unknown,
        }
    }
}

pub(crate) struct SourceFile {
    pub(crate) path: PathBuf,
    pub(crate) content: String,
    pub(crate) language: Language,
}
