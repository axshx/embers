use std::time::Duration;

use rig::providers::openai::OpenAIConfig;
use rig::run::output::OutputMode;
use rig::{Agent, AgentBuilder, serde_json};
use tokio::time::timeout;

use crate::config::Config;
use crate::triage::report::{AlertReport, fallback_report};
use crate::triage::tools::{DockerList, DockerLogs, KernelLog, TopProcesses};

// placeholder prompt
const PREAMBLE: &str = "You triage server alerts. Use your tools to find the cause, then report.";

pub fn build_agent(config: &Config) -> Agent {
    let model = OpenAIConfig::new(&config.agent.api_key)
        .with_base_url(&config.agent.base_url)
        .client()
        .chat(&config.agent.model);

    AgentBuilder::new(model)
        .preamble(PREAMBLE)
        .tool(KernelLog)
        .tool(TopProcesses)
        .tool(DockerList)
        .tool(DockerLogs)
        .output_mode(OutputMode::Tool)
        .output_schema::<AlertReport>()
        .default_max_turns(config.agent.max_turns)
        .build()
}

pub async fn run_alert(agent: &Agent, alerts: &[String]) -> AlertReport {
    let prompt = format!("ALERTS:\n{}", alerts.join("\n"));
    let response = match timeout(Duration::from_secs(300), agent.prompt(prompt)).await {
        Ok(Ok(response)) => response,
        Ok(Err(e)) => {
            eprintln!("alert triage failed: {e}");
            return fallback_report(alerts, "The triage agent failed. Raw alert data below.");
        }
        Err(_) => {
            eprintln!("alert triage timed out");
            return fallback_report(alerts, "The triage agent timed out. Raw alert data below.");
        }
    };

    match serde_json::from_str(&response.output()) {
        Ok(report) => report,
        Err(e) => {
            eprintln!("alert triage failed: {e}");
            fallback_report(alerts, "The triage agent failed. Raw alert data below.")
        }
    }
}
