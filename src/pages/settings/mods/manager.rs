use crate::backend;
use crate::components::dialog::{Alert, Response};
use crate::components::file_dialog;
use crate::components::preferences::{
    preference_group, preference_row, push_button, stacked_below, with_tooltip,
};
use crate::components::style::{Emphasis, Look};
use crate::pages::settings::SettingsMessage;
use crate::pages::settings::bound_rows::{switch, switch_row};
use crate::quadra::Message;
use crate::state::AppState;
use iced::widget::{image, row, text_input};
use iced::{Element, Length, Task};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const INPUT_WIDTH: f32 = 170.0;
const CURSOR_PREVIEW_HEIGHT: f32 = 28.0;
const KIB: f64 = 1024.0;
#[derive(Debug, Clone)]
pub enum ModsMessage {
    ToggleUnit(String, bool),
    RemoveUnit(String),
    ConfirmRemove(String),
    ShowVersions(String),
    RestoreVersion(String, u64),
    RestoreOriginals,
    ConfirmRestoreOriginals,
    CollectionNameChanged(String),
    ImportCollection,
    CollectionPicked(Option<PathBuf>),
    ExportCollection,
    CollectionSaved(Option<PathBuf>),
    ProfileNameChanged(String),
    SaveProfile,
    ApplyProfile(String),
    ForgetProfile(String),
    PlaceIdChanged(String),
    GameNameChanged(String),
    SaveGame,
    ApplyGame(String),
    ForgetGame(String),
    Open(String),
    OpenFolder,
    Refresh,
}

#[derive(Debug, Default)]
pub struct ModsPage {
    versions_of: Option<String>,
    collection_name: String,
    profile_name: String,
    place_id: String,
    game_name: String,
    problem: Option<String>,
    game_problem: Option<String>,
}

impl ModsPage {
    pub fn update(&mut self, state: &AppState, message: ModsMessage) -> Task<Message> {
        match message {
            ModsMessage::ToggleUnit(unit, enabled) => {
                backend::set_mod_enabled(state, &unit, enabled)
            }
            ModsMessage::RemoveUnit(unit) => {
                return Task::done(Message::Alert(remove_dialog(&unit)));
            }
            ModsMessage::ConfirmRemove(unit) => backend::remove_mod(state, &unit),
            ModsMessage::ShowVersions(unit) => {
                self.versions_of = match self.versions_of.as_deref() {
                    Some(shown) if shown == unit => None,
                    _ => Some(unit),
                };
            }
            ModsMessage::RestoreVersion(unit, stamp) => {
                backend::restore_mod_version(state, &unit, stamp)
            }
            ModsMessage::RestoreOriginals => {
                return Task::done(Message::Alert(restore_originals_dialog()));
            }
            ModsMessage::ConfirmRestoreOriginals => backend::restore_mod_originals(state),
            ModsMessage::CollectionNameChanged(name) => self.collection_name = name,
            ModsMessage::ImportCollection => {
                return file_dialog::pick_file(
                    "Choose a mod collection",
                    &[backend::mod_collection_extension()],
                )
                .map(|chosen| {
                    Message::Settings(SettingsMessage::Mods(ModsMessage::CollectionPicked(chosen)))
                });
            }
            ModsMessage::CollectionPicked(chosen) => {
                if let Some(source) = chosen {
                    backend::import_mod_collection(state, &source);
                }
            }
            ModsMessage::ExportCollection => {
                return file_dialog::save_file(
                    "Save the mod collection",
                    &backend::mod_collection_file_name(&self.collection_name),
                )
                .map(|chosen| {
                    Message::Settings(SettingsMessage::Mods(ModsMessage::CollectionSaved(chosen)))
                });
            }
            ModsMessage::CollectionSaved(chosen) => {
                if let Some(destination) = chosen {
                    backend::export_mod_collection(state, &destination, &self.collection_name);
                }
            }
            ModsMessage::ProfileNameChanged(name) => self.profile_name = name,
            ModsMessage::SaveProfile => {
                match backend::save_mod_profile(state, &self.profile_name) {
                    Ok(()) => {
                        self.profile_name.clear();
                        self.problem = None;
                    }
                    Err(problem) => self.problem = Some(problem),
                }
            }
            ModsMessage::ApplyProfile(name) => backend::apply_mod_profile(state, &name),
            ModsMessage::ForgetProfile(name) => backend::forget_mod_profile(state, &name),
            ModsMessage::PlaceIdChanged(place_id) => self.place_id = place_id,
            ModsMessage::GameNameChanged(game) => self.game_name = game,
            ModsMessage::SaveGame => {
                match backend::save_mod_game(state, &self.place_id, &self.game_name) {
                    Ok(()) => {
                        self.place_id.clear();
                        self.game_name.clear();
                        self.game_problem = None;
                    }
                    Err(problem) => self.game_problem = Some(problem),
                }
            }
            ModsMessage::ApplyGame(place_id) => backend::apply_mod_game(state, &place_id),
            ModsMessage::ForgetGame(place_id) => backend::forget_mod_game(state, &place_id),
            ModsMessage::Open(path) => crate::utils::open_with_default_app(path),
            ModsMessage::OpenFolder => match backend::mods_folder() {
                Ok(directory) => crate::utils::open_with_default_app(directory),
                Err(error) => {
                    state.report_error(&format!("Couldn't open the modifications folder: {error}"))
                }
            },
            ModsMessage::Refresh => backend::refresh_mods_report(state),
        }
        Task::none()
    }

    pub fn groups<'a>(&'a self, state: &AppState, look: Look) -> Vec<Element<'a, Message>> {
        let report = state.mods_report();
        let mut groups = vec![library_group(&report.units, state.custom_mods(), look)];
        groups.extend(set_aside_group(&report, look));

        if let Some(versions) = self.versions_group(&report, look) {
            groups.push(versions);
        }
        if let Some(conflicts) = conflicts_group(&report, look) {
            groups.push(conflicts);
        }
        if let Some(compatibility) = compatibility_group(&report, look) {
            groups.push(compatibility);
        }

        groups.push(originals_group(&report, look));
        groups.push(self.collections_group(look));
        groups.push(self.profiles_group(state, look));
        groups.push(self.games_group(state, look));
        if let Some(assets) = assets_group(&report, look) {
            groups.push(assets);
        }
        groups
    }

    fn versions_group<'a>(
        &'a self,
        report: &backend::ModReport,
        look: Look,
    ) -> Option<Element<'a, Message>> {
        let unit = self.versions_of.as_deref()?;
        let versions = report.versions_of(unit);
        let mut group = preference_group(look)
            .title(format!("Previous versions of {unit}"))
            .description("Quadra keeps the last five copies of a mod before it is replaced, imported or removed.");

        if versions.is_empty() {
            group = group.push(
                preference_row(look, "No previous versions yet")
                    .subtitle("They appear here after the mod changes"),
            );
        }

        for version in versions {
            let name = unit.to_owned();
            let restore = push_button(look, "Restore", Emphasis::Normal)
                .on_press(message(ModsMessage::RestoreVersion(name, version.stamp)));

            group = group.push(
                preference_row(look, ago_text(version.stamp))
                    .subtitle(format!(
                        "{} · {}",
                        files_text(version.files),
                        size_text(version.bytes)
                    ))
                    .suffix(restore),
            );
        }

        Some(group.into())
    }

    fn collections_group<'a>(&'a self, look: Look) -> Element<'a, Message> {
        preference_group(look)
            .title("Collections")
            .description(
                "A collection is a zip of your mods together with whether each one was turned on, \
                 so it can be moved to another computer.",
            )
            .push(
                preference_row(look, "Collection name")
                    .subtitle("Used as the file name when exporting")
                    .suffix(
                        text_input("My mods", &self.collection_name)
                            .on_input(|name| message(ModsMessage::CollectionNameChanged(name)))
                            .width(Length::Fixed(INPUT_WIDTH)),
                    ),
            )
            .into()
    }

    fn profiles_group<'a>(&'a self, state: &AppState, look: Look) -> Element<'a, Message> {
        let library = state.mod_library();
        let mut group = preference_group(look)
            .title("Profiles")
            .description(
                "A profile is the set of mods you had turned on when you saved it. Applying one \
                 turns exactly those mods on.",
            )
            .push(
                preference_row(look, "Save the mods turned on now")
                    .subtitle_maybe(self.problem.clone())
                    .suffix(
                        row![
                            text_input("Profile name", &self.profile_name)
                                .on_input(|name| message(ModsMessage::ProfileNameChanged(name)))
                                .width(Length::Fixed(INPUT_WIDTH)),
                            push_button(look, "Save", Emphasis::Normal)
                                .on_press(message(ModsMessage::SaveProfile)),
                        ]
                        .spacing(8),
                    ),
            );

        for profile in &library.profiles {
            let name = profile.name.clone();
            let apply = push_button(look, "Apply", Emphasis::Normal)
                .on_press(message(ModsMessage::ApplyProfile(name.clone())));
            let forget = push_button(look, "Delete", Emphasis::Flat)
                .on_press(message(ModsMessage::ForgetProfile(name.clone())));

            group = group.push(
                preference_row(look, profile.name.clone())
                    .subtitle(format!("{} turned on", files_text(profile.units.len())))
                    .suffix(row![apply, forget].spacing(8)),
            );
        }

        group.into()
    }

    fn games_group<'a>(&'a self, state: &AppState, look: Look) -> Element<'a, Message> {
        let library = state.mod_library();
        let mut group = preference_group(look)
            .title("Mods for particular games")
            .description(
                "When a place is opened from a link, Quadra applies the setup saved for it instead \
                 of the mods you normally have turned on.",
            )
            .push(
                preference_row(look, "Save the mods turned on now for a place")
                    .subtitle_maybe(self.game_problem.clone().or_else(|| {
                        Some("The place ID is the number in the game's address".to_owned())
                    }))
                    .suffix(
                        row![
                            text_input("Place ID", &self.place_id)
                                .on_input(|place_id| message(ModsMessage::PlaceIdChanged(place_id)))
                                .width(Length::Fixed(110.0)),
                            text_input("Game name", &self.game_name)
                                .on_input(|game| message(ModsMessage::GameNameChanged(game)))
                                .width(Length::Fixed(INPUT_WIDTH)),
                            push_button(look, "Save", Emphasis::Normal)
                                .on_press(message(ModsMessage::SaveGame)),
                        ]
                        .spacing(8),
                    ),
            );

        for game in &library.games {
            let place_id = game.place_id.clone();
            let apply = push_button(look, "Apply", Emphasis::Normal)
                .on_press(message(ModsMessage::ApplyGame(place_id.clone())));
            let place_id = game.place_id.clone();
            let forget = push_button(look, "Delete", Emphasis::Flat)
                .on_press(message(ModsMessage::ForgetGame(place_id)));

            group = group.push(
                preference_row(look, game.title())
                    .subtitle(format!(
                        "Place {} · {} turned on",
                        game.place_id,
                        files_text(game.units.len())
                    ))
                    .suffix(row![apply, forget].spacing(8)),
            );
        }

        group.into()
    }
}

fn library_group<'a>(
    units: &[backend::ModReportUnit],
    custom_mods: bool,
    look: Look,
) -> Element<'a, Message> {
    let units = units.to_vec();
    stacked_below(move |stacked| installed_mods_group(&units, custom_mods, look, stacked))
}

fn installed_mods_group<'a>(
    units: &[backend::ModReportUnit],
    custom_mods: bool,
    look: Look,
    stacked: bool,
) -> Element<'a, Message> {
    let actions: Element<Message> = row![
        with_tooltip(
            look,
            push_button(look, "Import", Emphasis::Normal)
                .on_press(message(ModsMessage::ImportCollection)),
            "Import a mod collection",
        ),
        with_tooltip(
            look,
            push_button(look, "Export", Emphasis::Normal)
                .on_press(message(ModsMessage::ExportCollection)),
            "Export the mods as a collection",
        ),
        with_tooltip(
            look,
            push_button(look, "Refresh", Emphasis::Flat).on_press(message(ModsMessage::Refresh)),
            "Read the modifications folder again",
        ),
    ]
    .spacing(8)
    .wrap()
    .vertical_spacing(8)
    .into();

    let mut group = preference_group(look).title("Installed mods").description(
        "Folders with sounds/, textures/, fonts/, models/, shaders/ or materials/ at their \
             top level are mods: their contents replace the client's paths. Other folders keep \
             their name in the path, and these paths decide the conflicts list.",
    );
    group = if stacked {
        group.header_suffix_below(actions)
    } else {
        group.header_suffix(actions)
    };
    group = group
        .push(
            switch_row(
                look,
                "Use the modifications folder",
                custom_mods,
                |state, on| state.set_custom_mods(on),
            )
            .subtitle("Applies the mods below when Roblox starts"),
        )
        .push(
            preference_row(look, "Modifications folder")
                .subtitle("Drop textures, sounds, models and other files here")
                .suffix(
                    push_button(look, "Open", Emphasis::Normal)
                        .on_press(message(ModsMessage::OpenFolder)),
                ),
        );

    if units.is_empty() {
        group = group.push(
            preference_row(look, "No mods installed yet")
                .subtitle("Import a collection or drop folders in the modifications folder"),
        );
    }

    for unit in units {
        let name = unit.name.clone();
        let toggle = switch(look, unit.enabled, true, move |on| {
            message(ModsMessage::ToggleUnit(name.clone(), on))
        });

        let shown = unit.name.clone();
        let versions = push_button(look, "Versions", Emphasis::Flat)
            .on_press(message(ModsMessage::ShowVersions(shown.clone())));

        let removed = unit.name.clone();
        let remove = push_button(look, "Remove", Emphasis::Flat)
            .on_press(message(ModsMessage::RemoveUnit(removed.clone())));

        let row = preference_row(look, unit.name.clone()).subtitle(unit_summary(unit));
        group = if stacked {
            group.push(row.suffix_below(row![versions, remove, toggle].spacing(8)))
        } else {
            group.push(row.suffix(row![versions, remove, toggle].spacing(8)))
        };
    }

    group.into()
}

fn set_aside_group<'a>(report: &backend::ModReport, look: Look) -> Option<Element<'a, Message>> {
    if report.set_aside.is_empty() {
        return None;
    }

    let rows = report.set_aside.iter().map(|unit| {
        let name = unit.clone();
        preference_row(look, unit.clone())
            .subtitle("Roblox crashed soon after this was added, so Quadra stopped applying it")
            .suffix(
                push_button(look, "Re-enable", Emphasis::Normal)
                    .on_press(message(ModsMessage::ToggleUnit(name, true))),
            )
    });

    Some(
        preference_group(look)
            .title("Set aside by the crash guard")
            .extend(rows)
            .into(),
    )
}

fn conflicts_group<'a>(report: &backend::ModReport, look: Look) -> Option<Element<'a, Message>> {
    if report.conflicts.is_empty() {
        return None;
    }

    let mut group = preference_group(look)
        .title("Conflicting files")
        .description("Two mods, or a mod and one of the settings above, resolve to the same client path. Mod folders and other folders can both reach it; the last one applied wins.");

    for conflict in &report.conflicts {
        let mut subtitle = conflict.units.join(", ");
        if let Some(setting) = &conflict.setting {
            if !subtitle.is_empty() {
                subtitle.push_str(" · ");
            }
            subtitle.push_str(setting);
        }
        group = group.push(preference_row(look, conflict.target.clone()).subtitle(subtitle));
    }

    Some(group.into())
}

fn compatibility_group<'a>(
    report: &backend::ModReport,
    look: Look,
) -> Option<Element<'a, Message>> {
    if report.units.is_empty() {
        return None;
    }

    let incompatible: Vec<&backend::ModReportUnit> = report
        .units
        .iter()
        .filter(|unit| !unit.is_compatible())
        .collect();
    let mut group = preference_group(look)
        .title("Compatibility")
        .description("Whether the files a mod replaces still exist in the installed client.");

    if !report.content_known {
        group = group.push(
            preference_row(look, "The Roblox client isn't installed")
                .subtitle("Quadra can't check the files against the current version"),
        );
    }

    if incompatible.is_empty() {
        group = group.push(
            preference_row(look, "Every mod matches this version of the client")
                .subtitle(format!("{} checked", files_text(report.units.len()))),
        );
    }

    for unit in incompatible {
        group = group.push(
            preference_row(
                look,
                format!("{} has files the client doesn't have", unit.name),
            )
            .subtitle(unit.missing.join(", ")),
        );
    }

    Some(group.into())
}

fn originals_group<'a>(report: &backend::ModReport, look: Look) -> Element<'a, Message> {
    let restore = push_button(look, "Restore originals", Emphasis::Normal)
        .on_press(message(ModsMessage::RestoreOriginals));

    let (title, subtitle) = match report.originals.is_empty() {
        true => (
            "No original files kept yet".to_owned(),
            "Quadra copies the client's own files here before a mod replaces them.".to_owned(),
        ),
        false => (
            format!("Kept from Roblox {}", report.originals.version),
            format!(
                "{} · {}",
                files_text(report.originals.files),
                size_text(report.originals.bytes)
            ),
        ),
    };

    preference_group(look)
        .title("Original files")
        .description("Restoring puts the client back the way it shipped, without any mods applied.")
        .push(
            preference_row(look, title)
                .subtitle(subtitle)
                .suffix(restore),
        )
        .into()
}

fn assets_group<'a>(report: &backend::ModReport, look: Look) -> Option<Element<'a, Message>> {
    if report.assets.is_empty() {
        return None;
    }

    let mut group = preference_group(look)
        .title("Custom sounds, cursors and fonts")
        .description("What the installed mods can preview. Open a sound or a font to hear or see it in its own app.");

    if !report.assets.cursors.is_empty() {
        let preview = row(report.assets.cursors.iter().map(|cursor| {
            image(cursor.handle.clone())
                .height(Length::Fixed(CURSOR_PREVIEW_HEIGHT))
                .into()
        }))
        .spacing(6);
        let names: Vec<String> = report
            .assets
            .cursors
            .iter()
            .map(|cursor| cursor.name.clone())
            .collect();
        group = group.push(
            preference_row(look, "Cursors")
                .prefix(preview)
                .subtitle(names.join(", ")),
        );
    }

    for sound in &report.assets.sounds {
        let path = sound.path.to_string_lossy().into_owned();
        group = group.push(
            preference_row(look, sound.name.clone())
                .subtitle(format!("Sound from {}", sound.unit))
                .suffix(
                    push_button(look, "Play", Emphasis::Normal)
                        .on_press(message(ModsMessage::Open(path))),
                ),
        );
    }

    for font in &report.assets.fonts {
        let path = font.path.to_string_lossy().into_owned();
        group = group.push(
            preference_row(look, font.family.clone())
                .subtitle(format!("{} from {}", font.name, font.unit))
                .suffix(
                    push_button(look, "Preview", Emphasis::Normal)
                        .on_press(message(ModsMessage::Open(path))),
                ),
        );
    }

    Some(group.into())
}

fn remove_dialog(unit: &str) -> Alert {
    Alert::new(
        format!("Remove {unit}?"),
        "Quadra keeps a copy of it in the mod's previous versions, so you can bring it back.",
    )
    .with_response(Response::close("Keep it"))
    .with_response(Response::destructive(
        "Remove",
        message(ModsMessage::ConfirmRemove(unit.to_owned())),
    ))
}

fn restore_originals_dialog() -> Alert {
    Alert::new(
        "Restore the original files?",
        "This puts back every file the mods replaced and removes the ones they added. Mods stay \
         in the modifications folder and are applied again the next time you play.",
    )
    .with_response(Response::close("Cancel"))
    .with_response(Response::destructive(
        "Restore",
        message(ModsMessage::ConfirmRestoreOriginals),
    ))
}

fn message(message: ModsMessage) -> Message {
    Message::Settings(SettingsMessage::Mods(message))
}

fn unit_summary(unit: &backend::ModReportUnit) -> String {
    let mapping = match (unit.kind, unit.mapping) {
        (backend::ModKind::Folder, backend::ModMapping::Mod) => {
            Some("Mod folder · contents replace the client's paths")
        }
        (backend::ModKind::Folder, backend::ModMapping::Direct) => {
            Some("Other folder · keeps its name in the path")
        }
        (backend::ModKind::File, _) => None,
    };
    let mut summary = match mapping {
        Some(mapping) => format!(
            "{mapping} · {} · {}",
            files_text(unit.files),
            size_text(unit.bytes)
        ),
        None => format!("{} · {}", files_text(unit.files), size_text(unit.bytes)),
    };
    if !unit.conflicts.is_empty() {
        summary.push_str(&format!(
            " · {} conflicting",
            files_text(unit.conflicts.len())
        ));
    }
    if !unit.is_compatible() {
        summary.push_str(&format!(
            " · {} missing from the client",
            files_text(unit.missing.len())
        ));
    }
    summary
}

fn files_text(count: usize) -> String {
    match count {
        1 => "1 file".to_owned(),
        count => format!("{count} files"),
    }
}

fn size_text(bytes: u64) -> String {
    let bytes = bytes as f64;
    if bytes >= KIB * KIB {
        format!("{:.1}\u{a0}MB", bytes / (KIB * KIB))
    } else if bytes >= KIB {
        format!("{:.0}\u{a0}KB", bytes / KIB)
    } else {
        format!("{bytes:.0}\u{a0}B")
    }
}

fn ago_text(stamp: u64) -> String {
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
