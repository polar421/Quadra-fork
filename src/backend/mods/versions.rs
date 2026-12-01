use super::units;
use crate::utils::{create_parent_directory, files_under};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const VERSIONS_DIRECTORY: &str = ".versions";
const KEPT_VERSIONS: usize = 5;
const ARCHIVED_NAME: &str = "copy";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitVersion {
    pub unit: String,
    pub stamp: u64,
    pub files: usize,
    pub bytes: u64,
}

pub fn archive_current(directory: &Path, unit: &str) -> io::Result<Option<UnitVersion>> {
    archive_at(directory, unit, units::now())
}

pub fn archive_at(directory: &Path, unit: &str, stamp: u64) -> io::Result<Option<UnitVersion>> {
    let Some(current) = units::path_of(directory, unit) else {
        return Ok(None);
    };
    let destination = versions_of(directory).join(unit).join(stamp.to_string());
    let _ = fs::remove_dir_all(&destination);
    fs::create_dir_all(&destination)?;
    copy(&current, &destination.join(ARCHIVED_NAME))?;
    let version = measure(directory, unit, stamp)
        .ok_or_else(|| io::Error::other("Couldn't read the archived copy back."))?;
    prune(directory, unit)?;
    Ok(Some(version))
}

pub fn list(directory: &Path) -> Vec<UnitVersion> {
    let mut versions = Vec::new();
    let Ok(units) = fs::read_dir(versions_of(directory)) else {
        return versions;
    };
    for unit in units.flatten() {
        let Some(unit_name) = unit.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let Ok(stamps) = fs::read_dir(unit.path()) else {
            continue;
        };
        for stamp in stamps.flatten() {
            let Some(stamp) = stamp
                .file_name()
                .to_str()
                .and_then(|name| name.parse::<u64>().ok())
            else {
                continue;
            };
            if let Some(version) = measure(directory, &unit_name, stamp) {
                versions.push(version);
            }
        }
    }
    versions.sort_by(|first, second| {
        second
            .stamp
            .cmp(&first.stamp)
            .then_with(|| first.unit.cmp(&second.unit))
    });
    versions
}

pub fn restore(directory: &Path, unit: &str, stamp: u64) -> io::Result<()> {
    let archived = archived_path(directory, unit, stamp);
    if !archived.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "That version is no longer in the history.",
        ));
    }

    archive_current(directory, unit)?;
    if let Some(current) = units::path_of(directory, unit) {
        remove(&current)?;
    }
    copy(&archived, &directory.join(unit))
}

fn measure(directory: &Path, unit: &str, stamp: u64) -> Option<UnitVersion> {
    let archived = archived_path(directory, unit, stamp);
    if !archived.exists() {
        return None;
    }
    let files = match archived.is_dir() {
        true => files_under(&archived).ok()?,
        false => vec![archived.clone()],
    };
    Some(UnitVersion {
        unit: unit.to_owned(),
        stamp,
        files: files.len(),
        bytes: files
            .iter()
            .filter_map(|file| fs::metadata(file).ok())
            .map(|meta| meta.len())
            .sum(),
    })
}

fn prune(directory: &Path, unit: &str) -> io::Result<()> {
    let mut kept: Vec<u64> = list(directory)
        .into_iter()
        .filter(|version| version.unit == unit)
        .map(|version| version.stamp)
        .collect();
    kept.sort_unstable_by(|first, second| second.cmp(first));
    kept.truncate(KEPT_VERSIONS);
    let Ok(stamps) = fs::read_dir(versions_of(directory).join(unit)) else {
        return Ok(());
    };
    for stamp in stamps.flatten() {
        let Some(stamp_number) = stamp
            .file_name()
            .to_str()
            .and_then(|name| name.parse::<u64>().ok())
        else {
            continue;
        };
        if !kept.contains(&stamp_number) {
            fs::remove_dir_all(stamp.path())?;
        }
    }
    Ok(())
}

fn versions_of(directory: &Path) -> PathBuf {
    directory.join(VERSIONS_DIRECTORY)
}

fn archived_path(directory: &Path, unit: &str, stamp: u64) -> PathBuf {
    versions_of(directory)
        .join(unit)
        .join(stamp.to_string())
        .join(ARCHIVED_NAME)
}

fn copy(from: &Path, to: &Path) -> io::Result<()> {
    if !from.is_dir() {
        create_parent_directory(to)?;
        return fs::copy(from, to).map(drop);
    }
    fs::create_dir_all(to)?;
    for file in files_under(from)? {
        let relative = file.strip_prefix(from).unwrap_or(&file);
        let destination = to.join(relative);
        create_parent_directory(&destination)?;
        fs::copy(&file, &destination)?;
    }
    Ok(())
}

fn remove(path: &Path) -> io::Result<()> {
    match path.is_dir() {
        true => fs::remove_dir_all(path),
        false => fs::remove_file(path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Sandbox(PathBuf);

    impl Sandbox {
        fn new(name: &str) -> Self {
            let root =
                std::env::temp_dir().join(format!("quadra-versions-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("Pack/sounds")).unwrap();
            fs::write(root.join("Pack/sounds/ouch.ogg"), "first").unwrap();
            Self(root)
        }

        fn versions(&self, unit: &str) -> Vec<UnitVersion> {
            list(&self.0)
                .into_iter()
                .filter(|version| version.unit == unit)
                .collect()
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn archiving_keeps_the_copy_that_was_there() {
        let sandbox = Sandbox::new("archive");

        let version = archive_at(&sandbox.0, "Pack", 10).unwrap().unwrap();

        assert_eq!(version.files, 1);
        assert_eq!(sandbox.versions("Pack").len(), 1);
        assert!(units::exists(&sandbox.0, "Pack"));
    }

    #[test]
    fn restoring_brings_back_the_archived_copy() {
        let sandbox = Sandbox::new("restore");
        archive_at(&sandbox.0, "Pack", 10).unwrap();
        fs::write(sandbox.0.join("Pack/sounds/ouch.ogg"), "second").unwrap();

        restore(&sandbox.0, "Pack", 10).unwrap();

        assert_eq!(
            fs::read_to_string(sandbox.0.join("Pack/sounds/ouch.ogg")).unwrap(),
            "first"
        );
    }

    #[test]
    fn a_disabled_unit_can_be_archived_and_restored_enabled() {
        let sandbox = Sandbox::new("disabled");
        archive_at(&sandbox.0, "Pack", 10).unwrap();
        units::set_enabled(&sandbox.0, "Pack", false).unwrap();

        restore(&sandbox.0, "Pack", 10).unwrap();

        assert!(sandbox.0.join("Pack").is_dir());
        assert!(!sandbox.0.join("Pack.disabled").exists());
    }

    #[test]
    fn only_the_newest_versions_are_kept() {
        let sandbox = Sandbox::new("prune");
        for stamp in 0..KEPT_VERSIONS as u64 + 3 {
            fs::write(sandbox.0.join("Pack/sounds/ouch.ogg"), format!("v{stamp}")).unwrap();
            archive_at(&sandbox.0, "Pack", stamp + 1).unwrap();
        }

        assert_eq!(sandbox.versions("Pack").len(), KEPT_VERSIONS);
    }

    #[test]
    fn a_single_file_mod_is_archived_too() {
        let sandbox = Sandbox::new("file");
        fs::write(sandbox.0.join("ouch.ogg"), "sound").unwrap();

        let version = archive_at(&sandbox.0, "ouch.ogg", 10).unwrap().unwrap();
        fs::remove_file(sandbox.0.join("ouch.ogg")).unwrap();
        restore(&sandbox.0, "ouch.ogg", 10).unwrap();

        assert_eq!(version.files, 1);
        assert!(sandbox.0.join("ouch.ogg").is_file());
    }
}
