use navaja_task_manager::application::ApplicationState;
use navaja_task_manager::process::{SortDirection, SortKey};

#[test]
fn application_state_keeps_search_and_sort_preferences() {
    let mut app = ApplicationState::new();
    app.set_query("firefox");
    app.set_sort(SortKey::Memory, SortDirection::Ascending);

    assert_eq!(app.query(), "firefox");
    assert!(app.visible_processes().is_empty());
}

#[test]
fn application_state_starts_with_an_empty_snapshot() {
    let app = ApplicationState::new();

    assert_eq!(app.process_count(), 0);
    assert!(app.system_snapshot().is_none());
}
