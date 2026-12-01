use super::units::{self, Unit};
use crate::utils::path_for_display;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const CURSOR_LIMIT: usize = 32;
const SOUND_LIMIT: usize = 24;
const FONT_LIMIT: usize = 12;
const SOUND_EXTENSIONS: [&str; 3] = ["ogg", "mp3", "wav"];
const FONT_EXTENSIONS: [&str; 2] = ["ttf", "otf"];

#[derive(Debug, Clone)]
pub struct CursorAsset {
    pub unit: String,
    pub name: String,
    pub handle: iced::widget::image::Handle,
}

#[derive(Debug, Clone)]
pub struct SoundAsset {
    pub unit: String,
    pub name: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone)]
pub struct FontAsset {
    pub unit: String,
    pub name: String,
    pub family: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, Default)]
pub struct Assets {
    pub cursors: Vec<CursorAsset>,
    pub sounds: Vec<SoundAsset>,
    pub fonts: Vec<FontAsset>,
}

impl Assets {
    pub fn is_empty(&self) -> bool {
        self.cursors.is_empty() && self.sounds.is_empty() && self.fonts.is_empty()
    }

    pub fn preview_sound(&self, path: &str) -> Option<&SoundAsset> {
        self.sounds
            .iter()
            .find(|sound| sound.path.to_string_lossy() == path)
    }
}

pub fn collect(units: &[Unit], directory: &Path) -> Assets {
    let names: Vec<String> = units.iter().map(|unit| unit.name.clone()).collect();
    let targets: BTreeMap<PathBuf, String> = units::placements(directory, &names)
        .unwrap_or_default()
        .into_iter()
        .map(|placement| (placement.source, placement.target))
        .collect();
    let mut assets = Assets::default();
    for unit in units {
        for file in &unit.files {
            let Some(name) = target_name(&targets, file) else {
                continue;
            };
            let Some(extension) = file
                .extension()
                .and_then(|extension| extension.to_str())
                .map(str::to_ascii_lowercase)
            else {
                continue;
            };
            match extension.as_str() {
                "png" if assets.cursors.len() < CURSOR_LIMIT && is_cursor(&name) => {
                    if let Ok(bytes) = fs::read(file) {
                        assets.cursors.push(CursorAsset {
                            unit: unit.name.clone(),
                            name: path_for_display(Path::new(&name)),
                            handle: iced::widget::image::Handle::from_bytes(bytes),
                        });
                    }
                }
                extension
                    if assets.sounds.len() < SOUND_LIMIT
                        && SOUND_EXTENSIONS.contains(&extension) =>
                {
                    assets.sounds.push(SoundAsset {
                        unit: unit.name.clone(),
                        name: path_for_display(Path::new(&name)),
                        path: file.clone(),
                    });
                }
                extension
                    if assets.fonts.len() < FONT_LIMIT && FONT_EXTENSIONS.contains(&extension) =>
                {
                    assets.fonts.push(FontAsset {
                        unit: unit.name.clone(),
                        name: path_for_display(Path::new(&name)),
                        family: super::super::fonts::family_of_file(file)
                            .unwrap_or_else(|| "Unreadable font".to_owned()),
                        path: file.clone(),
                    });
                }
                _ => {}
            }
        }
    }
    assets
}

fn is_cursor(name: &str) -> bool {
    name.contains("Cursors")
}

fn target_name(targets: &BTreeMap<PathBuf, String>, file: &Path) -> Option<String> {
    targets
        .get(file)
        .cloned()
        .or_else(|| file.file_name()?.to_str().map(str::to_owned))
}
