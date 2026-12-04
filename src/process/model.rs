/// A normalized, detached snapshot of a system process.
#[derive(Debug, Clone, PartialEq)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub executable_path: Option<String>,
    pub command_line: Option<String>,
    pub parent_pid: Option<u32>,
    pub start_time_seconds: Option<u64>,
    pub cpu_usage_percent: Option<f32>,
    /// Memory metric exposed by sysinfo, in bytes.
    pub memory_bytes: u64,
    pub status: Option<String>,
}

impl ProcessInfo {
    pub fn matches_query(&self, query: &str) -> bool {
        let query = query.trim();
        if query.is_empty() {
            return true;
        }

        let needle = query.to_lowercase();
        self.name.to_lowercase().contains(&needle)
            || self.pid.to_string().contains(query)
            || self
                .executable_path
                .as_ref()
                .is_some_and(|path| path.to_lowercase().contains(&needle))
            || self
                .command_line
                .as_ref()
                .is_some_and(|line| line.to_lowercase().contains(&needle))
    }
}
