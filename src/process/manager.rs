use sysinfo::{ProcessesToUpdate, System};

use crate::system::SystemSnapshot;

use super::ProcessInfo;

/// Owns the persistent sysinfo sampler and tracks whether CPU has a baseline.
pub struct ProcessManager {
    system: System,
    cpu_sample_ready: bool,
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
            cpu_sample_ready: false,
        }
    }

    /// Refresh process and system metrics.
    ///
    /// CPU percentages are unavailable on the first call because sysinfo
    /// needs two samples. The caller controls a conservative refresh interval.
    pub fn refresh(&mut self) -> Vec<ProcessInfo> {
        self.system.refresh_processes(ProcessesToUpdate::All, true);
        self.system.refresh_memory();
        self.system.refresh_cpu_usage();

        let cpu_is_ready = self.cpu_sample_ready;
        self.cpu_sample_ready = true;

        self.system
            .processes()
            .iter()
            .map(|(pid, process)| ProcessInfo {
                pid: pid.as_u32(),
                name: process.name().to_string_lossy().into_owned(),
                executable_path: process
                    .exe()
                    .map(|path| path.to_string_lossy().into_owned()),
                command_line: {
                    let command = process
                        .cmd()
                        .iter()
                        .map(|part| part.to_string_lossy())
                        .collect::<Vec<_>>()
                        .join(" ");
                    (!command.is_empty()).then_some(command)
                },
                parent_pid: process.parent().map(|parent| parent.as_u32()),
                start_time_seconds: Some(process.start_time()),
                cpu_usage_percent: cpu_is_ready.then_some(process.cpu_usage()),
                memory_bytes: process.memory(),
                status: Some(format!("{:?}", process.status())),
            })
            .collect()
    }

    /// Returns the latest system-wide metrics without triggering another sample.
    pub fn system_snapshot(&self) -> SystemSnapshot {
        SystemSnapshot {
            cpu_usage_percent: self
                .cpu_sample_ready
                .then_some(self.system.global_cpu_usage()),
            total_memory_bytes: self.system.total_memory(),
            used_memory_bytes: self.system.used_memory(),
            uptime_seconds: System::uptime(),
        }
    }
}
