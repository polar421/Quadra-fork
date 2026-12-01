use super::units::Unit;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    pub target: String,
    pub units: Vec<String>,
    pub setting: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Area {
    pub label: &'static str,
    pub paths: Vec<String>,
    pub prefixes: Vec<&'static str>,
}

impl Area {
    pub fn covers(&self, target: &str) -> bool {
        self.paths.iter().any(|path| path == target)
            || self
                .prefixes
                .iter()
                .any(|prefix| target.starts_with(prefix))
    }
}

pub fn find(units: &[Unit], areas: &[Area]) -> Vec<Conflict> {
    let mut claims: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for unit in units.iter().filter(|unit| unit.enabled) {
        for target in &unit.targets {
            claims
                .entry(target.as_str())
                .or_default()
                .push(unit.name.as_str());
        }
    }

    claims
        .into_iter()
        .filter_map(|(target, units)| {
            let setting = areas
                .iter()
                .find(|area| area.covers(target))
                .map(|area| area.label.to_owned());
            (units.len() > 1 || setting.is_some()).then(|| Conflict {
                target: target.to_owned(),
                units: units.into_iter().map(str::to_owned).collect(),
                setting,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::mods::units::{Kind, Mapping};
    use std::path::PathBuf;

    fn unit(name: &str, targets: &[&str], enabled: bool) -> Unit {
        Unit {
            name: name.to_owned(),
            enabled,
            kind: Kind::Folder,
            mapping: Mapping::Mod,
            bytes: 0,
            added_at: 0,
            targets: targets.iter().map(|target| (*target).to_owned()).collect(),
            files: Vec::<PathBuf>::new(),
        }
    }

    #[test]
    fn two_mods_that_write_the_same_file_conflict() {
        let units = [
            unit("Pack A", &["sounds/ouch.ogg"], true),
            unit("Pack B", &["sounds/ouch.ogg"], true),
        ];

        let conflicts = find(&units, &[]);

        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].target, "sounds/ouch.ogg");
        assert_eq!(conflicts[0].units, ["Pack A", "Pack B"]);
        assert_eq!(conflicts[0].setting, None);
    }

    #[test]
    fn a_disabled_mod_takes_no_part_in_conflicts() {
        let units = [
            unit("Pack A", &["sounds/ouch.ogg"], true),
            unit("Pack B", &["sounds/ouch.ogg"], false),
        ];

        assert!(find(&units, &[]).is_empty());
    }

    #[test]
    fn a_mod_that_overrides_a_setting_is_reported() {
        let units = [unit("Pack", &["sounds/ouch.ogg"], true)];
        let areas = [Area {
            label: "the death sound setting",
            paths: vec!["sounds/ouch.ogg".to_owned()],
            prefixes: Vec::new(),
        }];

        let conflicts = find(&units, &areas);

        assert_eq!(conflicts.len(), 1);
        assert_eq!(
            conflicts[0].setting.as_deref(),
            Some("the death sound setting")
        );
    }

    #[test]
    fn prefixes_cover_whole_folders() {
        let units = [unit("Pack", &["fonts/Comic/face.json"], true)];
        let areas = [Area {
            label: "the font setting",
            paths: Vec::new(),
            prefixes: vec!["fonts/"],
        }];

        assert_eq!(find(&units, &areas).len(), 1);
    }
}
