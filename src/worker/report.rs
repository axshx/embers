use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, JsonSchema, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Warning,
    Critical,
}

#[derive(Deserialize, JsonSchema, Debug)]
pub struct AlertReport {
    #[schemars(length(max = 120))]
    pub title: String,
    pub severity: Severity,
    #[schemars(length(max = 2000))]
    pub summary: String,
    #[schemars(length(max = 10))]
    pub findings: Vec<String>,
    #[schemars(length(max = 10))]
    pub actions: Vec<String>,
}

// used when the agent can't produce a report, so the alert still goes out
pub fn fallback_report(alerts: &[String], summary: &str) -> AlertReport {
    AlertReport {
        title: format!("Alert fired: {}", alerts.join(", ")).chars().take(120).collect(),
        severity: Severity::Warning,
        summary: summary.to_string(),
        findings: alerts.iter().take(10).cloned().collect(),
        actions: vec!["Re-check the affected metric.".to_string()],
    }
}
