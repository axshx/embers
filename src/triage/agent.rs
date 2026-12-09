use rig::providers::openai::OpenAIConfig;
use rig::run::output::OutputMode;
use rig::tool::ToolExecutionError;
use rig::{Agent, AgentBuilder, serde_json};

use crate::config::Config;
use crate::triage::report::{AlertReport, fallback_report};

// placeholder prompt
const PREAMBLE: &str = "You triage server alerts. Use your tools to find the cause, then report.";

#[rig::rig_tool]
fn kernel_log(lines: u32) -> Result<String, ToolExecutionError> {
    Ok(format!("todo: last {lines} kernel lines"))
}

pub fn build_agent(config: &Config) -> Agent {
    let model = OpenAIConfig::new(&config.agent.api_key)
        .with_base_url(&config.agent.base_url)
        .client()
        .chat(&config.agent.model);

    AgentBuilder::new(model)
        .preamble(PREAMBLE)
        .tool(KernelLog)
        .output_mode(OutputMode::Tool)
        .output_schema::<AlertReport>()
        .default_max_turns(config.agent.max_turns)
        .build()
}

pub async fn run_alert(agent: &Agent, alerts: &[String]) -> AlertReport {
    let prompt = format!("ALERTS:\n{}", alerts.join("\n"));
    let response = match agent.prompt(prompt).await {
        Ok(response) => response,
        Err(e) => {
            eprintln!("alert triage failed: {e}");
            return fallback_report(alerts, "The triage agent failed. Raw alert data below.");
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
