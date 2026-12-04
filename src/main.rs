use navaja_task_manager::process::{
    sort_processes, ProcessManager, SortDirection, SortKey,
};

fn main() {
    let mut manager = ProcessManager::new();
    let mut processes = manager.refresh();

    sort_processes(
        &mut processes,
        SortKey::Cpu,
        SortDirection::Descending,
    );

    println!("{:<8} {:>8} {:>12}  {}", "PID", "CPU %", "MEMORY", "PROCESS");
    for process in processes.iter().take(30) {
        println!(
            "{:<8} {:>8.1} {:>10.1} MiB  {}",
            process.pid,
            process.cpu_usage_percent.unwrap_or(0.0),
            process.memory_bytes as f64 / (1024.0 * 1024.0),
            process.name
        );
    }

    eprintln!("Showing up to 30 processes. This is an initial development CLI, not the final GUI.");
}
