use crate::backend::paths;
use crate::state::{CompatibilityEntry, CompatibilityReports};
use anyhow::Context;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const DATABASE_VERSION: u8 = 1;

#[derive(Debug, Serialize, Deserialize)]
struct Database {
    #[serde(default = "database_version")]
    version: u8,
    #[serde(default)]
    entries: Vec<CompatibilityEntry>,
}

fn database_version() -> u8 {
    DATABASE_VERSION
}

impl Default for Database {
    fn default() -> Self {
        Self {
            version: DATABASE_VERSION,
            entries: Vec::new(),
        }
    }
}

pub fn path() -> PathBuf {
    paths::quadra_data_directory()
        .join("compatibility")
        .join("reports.json")
}

pub fn load() -> CompatibilityReports {
    load_from(&path())
}

fn load_from(path: &Path) -> CompatibilityReports {
    let contents = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return CompatibilityReports::default();
        }
        Err(error) => {
            eprintln!(
                "Couldn't read compatibility reports from {}: {error}",
                path.display()
            );
            return CompatibilityReports::default();
        }
    };
    match serde_json::from_str::<Database>(&contents) {
        Ok(database) if database.version <= DATABASE_VERSION => {
            CompatibilityReports::from_entries(database.entries)
        }
        Ok(database) => {
            eprintln!(
                "Compatibility reports in {} use a newer schema ({})",
                path.display(),
                database.version
            );
            CompatibilityReports::default()
        }
        Err(error) => {
            eprintln!(
                "Couldn't use compatibility reports in {}: {error}",
                path.display()
            );
            CompatibilityReports::default()
        }
    }
}

pub fn save(reports: &CompatibilityReports) -> anyhow::Result<()> {
    save_to(&path(), reports)
}

fn save_to(path: &Path, reports: &CompatibilityReports) -> anyhow::Result<()> {
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory).context("Couldn't make the compatibility folder")?;
    }
    let database = Database {
        version: DATABASE_VERSION,
        entries: reports.entries().to_vec(),
    };
    let unfinished = path.with_extension("json.partial");
    fs::write(&unfinished, serde_json::to_string_pretty(&database)?)
        .with_context(|| format!("Couldn't write {}", unfinished.display()))?;
    fs::rename(&unfinished, path)
        .with_context(|| format!("Couldn't replace {}", path.display()))?;
    Ok(())
}

pub fn clear() -> anyhow::Result<()> {
    clear_from(&path())
}

fn clear_from(path: &Path) -> anyhow::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error).with_context(|| format!("Couldn't remove {}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{CompatibilityReport, ErrorCategory, LaunchOutcome, SessionLength};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_path() -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir()
            .join(format!("quadra-compatibility-{stamp}"))
            .join("reports.json")
    }

    fn report(outcome: LaunchOutcome) -> CompatibilityReport {
        CompatibilityReport {
            schema: 1,
            collected_on: "2026-12-01".to_owned(),
            quadra_version: "0.52.0".to_owned(),
            rosemary_version: "0.5.0".to_owned(),
            client: "player".to_owned(),
            distro: "Fedora Linux 42".to_owned(),
            kernel: "6.15.4".to_owned(),
            desktop: "KDE".to_owned(),
            session: "wayland".to_owned(),
            gpu_vendor: "AMD".to_owned(),
            gpu_model: "Radeon RX 6800 XT".to_owned(),
            gpu_driver: "amdgpu".to_owned(),
            gpu_driver_version: "6.15.4".to_owned(),
            vulkan_version: "1.4.0".to_owned(),
            graphics_api: "Vulkan".to_owned(),
            requested_graphics_api: "Automatic".to_owned(),
            vulkan: true,
            zink: false,
            vr: false,
            roblox_version: "0.700".to_owned(),
            runner: "quadra".to_owned(),
            flatpak: false,
            launched: true,
            outcome,
            error_category: ErrorCategory::None,
            session_length: SessionLength::Medium,
        }
    }

    #[test]
    fn reports_round_trip_through_the_store() {
        let path = temporary_path();
        let reports = CompatibilityReports::default()
            .push(report(LaunchOutcome::Clean))
            .mark_uploaded(&[report(LaunchOutcome::Clean)]);
        save_to(&path, &reports).unwrap();
        let loaded = load_from(&path);
        assert_eq!(loaded.len(), 1);
        assert!(loaded.entries()[0].uploaded);
        assert_eq!(loaded.entries()[0].report.gpu_model, "Radeon RX 6800 XT");
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_missing_or_damaged_database_reads_as_empty() {
        let path = temporary_path();
        assert!(load_from(&path).is_empty());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "not json").unwrap();
        assert!(load_from(&path).is_empty());
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn clearing_a_missing_database_is_fine() {
        let path = temporary_path();
        clear_from(&path).unwrap();
    }
}
