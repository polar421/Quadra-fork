use super::units;
use crate::backend::paths;
use crate::utils::create_parent_directory;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const SETTLE_AFTER: Duration = Duration::from_secs(300);
const DISABLED_SUFFIX: &str = units::DISABLED_SUFFIX;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Guard {
    session: Option<Session>,
    last_good: Option<Vec<String>>,
    set_aside: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct Session {
    units: Vec<String>,
    started: u64,
}

pub fn disabled_units(mods_directory: &Path) -> Vec<String> {
    load()
        .set_aside
        .into_iter()
        .filter(|unit| {
            mods_directory
                .join(format!("{unit}{DISABLED_SUFFIX}"))
                .exists()
        })
        .collect()
}

pub fn begin_session(units: &[String]) {
    let mut guard = load();
    guard.session = Some(Session {
        units: units.to_vec(),
        started: now(),
    });
    save(&guard);
}

pub fn end_session(mods_directory: &Path, crashed: bool) -> Vec<String> {
    let mut guard = load();
    let Some(session) = guard.session.take() else {
        return Vec::new();
    };

    let ran_for = Duration::from_secs(now().saturating_sub(session.started));
    let crashed_early = crashed && ran_for < SETTLE_AFTER;
    let mut set_aside = Vec::new();
    match (&guard.last_good, crashed_early) {
        (Some(last_good), true) => {
            for unit in session
                .units
                .iter()
                .filter(|unit| !last_good.contains(unit))
            {
                if disable(mods_directory, unit).is_ok() {
                    set_aside.push(unit.clone());
                }
            }
        }
        (None, true) => {}
        (_, false) => guard.last_good = Some(session.units),
    }
    let mut kept: Vec<String> = guard
        .set_aside
        .drain(..)
        .filter(|unit| {
            mods_directory
                .join(format!("{unit}{DISABLED_SUFFIX}"))
                .exists()
        })
        .collect();
    for unit in set_aside {
        if !kept.contains(&unit) {
            kept.push(unit);
        }
    }
    guard.set_aside = kept.clone();
    save(&guard);
    kept
}

pub fn enable(mods_directory: &Path, unit: &str) -> io::Result<()> {
    units::set_enabled(mods_directory, unit, true)?;
    let mut guard = load();
    guard.set_aside.retain(|kept| kept != unit);
    save(&guard);
    Ok(())
}

fn disable(mods_directory: &Path, unit: &str) -> io::Result<()> {
    units::set_enabled(mods_directory, unit, false)
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

fn load() -> Guard {
    fs::read(paths::mod_guard_file())
        .ok()
        .and_then(|contents| serde_json::from_slice(&contents).ok())
        .unwrap_or_default()
}

fn save(guard: &Guard) {
    let path = paths::mod_guard_file();
    let unfinished = path.with_extension("json.partial");
    let written = create_parent_directory(&path)
        .and_then(|()| fs::write(&unfinished, serde_json::to_vec(guard)?))
        .and_then(|()| fs::rename(&unfinished, &path));
    if let Err(error) = written {
        eprintln!("Couldn't save the mod crash guard state: {error}");
    }
}
