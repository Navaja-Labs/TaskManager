use std::cmp::Ordering;

use super::ProcessInfo;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    Name,
    Pid,
    Cpu,
    Memory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    Ascending,
    Descending,
}

pub fn filter_processes<'a>(processes: &'a [ProcessInfo], query: &str) -> Vec<&'a ProcessInfo> {
    processes
        .iter()
        .filter(|process| process.matches_query(query))
        .collect()
}

pub fn sort_processes(processes: &mut [ProcessInfo], key: SortKey, direction: SortDirection) {
    processes.sort_by(|left, right| {
        let ordering = match key {
            SortKey::Name => left.name.to_lowercase().cmp(&right.name.to_lowercase()),
            SortKey::Pid => left.pid.cmp(&right.pid),
            SortKey::Cpu => compare_optional_f32(left.cpu_usage_percent, right.cpu_usage_percent),
            SortKey::Memory => left.memory_bytes.cmp(&right.memory_bytes),
        };
        match direction {
            SortDirection::Ascending => ordering,
            SortDirection::Descending => ordering.reverse(),
        }
    });
}

fn compare_optional_f32(left: Option<f32>, right: Option<f32>) -> Ordering {
    match (left, right) {
        (Some(left), Some(right)) => left.total_cmp(&right),
        (Some(_), None) => Ordering::Greater,
        (None, Some(_)) => Ordering::Less,
        (None, None) => Ordering::Equal,
    }
}
