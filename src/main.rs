use std::thread;
use std::time::Duration;

use navaja_task_manager::application::ApplicationState;
use navaja_task_manager::formatting::{format_bytes, format_percent};
use navaja_task_manager::process::{sort_processes, SortDirection, SortKey};

fn main() {
    let query = std::env::args().nth(1).unwrap_or_default();
    let mut app = ApplicationState::new();
    app.set_query(query);

    // The first sample establishes a CPU baseline; the second measures usage.
    app.refresh();
    thread::sleep(Duration::from_secs(1));
    app.refresh();

    if let Some(system) = app.system_snapshot() {
        println!("NAVAJA TASK MANAGER — DEVELOPMENT CLI");
        println!(
            "CPU: {:>7}  RAM: {} / {} ({})  Uptime: {} h",
            format_percent(system.cpu_usage_percent),
            format_bytes(system.used_memory_bytes),
            format_bytes(system.total_memory_bytes),
            format_percent(system.memory_usage_percent()),
            system.uptime_seconds / 3600
        );
    }

    let mut processes = app.visible_processes();
    sort_processes(&mut processes, SortKey::Cpu, SortDirection::Descending);

    println!();
    println!("{:<8} {:>8} {:>12}  {:<24} {}", "PID", "CPU", "MEMORY", "PROCESS", "STATUS");
    for process in processes.iter().take(40) {
        println!(
            "{:<8} {:>8} {:>12}  {:<24.24} {}",
            process.pid,
            format_percent(process.cpu_usage_percent),
            format_bytes(process.memory_bytes),
            process.name,
            process.status.as_deref().unwrap_or("Unknown")
        );
    }

    println!();
    println!(
        "Showing {} of {} processes. Pass a search term as the first argument.",
        processes.len().min(40),
        app.process_count()
    );
    println!("This terminal view is temporary; the graphical toolkit has not been selected.");
}
