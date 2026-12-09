use crate::triage::report::AlertReport;

// title is left out, discord puts it in the embed title
pub fn to_markdown(report: &AlertReport) -> String {
    let mut out = format!("**Severity:** {:?}\n\n{}\n", report.severity, report.summary);
    out.push_str("\n### Findings\n");
    for f in &report.findings {
        out.push_str(&format!("- {f}\n"));
    }
    out.push_str("\n### Recommended Actions\n");
    for a in &report.actions {
        out.push_str(&format!("- {a}\n"));
    }
    out
}

// slack and telegram don't render standard markdown
pub fn to_plain(report: &AlertReport) -> String {
    let mut out = format!("{}\nSeverity: {:?}\n\n{}\n", report.title, report.severity, report.summary);
    out.push_str("\nFindings:\n");
    for f in &report.findings {
        out.push_str(&format!("- {f}\n"));
    }
    out.push_str("\nRecommended actions:\n");
    for a in &report.actions {
        out.push_str(&format!("- {a}\n"));
    }
    out
}
