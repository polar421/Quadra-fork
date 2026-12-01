use super::SettingsMessage;
use crate::backend::{self, BackupCategory, BackupEntry};
use crate::components::dialog::{Alert, Response};
use crate::components::icon::{self, Symbol};
use crate::components::preferences::{preference_group, preference_row, push_button};
use crate::components::style::{Emphasis, Look};
use crate::quadra::Message;
use crate::state::AppState;
use crate::utils::path_for_display;
use iced::widget::row;
use iced::{Element, Task};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Default)]
pub struct BackupsPage {
    selected: u64,
}

#[derive(Debug, Clone)]
pub enum BackupsMessage {
    Create,
    Refresh,
    OpenFolder,
    Select(u64),
    Close,
    Restore(u64, BackupCategory),
    ConfirmRestore(u64, BackupCategory),
}

pub fn update(page: &mut BackupsPage, state: &AppState, message: BackupsMessage) -> Task<Message> {
    match message {
        BackupsMessage::Create => backend::create_backup(state),
        BackupsMessage::Refresh => backend::refresh_backups(state),
        BackupsMessage::OpenFolder => backend::open_backups_folder(),
        BackupsMessage::Select(stamp) => page.selected = stamp,
        BackupsMessage::Close => page.selected = 0,
        BackupsMessage::Restore(stamp, category) => {
            if let Some(problem) = backend::restore_blocker(state) {
                return Task::done(Message::Alert(restore_blocked_dialog(problem)));
            }
            let entry = state
                .backups()
                .into_iter()
                .find(|entry| entry.stamp == stamp);
            if let Some(entry) = entry {
                return Task::done(Message::Alert(restore_dialog(&entry, category)));
            }
        }
        BackupsMessage::ConfirmRestore(stamp, category) => {
            backend::restore_backup(state, stamp, category);
        }
    }
    Task::none()
}

pub fn backups_section<'a>(
    page: &BackupsPage,
    state: &AppState,
    look: Look,
) -> Vec<Element<'a, Message>> {
    let is_idle = !state.busy();
    let mut sections = vec![back_up_group(page, state, look, is_idle)];
    if let Some(entry) = state
        .backups()
        .into_iter()
        .find(|entry| entry.stamp == page.selected)
    {
        sections.push(categories_group(&entry, look, is_idle));
    }
    if !state.backup_note().is_empty() {
        sections.push(note_group(state, look));
    }
    sections
}

fn back_up_group<'a>(
    page: &BackupsPage,
    state: &AppState,
    look: Look,
    is_idle: bool,
) -> Element<'a, Message> {
    let backups = state.backups();
    let actions: Element<Message> = row([
        push_button(look, "Refresh", Emphasis::Normal)
            .on_press(message(BackupsMessage::Refresh))
            .into(),
        push_button(look, "Back up now", Emphasis::Suggested)
            .on_press_maybe(is_idle.then_some(message(BackupsMessage::Create)))
            .into(),
    ])
    .spacing(8)
    .into();

    let mut group = preference_group(look)
        .title("Back up")
        .description(
            "One backup holds the settings, FastFlags, mod configurations and files, graphics \
             profiles, VR configuration, launcher preferences and safe account details. Nothing \
             that signs you in is ever included.",
        )
        .header_suffix(actions)
        .push(
            preference_row(look, "Backups folder")
                .subtitle(path_for_display(&backend::backups_directory()))
                .suffix(
                    push_button(look, "Open", Emphasis::Normal)
                        .on_press(message(BackupsMessage::OpenFolder)),
                ),
        );

    if let Some(problem) = backend::restore_blocker(state) {
        group = group.push(
            preference_row(look, "Restores are paused while Roblox runs")
                .prefix(icon::tinted(Symbol::Warning, look.warning))
                .subtitle(problem),
        );
    }

    group = group.push(
        preference_row(look, "What a backup holds")
            .prefix(icon::tinted(Symbol::Check, look.success))
            .subtitle(
                BackupCategory::ALL
                    .iter()
                    .map(|category| category.label())
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
    );

    if backups.is_empty() {
        group = group.push(
            preference_row(look, "No backups yet")
                .subtitle("Make one before changing mods or graphics settings"),
        );
        return group.into();
    }

    for entry in &backups {
        let is_open = entry.stamp == page.selected;
        group = group.push(
            preference_row(look, format!("Backup from {}", ago(entry.stamp)))
                .prefix(icon::tinted(Symbol::File, look.accent))
                .subtitle(format!(
                    "{} of {} parts · {}{}",
                    entry.categories.len(),
                    BackupCategory::ALL.len(),
                    size_text(entry.bytes),
                    match entry.app_version.is_empty() {
                        true => String::new(),
                        false => format!(" · made by Quadra {}", entry.app_version),
                    }
                ))
                .suffix(
                    push_button(
                        look,
                        if is_open { "Close" } else { "Open" },
                        Emphasis::Normal,
                    )
                    .on_press(message(match is_open {
                        true => BackupsMessage::Close,
                        false => BackupsMessage::Select(entry.stamp),
                    })),
                ),
        );
    }

    group.into()
}

fn categories_group<'a>(entry: &BackupEntry, look: Look, is_idle: bool) -> Element<'a, Message> {
    let actions: Element<Message> = row([push_button(look, "Close", Emphasis::Normal)
        .on_press(message(BackupsMessage::Close))
        .into()])
    .into();

    let mut group = preference_group(look)
        .title(format!("Restore from {}", ago(entry.stamp)))
        .description(
            "Pick one part to put back. Quadra keeps a copy of what it replaces first and checks \
             the result afterwards.",
        )
        .header_suffix(actions);

    for category in BackupCategory::ALL {
        let included = entry.categories.contains(&category);
        group = group.push(
            preference_row(look, category.label())
                .subtitle(match included {
                    true => format!("{} · In this backup", category.explanation()),
                    false => "Not in this backup".to_owned(),
                })
                .suffix(
                    push_button(look, "Restore", Emphasis::Normal).on_press_maybe(
                        (included && is_idle)
                            .then_some(message(BackupsMessage::Restore(entry.stamp, category))),
                    ),
                ),
        );
    }

    group.into()
}

fn note_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    preference_group(look)
        .title("Last backup or restore")
        .push(
            preference_row(look, "What Quadra did")
                .prefix(icon::tinted(Symbol::Check, look.success))
                .subtitle(state.backup_note()),
        )
        .into()
}

fn restore_blocked_dialog(problem: &str) -> Alert {
    Alert::new(
        "Close Roblox before restoring",
        format!(
            "{problem}\n\nYou can still make a new backup or open older ones while Roblox runs."
        ),
    )
    .with_response(Response::close("OK"))
}

fn restore_dialog(entry: &BackupEntry, category: BackupCategory) -> Alert {
    Alert::new(
        format!("Restore {}?", category.label()),
        format!(
            "Quadra will put back the {} from the backup made {}.\n\n{}\n\nQuadra keeps a copy of \
             what it replaces first, and checks the result afterwards. Sign-in sessions are never \
             part of a backup.",
            category.label().to_lowercase(),
            ago(entry.stamp),
            category.explanation()
        ),
    )
    .with_response(Response::close("Cancel"))
    .with_response(Response::suggested(
        "Restore",
        message(BackupsMessage::ConfirmRestore(entry.stamp, category)),
    ))
}

fn message(message: BackupsMessage) -> Message {
    Message::Settings(SettingsMessage::Backups(message))
}

fn ago(stamp: u64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let elapsed = now.saturating_sub(stamp);
    match elapsed {
        elapsed if elapsed < 60 => "Just now".to_owned(),
        elapsed if elapsed < 3600 => format!("{} minutes ago", elapsed / 60),
        elapsed if elapsed < 86_400 => format!("{} hours ago", elapsed / 3600),
        elapsed => format!("{} days ago", elapsed / 86_400),
    }
}

fn size_text(bytes: u64) -> String {
    let bytes = bytes as f64;
    if bytes >= 1024.0 * 1024.0 {
        format!("{:.1} MB", bytes / (1024.0 * 1024.0))
    } else if bytes >= 1024.0 {
        format!("{:.0} KB", bytes / 1024.0)
    } else {
        format!("{bytes:.0} B")
    }
}
