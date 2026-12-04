use crate::process::{
    filter_processes, sort_processes, ProcessInfo, ProcessManager, SortDirection, SortKey,
};
use crate::system::SystemSnapshot;

/// Coordinates process sampling and presentation state without depending on a GUI.
pub struct ApplicationState {
    manager: ProcessManager,
    processes: Vec<ProcessInfo>,
    system: Option<SystemSnapshot>,
    query: String,
    sort_key: SortKey,
    sort_direction: SortDirection,
}

impl Default for ApplicationState {
    fn default() -> Self {
        Self::new()
    }
}

impl ApplicationState {
    pub fn new() -> Self {
        Self {
            manager: ProcessManager::new(),
            processes: Vec::new(),
            system: None,
            query: String::new(),
            sort_key: SortKey::Cpu,
            sort_direction: SortDirection::Descending,
        }
    }

    /// Collect one sample. The caller controls the refresh interval.
    pub fn refresh(&mut self) {
        self.processes = self.manager.refresh();
        self.system = Some(self.manager.system_snapshot());
    }

    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn set_sort(&mut self, key: SortKey, direction: SortDirection) {
        self.sort_key = key;
        self.sort_direction = direction;
    }

    pub fn system_snapshot(&self) -> Option<&SystemSnapshot> {
        self.system.as_ref()
    }

    pub fn process_count(&self) -> usize {
        self.processes.len()
    }

    /// Returns an owned, filtered and sorted view for a UI or CLI renderer.
    pub fn visible_processes(&self) -> Vec<ProcessInfo> {
        let mut visible: Vec<ProcessInfo> = filter_processes(&self.processes, &self.query)
            .into_iter()
            .cloned()
            .collect();

        sort_processes(&mut visible, self.sort_key, self.sort_direction);
        visible
    }
}
