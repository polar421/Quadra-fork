use super::SettingsMessage;
use crate::backend::{self, ExtensionInfo, ExtensionState};
use crate::components::dialog::{Alert, Response};
use crate::components::file_dialog;
use crate::components::icon::{self, Symbol};
use crate::components::preferences::{preference_group, preference_row, push_button};
use crate::components::style::{Emphasis, Look};
use crate::quadra::Message;
use crate::state::AppState;
use iced::widget::row;
use iced::{Element, Task};
use std::path::PathBuf;

#[derive(Default)]
pub struct ExtensionsPage {}

#[derive(Debug, Clone)]
pub enum ExtensionsMessage {
    InstallFile,
    InstallFolder,
    Update(String),
    InstallChosen(Option<PathBuf>),
    UpdateChosen(String, Option<PathBuf>),
    Enable(String),
    Disable(String),
    Review(String),
    Grant(String),
    Remove(String),
    ConfirmRemove(String),
    Refresh,
    OpenFolder,
    OpenLog(String),
}

pub fn update(
    _page: &mut ExtensionsPage,
    state: &AppState,
    action: ExtensionsMessage,
) -> Task<Message> {
    match action {
        ExtensionsMessage::InstallFile => {
            return file_dialog::pick_file("Choose an extension package", &["zip"])
                .map(|chosen| message(ExtensionsMessage::InstallChosen(chosen)));
        }
        ExtensionsMessage::InstallFolder => {
            return file_dialog::pick_folder("Choose an extension folder")
                .map(|chosen| message(ExtensionsMessage::InstallChosen(chosen)));
        }
        ExtensionsMessage::InstallChosen(Some(source)) => {
            backend::install_extension(state, source);
        }
        ExtensionsMessage::InstallChosen(None) => {}
        ExtensionsMessage::Update(id) => {
            return file_dialog::pick_file("Choose the updated extension package", &["zip"])
                .map(move |chosen| message(ExtensionsMessage::UpdateChosen(id.clone(), chosen)));
        }
        ExtensionsMessage::UpdateChosen(id, Some(source)) => {
            backend::update_extension(state, id, source);
        }
        ExtensionsMessage::UpdateChosen(_, None) => {}
        ExtensionsMessage::Enable(id) => backend::set_extension_enabled(state, &id, true),
        ExtensionsMessage::Disable(id) => backend::set_extension_enabled(state, &id, false),
        ExtensionsMessage::Review(id) => {
            if let Some(extension) = state.extensions().of(&id) {
                return Task::done(Message::Alert(permission_dialog(extension)));
            }
        }
        ExtensionsMessage::Grant(id) => backend::grant_extension_permissions(state, &id),
        ExtensionsMessage::Remove(id) => {
            if let Some(extension) = state.extensions().of(&id) {
                return Task::done(Message::Alert(remove_dialog(extension)));
            }
        }
        ExtensionsMessage::ConfirmRemove(id) => backend::remove_extension(state, id),
        ExtensionsMessage::Refresh => backend::refresh_extensions(state),
        ExtensionsMessage::OpenFolder => backend::open_extensions_folder(),
        ExtensionsMessage::OpenLog(id) => {
            return Task::done(Message::Open(
                backend::extension_log_path(&id).display().to_string(),
            ));
        }
    }
    Task::none()
}

pub fn extensions_section<'a>(state: &AppState, look: Look) -> Vec<Element<'a, Message>> {
    let report = state.extensions();
    let is_idle = !state.busy();
    let mut sections = vec![overview_group(&report, look, is_idle)];

    if !state.extensions_note().is_empty() {
        sections.push(
            preference_group(look)
                .push(preference_row(look, state.extensions_note()))
                .into(),
        );
    }

    for extension in &report.extensions {
        sections.push(extension_group(extension, look, is_idle));
    }

    if !report.broken.is_empty() {
        let mut group = preference_group(look)
            .title("Couldn't be read")
            .description(
                "These folders have a manifest Quadra couldn't accept. Fix the manifest or \
                 remove the folder.",
            );
        for broken in &report.broken {
            group = group.push(
                preference_row(look, broken.id.clone())
                    .prefix(icon::tinted(Symbol::Warning, look.destructive))
                    .subtitle(broken.problem.clone()),
            );
        }
        sections.push(group.into());
    }

    if !report.notifications.is_empty() {
        let mut group = preference_group(look)
            .title("Notifications from extensions")
            .description("Extensions can only show in-app notices, never system dialogs.");
        for notification in &report.notifications {
            group = group.push(
                preference_row(look, notification.title.clone())
                    .prefix(icon::tinted(Symbol::File, look.accent))
                    .subtitle(format!(
                        "{} · {}",
                        notification.extension, notification.body
                    )),
            );
        }
        sections.push(group.into());
    }

    sections
}

fn overview_group<'a>(
    report: &backend::ExtensionsReport,
    look: Look,
    is_idle: bool,
) -> Element<'a, Message> {
    let actions: Element<'a, Message> = row([
        push_button(look, "Install from file", Emphasis::Suggested)
            .on_press_maybe(is_idle.then_some(message(ExtensionsMessage::InstallFile)))
            .into(),
        push_button(look, "Install from folder", Emphasis::Normal)
            .on_press_maybe(is_idle.then_some(message(ExtensionsMessage::InstallFolder)))
            .into(),
        push_button(look, "Refresh", Emphasis::Normal)
            .on_press(message(ExtensionsMessage::Refresh))
            .into(),
    ])
    .spacing(8)
    .into();

    let mut group = preference_group(look)
        .title("Extensions")
        .description(
            "Extensions run in their own process and only get the data they ask for. They \
             never receive sign-in details, private-server codes or your account session.",
        )
        .header_suffix(actions)
        .push(
            preference_row(
                look,
                format!(
                    "{} installed · {} running",
                    report.extensions.len(),
                    report.running()
                ),
            )
            .subtitle("Developer reference: DEV_WIKI.md in the Quadra repository"),
        )
        .push(
            preference_row(look, "Extensions folder")
                .subtitle(backend::extensions_folder().display().to_string())
                .suffix(
                    push_button(look, "Open", Emphasis::Normal)
                        .on_press(message(ExtensionsMessage::OpenFolder)),
                ),
        );

    if report.extensions.is_empty() {
        group = group.push(preference_row(look, "No extensions yet").subtitle(
            "Install a package, or copy a folder into the extensions folder and refresh",
        ));
    }

    group.into()
}

fn extension_group<'a>(
    extension: &ExtensionInfo,
    look: Look,
    is_idle: bool,
) -> Element<'a, Message> {
    let running = extension.status.running();
    let toggle = match running {
        true => push_button(look, "Disable", Emphasis::Normal)
            .on_press(message(ExtensionsMessage::Disable(extension.id.clone()))),
        false => push_button(look, "Enable", Emphasis::Suggested).on_press_maybe(
            (is_idle && extension.enabled && extension.missing_permissions().is_empty())
                .then_some(message(ExtensionsMessage::Enable(extension.id.clone()))),
        ),
    };
    let actions: Element<'a, Message> = row([
        toggle.into(),
        push_button(look, "Update", Emphasis::Normal)
            .on_press_maybe(
                is_idle.then_some(message(ExtensionsMessage::Update(extension.id.clone()))),
            )
            .into(),
        push_button(look, "Remove", Emphasis::Destructive)
            .on_press(message(ExtensionsMessage::Remove(extension.id.clone())))
            .into(),
    ])
    .spacing(8)
    .into();

    let mut group = preference_group(look)
        .title(format!("{} {}", extension.name, extension.version))
        .description(extension.description.clone())
        .header_suffix(actions)
        .push(
            preference_row(look, status_title(extension))
                .prefix(status_icon(look, extension.status))
                .subtitle(format!(
                    "{} · {} · API v{}",
                    extension.id, extension.author, extension.api
                )),
        );

    if !extension.error.is_empty() {
        group = group.push(
            preference_row(look, "Last problem")
                .prefix(icon::tinted(Symbol::Warning, look.destructive))
                .subtitle(extension.error.clone()),
        );
    }

    let missing = extension.missing_permissions();
    if !missing.is_empty() {
        group = group.push(
            preference_row(look, "Permissions to review")
                .prefix(icon::tinted(Symbol::Warning, look.warning))
                .subtitle(
                    missing
                        .iter()
                        .map(|permission| permission.id())
                        .collect::<Vec<_>>()
                        .join(", "),
                )
                .suffix(
                    push_button(look, "Review", Emphasis::Suggested)
                        .on_press(message(ExtensionsMessage::Review(extension.id.clone()))),
                ),
        );
    }

    if !extension.subscriptions.is_empty() {
        group = group
            .push(preference_row(look, "Listens for").subtitle(extension.subscriptions.join(", ")));
    }

    for setting in &extension.settings {
        group = group.push(
            preference_row(look, setting.label.clone()).subtitle(format!(
                "{}{} — {}",
                setting.description, " · ", setting.value
            )),
        );
    }

    for ui_row in &extension.ui_rows {
        group = group.push(
            preference_row(look, ui_row.label.clone())
                .prefix(icon::tinted(Symbol::File, look.accent))
                .subtitle(ui_row.value.clone()),
        );
    }

    group = group.push(
        preference_row(look, "Extension log")
            .subtitle(extension.log.clone())
            .suffix(
                push_button(look, "Show", Emphasis::Normal)
                    .on_press(message(ExtensionsMessage::OpenLog(extension.id.clone()))),
            ),
    );

    group.into()
}

fn status_title(extension: &ExtensionInfo) -> String {
    match extension.status {
        ExtensionState::Running => "Running".to_owned(),
        ExtensionState::Disabled => "Off".to_owned(),
        ExtensionState::NeedsPermission => "Needs your permission".to_owned(),
        ExtensionState::Stopped => "Stopped".to_owned(),
        ExtensionState::Incompatible => "Incompatible with this Quadra".to_owned(),
        ExtensionState::Error => "Stopped by an error".to_owned(),
    }
}

fn status_icon<'a>(look: Look, status: ExtensionState) -> Element<'a, Message> {
    match status {
        ExtensionState::Running => icon::tinted(Symbol::Check, look.success),
        ExtensionState::NeedsPermission | ExtensionState::Stopped => {
            icon::tinted(Symbol::Warning, look.warning)
        }
        ExtensionState::Error | ExtensionState::Incompatible => {
            icon::tinted(Symbol::Warning, look.destructive)
        }
        ExtensionState::Disabled => icon::tinted(Symbol::File, look.accent),
    }
}

fn permission_dialog(extension: &ExtensionInfo) -> Alert {
    let mut body = format!(
        "{} wants these permissions. They only cover the data listed here, and you can turn \
         the extension off at any time.\n",
        extension.name
    );
    for permission in &extension.required {
        body.push_str(&format!(
            "\n• {} — {}",
            permission.id(),
            permission.description()
        ));
    }
    if !extension.optional.is_empty() {
        body.push_str("\n\nOptional, not granted:");
        for permission in &extension.optional {
            body.push_str(&format!(
                "\n• {} — {}",
                permission.id(),
                permission.description()
            ));
        }
    }
    Alert::new(format!("Allow {} to run?", extension.name), body)
        .with_response(Response::close("Cancel"))
        .with_response(Response::suggested(
            "Allow and enable",
            message(ExtensionsMessage::Grant(extension.id.clone())),
        ))
}

fn remove_dialog(extension: &ExtensionInfo) -> Alert {
    Alert::new(
        format!("Remove {}?", extension.name),
        format!(
            "This deletes the extension's folder and its saved settings. Its log stays in {}.",
            extension.log
        ),
    )
    .with_response(Response::close("Cancel"))
    .with_response(Response::destructive(
        "Remove",
        message(ExtensionsMessage::ConfirmRemove(extension.id.clone())),
    ))
}

fn message(message: ExtensionsMessage) -> Message {
    Message::Settings(SettingsMessage::Extensions(message))
}
