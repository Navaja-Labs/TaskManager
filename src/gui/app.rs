use std::time::Duration;

use iced::widget::{
    button, column, container, progress_bar, row, scrollable, svg, text, text_input,
};
use iced::{executor, time, Application, Command, Element, Length, Settings, Subscription, Theme};

use crate::application::ApplicationState;
use crate::formatting::{format_bytes, format_percent};
use crate::process::{ProcessInfo, SortDirection, SortKey};
use crate::system::SystemSnapshot;

const REFRESH_INTERVAL: Duration = Duration::from_secs(2);

#[derive(Debug, Clone)]
enum Message {
    Refresh,
    SearchChanged(String),
    ClearSearch,
    SelectProcess(u32),
    SortBy(SortKey),
}

pub fn run() -> iced::Result {
    NavajaApp::run(Settings {
        window: iced::window::Settings {
            size: [1180_u16, 780_u16].into(),
            min_size: Some([860_u16, 600_u16].into()),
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
        String::from("Navaja | Administrador de tareas")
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
            Message::ClearSearch => {
                self.search.clear();
                self.state.set_query(String::new());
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
        let selected = visible
            .iter()
            .find(|process| Some(process.pid) == self.selected_pid);

        let brand_mark = svg::Svg::new(svg::Handle::from_memory(
            include_bytes!("../../assets/navaja-mark.svg").to_vec(),
        ))
        .width(Length::Fixed(48.0))
        .height(Length::Fixed(48.0));

        let header = row![
            brand_mark,
            column![
                text("NAVAJA LABS").size(12),
                text("Administrador de tareas").size(27),
                text("Monitor del sistema y explorador de procesos").size(13),
            ]
            .spacing(3),
            iced::widget::Space::with_width(Length::Fill),
            button(text("↻  Actualizar").size(13))
                .padding([10, 16])
                .on_press(Message::Refresh),
        ]
        .align_items(iced::Alignment::Center);

        let metrics = metrics_view(snapshot);

        let search_bar = row![
            text_input(
                "Buscar procesos por nombre, PID, ejecutable o comando…",
                &self.search
            )
            .on_input(Message::SearchChanged)
            .padding([11, 13])
            .size(14)
            .width(Length::Fill),
            button(text("Limpiar").size(12))
                .padding([10, 13])
                .on_press(Message::ClearSearch),
        ]
        .spacing(8)
        .align_items(iced::Alignment::Center);

        let process_header = row![
            column![
                text("PROCESOS EN EJECUCIÓN").size(12),
                text(format!(
                    "{} visibles · {} en total",
                    visible.len(),
                    self.state.process_count()
                ))
                .size(11),
            ]
            .spacing(3),
            iced::widget::Space::with_width(Length::Fill),
            text("Actualización automática · 2 s").size(11),
        ]
        .align_items(iced::Alignment::Center);

        let sorting = row![
            sort_button("NOMBRE", SortKey::Name, self.sort_key, self.sort_direction),
            sort_button("PID", SortKey::Pid, self.sort_key, self.sort_direction),
            sort_button("CPU", SortKey::Cpu, self.sort_key, self.sort_direction),
            sort_button(
                "MEMORIA",
                SortKey::Memory,
                self.sort_key,
                self.sort_direction
            ),
        ]
        .spacing(6);

        let mut process_list = column![].spacing(5);
        for process in &visible {
            process_list = process_list.push(process_row(process, self.selected_pid, snapshot));
        }

        if visible.is_empty() {
            let empty_message = if self.search.trim().is_empty() {
                "Todavía no hay información de procesos."
            } else {
                "Ningún proceso coincide con la búsqueda."
            };
            process_list = process_list.push(
                container(
                    column![
                        text("Nada que mostrar").size(16),
                        text(empty_message).size(12),
                    ]
                    .spacing(6),
                )
                .padding(24)
                .width(Length::Fill),
            );
        }

        let process_section = container(
            column![
                process_header,
                sorting,
                scrollable(process_list).height(Length::Fill),
            ]
            .spacing(14),
        )
        .padding(16)
        .width(Length::FillPortion(3))
        .height(Length::Fill);

        let details_section = details_view(selected, snapshot);

        let footer = row![
            text("Navaja Labs").size(11),
            iced::widget::Space::with_width(Length::Fill),
            text("Modo de solo lectura · Sin controles de procesos").size(11),
        ];

        let layout = column![
            header,
            metrics,
            search_bar,
            row![process_section, details_section]
                .spacing(14)
                .height(Length::Fill),
            footer,
        ]
        .spacing(16)
        .padding(22)
        .height(Length::Fill);

        container(layout)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

fn metrics_view(snapshot: Option<&SystemSnapshot>) -> Element<'static, Message> {
    let (cpu_value, memory_value, memory_percent, uptime_value) = match snapshot {
        Some(snapshot) => (
            format_percent(snapshot.cpu_usage_percent),
            format!(
                "{} / {}",
                format_bytes(snapshot.used_memory_bytes),
                format_bytes(snapshot.total_memory_bytes)
            ),
            snapshot.memory_usage_percent().unwrap_or(0.0),
            format_uptime(snapshot.uptime_seconds),
        ),
        None => (String::from("—"), String::from("—"), 0.0, String::from("—")),
    };

    row![
        metric_card("PROCESADOR", cpu_value, None, "Uso global de CPU"),
        metric_card(
            "MEMORIA",
            memory_value,
            Some(memory_percent),
            "Memoria física utilizada"
        ),
        metric_card(
            "TIEMPO ACTIVO",
            uptime_value,
            None,
            "Tiempo desde el inicio del sistema"
        ),
    ]
    .spacing(12)
    .width(Length::Fill)
    .into()
}

fn metric_card(
    label: &'static str,
    value: String,
    progress: Option<f32>,
    caption: &'static str,
) -> Element<'static, Message> {
    let mut content = column![
        text(label).size(11),
        text(value).size(21),
        text(caption).size(10),
    ]
    .spacing(7);

    if let Some(percentage) = progress {
        content = content.push(progress_bar(0.0..=100.0, percentage.clamp(0.0, 100.0)));
    }

    container(content)
        .padding(15)
        .width(Length::FillPortion(1))
        .into()
}

fn sort_button(
    label: &'static str,
    key: SortKey,
    active_key: SortKey,
    direction: SortDirection,
) -> iced::widget::Button<'static, Message> {
    let indicator = if key == active_key {
        match direction {
            SortDirection::Ascending => " ↑",
            SortDirection::Descending => " ↓",
        }
    } else {
        ""
    };

    button(text(format!("{label}{indicator}")).size(11))
        .padding([7, 11])
        .on_press(Message::SortBy(key))
}

fn process_row<'a>(
    process: &ProcessInfo,
    selected_pid: Option<u32>,
    snapshot: Option<&SystemSnapshot>,
) -> iced::widget::Button<'a, Message> {
    let is_selected = selected_pid == Some(process.pid);
    let name = if process.name.is_empty() {
        String::from("(proceso sin nombre)")
    } else {
        process.name.clone()
    };
    let memory_share = snapshot
        .filter(|system| system.total_memory_bytes > 0)
        .map(|system| process.memory_bytes as f64 / system.total_memory_bytes as f64 * 100.0)
        .map(|value| format!("{value:.1}% de RAM"))
        .unwrap_or_else(|| String::from("—"));

    let marker = if is_selected { "●" } else { "○" };

    button(
        row![
            text(marker).size(10),
            column![
                text(name).size(13),
                text(format!(
                    "PID {} · {}",
                    process.pid,
                    process.status.as_deref().unwrap_or("Desconocido")
                ))
                .size(10),
            ]
            .spacing(3)
            .width(Length::Fill),
            column![
                text(format_percent(process.cpu_usage_percent)).size(12),
                text("CPU").size(9),
            ]
            .spacing(2)
            .width(Length::Shrink),
            column![
                text(format_bytes(process.memory_bytes)).size(12),
                text(memory_share).size(9),
            ]
            .spacing(2)
            .width(Length::Shrink),
        ]
        .spacing(12)
        .align_items(iced::Alignment::Center),
    )
    .width(Length::Fill)
    .padding([10, 11])
    .on_press(Message::SelectProcess(process.pid))
}

fn details_view(
    process: Option<&ProcessInfo>,
    snapshot: Option<&SystemSnapshot>,
) -> Element<'static, Message> {
    let content = match process {
        Some(process) => {
            let executable = process
                .executable_path
                .clone()
                .unwrap_or_else(|| String::from("No disponible"));
            let command = process
                .command_line
                .clone()
                .unwrap_or_else(|| String::from("No disponible"));
            let parent = process
                .parent_pid
                .map(|pid| pid.to_string())
                .unwrap_or_else(|| String::from("No disponible"));
            let started = process
                .start_time_seconds
                .map(|seconds| format!("{seconds} (marca de tiempo Unix)"))
                .unwrap_or_else(|| String::from("No disponible"));
            let memory_percent = snapshot
                .filter(|system| system.total_memory_bytes > 0)
                .map(|system| {
                    format!(
                        "{:.2}%",
                        process.memory_bytes as f64 / system.total_memory_bytes as f64 * 100.0
                    )
                })
                .unwrap_or_else(|| String::from("No disponible"));

            column![
                text("DETALLES DEL PROCESO").size(11),
                text(process.name.clone()).size(20),
                text(format!("ID del proceso · {}", process.pid)).size(11),
                detail_group("USO DE RECURSOS"),
                detail_line("Uso de CPU", format_percent(process.cpu_usage_percent)),
                detail_line("Memoria", format_bytes(process.memory_bytes)),
                detail_line("Porcentaje de RAM", memory_percent),
                detail_group("INFORMACIÓN DEL PROCESO"),
                detail_line(
                    "Estado",
                    process
                        .status
                        .clone()
                        .unwrap_or_else(|| "Desconocido".into())
                ),
                detail_line("PID del proceso padre", parent),
                detail_line("Inicio", started),
                detail_group("EJECUCIÓN"),
                detail_line("Ejecutable", executable),
                detail_line("Línea de comandos", command),
            ]
            .spacing(11)
        }
        None => column![
            text("DETALLES DEL PROCESO").size(11),
            text("Ningún proceso seleccionado").size(18),
            text("Selecciona un proceso de la lista para consultar su uso de recursos y los metadatos disponibles.").size(12),
        ]
        .spacing(12),
    };

    container(scrollable(content))
        .padding(16)
        .width(Length::FillPortion(2))
        .height(Length::Fill)
        .into()
}

fn detail_group(label: &'static str) -> Element<'static, Message> {
    text(label).size(10).into()
}

fn detail_line(label: &'static str, value: String) -> Element<'static, Message> {
    column![text(label).size(10), text(value).size(12)]
        .spacing(3)
        .width(Length::Fill)
        .into()
}

fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;

    if days > 0 {
        format!("{days} días, {hours} h y {minutes} min")
    } else if hours > 0 {
        format!("{hours} h y {minutes} min")
    } else {
        format!("{minutes} min")
    }
}
