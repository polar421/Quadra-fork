use super::assets::{self, Assets};
use super::conflicts::{self, Conflict};
use super::crash_guard;
use super::presets;
use super::settings::ModSettings;
use super::units;
use super::versions::{self, UnitVersion};
use crate::backend::{paths, roblox};
use crate::state::Client;
use std::fs;
use std::path::PathBuf;

pub use super::units::{Kind, Mapping};

const CONTENT_INSIDE_APP: &str = "Contents/Resources/content";
const ORIGINALS_DIRECTORY: &str = "originals";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitInfo {
    pub name: String,
    pub enabled: bool,
    pub kind: Kind,
    pub mapping: Mapping,
    pub files: usize,
    pub bytes: u64,
    pub added_at: u64,
    pub targets: Vec<String>,
    pub missing: Vec<String>,
    pub conflicts: Vec<String>,
}

impl UnitInfo {
    pub fn is_compatible(&self) -> bool {
        self.missing.is_empty()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Originals {
    pub version: String,
    pub files: usize,
    pub bytes: u64,
}

impl Originals {
    pub fn is_empty(&self) -> bool {
        self.files == 0
    }
}

#[derive(Debug, Clone, Default)]
pub struct ModReport {
    pub units: Vec<UnitInfo>,
    pub conflicts: Vec<Conflict>,
    pub versions: Vec<UnitVersion>,
    pub originals: Originals,
    pub assets: Assets,
    pub set_aside: Vec<String>,
    pub content_known: bool,
    pub scanned_at: u64,
}

impl ModReport {
    pub fn enabled(&self) -> usize {
        self.units.iter().filter(|unit| unit.enabled).count()
    }

    pub fn versions_of(&self, unit: &str) -> Vec<&UnitVersion> {
        self.versions
            .iter()
            .filter(|version| version.unit == unit)
            .collect()
    }

    pub fn unit(&self, name: &str) -> Option<&UnitInfo> {
        self.units.iter().find(|unit| unit.name == name)
    }
}

pub fn collect(settings: &ModSettings) -> ModReport {
    let directory = paths::mods_directory();
    let units = units::scan(&directory).unwrap_or_else(|error| {
        eprintln!("Couldn't read the modifications folder: {error}");
        Vec::new()
    });
    let areas = presets::areas(settings);
    let conflicts = conflicts::find(&units, &areas);
    let content = installed_content();
    let assets = assets::collect(&units, &directory);

    let unit_infos = units
        .iter()
        .map(|unit| {
            let missing = content.as_ref().map_or_else(Vec::new, |content| {
                unit.targets
                    .iter()
                    .filter(|target| !content.join(target).exists())
                    .cloned()
                    .collect()
            });
            UnitInfo {
                name: unit.name.clone(),
                enabled: unit.enabled,
                kind: unit.kind,
                mapping: unit.mapping,
                files: unit.files.len(),
                bytes: unit.bytes,
                added_at: unit.added_at,
                targets: unit.targets.clone(),
                missing,
                conflicts: conflicts
                    .iter()
                    .filter(|conflict| conflict.units.contains(&unit.name))
                    .map(|conflict| conflict.target.clone())
                    .collect(),
            }
        })
        .collect();

    ModReport {
        units: unit_infos,
        conflicts,
        versions: versions::list(&directory),
        originals: originals(),
        assets,
        set_aside: crash_guard::disabled_units(&directory),
        content_known: content.is_some(),
        scanned_at: units::now(),
    }
}

pub fn installed_content() -> Option<PathBuf> {
    roblox::installed_release(Client::Player)?;
    let content = roblox::app_path(Client::Player).join(CONTENT_INSIDE_APP);
    content.is_dir().then_some(content)
}

pub fn originals() -> Originals {
    let Some(release) = roblox::installed_release(Client::Player) else {
        return Originals::default();
    };
    let backups = paths::mods_backup_directory()
        .join(&release.version)
        .join(ORIGINALS_DIRECTORY);
    let files = crate::utils::files_under(&backups).unwrap_or_default();
    Originals {
        version: release.version,
        bytes: files
            .iter()
            .filter_map(|file| fs::metadata(file).ok())
            .map(|meta| meta.len())
            .sum(),
        files: files.len(),
    }
}
