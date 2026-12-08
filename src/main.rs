mod alerts;
mod config;
mod daemon;
use std::time::Duration;

use bollard::Docker;
use daemon::system::*;

use sysinfo::System;

use crate::{alerts::Alert, daemon::docker::collect_docker_metrics};

use alerts::check_alerts;
use config::Config;
use config::load_config;

#[tokio::main]
async fn main() {
    let mut sys = System::new_all().expect("failed to start system polling");
    let docker = Docker::connect_with_local_defaults().expect("can't create docker client");

    let (config, mut alert_states): (Config, Vec<Alert>) = load_config();

    loop {
        tokio::time::sleep(Duration::from_secs(5)).await;
        let mut metrics = collect_system_metrics(&mut sys);
        metrics.extend(collect_docker_metrics(&docker).await);
        println!("{metrics:#?}");

        println!("---");
        let to_report = check_alerts(&mut alert_states, &metrics);
        if !to_report.is_empty() {
            println!("report: {to_report:?}");
        }
    }
}
