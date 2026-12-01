mod assets;
mod collections;
mod conflicts;
mod content_files;
mod crash_guard;
mod cursor_presets;
mod custom_font;
mod folder_overlay;
mod presets;
mod report;
mod settings;
mod sound_presets;
mod units;
mod versions;

pub use cursor_presets::arrow_of as cursor_arrow;
pub use report::{Kind, Mapping, ModReport, UnitInfo};
pub use settings::ModSettings;

use super::{paths, roblox};
use crate::state::{AppState, Client, ModGame, ModLibrary, ModProfile};
use anyhow::Context;
use content_files::ContentFiles;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const CONTENT_INSIDE_APP: &str = "Contents/Resources/content";
const COLLECTION_EXTENSION: &str = "zip";

pub fn prepare(settings: &ModSettings, units: &[String]) -> anyhow::Result<()> {
    let Some(release) = roblox::installed_release(Client::Player) else {
        return Ok(());
    };
    let content = roblox::app_path(Client::Player).join(CONTENT_INSIDE_APP);
    if !content.is_dir() {
        return Ok(());
    }

    forget_backups_of_other_versions(&release.version)?;
    let backups = paths::mods_backup_directory().join(&release.version);
    let mut files =
        ContentFiles::open_clean(content, backups).context("Couldn't undo the previous mods")?;

    report(
        "death sound",
        sound_presets::apply_death_sound(&mut files, settings),
    );
    report(
        "classic movement sounds",
        sound_presets::apply_old_character_sounds(&mut files, settings),
    );
    report("cursors", cursor_presets::apply(&mut files, settings));
    report("font", custom_font::apply(&mut files, settings));
    if settings.custom_mods {
        report(
            "modifications folder",
            folder_overlay::apply(&mut files, &paths::mods_directory(), units),
        );
    }
    files.finish().context("Couldn't record the applied mods")?;

    crash_guard::begin_session(units);
    Ok(())
}

pub fn finish_session(crashed: bool) -> Vec<String> {
    crash_guard::end_session(&paths::mods_directory(), crashed)
}

pub fn folder() -> io::Result<PathBuf> {
    let directory = paths::mods_directory();
    folder_overlay::create_folder(&directory)?;
    Ok(directory)
}

pub fn set_unit_enabled(unit: &str, enabled: bool) -> io::Result<()> {
    let directory = paths::mods_directory();
    match enabled {
        true => crash_guard::enable(&directory, unit),
        false => units::set_enabled(&directory, unit, false),
    }
}

pub fn collect(settings: &ModSettings) -> ModReport {
    report::collect(settings)
}

pub fn units_for_launch(library: &ModLibrary, place_id: Option<&str>) -> Vec<String> {
    let directory = paths::mods_directory();
    match place_id.and_then(|place_id| library.game(place_id)) {
        Some(game) => game
            .units
            .iter()
            .filter(|unit| units::exists(&directory, unit))
            .cloned()
            .collect(),
        None => units::enabled_names(&directory),
    }
}

pub fn remove_unit(unit: &str) -> anyhow::Result<()> {
    let directory = paths::mods_directory();
    let path = units::path_of(&directory, unit)
        .with_context(|| format!("{unit} isn't in the modifications folder anymore."))?;
    versions::archive_current(&directory, unit)
        .with_context(|| format!("Couldn't back up {unit} before removing it"))?;
    match path.is_dir() {
        true => fs::remove_dir_all(&path),
        false => fs::remove_file(&path),
    }
    .with_context(|| format!("Couldn't remove {unit}"))
}

pub fn restore_unit_version(unit: &str, stamp: u64) -> anyhow::Result<()> {
    versions::restore(&paths::mods_directory(), unit, stamp)
        .with_context(|| format!("Couldn't restore {unit}"))
}

pub fn restore_originals() -> anyhow::Result<()> {
    let Some(release) = roblox::installed_release(Client::Player) else {
        return Ok(());
    };
    let content = roblox::app_path(Client::Player).join(CONTENT_INSIDE_APP);
    if !content.is_dir() {
        return Ok(());
    }
    let backups = paths::mods_backup_directory().join(&release.version);
    ContentFiles::open_clean(content, backups)
        .context("Couldn't restore the original files")?
        .finish()
        .context("Couldn't finish restoring the original files")
}

pub fn collection_file_name(name: &str) -> String {
    let name = name.trim();
    let name = if name.is_empty() { "My mods" } else { name };
    format!("{name}.{COLLECTION_EXTENSION}")
}

pub fn collection_extension() -> &'static str {
    COLLECTION_EXTENSION
}

pub fn export_collection(
    destination: &Path,
    name: &str,
) -> anyhow::Result<collections::Collection> {
    collections::export(&paths::mods_directory(), destination, name)
}

pub fn import_collection(source: &Path) -> anyhow::Result<collections::Collection> {
    collections::import(&paths::mods_directory(), source)
}

pub fn save_profile(state: &AppState, name: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Give the profile a name.".to_owned());
    }
    let units = units::enabled_names(&paths::mods_directory());
    if units.is_empty() {
        return Err("Turn on the mods you want in the profile first.".to_owned());
    }
    let mut library = state.mod_library();
    library.remember_profile(ModProfile {
        name: name.to_owned(),
        units,
    });
    state.set_mod_library(library);
    Ok(())
}

pub fn apply_profile(state: &AppState, name: &str) -> anyhow::Result<()> {
    let library = state.mod_library();
    let profile = library
        .profile(name)
        .with_context(|| format!("There's no profile called {name} anymore."))?;
    enable_only(&paths::mods_directory(), &profile.units)
}

pub fn forget_profile(state: &AppState, name: &str) {
    let mut library = state.mod_library();
    library.forget_profile(name);
    state.set_mod_library(library);
}

pub fn save_game(state: &AppState, place_id: &str, game: &str) -> Result<(), String> {
    let place_id = place_id.trim();
    let place_id_looks_right = !place_id.is_empty()
        && place_id.len() <= 20
        && place_id.chars().all(|character| character.is_ascii_digit());
    if !place_id_looks_right {
        return Err("A place ID is the number in the game's address, like 920587237.".to_owned());
    }
    let mut library = state.mod_library();
    library.remember_game(ModGame {
        place_id: place_id.to_owned(),
        game: game.trim().to_owned(),
        units: units::enabled_names(&paths::mods_directory()),
    });
    state.set_mod_library(library);
    Ok(())
}

pub fn apply_game(state: &AppState, place_id: &str) -> anyhow::Result<()> {
    let library = state.mod_library();
    let game = library
        .game(place_id)
        .with_context(|| format!("There's no setup for place {place_id} anymore."))?;
    enable_only(&paths::mods_directory(), &game.units)
}

pub fn forget_game(state: &AppState, place_id: &str) {
    let mut library = state.mod_library();
    library.forget_game(place_id);
    state.set_mod_library(library);
}

fn enable_only(directory: &Path, wanted: &[String]) -> anyhow::Result<()> {
    for unit in units::scan(directory).context("Couldn't read the modifications folder")? {
        let should_be_enabled = wanted.iter().any(|wanted| wanted == &unit.name);
        if should_be_enabled != unit.enabled {
            units::set_enabled(directory, &unit.name, should_be_enabled)
                .with_context(|| format!("Couldn't change {}", unit.name))?;
        }
    }
    Ok(())
}

fn forget_backups_of_other_versions(current_version: &str) -> anyhow::Result<()> {
    let backups = paths::mods_backup_directory();
    let Ok(entries) = fs::read_dir(&backups) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        if entry.file_name().to_str() != Some(current_version) {
            fs::remove_dir_all(entry.path())?;
        }
    }
    Ok(())
}

fn report(step: &str, result: io::Result<()>) {
    if let Err(error) = result {
        eprintln!("Couldn't apply the mods for the {step}: {error}");
    }
}
