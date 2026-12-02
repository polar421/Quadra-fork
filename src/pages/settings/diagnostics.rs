use super::SettingsMessage;
use super::bound_rows::switch;
use crate::backend;
use crate::components::file_dialog;
use crate::components::preferences::{
    caption, heading, preference_group, preference_row, push_button, searchable,
};
use crate::components::style::{self, Emphasis, Look};
use crate::quadra::Message;
use crate::state::{
    AppState, Availability, CompatibilityGroup, CompatibilityOverview, CompatibilityReport,
    CompatibilityReports, LaunchOutcome,
};
use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use std::path::PathBuf;

const COMPATIBILITY_EXPORT: &str = "quadra-compatibility.json";
const GROUPS_SHOWN: usize = 5;

fn availability_word(availability: &Availability) -> &'static str {
    match availability {
        Availability::Unknown => "checking",
        Availability::Available => "available",
        Availability::Unavailable(_) => "unavailable",
    }
}

#[derive(Debug, Clone)]
pub enum DiagnosticsMessage {
    SetSharing(bool),
    TogglePayload,
    Send,
    Delete,
    CancelDelete,
    Export,
    Exported(Option<PathBuf>),
    Refresh,
}

#[derive(Default)]
pub struct DiagnosticsPage {
    show_payload: bool,
    delete_armed: bool,
}

impl DiagnosticsPage {
    pub fn opened(&mut self) {
        self.delete_armed = false;
    }

    pub fn update(&mut self, state: &AppState, message: DiagnosticsMessage) -> iced::Task<Message> {
        match message {
            DiagnosticsMessage::SetSharing(on) => {
                state.set_compatibility_opt_in(on);
                backend::refresh_compatibility(state);
            }
            DiagnosticsMessage::TogglePayload => self.show_payload = !self.show_payload,
            DiagnosticsMessage::Send => backend::send_compatibility_reports(state),
            DiagnosticsMessage::Delete => {
                if self.delete_armed {
                    if let Err(error) = backend::delete_compatibility_reports(state) {
                        state.report_error(&format!(
                            "Couldn't delete compatibility reports: {error:#}"
                        ));
                    }
                    self.delete_armed = false;
                } else {
                    self.delete_armed = true;
                }
            }
            DiagnosticsMessage::CancelDelete => self.delete_armed = false,
            DiagnosticsMessage::Export => {
                return file_dialog::save_file(
                    "Export compatibility reports",
                    COMPATIBILITY_EXPORT,
                )
                .map(|path| {
                    Message::Settings(SettingsMessage::Diagnostics(DiagnosticsMessage::Exported(
                        path,
                    )))
                });
            }
            DiagnosticsMessage::Exported(path) => {
                if let Some(path) = path
                    && let Err(error) = backend::export_compatibility_reports(&path, state)
                {
                    state
                        .report_error(&format!("Couldn't export compatibility reports: {error:#}"));
                }
            }
            DiagnosticsMessage::Refresh => {
                backend::refresh_compatibility(state);
                backend::refresh_compatibility_community(state);
            }
        }
        iced::Task::none()
    }

    fn view<'a>(&self, state: &AppState, look: Look) -> Vec<Element<'a, Message>> {
        let reports = state.compatibility_reports();
        let overview = reports.overview();
        let host = state.compatibility_host();
        let capabilities = state.detected_graphics_capabilities();
        let graphics = state.graphics_report();
        let graphics_api = format!(
            "{} · Vulkan {} · Zink {}",
            graphics.backend_label(),
            availability_word(&capabilities.vulkan),
            availability_word(&capabilities.zink)
        );
        let runtime = format!(
            "Quadra {} · Roblox {} · runner {}",
            env!("CARGO_PKG_VERSION"),
            state.roblox_version(),
            state.runner()
        );
        let gpu = if capabilities.vulkan_device.is_empty() {
            format!("{} {}", host.gpu_vendor, host.gpu_model)
                .trim()
                .to_owned()
        } else {
            capabilities.vulkan_device.clone()
        };
        let driver = match (host.gpu_driver.trim(), host.gpu_driver_version.trim()) {
            ("", "") => capabilities.vulkan_driver.clone(),
            (driver, "") => driver.to_owned(),
            (driver, version) => format!("{driver} {version}"),
        };
        let last = reports.latest().map(|entry| &entry.report);

        vec![
            sharing_group(self, state, look, &reports),
            setup_group(look, &host, &graphics_api, &runtime, &gpu, &driver, last),
            overview_group(look, &overview, &reports),
            community_group(state, look),
        ]
    }
}

pub fn diagnostics_section<'a>(
    page: &'a DiagnosticsPage,
    state: &AppState,
    look: Look,
) -> Vec<Element<'a, Message>> {
    page.view(state, look)
}

fn sharing_group<'a>(
    page: &DiagnosticsPage,
    state: &AppState,
    look: Look,
    reports: &CompatibilityReports,
) -> Element<'a, Message> {
    let mut group = preference_group(look)
        .title("Compatibility reports")
        .description(
            "Help find hardware-specific bugs with anonymous launch reports. Reporting is off until you turn it on.",
        )
        .push(searchable(
            preference_row(look, "Share anonymous compatibility reports")
                .subtitle(
                    "Created after each Roblox launch, stored on this device, and sent only to the configured community database",
                )
                .suffix(switch(
                    look,
                    state.compatibility_opt_in(),
                    true,
                    |on| {
                        Message::Settings(SettingsMessage::Diagnostics(
                            DiagnosticsMessage::SetSharing(on),
                        ))
                    },
                ))
                .stack_suffixes(),
            "compatibility reports sharing opt in consent privacy telemetry",
        ))
        .push(searchable(
            preference_row(look, "Sharing status")
                .subtitle(state.compatibility_status())
                .suffix(
                    push_button(look, "Send now", Emphasis::Normal).on_press_maybe(
                        (state.compatibility_opt_in()
                            && reports.pending() > 0
                            && backend::compatibility_upload_available())
                        .then_some(Message::Settings(SettingsMessage::Diagnostics(
                            DiagnosticsMessage::Send,
                        ))),
                    ),
                )
                .stack_suffixes(),
            "compatibility reports status send upload community",
        ));

    group = group.push(searchable(
        preference_row(look, "See what is sent")
            .subtitle(if reports.is_empty() {
                "The first report is created after your next launch. These fields are all it will contain."
            } else {
                "The last report, exactly as it is stored before sending."
            })
            .suffix(
                push_button(
                    look,
                    if page.show_payload { "Hide" } else { "Show" },
                    Emphasis::Normal,
                )
                .on_press(Message::Settings(SettingsMessage::Diagnostics(
                    DiagnosticsMessage::TogglePayload,
                ))),
            )
            .stack_suffixes(),
        "compatibility reports payload fields privacy data",
    ));
    if page.show_payload {
        group = group.push(searchable(
            payload(look, reports),
            "compatibility report json payload fields data",
        ));
    }

    let has_reports = !reports.is_empty();
    let delete_actions: Element<'a, Message> =
        if page.delete_armed {
            column![
                push_button(look, "Cancel", Emphasis::Normal).on_press(Message::Settings(
                    SettingsMessage::Diagnostics(DiagnosticsMessage::CancelDelete)
                )),
                push_button(look, "Delete all reports", Emphasis::Destructive).on_press(
                    Message::Settings(SettingsMessage::Diagnostics(DiagnosticsMessage::Delete))
                ),
            ]
            .spacing(8)
            .into()
        } else {
            push_button(look, "Delete", Emphasis::Normal)
                .on_press_maybe(has_reports.then_some(Message::Settings(
                    SettingsMessage::Diagnostics(DiagnosticsMessage::Delete),
                )))
                .into()
        };
    group = group.push(searchable(
        preference_row(look, "Stored reports")
            .subtitle(if page.delete_armed {
                format!(
                    "Deleting removes {} local report{} and cannot be undone.",
                    reports.len(),
                    if reports.len() == 1 { "" } else { "s" }
                )
            } else {
                format!(
                    "{} local report{}, {} waiting to be sent. Reports stay on this device until sent or deleted.",
                    reports.len(),
                    if reports.len() == 1 { "" } else { "s" },
                    reports.pending()
                )
            })
            .suffix(delete_actions)
            .stack_suffixes(),
        "compatibility reports delete remove local data",
    ));
    group = group.push(searchable(
        preference_row(look, "Export reports")
            .subtitle("Save the anonymous reports as JSON to share with a maintainer. Exporting does not upload them.")
            .suffix(
                push_button(look, "Export", Emphasis::Normal)
                    .on_press_maybe(has_reports.then_some(Message::Settings(
                        SettingsMessage::Diagnostics(DiagnosticsMessage::Export),
                    ))),
            )
            .stack_suffixes(),
        "compatibility reports export json share maintainer",
    ));
    group = group.push(searchable(
        preference_row(look, "Network")
            .subtitle("Sending a report uses HTTPS and reveals your IP address to the database, as any web request does. No account, cookie or session is sent.")
            .suffix(
                text("HTTPS or loopback")
                    .font(look.mono)
                    .size(look.sized(11.0)),
            ),
        "compatibility network ip https privacy",
    ));
    group =
        group.push(searchable(
            preference_row(look, "Refresh setup")
                .subtitle(
                    "Read the GPU, driver and desktop details again. No launch report is created.",
                )
                .suffix(push_button(look, "Refresh", Emphasis::Normal).on_press(
                    Message::Settings(SettingsMessage::Diagnostics(DiagnosticsMessage::Refresh)),
                )),
            "compatibility refresh hardware setup",
        ));

    group.into()
}

fn setup_group<'a>(
    look: Look,
    host: &crate::state::HostProfile,
    graphics_api: &str,
    runtime: &str,
    gpu: &str,
    driver: &str,
    last: Option<&CompatibilityReport>,
) -> Element<'a, Message> {
    let system = match (host.distro.trim(), host.kernel.trim()) {
        ("", "") => "Unknown".to_owned(),
        (distro, "") => distro.to_owned(),
        ("", kernel) => kernel.to_owned(),
        (distro, kernel) => format!("{distro} · {kernel}"),
    };
    let desktop = match (host.desktop.trim(), host.session.trim()) {
        ("", "") => "Unknown".to_owned(),
        (desktop, "") => desktop.to_owned(),
        ("", session) => session.to_owned(),
        (desktop, session) => format!("{desktop} · {session}"),
    };
    let last_launch = last.map_or_else(
        || "No launches recorded yet".to_owned(),
        |report| {
            format!(
                "{} · {} · {}",
                report.collected_on,
                report.outcome.label(),
                if report.launched {
                    "reached graphics"
                } else {
                    "didn't reach graphics"
                }
            )
        },
    );

    let mut group = preference_group(look)
        .title("Your setup")
        .description("This is the hardware and runtime information a report would include.");
    for (label, value, search_words) in [
        ("System", system, "system distro kernel linux"),
        ("Desktop", desktop, "desktop session wayland x11"),
        ("GPU", gpu.to_owned(), "gpu graphics card vendor model"),
        (
            "Driver",
            driver.to_owned(),
            "driver mesa proprietary version",
        ),
        (
            "Graphics API",
            graphics_api.to_owned(),
            "graphics api vulkan opengl zink",
        ),
        (
            "Runtime",
            runtime.to_owned(),
            "runtime version roblox rosemary runner quadra",
        ),
        ("Last launch", last_launch, "last launch outcome status"),
    ] {
        let value = if value.is_empty() {
            "Unknown".to_owned()
        } else {
            value
        };
        group = group.push(searchable(
            preference_row(look, label)
                .suffix(text(value).font(look.mono).size(look.sized(12.0)))
                .stack_suffixes(),
            search_words,
        ));
    }
    group.into()
}

fn overview_group<'a>(
    look: Look,
    overview: &CompatibilityOverview,
    reports: &CompatibilityReports,
) -> Element<'a, Message> {
    trends_group(
        look,
        "Compatibility trends",
        "Calculated from the reports stored on this device. Nothing here is uploaded.",
        overview,
        Some(reports),
    )
    .into()
}

fn community_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let Some(overview) = state.compatibility_community() else {
        let status = state.compatibility_community_status();
        let status = if !backend::compatibility_upload_available() {
            "This build has no community database endpoint.".to_owned()
        } else if status.is_empty() {
            "Refresh to load aggregate community trends. This makes a network request but sends no report."
                .to_owned()
        } else {
            status
        };
        return preference_group(look)
            .title("Community database")
            .description(
                "Anonymous reports can build a shared picture of which GPUs, drivers and desktops work.",
            )
            .push(searchable(
                preference_row(look, "Community overview")
                    .subtitle(status)
                    .suffix(
                        push_button(look, "Refresh", Emphasis::Normal).on_press_maybe(
                            backend::compatibility_upload_available().then_some(Message::Settings(
                                SettingsMessage::Diagnostics(DiagnosticsMessage::Refresh),
                            )),
                        ),
                    )
                    .stack_suffixes(),
                "community database overview reports refresh",
            ))
            .into();
    };
    trends_group(
        look,
        "Community database",
        "Anonymous reports shared by Quadra users. This is aggregate data, not this device's history.",
        &overview,
        None,
    )
    .push(searchable(
        preference_row(look, "Community source")
            .subtitle(state.compatibility_community_status())
            .suffix(
                push_button(look, "Refresh", Emphasis::Normal).on_press(Message::Settings(
                    SettingsMessage::Diagnostics(DiagnosticsMessage::Refresh),
                )),
            ),
        "community database source status",
    ))
    .into()
}

fn trends_group<'a>(
    look: Look,
    title: &'a str,
    description: &'a str,
    overview: &CompatibilityOverview,
    reports: Option<&CompatibilityReports>,
) -> crate::components::preferences::PreferenceGroup<'a> {
    let mut group = preference_group(look).title(title).description(description);
    if overview.total == 0 {
        return group.push(searchable(
            preference_row(look, "No reports yet")
                .subtitle("Turn on sharing, then launch Roblox to create the first report.")
                .suffix(text("0 reports").font(look.mono).size(look.sized(12.0))),
            "compatibility trends empty reports launch",
        ));
    }
    group = group.push(searchable(
        stat_grid(look, overview),
        "compatibility summary launches success crashes",
    ));
    for (title, groups, words) in [
        ("GPUs", &overview.by_gpu, "gpu hardware vendor model"),
        (
            "Graphics APIs",
            &overview.by_backend,
            "graphics api backend vulkan opengl zink",
        ),
        (
            "Distributions",
            &overview.by_distro,
            "distribution distro linux",
        ),
        (
            "Error categories",
            &overview.by_error,
            "error categories failures",
        ),
    ] {
        if !groups.is_empty() {
            group = group.push(searchable(group_panel(look, title, groups), words));
        }
    }
    if let Some(reports) = reports {
        group = group.push(searchable(
            recent_panel(look, reports),
            "compatibility recent launches reports history",
        ));
    }
    group
}

fn stat_grid<'a>(look: Look, overview: &CompatibilityOverview) -> Element<'a, Message> {
    let reached_graphics = overview.total.saturating_sub(overview.not_launched);
    let percent = if overview.total == 0 {
        0
    } else {
        (reached_graphics * 100)
            .checked_div(overview.total)
            .unwrap_or(0)
    };
    let stats = [
        ("Reports", overview.total.to_string()),
        ("Reached graphics", format!("{percent}%")),
        ("Crashes", overview.crashed.to_string()),
        ("Didn't launch", overview.not_launched.to_string()),
    ];
    column![
        row![
            stat(look, stats[0].0, stats[0].1.clone(), look.accent),
            stat(look, stats[1].0, stats[1].1.clone(), look.success),
        ]
        .spacing(8),
        row![
            stat(look, stats[2].0, stats[2].1.clone(), look.destructive),
            stat(look, stats[3].0, stats[3].1.clone(), look.warning),
        ]
        .spacing(8),
    ]
    .spacing(8)
    .into()
}

fn stat<'a>(look: Look, label: &'a str, value: String, color: iced::Color) -> Element<'a, Message> {
    container(
        column![
            text(value)
                .font(look.font)
                .size(look.sized(20.0))
                .style(move |_| iced::widget::text::Style { color: Some(color) }),
            caption(look, label),
        ]
        .spacing(2),
    )
    .padding([8, 10])
    .width(Length::Fill)
    .style(style::raised(look))
    .into()
}

fn group_panel<'a>(
    look: Look,
    title: &'a str,
    groups: &[CompatibilityGroup],
) -> Element<'a, Message> {
    let rows = groups.iter().take(GROUPS_SHOWN).map(|group| {
        let failures = group.total.saturating_sub(group.successful) as u16;
        let successes = group.successful as u16;
        let mut bar = row![].height(6).width(Length::Fill);
        if successes > 0 {
            bar = bar.push(
                container(space())
                    .width(Length::FillPortion(successes))
                    .height(6)
                    .style(style::success_bar(look)),
            );
        }
        if failures > 0 {
            bar = bar.push(
                container(space())
                    .width(Length::FillPortion(failures))
                    .height(6)
                    .style(style::failure_bar(look)),
            );
        }
        column![
            row![
                text(group.label.clone())
                    .font(look.font)
                    .size(look.sized(12.0))
                    .width(Length::Fill),
                text(format!("{}/{}", group.successful, group.total))
                    .font(look.mono)
                    .size(look.sized(11.0))
                    .color(look.dimmed),
            ]
            .align_y(Alignment::Center),
            bar,
        ]
        .spacing(4)
        .into()
    });
    container(
        column![
            heading(look, title),
            column(rows).spacing(8).push(space().height(1)),
        ]
        .spacing(8),
    )
    .padding(10)
    .width(Length::Fill)
    .style(style::raised(look))
    .into()
}

fn recent_panel<'a>(look: Look, reports: &CompatibilityReports) -> Element<'a, Message> {
    let mut list = column![].spacing(4);
    for entry in reports.entries().iter().rev().take(6) {
        let report = &entry.report;
        let dot = if report.successful() {
            look.success
        } else if report.outcome == LaunchOutcome::Failed {
            look.destructive
        } else {
            look.warning
        };
        list = list.push(
            row![
                container(space().width(7).height(7)).style(move |_| container::Style {
                    background: Some(Background::Color(dot)),
                    border: Border {
                        radius: 4.0.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }),
                text(report.collected_on.clone())
                    .font(look.mono)
                    .size(look.sized(11.0))
                    .width(72),
                text(report.gpu_label())
                    .font(look.font)
                    .size(look.sized(11.0))
                    .width(Length::Fill),
                text(report.graphics_api.clone())
                    .font(look.mono)
                    .size(look.sized(10.0))
                    .width(78),
                text(report.outcome.label())
                    .font(look.font)
                    .size(look.sized(11.0))
                    .width(82),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
        );
    }
    container(
        column![
            heading(look, "Recent launches"),
            row![
                text("Date")
                    .font(look.font)
                    .size(look.sized(10.0))
                    .width(72),
                text("GPU")
                    .font(look.font)
                    .size(look.sized(10.0))
                    .width(Length::Fill),
                text("API").font(look.font).size(look.sized(10.0)).width(78),
                text("Result")
                    .font(look.font)
                    .size(look.sized(10.0))
                    .width(82),
            ]
            .padding(Padding::from([0, 19])),
            list,
        ]
        .spacing(7),
    )
    .padding(10)
    .width(Length::Fill)
    .style(style::raised(look))
    .into()
}

fn payload<'a>(look: Look, reports: &CompatibilityReports) -> Element<'a, Message> {
    let contents = reports.latest().map_or_else(
        || {
            [
                "distro, kernel and desktop session",
                "GPU vendor, model, driver and Vulkan version",
                "graphics API, Zink and VR use",
                "Quadra, Rosemary and Roblox versions",
                "whether graphics started, the outcome and a coarse session length",
                "one general error category, never the error text",
                "no usernames, authentication cookies, private server codes, file contents or raw logs",
            ]
            .join("\n")
        },
        |entry| {
            serde_json::to_string_pretty(&entry.report)
                .unwrap_or_else(|error| format!("Couldn't show the report: {error}"))
        },
    );
    container(
        text(contents)
            .font(look.mono)
            .size(look.sized(11.0))
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
    )
    .padding(12)
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: Some(Background::Color(look.field)),
        border: Border {
            color: look.border,
            width: 1.0,
            radius: 6.0.into(),
        },
        ..container::Style::default()
    })
    .into()
}
