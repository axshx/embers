use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, JsonSchema, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Warning,
    Critical,
}

// TODO: doc comments and length (max) are baked in compile
// to expose these for configuration later,
// the cheap way is to edit the preamble,
// built from the config, and let that prompt
// be overrideable as well
#[derive(Deserialize, JsonSchema, Debug)]
pub struct AlertReport {
    /// Under 10 words. The title is for what broke, not why.
    #[schemars(length(max = 120))]
    pub title: String,

    pub severity: Severity,

    /// 1-2 sentences. Cause if known, otherwise say it is unknown. Don't restate findings.
    #[schemars(length(max = 2000))]
    pub summary: String,

    /// At most 3. Only facts from the alerts or tool output, no speculation.
    #[schemars(length(max = 5))]
    pub findings: Vec<String>,

    /// At most 3, most urgent first. Specific to this host, not generic checklists.
    #[schemars(length(max = 10))]
    pub actions: Vec<String>,
}

// used when the agent can't produce a report, so the alert still goes out
pub fn fallback_report(alerts: &[String], summary: &str) -> AlertReport {
    AlertReport {
        title: format!("Alert fired: {}", alerts.join(", ")).chars().take(120).collect(),
        severity: Severity::Warning,
        summary: summary.to_string(),
        findings: alerts.iter().take(5).cloned().collect(),
        actions: vec!["Re-check the affected metric.".to_string()],
    }
}
