use sysinfo::{ProcessesToUpdate, System};

use super::ProcessInfo;

/// Owns the system sampler so CPU measurements can use successive refreshes.
pub struct ProcessManager {
    system: System,
}

impl Default for ProcessManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessManager {
    pub fn new() -> Self {
        Self {
            system: System::new(),
        }
    }

    /// Refreshes process data and returns a detached, UI-friendly snapshot.
    ///
    /// The caller controls the refresh cadence. Avoid calling this on every
    /// UI frame; a conservative interval should be selected and measured.
    pub fn refresh(&mut self) -> Vec<ProcessInfo> {
        self.system
            .refresh_processes(ProcessesToUpdate::All, true);

        self.system
            .processes()
            .iter()
            .map(|(pid, process)| ProcessInfo {
                pid: pid.as_u32(),
                name: process.name().to_string_lossy().into_owned(),
                cpu_usage_percent: Some(process.cpu_usage()),
                memory_bytes: process.memory(),
                status: Some(format!("{:?}", process.status())),
            })
            .collect()
    }
}
