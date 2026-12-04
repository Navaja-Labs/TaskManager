/// A normalized snapshot of a system process.
///
/// Memory is expressed in bytes. CPU usage is a percentage when the
/// operating system and sampling interval provide it. Optional values remain
/// optional rather than pretending unavailable data is zero.
#[derive(Debug, Clone, PartialEq)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_usage_percent: Option<f32>,
    pub memory_bytes: u64,
    pub status: Option<String>,
}

impl ProcessInfo {
    pub fn matches_query(&self, query: &str) -> bool {
        let query = query.trim();
        if query.is_empty() {
            return true;
        }

        self.name.to_lowercase().contains(&query.to_lowercase())
            || self.pid.to_string().contains(query)
    }
}
