use super::Choice;
use gtk::glib;
use serde::{Deserialize, Serialize};

pub const BACKGROUND_INTENSITY_RANGE: std::ops::RangeInclusive<u32> = 0..=100;
pub const BACKGROUND_SPEED_RANGE: std::ops::RangeInclusive<u32> = 25..=200;
pub const DEFAULT_BACKGROUND_PRIMARY: &str = "#6c8cff";
pub const DEFAULT_BACKGROUND_SECONDARY: &str = "#22d3ee";

/// The animated backdrop drawn behind the shell. `None` keeps the theme backdrop.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraBackgroundEffect")]
#[serde(rename_all = "lowercase")]
pub enum BackgroundEffect {
    #[default]
    None,
    Warp,
    Rain,
    Lava,
    Silk,
    Snow,
    Petals,
    Horizon,
}

impl BackgroundEffect {
    pub const ANIMATED: &'static [Self] = &[
        Self::Warp,
        Self::Rain,
        Self::Lava,
        Self::Silk,
        Self::Snow,
        Self::Petals,
        Self::Horizon,
    ];

    pub fn is_animated(self) -> bool {
        self != Self::None
    }
}

impl Choice for BackgroundEffect {
    const ALL: &'static [Self] = &[
        Self::None,
        Self::Warp,
        Self::Rain,
        Self::Lava,
        Self::Silk,
        Self::Snow,
        Self::Petals,
        Self::Horizon,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Warp => "Warp",
            Self::Rain => "Rain",
            Self::Lava => "Lava",
            Self::Silk => "Silk",
            Self::Snow => "Snow",
            Self::Petals => "Petals",
            Self::Horizon => "Horizon",
        }
    }
}

/// Curated starting points for the animated background controls.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum BackgroundPreset {
    #[default]
    Aurora,
    Ember,
    Ice,
    Neon,
    Monochrome,
}

impl BackgroundPreset {
    pub const ALL: &'static [Self] = &[
        Self::Aurora,
        Self::Ember,
        Self::Ice,
        Self::Neon,
        Self::Monochrome,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Aurora => "Aurora",
            Self::Ember => "Ember",
            Self::Ice => "Ice",
            Self::Neon => "Neon",
            Self::Monochrome => "Monochrome",
        }
    }

    pub fn settings(self) -> (BackgroundEffect, &'static str, &'static str, u32, u32) {
        match self {
            Self::Aurora => (BackgroundEffect::Silk, "#63e6be", "#8b5cf6", 58, 75),
            Self::Ember => (BackgroundEffect::Lava, "#ff7a18", "#ff2e63", 72, 80),
            Self::Ice => (BackgroundEffect::Snow, "#dbeafe", "#60a5fa", 52, 70),
            Self::Neon => (BackgroundEffect::Horizon, "#ff2bd6", "#22d3ee", 68, 120),
            Self::Monochrome => (BackgroundEffect::Rain, "#e5e7eb", "#6b7280", 45, 95),
        }
    }
}
