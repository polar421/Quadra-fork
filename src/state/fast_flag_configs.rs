use super::fast_flags::{FastFlagValue, FastFlags};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const HISTORY_LIMIT: usize = 40;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameFlags {
    pub place_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub game: String,
    #[serde(default)]
    pub flags: FastFlags,
}

impl GameFlags {
    pub fn title(&self) -> String {
        if self.game.is_empty() {
            format!("Place {}", self.place_id)
        } else {
            self.game.clone()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlagSnapshot {
    pub at: u64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub change: String,
    #[serde(default)]
    pub flags: FastFlags,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FastFlagConfigs {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub games: Vec<GameFlags>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub history: Vec<FlagSnapshot>,
}

impl FastFlagConfigs {
    pub fn game(&self, place_id: &str) -> Option<&GameFlags> {
        self.games
            .iter()
            .find(|game| game.place_id == place_id.trim())
    }

    pub fn remember_game(&mut self, game: GameFlags) {
        match self
            .games
            .iter_mut()
            .find(|kept| kept.place_id == game.place_id)
        {
            Some(kept) => *kept = game,
            None => self.games.push(game),
        }
    }

    pub fn forget_game(&mut self, place_id: &str) {
        self.games.retain(|game| game.place_id != place_id.trim());
    }

    pub fn latest(&self) -> Option<&FlagSnapshot> {
        self.history.last()
    }

    pub fn snapshot(&self, index: usize) -> Option<&FlagSnapshot> {
        self.history.get(index)
    }

    pub fn record(&mut self, at: u64, change: String, flags: &FastFlags) {
        if self.latest().is_some_and(|latest| latest.flags == *flags) {
            return;
        }
        self.history.push(FlagSnapshot {
            at,
            change,
            flags: flags.clone(),
        });
        if self.history.len() > HISTORY_LIMIT {
            self.history.remove(0);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    pub name: String,
    pub before: Option<FastFlagValue>,
    pub after: Option<FastFlagValue>,
}

impl Difference {
    pub fn is_added(&self) -> bool {
        self.before.is_none()
    }

    pub fn is_removed(&self) -> bool {
        self.after.is_none()
    }

    pub fn described(&self) -> String {
        match (&self.before, &self.after) {
            (None, Some(after)) => format!("set to {}", after.as_text()),
            (Some(before), None) => format!("was {}", before.as_text()),
            (Some(before), Some(after)) => {
                format!("{} → {}", before.as_text(), after.as_text())
            }
            (None, None) => String::new(),
        }
    }
}

pub fn differences(before: &FastFlags, after: &FastFlags) -> Vec<Difference> {
    let names: BTreeSet<&String> = before.0.keys().chain(after.0.keys()).collect();
    names
        .into_iter()
        .filter_map(|name| {
            let was = before.0.get(name).cloned();
            let is = after.0.get(name).cloned();
            (was != is).then(|| Difference {
                name: name.clone(),
                before: was,
                after: is,
            })
        })
        .collect()
}

pub fn change_summary(differences: &[Difference]) -> String {
    let added = differences
        .iter()
        .filter(|change| change.is_added())
        .count();
    let removed = differences
        .iter()
        .filter(|change| change.is_removed())
        .count();
    let changed = differences.len() - added - removed;
    if differences.is_empty() {
        return "No changes".to_owned();
    }
    let mut parts = Vec::new();
    if added > 0 {
        parts.push(format!("{added} added"));
    }
    if changed > 0 {
        parts.push(format!("{changed} changed"));
    }
    if removed > 0 {
        parts.push(format!("{removed} removed"));
    }
    parts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flags(pairs: &[(&str, i64)]) -> FastFlags {
        pairs
            .iter()
            .fold(FastFlags::default(), |flags, (name, value)| {
                flags.with(name, Some(FastFlagValue::Number(*value)))
            })
    }

    #[test]
    fn describes_what_changed_between_two_sets() {
        let before = flags(&[("Keep", 1), ("Change", 2), ("Remove", 3)]);
        let after = flags(&[("Keep", 1), ("Change", 9), ("Add", 4)]);

        let changes = differences(&before, &after);

        assert_eq!(changes.len(), 3);
        assert_eq!(change_summary(&changes), "1 added, 1 changed, 1 removed");
        assert_eq!(
            changes
                .iter()
                .find(|change| change.name == "Change")
                .map(Difference::described),
            Some("2 → 9".to_owned())
        );
        assert_eq!(
            changes
                .iter()
                .find(|change| change.name == "Add")
                .map(Difference::described),
            Some("set to 4".to_owned())
        );
    }

    #[test]
    fn identical_sets_have_no_changes() {
        let same = flags(&[("A", 1)]);

        assert!(differences(&same, &same).is_empty());
        assert_eq!(change_summary(&[]), "No changes");
    }

    #[test]
    fn history_skips_repeats_and_stays_short() {
        let mut configs = FastFlagConfigs::default();
        configs.record(1, "Starting point".to_owned(), &flags(&[("A", 1)]));
        configs.record(2, "No changes".to_owned(), &flags(&[("A", 1)]));
        for step in 0..HISTORY_LIMIT + 5 {
            configs.record(
                3 + step as u64,
                "Changed".to_owned(),
                &flags(&[("A", step as i64)]),
            );
        }

        assert_eq!(configs.history.len(), HISTORY_LIMIT);
        assert_eq!(
            configs.latest().map(|snapshot| snapshot.flags.clone()),
            Some(flags(&[("A", (HISTORY_LIMIT + 4) as i64)]))
        );
    }

    #[test]
    fn a_game_configuration_replaces_the_one_for_the_same_place() {
        let mut configs = FastFlagConfigs::default();
        configs.remember_game(GameFlags {
            place_id: "1".to_owned(),
            game: "First".to_owned(),
            flags: flags(&[("A", 1)]),
        });
        configs.remember_game(GameFlags {
            place_id: "1".to_owned(),
            game: "Better name".to_owned(),
            flags: flags(&[("A", 2)]),
        });

        assert_eq!(configs.games.len(), 1);
        assert_eq!(
            configs.game("1").map(GameFlags::title),
            Some("Better name".to_owned())
        );
        assert_eq!(
            configs.game("1").map(|game| game.flags.clone()),
            Some(flags(&[("A", 2)]))
        );

        configs.forget_game(" 1 ");
        assert!(configs.games.is_empty());
    }

    #[test]
    fn configurations_survive_a_trip_through_toml() {
        let mut configs = FastFlagConfigs::default();
        configs.remember_game(GameFlags {
            place_id: "920587237".to_owned(),
            game: "Adopt Me".to_owned(),
            flags: FastFlags::default()
                .with("FFlagDebugSkyGray", Some(FastFlagValue::Toggle(true)))
                .with(
                    "DFIntTextureQualityOverride",
                    Some(FastFlagValue::Number(4)),
                ),
        });
        configs.record(9, "Starting point".to_owned(), &flags(&[("A", 1)]));
        let saved = toml::to_string(&configs).unwrap();

        let loaded: FastFlagConfigs = toml::from_str(&saved).unwrap();

        assert_eq!(loaded, configs);
    }
}
