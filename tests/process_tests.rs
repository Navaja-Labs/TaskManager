use navaja_task_manager::process::{
    filter_processes, sort_processes, ProcessInfo, SortDirection, SortKey,
};

fn sample_process(pid: u32, name: &str, cpu: Option<f32>, memory: u64) -> ProcessInfo {
    ProcessInfo {
        pid,
        name: name.to_owned(),
        executable_path: None,
        command_line: None,
        parent_pid: None,
        start_time_seconds: None,
        cpu_usage_percent: cpu,
        memory_bytes: memory,
        status: Some("Run".to_owned()),
    }
}

#[test]
fn filters_by_process_name_without_case_sensitivity() {
    let processes = vec![
        sample_process(10, "Firefox", Some(2.0), 100),
        sample_process(20, "terminal", Some(1.0), 200),
    ];
    let found = filter_processes(&processes, "FIRE");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].pid, 10);
}

#[test]
fn filters_by_pid() {
    let processes = vec![
        sample_process(1234, "worker", None, 100),
        sample_process(5678, "service", None, 200),
    ];
    let found = filter_processes(&processes, "567");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].pid, 5678);
}

#[test]
fn filters_by_executable_and_command_line() {
    let mut process = sample_process(42, "worker", None, 0);
    process.executable_path = Some("/usr/bin/example-worker".to_owned());
    process.command_line = Some("example-worker --mode background".to_owned());
    assert_eq!(
        filter_processes(&[process.clone()], "example-worker").len(),
        1
    );
    assert_eq!(filter_processes(&[process], "--mode").len(), 1);
}

#[test]
fn empty_query_matches_every_process() {
    let processes = vec![
        sample_process(1, "init", None, 100),
        sample_process(2, "worker", None, 200),
    ];
    assert_eq!(filter_processes(&processes, " ").len(), 2);
}

#[test]
fn sorts_by_memory_descending() {
    let mut processes = vec![
        sample_process(1, "small", Some(0.1), 100),
        sample_process(2, "large", Some(0.2), 900),
    ];
    sort_processes(&mut processes, SortKey::Memory, SortDirection::Descending);
    assert_eq!(processes[0].name, "large");
}

#[test]
fn sorts_by_name_ascending() {
    let mut processes = vec![
        sample_process(1, "Zulu", None, 0),
        sample_process(2, "alpha", None, 0),
    ];
    sort_processes(&mut processes, SortKey::Name, SortDirection::Ascending);
    assert_eq!(processes[0].name, "alpha");
}

#[test]
fn unavailable_cpu_is_sorted_before_measured_cpu() {
    let mut processes = vec![
        sample_process(1, "measured", Some(5.0), 0),
        sample_process(2, "unavailable", None, 0),
    ];
    sort_processes(&mut processes, SortKey::Cpu, SortDirection::Ascending);
    assert_eq!(processes[0].name, "unavailable");
}
