use std::time::Duration;

use iced::widget::{button, column, container, progress_bar, row, scrollable, text, text_input};
use iced::{
    executor, time, Application, Command, Element, Length, Settings, Subscription, Theme,
};

use crate::application::ApplicationState;
use crate::formatting::{format_bytes, format_percent};
use crate::process::{ProcessInfo, SortDirection, SortKey};
use crate::system::SystemSnapshot;

const REFRESH_INTERVAL: Duration = Duration::from_secs(2);

#[derive(Debug, Clone)]
enum Message {
    Refresh,
    SearchChanged(String),
    SelectProcess(u32),
    SortBy(SortKey),
}

pub fn run() -> iced::Result {
    NavajaApp::run(Settings {
        window: iced::window::Settings {
            size: iced::Size::new(1120.0, 760.0),
            min_size: Some(iced::Size::new(820.0, 560.0)),
            ..iced::window::Settings::default()
        },
        ..Settings::default()
    })
}

struct NavajaApp {
    state: ApplicationState,
    search: String,
    selected_pid: Option<u32>,
    sort_key: SortKey,
    sort_direction: SortDirection,
}

impl Application for NavajaApp {
    type Executor = executor::Default;
    type Message = Message;
    type Theme = Theme;
    type Flags = ();

    fn new(_: ()) -> (Self, Command<Message>) {
        let mut state = ApplicationState::new();
        state.refresh();
        (
            Self {
                state,
                search: String::new(),
                selected_pid: None,
                sort_key: SortKey::Cpu,
                sort_direction: SortDirection::Descending,
            },
            Command::none(),
        )
    }

    fn title(&self) -> String {
        String::from("Navaja Task Manager")
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::Refresh => self.state.refresh(),
            Message::SearchChanged(value) => {
                self.search = value;
                self.state.set_query(self.search.clone());
            }
            Message::SelectProcess(pid) => self.selected_pid = Some(pid),
            Message::SortBy(key) => {
                if self.sort_key == key {
                    self.sort_direction = match self.sort_direction {
                        SortDirection::Ascending => SortDirection::Descending,
                        SortDirection::Descending => SortDirection::Ascending,
                    };
                } else {
                    self.sort_key = key;
                    self.sort_direction = SortDirection::Descending;
                }
                self.state.set_sort(self.sort_key, self.sort_direction);
            }
        }
        Command::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        time::every(REFRESH_INTERVAL).map(|_| Message::Refresh)
    }

    fn view(&self) -> Element<'_, Message> {
        let snapshot = self.state.system_snapshot();
        let visible = self.state.visible_processes();

        let header = column![
            text("NAVAJA TASK MANAGER").size(26),
            text("System overview · Process explorer").size(13),
        ]
        .spacing(4);

        let metrics = metric_panel(snapshot);
        let search = text_input("Search by name, PID, path or command line…", &self.search)
            .on_input(Message::SearchChanged)
            .padding(10)
            .size(14);

        let sorting = row![
            sort_button("Process", SortKey::Name),
            sort_button("PID", SortKey::Pid),
            sort_button("CPU", SortKey::Cpu),
            sort_button("Memory", SortKey::Memory),
        ]
        .spacing(8);

        let mut process_list = column![].spacing(4);
        for process in &visible {
            process_list = process_list.push(process_button(process, self.selected_pid));
        }
        if visible.is_empty() {
            process_list = process_list.push(text("No processes match this search.").size(13));
        }

        let table = container(
            column![
                row![
                    text(format!("PROCESSES · {}", visible.len())).size(12),
                    text("Select a row to inspect details").size(11),
                ]
                .spacing(16),
                sorting,
                scrollable(process_list).height(Length::Fill),
            ]
            .spacing(12),
        )
        .padding(16)
        .width(Length::FillPortion(3))
        .height(Length::Fill);

        let details = detail_panel(
            visible.iter().find(|process| Some(process.pid) == self.selected_pid),
        );

        let content = column![
            header,
            metrics,
            search,
            row![table, details].spacing(14).height(Length::Fill),
            text("Refresh interval: 2 seconds · Read-only mode").size(11),
        ]
        .spacing(16)
        .padding(22)
        .height(Length::Fill);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

fn metric_panel(snapshot: Option<&SystemSnapshot>) -> Element<'static, Message> {
    let (cpu, memory, uptime, memory_percent) = match snapshot {
        Some(snapshot) => (
            format_percent(snapshot.cpu_usage_percent),
            format!(
                "{} / {}",
                format_bytes(snapshot.used_memory_bytes),
                format_bytes(snapshot.total_memory_bytes)
            ),
            format_uptime(snapshot.uptime_seconds),
            snapshot.memory_usage_percent().unwrap_or(0.0),
        ),
        None => (String::from("—"), String::from("—"), String::from("—"), 0.0),
    };

    row![
        metric_card("CPU USAGE", cpu, None),
        metric_card("MEMORY", memory, Some(memory_percent)),
        metric_card("UPTIME", uptime, None),
    ]
    .spacing(12)
    .width(Length::Fill)
    .into()
}

fn metric_card(
    label: &'static str,
    value: String,
    progress: Option<f32>,
) -> Element<'static, Message> {
    let mut content = column![text(label).size(11), text(value).size(21)].spacing(8);
    if let Some(value) = progress {
        content = content.push(progress_bar(0.0..=100.0, value.clamp(0.0, 100.0)));
    }
    container(content)
        .padding(14)
        .width(Length::FillPortion(1))
        .into()
}

fn sort_button(label: &'static str, key: SortKey) -> iced::widget::Button<'static, Message> {
    button(text(label).size(12))
        .padding([7, 11])
        .on_press(Message::SortBy(key))
}

fn process_button<'a>(
    process: &ProcessInfo,
    selected_pid: Option<u32>,
) -> iced::widget::Button<'a, Message> {
    let marker = if selected_pid == Some(process.pid) { "▸ " } else { "  " };
    let label = format!(
        "{marker}{:<7} {:>7} {:>10}   {}",
        process.pid,
        format_percent(process.cpu_usage_percent),
        format_bytes(process.memory_bytes),
        process.name
    );
    button(text(label).size(12))
        .width(Length::Fill)
        .padding([9, 10])
        .on_press(Message::SelectProcess(process.pid))
}

fn detail_panel(process: Option<&ProcessInfo>) -> Element<'static, Message> {
    let content = match process {
        Some(process) => {
            let executable = process.executable_path.clone().unwrap_or_else(|| "Unavailable".into());
            let command = process.command_line.clone().unwrap_or_else(|| "Unavailable".into());
            let parent = process.parent_pid.map(|pid| pid.to_string()).unwrap_or_else(|| "Unavailable".into());
            let started = process.start_time_seconds.map(|time| format!("{time} s since epoch")).unwrap_or_else(|| "Unavailable".into());
            column![
                text("PROCESS DETAILS").size(12),
                text(process.name.clone()).size(20),
                detail_line("PID", process.pid.to_string()),
                detail_line("CPU", format_percent(process.cpu_usage_percent)),
                detail_line("Memory", format_bytes(process.memory_bytes)),
                detail_line("Status", process.status.clone().unwrap_or_else(|| "Unknown".into())),
                detail_line("Parent PID", parent),
                detail_line("Started", started),
                text("EXECUTABLE").size(11),
                text(executable).size(11),
                text("COMMAND LINE").size(11),
                text(command).size(11),
            ]
            .spacing(12)
        }
        None => column![
            text("PROCESS DETAILS").size(12),
            text("Select a process").size(18),
            text("Choose a process from the list to inspect its available metadata.").size(12),
        ]
        .spacing(12),
    };

    container(scrollable(content))
        .padding(16)
        .width(Length::FillPortion(2))
        .height(Length::Fill)
        .into()
}

fn detail_line(label: &'static str, value: String) -> Element<'static, Message> {
    column![text(label).size(10), text(value).size(13)]
        .spacing(3)
        .into()
}

fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;
    format!("{days}d {hours}h {minutes}m")
}
