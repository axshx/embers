use bollard::Docker;
use bollard::query_parameters::{ListContainersOptionsBuilder, StatsOptionsBuilder};
use futures_util::StreamExt;
use std::collections::HashMap;
use std::sync::LazyLock;

pub static DOCKER: LazyLock<Docker> =
    LazyLock::new(|| Docker::connect_with_local_defaults().expect("can't create docker client"));

// naming keys: docker.<container>.<measure>
const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
pub async fn collect_docker_metrics(docker: &Docker) -> HashMap<String, f64> {
    let mut docker_metrics: HashMap<String, f64> = HashMap::new();

    let opts = ListContainersOptionsBuilder::default().all(false).build();
    let Ok(containers) = docker.list_containers(Some(opts)).await else { return docker_metrics };

    for container in containers {
        let Some(id) = container.id else { continue };
        // docker prefixes names with a slash
        let name = container
            .names
            .and_then(|n| n.into_iter().next())
            .map(|n| n.trim_start_matches('/').to_owned())
            .unwrap_or(id.clone());

        let opts = StatsOptionsBuilder::default().stream(false).build();
        let Some(Ok(stats)) = docker.stats(&id, Some(opts)).next().await else { continue };

        // memory
        if let Some(mem) = stats.memory_stats {
            if let Some(usage) = mem.usage {
                docker_metrics.insert(format!("docker.{name}.memory.used_gib"), usage as f64 / GIB);
            }
            if let Some(limit) = mem.limit {
                docker_metrics.insert(format!("docker.{name}.memory.total_gib"), limit as f64 / GIB);
            }
            if let Some(limit) = mem.limit
                && let Some(usage) = mem.usage
            {
                let pct = usage as f64 / limit as f64 * 100.0;
                docker_metrics.insert(format!("docker.{name}.memory.used_pct"), pct);
            }
        }

        // cpu, docker gives cumulative counters so the delta against the previous sample
        if let (Some(cpu), Some(precpu)) = (stats.cpu_stats, stats.precpu_stats) {
            let total = |c: &bollard::models::ContainerCpuStats| {
                c.cpu_usage.as_ref().and_then(|u| u.total_usage).unwrap_or(0) as f64
            };
            let cpu_delta = total(&cpu) - total(&precpu);
            let sys_delta = cpu.system_cpu_usage.unwrap_or(0) as f64 - precpu.system_cpu_usage.unwrap_or(0) as f64;
            let cores = cpu.online_cpus.unwrap_or(1) as f64;
            if sys_delta > 0.0 {
                docker_metrics.insert(format!("docker.{name}.cpu.used_pct"), cpu_delta / sys_delta * cores * 100.0);
            }
        }
    }

    docker_metrics
}
