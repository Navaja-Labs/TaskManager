use navaja_task_manager::system::SystemSnapshot;

#[test]
fn memory_percentage_is_calculated_from_byte_values() {
    let snapshot = SystemSnapshot {
        cpu_usage_percent: Some(25.0),
        total_memory_bytes: 8_000,
        used_memory_bytes: 2_000,
        uptime_seconds: 60,
    };

    assert_eq!(snapshot.memory_usage_percent(), Some(25.0));
}

#[test]
fn memory_percentage_is_unavailable_when_total_memory_is_zero() {
    let snapshot = SystemSnapshot {
        cpu_usage_percent: None,
        total_memory_bytes: 0,
        used_memory_bytes: 0,
        uptime_seconds: 0,
    };

    assert_eq!(snapshot.memory_usage_percent(), None);
}
