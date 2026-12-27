use std::time::Duration;

use rig::providers::openai::OpenAIConfig;
use rig::run::output::OutputMode;
use rig::{Agent, AgentBuilder, serde_json};
use tokio::time::timeout;

use crate::config::Config;
use crate::triage::report::{AlertReport, fallback_report};
use crate::triage::tools::{DockerList, DockerLogs, KernelLog, TopProcesses};
use crate::triage::tools::{top_processes}; // manual call for snapshot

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
    let mut prompt = format!("ALERTS:\n{}", alerts.join("\n"));
    
    // note: these two calls do two full /proc refreshes (blocking sleeps) in async
    let top_procs_cpu = top_processes("cpu".to_owned(), 5).unwrap_or_else(|e| format!("Unavailable: {e}"));
    let top_procs_mem = top_processes("memory".to_owned(), 5).unwrap_or_else(|e| format!("Unavailable: {e}"));
    
    let formatted_procs = format!("\n\nPROCESS SNAPSHOTS:\nSorted by CPU usage:\n{}\nSorted by memory usage:\n{}", &top_procs_cpu, &top_procs_mem);
    prompt.push_str(&formatted_procs);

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
