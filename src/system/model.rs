/// A lightweight snapshot of system-wide resource metrics.
#[derive(Debug, Clone, PartialEq)]
pub struct SystemSnapshot {
    /// Global CPU usage as a percentage, unavailable until a second sample.
    pub cpu_usage_percent: Option<f32>,
    /// Total physical memory reported by the operating system, in bytes.
    pub total_memory_bytes: u64,
    /// Used physical memory reported by the operating system, in bytes.
    pub used_memory_bytes: u64,
    /// System uptime in seconds.
    pub uptime_seconds: u64,
}

impl SystemSnapshot {
    pub fn memory_usage_percent(&self) -> Option<f32> {
        if self.total_memory_bytes == 0 {
            return None;
        }

        Some(self.used_memory_bytes as f32 / self.total_memory_bytes as f32 * 100.0)
    }
}
