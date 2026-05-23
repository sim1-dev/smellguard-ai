use crate::report::issue::{Issue, Severity};
use std::fmt::Write;

pub(crate) fn format_text_report(mut issues: Vec<Issue>) -> String {
    issues.sort_by(|left, right| {
        left.file
            .cmp(&right.file)
            .then(left.line.cmp(&right.line))
            .then(left.rule_id.cmp(right.rule_id))
    });

    let mut output = String::new();
    for issue in &issues {
        writeln!(
            output,
            "{} {} {}:{} - {}",
            issue.severity.colored_label(),
            issue.rule_id,
            issue.file.display(),
            issue.line,
            issue.message
        )
        .expect("Error writing issues");
    }

    output.push('\n');
    if issues.is_empty() {
        output.push_str("Scan completed, no issues found\n");
        return output;
    }

    let (info_count, warning_count) =
        issues
            .iter()
            .fold((0, 0), |(info, warning), issue| match issue.severity {
                Severity::Info => (info + 1, warning),
                Severity::Warning => (info, warning + 1),
            });

    writeln!(
        output,
        "Scan completed, found {} issues ({} warnings, {} infos)",
        issues.len(),
        warning_count,
        info_count
    )
    .expect("Error writing scan completion message");

    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::issue::{Issue, Severity};
    use std::path::PathBuf;

    #[test]
    fn formats_issues_in_stable_order() {
        let issues = vec![
            Issue::new(
                "todo-comment",
                "Found TODO marker",
                Severity::Info,
                PathBuf::from("b.ts"),
                4,
            ),
            Issue::new(
                "line-too-long",
                "Line has 130 characters, max is 120",
                Severity::Warning,
                PathBuf::from("a.ts"),
                2,
            ),
        ];

        let output = format_text_report(issues);

        assert_eq!(
            output,
            "\u{1b}[33m[WARN]\u{1b}[0m line-too-long a.ts:2 - Line has 130 characters, max is 120\n\u{1b}[36m[INFO]\u{1b}[0m todo-comment b.ts:4 - Found TODO marker\n\nScan completed, found 2 issues (1 warnings, 1 infos)\n"
        );
    }

    #[test]
    fn formats_empty_report() {
        let output = format_text_report(Vec::new());

        assert_eq!(output, "\nScan completed, no issues found\n");
    }
}
