use super::paths;
use super::req_agent::api_agent;
use crate::utils::{create_parent_directory, decode_base64};
use anyhow::{Context, anyhow};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::fs;
use std::sync::RwLock;
use std::time::{SystemTime, UNIX_EPOCH};

const SETTINGS_URL: &str =
    "https://clientsettingscdn.roblox.com/v2/settings/application/PCDesktopClient";
const ALLOWLIST_SETTING: &str = "DFStringAllowedPublicFlags";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allowlist {
    pub allowed: HashSet<String>,
    pub dropped: HashSet<String>,
    pub checked_at: u64,
}

static CURRENT: RwLock<Option<Allowlist>> = RwLock::new(None);

pub fn initialize() {
    if let Some(cached) = read_cache() {
        remember(cached);
    }
    std::thread::spawn(|| match fetch() {
        Ok(allowed) => {
            let refreshed = Allowlist::refreshed(snapshot().as_ref(), allowed);
            write_cache(&refreshed);
            remember(refreshed);
        }
        Err(error) => eprintln!("Using the last known FastFlag allowlist: {error:#}"),
    });
}

pub fn snapshot() -> Option<Allowlist> {
    CURRENT
        .read()
        .ok()
        .and_then(|current| current.as_ref().cloned())
}

impl Allowlist {
    pub fn refreshed(previous: Option<&Self>, allowed: HashSet<String>) -> Self {
        let mut dropped = previous
            .map(|previous| previous.dropped.clone())
            .unwrap_or_default();
        if let Some(previous) = previous {
            dropped.extend(
                previous
                    .allowed
                    .iter()
                    .filter(|name| !allowed.contains(*name))
                    .cloned(),
            );
        }
        dropped.retain(|name| !allowed.contains(name));
        Self {
            allowed,
            dropped,
            checked_at: now(),
        }
    }
}

fn remember(allowlist: Allowlist) {
    if let Ok(mut current) = CURRENT.write() {
        *current = Some(allowlist);
    }
}

fn fetch() -> anyhow::Result<HashSet<String>> {
    let settings: Value = api_agent()
        .get(SETTINGS_URL)
        .call()
        .and_then(|mut response| response.body_mut().read_json())
        .context("Couldn't download Roblox's FastFlag allowlist")?;

    let encoded = settings["applicationSettings"][ALLOWLIST_SETTING]
        .as_str()
        .ok_or_else(|| anyhow!("Roblox's settings have no FastFlag allowlist"))?;
    let decoded =
        decode_base64(encoded).ok_or_else(|| anyhow!("The FastFlag allowlist isn't base64"))?;
    let allowlist: Value = serde_json::from_slice(&decoded)?;

    let allowed: HashSet<String> = allowlist["Allowed"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|name| name.as_str().map(str::to_owned))
        .collect();
    if allowed.is_empty() {
        return Err(anyhow!("Roblox's FastFlag allowlist is empty"));
    }
    Ok(allowed)
}

fn read_cache() -> Option<Allowlist> {
    let contents = fs::read(paths::fast_flag_allowlist_file()).ok()?;
    let cached: Value = serde_json::from_slice(&contents).ok()?;
    let allowed: HashSet<String> = cached["allowed"]
        .as_array()?
        .iter()
        .filter_map(|name| name.as_str().map(str::to_owned))
        .collect();
    if allowed.is_empty() {
        return None;
    }
    let dropped: HashSet<String> = cached["dropped"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|name| name.as_str().map(str::to_owned))
        .collect();
    Some(Allowlist {
        allowed,
        dropped,
        checked_at: cached["checked_at"].as_u64().unwrap_or_default(),
    })
}

fn write_cache(allowlist: &Allowlist) {
    let path = paths::fast_flag_allowlist_file();
    let mut allowed: Vec<&String> = allowlist.allowed.iter().collect();
    allowed.sort();
    let mut dropped: Vec<&String> = allowlist.dropped.iter().collect();
    dropped.sort();
    let contents = json!({
        "allowed": allowed,
        "dropped": dropped,
        "checked_at": allowlist.checked_at,
    })
    .to_string();
    let written = create_parent_directory(&path).and_then(|()| fs::write(&path, contents));
    if let Err(error) = written {
        eprintln!("Couldn't cache the FastFlag allowlist: {error}");
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(names: &[&str]) -> HashSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn remembers_flags_the_new_allowlist_dropped() {
        let previous = Allowlist {
            allowed: set(&["A", "B", "C"]),
            dropped: set(&["Gone"]),
            checked_at: 1,
        };

        let refreshed = Allowlist::refreshed(Some(&previous), set(&["A", "C", "Gone"]));

        assert_eq!(refreshed.dropped, set(&["B"]));
        assert_eq!(refreshed.allowed, set(&["A", "C", "Gone"]));
    }

    #[test]
    fn forgets_a_flag_once_the_allowlist_takes_it_back() {
        let previous = Allowlist {
            allowed: set(&["A"]),
            dropped: set(&["B"]),
            checked_at: 1,
        };

        let refreshed = Allowlist::refreshed(Some(&previous), set(&["A", "B"]));

        assert!(refreshed.dropped.is_empty());
    }
}
