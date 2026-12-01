use super::Choice;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeathSound {
    #[default]
    Stock,
    ClassicOof,
    Custom,
}

impl Choice for DeathSound {
    const ALL: &'static [Self] = &[Self::Stock, Self::ClassicOof, Self::Custom];

    fn label(self) -> &'static str {
        match self {
            Self::Stock => "Default",
            Self::ClassicOof => "Classic OOF",
            Self::Custom => "Custom file",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CursorStyle {
    #[default]
    Stock,
    Classic2006,
    Classic2013,
    PurpleCross,
    Dot,
    Modern,
    Dark,
    Neon,
    Crosshair,
    Ring,
    Custom,
}

impl Choice for CursorStyle {
    const ALL: &'static [Self] = &[
        Self::Stock,
        Self::Classic2006,
        Self::Classic2013,
        Self::Modern,
        Self::Dark,
        Self::Neon,
        Self::Crosshair,
        Self::Ring,
        Self::PurpleCross,
        Self::Dot,
        Self::Custom,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Stock => "Default",
            Self::Classic2006 => "2006",
            Self::Classic2013 => "2013",
            Self::PurpleCross => "Purple cross",
            Self::Dot => "Dot",
            Self::Modern => "Modern arrow",
            Self::Dark => "Dark arrow",
            Self::Neon => "Neon arrow",
            Self::Crosshair => "Crosshair",
            Self::Ring => "Ring",
            Self::Custom => "Custom file or folder",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FontStyle {
    #[default]
    Stock,
    ComicNeue,
    PressStart,
    Bangers,
    Vt323,
    PatrickHand,
    AtkinsonHyperlegible,
    Custom,
}

impl FontStyle {
    pub fn preset(self) -> Option<&'static crate::utils::PresetFont> {
        let index = match self {
            Self::Stock | Self::Custom => return None,
            Self::ComicNeue => 0,
            Self::PressStart => 1,
            Self::Bangers => 2,
            Self::Vt323 => 3,
            Self::PatrickHand => 4,
            Self::AtkinsonHyperlegible => 5,
        };
        crate::utils::PRESET_FONTS.get(index)
    }
}

impl Choice for FontStyle {
    const ALL: &'static [Self] = &[
        Self::Stock,
        Self::ComicNeue,
        Self::PressStart,
        Self::Bangers,
        Self::Vt323,
        Self::PatrickHand,
        Self::AtkinsonHyperlegible,
        Self::Custom,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Stock => "Default",
            Self::ComicNeue => "Comic Neue",
            Self::PressStart => "Press Start 2P",
            Self::Bangers => "Bangers",
            Self::Vt323 => "VT323",
            Self::PatrickHand => "Patrick Hand",
            Self::AtkinsonHyperlegible => "Atkinson Hyperlegible",
            Self::Custom => "Custom file",
        }
    }
}

const PROFILE_LIMIT: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModProfile {
    pub name: String,
    #[serde(default)]
    pub units: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModGame {
    pub place_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub game: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub units: Vec<String>,
}

impl ModGame {
    pub fn title(&self) -> String {
        if self.game.is_empty() {
            format!("Place {}", self.place_id)
        } else {
            self.game.clone()
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModLibrary {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub profiles: Vec<ModProfile>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub games: Vec<ModGame>,
}

impl ModLibrary {
    pub fn profile(&self, name: &str) -> Option<&ModProfile> {
        self.profiles
            .iter()
            .find(|profile| profile.name.eq_ignore_ascii_case(name.trim()))
    }

    pub fn remember_profile(&mut self, profile: ModProfile) {
        match self
            .profiles
            .iter_mut()
            .find(|kept| kept.name.eq_ignore_ascii_case(&profile.name))
        {
            Some(kept) => *kept = profile,
            None => self.profiles.push(profile),
        }
        if self.profiles.len() > PROFILE_LIMIT {
            self.profiles.remove(0);
        }
    }

    pub fn forget_profile(&mut self, name: &str) {
        self.profiles
            .retain(|profile| !profile.name.eq_ignore_ascii_case(name.trim()));
    }

    pub fn game(&self, place_id: &str) -> Option<&ModGame> {
        self.games
            .iter()
            .find(|game| game.place_id == place_id.trim())
    }

    pub fn remember_game(&mut self, game: ModGame) {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(name: &str, units: &[&str]) -> ModProfile {
        ModProfile {
            name: name.to_owned(),
            units: units.iter().map(|unit| (*unit).to_owned()).collect(),
        }
    }

    #[test]
    fn a_profile_with_the_same_name_replaces_the_old_one() {
        let mut library = ModLibrary::default();
        library.remember_profile(profile("Competitive", &["Fps"]));
        library.remember_profile(profile("competitive", &["Fps", "Textures"]));

        assert_eq!(library.profiles.len(), 1);
        assert_eq!(library.profile("COMPETITIVE").unwrap().units.len(), 2);
    }

    #[test]
    fn profiles_can_be_forgotten() {
        let mut library = ModLibrary::default();
        library.remember_profile(profile("A", &[]));
        library.forget_profile(" a ");

        assert!(library.profiles.is_empty());
    }

    #[test]
    fn a_game_replaces_the_configuration_for_the_same_place() {
        let mut library = ModLibrary::default();
        library.remember_game(ModGame {
            place_id: "1".to_owned(),
            game: "First".to_owned(),
            units: vec!["A".to_owned()],
        });
        library.remember_game(ModGame {
            place_id: "1".to_owned(),
            game: "Better".to_owned(),
            units: Vec::new(),
        });

        assert_eq!(library.games.len(), 1);
        assert_eq!(
            library.game("1").map(ModGame::title),
            Some("Better".to_owned())
        );
    }

    #[test]
    fn a_game_without_a_name_is_named_after_its_place() {
        let game = ModGame {
            place_id: "920587237".to_owned(),
            game: String::new(),
            units: Vec::new(),
        };

        assert_eq!(game.title(), "Place 920587237");
    }

    #[test]
    fn the_library_survives_a_trip_through_toml() {
        let mut library = ModLibrary::default();
        library.remember_profile(profile("Vanilla-ish", &["Fonts", "Cursor"]));
        library.remember_game(ModGame {
            place_id: "920587237".to_owned(),
            game: "Adopt Me".to_owned(),
            units: vec!["Fonts".to_owned()],
        });
        let saved = toml::to_string(&library).unwrap();

        let loaded: ModLibrary = toml::from_str(&saved).unwrap();

        assert_eq!(loaded, library);
    }
}
