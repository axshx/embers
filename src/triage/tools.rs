use crate::System;
use bollard::query_parameters::{ListContainersOptionsBuilder, LogsOptionsBuilder};
use rig::tool::ToolExecutionError;
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;
use sysinfo::ProcessRefreshKind;

use futures_util::stream::TryStreamExt;

use crate::daemon::docker::DOCKER;

// note to self: LazyLock is like cache
// run nonce, then returned cached result
static HOST: LazyLock<&'static str> = LazyLock::new(|| if Path::new("/host").is_dir() { "/host" } else { "/" });

/// Recent kernel messages on the host, e.g. OOM kills and disk errors.
#[rig::rig_tool]
pub fn kernel_log(lines: u32) -> Result<String, ToolExecutionError> {
    let clamped_lines: &str = &lines.clamp(1, 1000).to_string();

    let output = match Command::new("chroot")
        .args([*HOST, "journalctl", "-k", "-n", clamped_lines, "--no-pager", "-q"])
        .output()
    {
        Ok(output) => output,
        Err(e) => return Err(ToolExecutionError::from_error(e)),
    };

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(ToolExecutionError::other(err));
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The host's busiest processes, sorted by "cpu" or "memory".
#[rig::rig_tool]
pub fn top_processes(sort_by: String, limit: u32) -> Result<String, ToolExecutionError> {
    // exe, cwd, environ etc. need ptrace access, which docker's apparmor profile denies
    let kind = ProcessRefreshKind::nothing().with_cpu().with_memory().without_tasks();
    let mut sys = match System::new() {
        Ok(sys) => sys,
        Err(e) => return Err(ToolExecutionError::from_error(e)),
    };

    // cpu usage is measured between two refreshes
    sys.refresh_processes_specifics(sysinfo::ProcessesToUpdate::All, true, kind);
    std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
    sys.refresh_processes_specifics(sysinfo::ProcessesToUpdate::All, true, kind);

    let mut procs: Vec<_> = sys.processes().values().collect();

    if sort_by == "memory" {
        procs.sort_by(|a, b| b.memory().cmp(&a.memory()));
    } else {
        procs.sort_by(|a, b| b.cpu_usage().total_cmp(&a.cpu_usage()));
    }

    procs.truncate(limit as usize);

    let mut lines: Vec<String> = Vec::new();
    for proc in procs {
        let pid = proc.pid();
        let name = proc.name().to_string_lossy();
        let mem = proc.memory() / 1024 / 1024;
        let cpu = proc.cpu_usage();

        lines.push(format!("{name} ({pid}): mem {mem} MB, cpu {cpu:.1}%"));
    }

    Ok(lines.join("\n"))
}

/// List all containers, including stopped ones.
#[rig::rig_tool]
pub async fn docker_list() -> Result<String, ToolExecutionError> {
    let opts = ListContainersOptionsBuilder::default().all(true).build();
    let containers = match DOCKER.list_containers(Some(opts)).await {
        Ok(containers) => containers,
        Err(e) => return Err(ToolExecutionError::from_error(e)),
    };

    let mut lines: Vec<String> = Vec::new();
    for c in containers {
        let name = c.names.unwrap_or_default().join(", ");
        let image = c.image.unwrap_or_default();
        let status = c.status.unwrap_or_default();
        lines.push(format!("{name} | {image} | {status}"));
    }

    Ok(lines.join("\n"))
}

/// The last lines of a container's logs. Max 2000.
#[rig::rig_tool]
pub async fn docker_logs(name: String, lines: String) -> Result<String, ToolExecutionError> {
    let opts = LogsOptionsBuilder::default().stdout(true).stderr(true).tail(&lines).build();
    let mut log_stream = DOCKER.logs(&name, Some(opts));
    let mut out = String::new();
    loop {
        match log_stream.try_next().await {
            Ok(Some(log)) => out.push_str(&log.to_string()),
            Ok(None) => return Ok(out),
            Err(e) => return Err(ToolExecutionError::from_error(e)),
        };
    }
}
