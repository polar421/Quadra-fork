use super::paths;
use crate::utils::{directory_bytes, path_for_display};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const BACKUPS_FOLDER: &str = "repair-backups";
const BEFORE_REPAIR_SUFFIX: &str = "-before-repair-";
pub const REPAIR_BACKUPS_KEPT: usize = 10;
pub const BEFORE_REPAIR_KEPT: usize = 1;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RepairBackupUsage {
    pub backup_bytes: u64,
    pub backup_folders: usize,
    pub before_repair_bytes: u64,
    pub before_repair_folders: usize,
}

pub fn directory() -> PathBuf {
    paths::quadra_data_directory().join(BACKUPS_FOLDER)
}

pub fn prune() {
    prune_in(&directory(), &before_repair_directories());
}

pub fn usage() -> RepairBackupUsage {
    usage_in(&directory(), &before_repair_directories())
}

fn prune_in(backups: &Path, before_repair: &[PathBuf]) {
    prune_numbered_folders(backups, REPAIR_BACKUPS_KEPT);
    for directory in before_repair {
        prune_before_repair_folders(directory, BEFORE_REPAIR_KEPT);
    }
}

fn usage_in(backups: &Path, before_repair: &[PathBuf]) -> RepairBackupUsage {
    let backup_folders = numbered_folders(backups);
    let mut usage = RepairBackupUsage {
        backup_bytes: directory_bytes(backups),
        backup_folders: backup_folders.len(),
        ..RepairBackupUsage::default()
    };
    for directory in before_repair {
        for folder in before_repair_folders(directory) {
            usage.before_repair_bytes = usage
                .before_repair_bytes
                .saturating_add(directory_bytes(&folder.path));
            usage.before_repair_folders += 1;
        }
    }
    usage
}

fn before_repair_directories() -> [PathBuf; 3] {
    [
        paths::quadra_data_directory(),
        paths::roblox_directory(),
        paths::studio_directory(),
    ]
}

fn numbered_folders(directory: &Path) -> Vec<(u64, PathBuf)> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let stamp = entry.file_name().to_string_lossy().parse::<u64>().ok()?;
            let path = entry.path();
            path.is_dir().then_some((stamp, path))
        })
        .collect()
}

struct BeforeRepairFolder {
    target: String,
    stamp: u64,
    path: PathBuf,
}

fn before_repair_folders(directory: &Path) -> Vec<BeforeRepairFolder> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let (target, stamp) = name.rsplit_once(BEFORE_REPAIR_SUFFIX)?;
            let stamp = stamp.parse::<u64>().ok()?;
            let path = entry.path();
            path.is_dir().then(|| BeforeRepairFolder {
                target: target.to_owned(),
                stamp,
                path,
            })
        })
        .collect()
}

fn newest_paths(mut folders: Vec<(u64, PathBuf)>) -> Vec<PathBuf> {
    folders.sort_unstable_by_key(|(stamp, _)| std::cmp::Reverse(*stamp));
    folders.into_iter().map(|(_, path)| path).collect()
}

fn prune_numbered_folders(directory: &Path, keep: usize) {
    for path in newest_paths(numbered_folders(directory))
        .into_iter()
        .skip(keep)
    {
        remove_backup(&path);
    }
}

fn prune_before_repair_folders(directory: &Path, keep: usize) {
    let mut targets: BTreeMap<String, Vec<BeforeRepairFolder>> = BTreeMap::new();
    for folder in before_repair_folders(directory) {
        targets
            .entry(folder.target.clone())
            .or_default()
            .push(folder);
    }
    for folders in targets.values_mut() {
        folders.sort_unstable_by_key(|folder| std::cmp::Reverse(folder.stamp));
        let keep = keep.min(folders.len());
        for folder in folders.drain(keep..) {
            remove_backup(&folder.path);
        }
    }
}

fn remove_backup(path: &Path) {
    if let Err(error) = fs::remove_dir_all(path) {
        eprintln!("Couldn't remove {}: {error}", path_for_display(path));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Sandbox(PathBuf);

    impl Sandbox {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!(
                "quadra-repair-backups-{name}-{}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
            Self(root)
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn only_the_newest_repair_backups_are_kept() {
        let sandbox = Sandbox::new("folder-retention");
        let backups = sandbox.0.join("repair-backups");
        let total = REPAIR_BACKUPS_KEPT + 2;
        for stamp in 1..=total {
            let directory = backups.join(stamp.to_string());
            fs::create_dir_all(&directory).unwrap();
            fs::write(directory.join("config.toml"), "x").unwrap();
        }
        fs::create_dir_all(backups.join("notes")).unwrap();

        prune_in(&backups, &[]);

        let remaining = numbered_folders(&backups);
        assert_eq!(remaining.len(), REPAIR_BACKUPS_KEPT);
        assert!(!backups.join("1").exists());
        assert!(!backups.join("2").exists());
        assert!(backups.join(total.to_string()).is_dir());
        assert!(backups.join("notes").is_dir());
    }

    #[test]
    fn one_before_repair_folder_is_kept_for_each_target() {
        let sandbox = Sandbox::new("aside-retention");
        for name in [
            "prefix-before-repair-3",
            "prefix-before-repair-8",
            "RobloxPlayer.app-before-repair-10",
            "RobloxPlayer.app-before-repair-11",
        ] {
            fs::create_dir_all(sandbox.0.join(name).join("Contents")).unwrap();
        }
        fs::create_dir_all(sandbox.0.join("prefix")).unwrap();

        prune_in(
            &sandbox.0.join("repair-backups"),
            std::slice::from_ref(&sandbox.0),
        );

        assert!(sandbox.0.join("prefix-before-repair-8").is_dir());
        assert!(!sandbox.0.join("prefix-before-repair-3").exists());
        assert!(sandbox.0.join("RobloxPlayer.app-before-repair-11").is_dir());
        assert!(!sandbox.0.join("RobloxPlayer.app-before-repair-10").exists());
        assert!(sandbox.0.join("prefix").is_dir());
    }

    #[test]
    fn every_before_repair_root_is_pruned() {
        let sandbox = Sandbox::new("aside-roots");
        let data = sandbox.0.join("data");
        let roblox = data.join("roblox");
        let studio = data.join("studio");
        for (root, old, new) in [
            (&data, "prefix-before-repair-2", "prefix-before-repair-3"),
            (
                &roblox,
                "RobloxPlayer.app-before-repair-3",
                "RobloxPlayer.app-before-repair-4",
            ),
            (
                &studio,
                "RobloxStudio.app-before-repair-4",
                "RobloxStudio.app-before-repair-5",
            ),
        ] {
            fs::create_dir_all(root.join(old)).unwrap();
            fs::create_dir_all(root.join(new)).unwrap();
        }

        prune_in(&sandbox.0.join("repair-backups"), &[data, roblox, studio]);

        assert!(!sandbox.0.join("data/prefix-before-repair-2").exists());
        assert!(sandbox.0.join("data/prefix-before-repair-3").is_dir());
        assert!(
            !sandbox
                .0
                .join("data/roblox/RobloxPlayer.app-before-repair-3")
                .exists()
        );
        assert!(
            sandbox
                .0
                .join("data/roblox/RobloxPlayer.app-before-repair-4")
                .is_dir()
        );
        assert!(
            !sandbox
                .0
                .join("data/studio/RobloxStudio.app-before-repair-4")
                .exists()
        );
        assert!(
            sandbox
                .0
                .join("data/studio/RobloxStudio.app-before-repair-5")
                .is_dir()
        );
    }

    #[test]
    fn usage_separates_repair_backups_from_before_repair_folders() {
        let sandbox = Sandbox::new("usage");
        let backups = sandbox.0.join("repair-backups");
        fs::create_dir_all(backups.join("10")).unwrap();
        fs::write(backups.join("10/config.toml"), "12345").unwrap();
        fs::create_dir_all(backups.join("notes")).unwrap();
        fs::write(backups.join("notes/readme"), "01234567890123456789").unwrap();
        fs::create_dir_all(sandbox.0.join("prefix-before-repair-9")).unwrap();
        fs::write(sandbox.0.join("prefix-before-repair-9/state"), "0123456789").unwrap();
        fs::create_dir_all(sandbox.0.join("prefix")).unwrap();
        fs::write(sandbox.0.join("prefix/not-a-backup"), vec![0; 100]).unwrap();

        let usage = usage_in(&backups, std::slice::from_ref(&sandbox.0));

        assert_eq!(usage.backup_folders, 1);
        assert_eq!(usage.backup_bytes, 25);
        assert_eq!(usage.before_repair_folders, 1);
        assert_eq!(usage.before_repair_bytes, 10);
    }
}
