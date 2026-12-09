mod alerts;
mod config;
mod daemon;
mod sinks;
mod triage;
use std::time::Duration;

use bollard::Docker;
use daemon::system::*;

use sysinfo::System;

use crate::triage::report::AlertReport;
use crate::{alerts::Alert, daemon::docker::collect_docker_metrics};

use alerts::check_alerts;
use config::Config;
use config::load_config;
use sinks::send::send_all;
use triage::agent::{build_agent, run_alert};

#[tokio::main]
async fn main() {
    let mut sys = System::new_all().expect("failed to start system polling");
    let docker = Docker::connect_with_local_defaults().expect("can't create docker client");

    let (config, mut alert_states): (Config, Vec<Alert>) = load_config();
    let agent = build_agent(&config);
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .expect("can't create http client");
    if config.sinks.is_empty() {
        eprintln!("no sinks configured, reports will only be printed");
    }

    loop {
        tokio::time::sleep(Duration::from_secs(5)).await;
        let mut metrics = collect_system_metrics(&mut sys);
        metrics.extend(collect_docker_metrics(&docker).await);
        println!("{metrics:#?}");

        println!("---");
        let to_report = check_alerts(&mut alert_states, &metrics);
        if !to_report.is_empty() {
            let report: AlertReport = run_alert(&agent, &to_report).await;
            println!("report: {report:#?}");
            send_all(&http, &config.sinks, &report).await;
        }
    }
}
