use std::{collections::HashMap, sync::LazyLock};
use sysinfo::{Disks, System};

// sysinfo returns measurements in bytes
// naming keys: system.<component>.<instance>.<measure>
// TODO: Implement more sysinfo metric collections
const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
pub fn collect_system_metrics(sys: &mut System) -> HashMap<String, f64> {
    let mut system_metrics: HashMap<String, f64> = HashMap::new();
    sys.refresh_memory();
    sys.refresh_cpu_usage();

    // ram
    system_metrics.insert(String::from("system.memory.total_gib"), sys.total_memory() as f64 / GIB);
    system_metrics.insert(String::from("system.memory.used_gib"), sys.used_memory() as f64 / GIB);
    let mem_pct = sys.used_memory() as f64 / sys.total_memory() as f64 * 100.0;
    system_metrics.insert(String::from("system.memory.used_pct"), mem_pct);

    if sys.total_swap() > 0 {
        system_metrics.insert(String::from("system.swap.total_gib"), sys.total_swap() as f64 / GIB);
        system_metrics.insert(String::from("system.swap.used_gib"), sys.used_swap() as f64 / GIB);
        let swap_pct = sys.used_swap() as f64 / sys.total_swap() as f64 * 100.0;
        system_metrics.insert(String::from("system.swap.used_pct"), swap_pct);
    }

    // cpu
    system_metrics.insert(String::from("system.cpu.global.used_pct"), sys.global_cpu_usage() as f64);
    for (i, cpu) in sys.cpus().iter().enumerate() {
        let key = format!("system.cpu.core{i}.used_pct");
        system_metrics.insert(key, cpu.usage() as f64);
    }

    // disks
    if let Ok(disks) = Disks::new_with_refreshed_list() {
        for disk in &disks {
            let disk_name = disk.name().to_string_lossy().trim_start_matches("/dev/").to_owned();
            let space_key = format!("system.disk.{disk_name}.total_gib");
            let avail_key = format!("system.disk.{disk_name}.available_gib");
            let used_key = format!("system.disk.{disk_name}.used_gib");
            let total = disk.total_space() as f64;
            let available = disk.available_space() as f64;
            system_metrics.insert(space_key, total / GIB);
            system_metrics.insert(avail_key, available / GIB);
            system_metrics.insert(used_key, (total - available) / GIB);
            let disk_pct = (total - available) / total * 100.0;
            system_metrics.insert(format!("system.disk.{disk_name}.used_pct"), disk_pct);
        }
    }

    system_metrics
}
