mod alerts;
mod config;
mod daemon;
mod sinks;
mod triage;
use std::time::Duration;

use bollard::Docker;
use daemon::system::*;

use sysinfo::System;

use crate::alerts::Alert;
use crate::daemon::docker::{DOCKER, collect_docker_metrics};
use crate::triage::report::AlertReport;

use alerts::check_alerts;
use config::Config;
use config::load_config;
use sinks::send::{send_all, send_resolved};
use triage::agent::{build_agent, run_alert};

#[tokio::main]
async fn main() {
    let mut sys = System::new().expect("failed to start system polling");
    sys.refresh_cpu_usage(); // usage is measured between two refreshes

    let (config, mut alert_states): (Config, Vec<Alert>) = load_config();
    let agent = build_agent(&config);
    let http = reqwest::Client::builder().timeout(Duration::from_secs(10)).build().expect("can't create http client");
    if config.sinks.is_empty() {
        eprintln!("no sinks configured, reports will only be printed");
    }

    loop {
        tokio::time::sleep(Duration::from_secs(5)).await;
        let mut metrics = collect_system_metrics(&mut sys);
        metrics.extend(collect_docker_metrics(&DOCKER).await);
        println!("{metrics:#?}");

        println!("---");
        let (to_report, resolved) = check_alerts(&mut alert_states, &metrics);
        if !resolved.is_empty() {
            println!("resolved: {resolved:#?}");
            send_resolved(&http, &config.sinks, &resolved).await;
        }
        if !to_report.is_empty() {
            let report: AlertReport = run_alert(&agent, &to_report).await;
            println!("report: {report:#?}");
            send_all(&http, &config.sinks, &report).await;
        }
    }
}
