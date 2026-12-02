use super::background::Progress;
use super::paths;
use super::prefix;
use crate::state::FastFlags;
use crate::utils::{create_parent_directory, directory_bytes, files_under, path_for_display};
use anyhow::{Context, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const BACKUP_VERSION: u32 = 1;
const MANIFEST_FILE: &str = "backup.json";
const SETTINGS_FILE: &str = "settings.toml";
const FAST_FLAGS_FILE: &str = "fast-flags.json";
const MODS_FOLDER: &str = "mods";
const ACCOUNT_FILE: &str = "account.json";
const BEFORE_RESTORE: &str = "before-restore";

pub const RESTORE_WHILE_RUNNING: &str = "Roblox is still running. Its client keeps rewriting the mod files it loaded and the settings it saves, so a restore now would be overwritten when you close the game. Close Roblox first, then restore.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Settings,
    FastFlags,
    Mods,
    ModFiles,
    Graphics,
    Vr,
    Launcher,
    Account,
}

impl Category {
    pub const ALL: [Self; 8] = [
        Self::Settings,
        Self::FastFlags,
        Self::Mods,
        Self::ModFiles,
        Self::Graphics,
        Self::Vr,
        Self::Launcher,
        Self::Account,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Settings => "Settings",
            Self::FastFlags => "FastFlags",
            Self::Mods => "Mod configurations",
            Self::ModFiles => "Installed mod files",
            Self::Graphics => "Graphics profiles",
            Self::Vr => "VR configuration",
            Self::Launcher => "Launcher preferences",
            Self::Account => "Account details",
        }
    }

    pub fn explanation(self) -> &'static str {
        match self {
            Self::Settings => {
                "Appearance, themes, animations, cursor and sounds, and how Quadra behaves"
            }
            Self::FastFlags => "The FastFlags Quadra writes when Roblox starts",
            Self::Mods => "Mod profiles, per-game mod sets and whether custom mods are on",
            Self::ModFiles => "The files of the mods installed in the client",
            Self::Graphics => {
                "Renderer, refresh rate, presentation mode, MangoHud, video memory and the \
                 per-game flag profiles"
            }
            Self::Vr => "VR on or off, mirroring, render scale, zink and the runtime profiles",
            Self::Launcher => {
                "Launch mode, runner, prefix, environment variables, wrapper and window behaviour"
            }
            Self::Account => {
                "Your preferred region and the Roblox accounts the prefix holds, never sign-in sessions"
            }
        }
    }

    pub fn keys(self) -> &'static [&'static str] {
        match self {
            Self::Settings => &[
                "discord_rich_presence",
                "title_bar",
                "show_menu_bar",
                "command_key",
                "ctrl_edit_shortcuts",
                "plain_ctrl_click",
                "death_sound",
                "custom_death_sound",
                "old_character_sounds",
                "cursor_style",
                "custom_cursor",
                "custom_font",
                "font_style",
                "block_telemetry",
                "web_window",
                "notify_server_location",
                "playtime_seconds",
                "theme",
                "imported_theme",
                "layout",
                "background_animation",
                "animation_colors",
                "background_colors",
                "background_speed",
                "background_intensity",
                "background_density",
                "background_quality",
                "background_effect_dimming",
                "background_profiles",
                "compatibility_opt_in",
                "animations",
                "cursor_effect",
                "cursor_effect_size",
                "grid_bulge",
                "background_picture",
                "background_dimming",
                "ui_font",
                "text_size",
                "accent_color",
                "advanced_settings_visible",
                "system_title_bar",
            ],
            Self::FastFlags => &["fast_flags"],
            Self::Mods => &["custom_mods", "mod_library"],
            Self::ModFiles => &[],
            Self::Graphics => &[
                "renderer",
                "mangohud",
                "refresh_rate",
                "presentation_mode",
                "opengl_swap_interval",
                "video_memory_mb",
                "fast_flag_configs",
            ],
            Self::Vr => &[
                "vr",
                "vr_mirror",
                "vr_render_scale",
                "vr_zink",
                "vr_profiles",
                "vr_auto_setup",
            ],
            Self::Launcher => &[
                "launch_mode",
                "run_in_background",
                "runner",
                "custom_runner_path",
                "prefix",
                "environment_variables",
                "launch_wrapper",
                "hide_launcher_while_playing",
                "open_after_exit",
                "show_playtime",
                "cpu_core_limit",
            ],
            Self::Account => &["preferred_region"],
        }
    }
}

#[derive(Debug, Clone)]
pub struct BackupEntry {
    pub stamp: u64,
    pub categories: Vec<Category>,
    pub bytes: u64,
    pub app_version: String,
}

pub struct BackupSource {
    pub settings: toml::Table,
    pub prefix: String,
    pub fast_flags: FastFlags,
}

pub struct PreparedRestore {
    pub settings: Option<toml::Table>,
    pub notes: Vec<String>,
    pub kept: Vec<String>,
    pub verified: bool,
}

#[derive(Serialize, Deserialize)]
struct Manifest {
    version: u32,
    created_at: u64,
    app_version: String,
    categories: Vec<Category>,
    bytes: u64,
}

#[derive(Serialize, Deserialize)]
struct AccountBackup {
    accounts: Vec<String>,
}

pub fn backups_directory() -> PathBuf {
    paths::backups_directory()
}

pub fn backup_directory(stamp: u64) -> PathBuf {
    backups_directory().join(stamp.to_string())
}

pub fn entries() -> anyhow::Result<Vec<BackupEntry>> {
    let mut entries = Vec::new();
    let directory = backups_directory();
    let Ok(directories) = fs::read_dir(&directory) else {
        return Ok(entries);
    };
    for directory in directories.flatten() {
        let stamp = directory
            .file_name()
            .to_string_lossy()
            .parse::<u64>()
            .ok()
            .filter(|_| directory.path().is_dir());
        let Some(stamp) = stamp else {
            continue;
        };
        let Ok(manifest) = read_manifest(&directory.path()) else {
            continue;
        };
        entries.push(BackupEntry {
            stamp,
            categories: manifest.categories,
            bytes: manifest.bytes,
            app_version: manifest.app_version,
        });
    }
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.stamp));
    Ok(entries)
}

pub fn create(source: &BackupSource, progress: &Progress) -> anyhow::Result<BackupEntry> {
    let stamp = free_stamp(now());
    let directory = backup_directory(stamp);
    let result = write_backup(source, &directory, stamp, progress);
    if result.is_err() {
        let _ = fs::remove_dir_all(&directory);
    }
    result
}

fn write_backup(
    source: &BackupSource,
    directory: &Path,
    stamp: u64,
    progress: &Progress,
) -> anyhow::Result<BackupEntry> {
    fs::create_dir_all(directory)
        .with_context(|| format!("Couldn't make {}", path_for_display(directory)))?;

    progress.step("Writing the settings");
    let settings = toml::to_string_pretty(&source.settings)?;
    fs::write(directory.join(SETTINGS_FILE), settings)?;

    progress.step("Writing the FastFlags");
    fs::write(
        directory.join(FAST_FLAGS_FILE),
        serde_json::to_vec_pretty(&source.fast_flags)?,
    )?;

    progress.step("Copying the installed mods");
    let mods = paths::mods_directory();
    if mods.is_dir() {
        copy_directory(&mods, &directory.join(MODS_FOLDER))?;
    }

    progress.step("Writing the account details");
    fs::write(
        directory.join(ACCOUNT_FILE),
        serde_json::to_vec_pretty(&AccountBackup {
            accounts: account_names(&source.prefix),
        })?,
    )?;

    progress.step("Finishing the backup");
    let mut categories = Category::ALL.to_vec();
    if !directory.join(MODS_FOLDER).is_dir() {
        categories.retain(|category| *category != Category::ModFiles);
    }
    let app_version = env!("CARGO_PKG_VERSION").to_owned();
    let manifest = Manifest {
        version: BACKUP_VERSION,
        created_at: stamp,
        app_version: app_version.clone(),
        categories: categories.clone(),
        bytes: directory_bytes(directory),
    };
    fs::write(
        directory.join(MANIFEST_FILE),
        serde_json::to_vec_pretty(&manifest)?,
    )?;

    Ok(BackupEntry {
        stamp,
        categories,
        bytes: manifest.bytes,
        app_version,
    })
}

pub fn prepare_restore(
    stamp: u64,
    category: Category,
    progress: &Progress,
) -> anyhow::Result<PreparedRestore> {
    let directory = backup_directory(stamp);
    let manifest = read_manifest(&directory).context("This backup can't be read")?;
    if !manifest.categories.contains(&category) {
        bail!("This backup doesn't hold that part");
    }

    if category == Category::ModFiles {
        return restore_mod_files(stamp, &directory, progress);
    }

    let settings = fs::read_to_string(directory.join(SETTINGS_FILE))
        .context("This backup has no settings to read")?;
    let settings: toml::Table =
        toml::from_str(&settings).context("This backup's settings can't be read")?;

    let mut notes = Vec::new();
    if category == Category::Account {
        let accounts = fs::read_to_string(directory.join(ACCOUNT_FILE))
            .ok()
            .and_then(|contents| serde_json::from_str::<AccountBackup>(&contents).ok())
            .map_or(0, |account| account.accounts.len());
        notes.push(match accounts {
            0 => {
                "This backup lists no Roblox accounts. Sign-in sessions are never part of a backup."
                    .to_owned()
            }
            1 => {
                "This backup lists 1 Roblox account. Sign-in sessions are never part of a backup, \
                  so you may need to sign in again."
                    .to_owned()
            }
            accounts => format!(
                "This backup lists {accounts} Roblox accounts. Sign-in sessions are never part of \
                 a backup, so each one may need to sign in again."
            ),
        });
    }

    Ok(PreparedRestore {
        settings: Some(settings),
        notes,
        kept: keep_settings_before_restore()?
            .into_iter()
            .map(|path| path_for_display(&path))
            .collect(),
        verified: false,
    })
}

pub fn merge_settings(
    current: &toml::Table,
    backup: &toml::Table,
    category: Category,
) -> toml::Table {
    let mut merged = current.clone();
    for key in category.keys() {
        match backup.get(*key) {
            Some(value) => {
                merged.insert((*key).to_owned(), value.clone());
            }
            None => {
                merged.remove(*key);
            }
        }
    }
    merged
}

pub fn same_values(left: &toml::Table, right: &toml::Table, category: Category) -> bool {
    category.keys().iter().all(|key| match right.get(*key) {
        Some(right) => left.get(*key) == Some(right),
        None => true,
    })
}

fn restore_mod_files(
    stamp: u64,
    directory: &Path,
    progress: &Progress,
) -> anyhow::Result<PreparedRestore> {
    let source = directory.join(MODS_FOLDER);
    if !source.is_dir() {
        bail!("This backup has no installed mod files");
    }
    let target = paths::mods_directory();
    let kept = move_aside(&target, stamp)?;

    progress.step("Copying the mods back");
    if let Err(error) = copy_directory(&source, &target) {
        let _ = fs::remove_dir_all(&target);
        if let Some(kept) = &kept {
            let _ = fs::rename(kept, &target);
        }
        return Err(error);
    }

    Ok(PreparedRestore {
        settings: None,
        notes: Vec::new(),
        kept: kept
            .into_iter()
            .map(|path| path_for_display(&path))
            .collect(),
        verified: same_files(&source, &target),
    })
}

fn keep_settings_before_restore() -> anyhow::Result<Option<PathBuf>> {
    let settings = crate::state::settings_path();
    if !settings.is_file() {
        return Ok(None);
    }
    let copy = super::health::backups_directory()
        .join(now().to_string())
        .join("config.toml");
    create_parent_directory(&copy)?;
    fs::copy(&settings, &copy)
        .with_context(|| format!("Couldn't keep a copy of {}", settings.display()))?;
    super::repair_backups::prune();
    Ok(Some(copy))
}

fn read_manifest(directory: &Path) -> anyhow::Result<Manifest> {
    let contents = fs::read_to_string(directory.join(MANIFEST_FILE))
        .with_context(|| format!("Couldn't read {}", path_for_display(directory)))?;
    let manifest: Manifest = serde_json::from_str(&contents)?;
    if manifest.version > BACKUP_VERSION {
        bail!("This backup was made by a newer Quadra");
    }
    Ok(manifest)
}

fn account_names(prefix_name: &str) -> Vec<String> {
    prefix::directory_for(prefix_name)
        .map(|directory| directory.join("root/Users"))
        .map(|users| names_in_users(&users))
        .unwrap_or_default()
}

fn names_in_users(users: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(users)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().to_str().map(str::to_owned))
        .filter(|name| !name.starts_with('.'))
        .collect();
    names.sort();
    names
}

fn free_stamp(stamp: u64) -> u64 {
    let mut stamp = stamp;
    while backup_directory(stamp).exists() {
        stamp += 1;
    }
    stamp
}

fn move_aside(path: &Path, stamp: u64) -> anyhow::Result<Option<PathBuf>> {
    if !path.exists() {
        return Ok(None);
    }
    let name = path
        .file_name()
        .context("The folder has no name")?
        .to_string_lossy()
        .into_owned();
    let kept = path.with_file_name(format!("{name}-{BEFORE_RESTORE}-{stamp}"));
    fs::rename(path, &kept).with_context(|| format!("Couldn't move {} aside", path.display()))?;
    Ok(Some(kept))
}

fn copy_directory(from: &Path, to: &Path) -> anyhow::Result<()> {
    for file in files_under(from)? {
        let relative = file.strip_prefix(from).unwrap_or(&file);
        let destination = to.join(relative);
        create_parent_directory(&destination)?;
        fs::copy(&file, &destination)
            .with_context(|| format!("Couldn't copy {}", file.display()))?;
    }
    Ok(())
}

fn same_files(left: &Path, right: &Path) -> bool {
    let (Ok(left_files), Ok(right_files)) = (files_under(left), files_under(right)) else {
        return false;
    };
    left_files.len() == right_files.len()
        && left_files.iter().all(|file| {
            let Ok(relative) = file.strip_prefix(left) else {
                return false;
            };
            match (fs::metadata(file), fs::metadata(right.join(relative))) {
                (Ok(left), Ok(right)) => left.len() == right.len(),
                _ => false,
            }
        })
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Sandbox(PathBuf);

    impl Sandbox {
        fn new(name: &str) -> Self {
            let root =
                std::env::temp_dir().join(format!("quadra-backup-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
            Self(root)
        }

        fn path(&self, relative: &str) -> PathBuf {
            self.0.join(relative)
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn every_category_covers_its_own_settings_and_never_shares_them() {
        let categories = Category::ALL;
        let mut seen = Vec::new();
        for category in categories {
            for key in category.keys() {
                assert!(!seen.contains(key), "{key} is in more than one category");
                seen.push(*key);
            }
        }
        assert!(seen.contains(&"renderer"));
        assert!(seen.contains(&"vr_profiles"));
        assert!(seen.contains(&"mod_library"));
        assert!(seen.contains(&"fast_flags"));
        assert!(seen.contains(&"prefix"));
    }

    #[test]
    fn merging_one_category_leaves_every_other_setting_alone() {
        let current: toml::Table =
            toml::from_str("renderer = \"opengl\"\nvr = false\ntheme = \"aurora\"\n").unwrap();
        let backup: toml::Table =
            toml::from_str("renderer = \"vulkan\"\nvr = true\ntheme = \"paper\"\n").unwrap();

        let merged = merge_settings(&current, &backup, Category::Graphics);

        assert_eq!(merged.get("renderer").unwrap().as_str(), Some("vulkan"));
        assert_eq!(merged.get("vr").unwrap().as_bool(), Some(false));
        assert_eq!(merged.get("theme").unwrap().as_str(), Some("aurora"));
    }

    #[test]
    fn a_key_the_backup_left_empty_falls_back_to_the_default() {
        let current: toml::Table = toml::from_str("mangohud = true\nrefresh_rate = 144\n").unwrap();
        let backup: toml::Table = toml::from_str("refresh_rate = 60\n").unwrap();

        let merged = merge_settings(&current, &backup, Category::Graphics);

        assert_eq!(merged.get("refresh_rate").unwrap().as_integer(), Some(60));
        assert!(merged.get("mangohud").is_none());
    }

    #[test]
    fn verification_compares_only_the_category_keys() {
        let before: toml::Table = toml::from_str("vr = true\nvr_mirror = false\n").unwrap();
        let after: toml::Table =
            toml::from_str("vr = true\nvr_mirror = false\nrenderer = \"opengl\"\n").unwrap();

        assert!(same_values(&before, &after, Category::Vr));
        assert!(!same_values(&before, &after, Category::Graphics));

        let changed: toml::Table = toml::from_str("vr = false\nvr_mirror = false\n").unwrap();
        assert!(!same_values(&before, &changed, Category::Vr));
    }

    #[test]
    fn copying_a_folder_keeps_its_shape() {
        let sandbox = Sandbox::new("copy");
        let from = sandbox.path("from");
        fs::create_dir_all(from.join("sounds")).unwrap();
        fs::write(from.join("sounds").join("oof.ogg"), "sound").unwrap();
        fs::write(from.join("top.txt"), "top").unwrap();

        copy_directory(&from, &sandbox.path("to")).unwrap();

        assert_eq!(
            fs::read_to_string(sandbox.path("to/sounds/oof.ogg")).unwrap(),
            "sound"
        );
        assert_eq!(
            fs::read_to_string(sandbox.path("to/top.txt")).unwrap(),
            "top"
        );
        assert!(same_files(&from, &sandbox.path("to")));
    }

    #[test]
    fn a_folder_restore_moves_the_old_one_aside() {
        let sandbox = Sandbox::new("aside");
        let folder = sandbox.path("modifications");
        fs::create_dir_all(folder.join("textures")).unwrap();

        let kept = move_aside(&folder, 12).unwrap().unwrap();

        assert!(!folder.exists());
        assert!(kept.ends_with("modifications-before-restore-12"));
        assert!(kept.join("textures").is_dir());
    }

    #[test]
    fn a_manifest_round_trips_and_newer_versions_are_refused() {
        let sandbox = Sandbox::new("manifest");
        let manifest = Manifest {
            version: BACKUP_VERSION,
            created_at: 9,
            app_version: "0.50.0".to_owned(),
            categories: Category::ALL.to_vec(),
            bytes: 1234,
        };
        fs::write(
            sandbox.path(MANIFEST_FILE),
            serde_json::to_vec(&manifest).unwrap(),
        )
        .unwrap();

        let read = read_manifest(&sandbox.0).unwrap();

        assert_eq!(read.created_at, 9);
        assert_eq!(read.bytes, 1234);
        assert_eq!(read.categories, Category::ALL);

        let newer = Manifest {
            version: BACKUP_VERSION + 1,
            ..manifest
        };
        fs::write(
            sandbox.path(MANIFEST_FILE),
            serde_json::to_vec(&newer).unwrap(),
        )
        .unwrap();
        assert!(read_manifest(&sandbox.0).is_err());
    }

    #[test]
    fn account_details_never_include_session_data() {
        let sandbox = Sandbox::new("account");
        let users = sandbox.path("prefix/root/Users");
        fs::create_dir_all(users.join("polar")).unwrap();
        fs::write(users.join("polar").join("note.txt"), "x").unwrap();

        assert_eq!(names_in_users(&users), vec!["polar".to_owned()]);
    }
}
