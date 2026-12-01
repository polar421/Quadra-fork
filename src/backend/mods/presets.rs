use super::conflicts::Area;
use super::settings::ModSettings;
use super::sound_presets;
use crate::state::{CursorStyle, DeathSound, FontStyle};

const CURSOR_PREFIX: &str = "textures/Cursors/";
const FONT_PREFIX: &str = "fonts/";
const DEATH_SOUND: &str = "sounds/ouch.ogg";

pub fn areas(settings: &ModSettings) -> Vec<Area> {
    let mut areas = Vec::new();

    if settings.death_sound != DeathSound::Stock {
        areas.push(Area {
            label: "the death sound setting",
            paths: vec![DEATH_SOUND.to_owned()],
            prefixes: Vec::new(),
        });
    }
    if settings.old_character_sounds {
        areas.push(Area {
            label: "classic movement sounds",
            paths: sound_presets::old_character_paths(),
            prefixes: Vec::new(),
        });
    }
    if settings.cursor_style != CursorStyle::Stock {
        areas.push(Area {
            label: "the cursor style setting",
            paths: Vec::new(),
            prefixes: vec![CURSOR_PREFIX],
        });
    }
    if settings.font_style != FontStyle::Stock {
        areas.push(Area {
            label: "the font setting",
            paths: Vec::new(),
            prefixes: vec![FONT_PREFIX],
        });
    }

    areas
}
