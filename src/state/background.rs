use super::{BackgroundAnimation, Choice};
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;
use std::time::{SystemTime, UNIX_EPOCH};

pub const BACKGROUND_SPEEDS: RangeInclusive<u32> = 25..=200;
pub const BACKGROUND_SPEED_STEP: u32 = 5;
pub const DEFAULT_BACKGROUND_SPEED: u32 = 100;
pub const BACKGROUND_INTENSITIES: RangeInclusive<u32> = 20..=150;
pub const BACKGROUND_INTENSITY_STEP: u32 = 5;
pub const DEFAULT_BACKGROUND_INTENSITY: u32 = 100;
pub const BACKGROUND_DENSITIES: RangeInclusive<u32> = 25..=150;
pub const BACKGROUND_DENSITY_STEP: u32 = 5;
pub const DEFAULT_BACKGROUND_DENSITY: u32 = 100;
pub const BACKGROUND_EFFECT_DIMMINGS: RangeInclusive<u32> = 30..=80;
pub const BACKGROUND_EFFECT_DIMMING_STEP: u32 = 5;
pub const DEFAULT_BACKGROUND_EFFECT_DIMMING: u32 = 30;

pub const MAX_BACKGROUND_PROFILES: usize = 24;
pub const MAX_BACKGROUND_PROFILE_NAME: usize = 60;
pub const MAX_BACKGROUND_PROFILE_COLORS: usize = 3;
const MAX_COLOR_TEXT: usize = 40;

pub fn normalized_colors(mut colors: Vec<String>) -> Vec<String> {
    colors.truncate(MAX_BACKGROUND_PROFILE_COLORS);
    for color in &mut colors {
        *color = color.chars().take(MAX_COLOR_TEXT).collect();
    }
    colors
}

pub fn normalized_palettes(
    mut palettes: std::collections::BTreeMap<String, Vec<String>>,
) -> std::collections::BTreeMap<String, Vec<String>> {
    for colors in palettes.values_mut() {
        *colors = normalized_colors(std::mem::take(colors));
    }
    palettes.retain(|_, colors| !colors.is_empty());
    palettes
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackgroundQuality {
    #[default]
    Automatic,
    Low,
    Balanced,
    High,
}

impl Choice for BackgroundQuality {
    const ALL: &'static [Self] = &[Self::Automatic, Self::Low, Self::Balanced, Self::High];

    fn label(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic",
            Self::Low => "Low",
            Self::Balanced => "Balanced",
            Self::High => "High",
        }
    }
}

impl BackgroundQuality {
    pub fn explanation(self) -> &'static str {
        match self {
            Self::Automatic => {
                "Balanced pacing, with lower detail when the GPU reports tight limits."
            }
            Self::Low => "Fewer frames and particles with a smaller glow texture.",
            Self::Balanced => "The default frame rate and particle density.",
            Self::High => "Smoother motion and more particles, using more GPU time.",
        }
    }

    pub fn pace_factor(self) -> f32 {
        match self {
            Self::Automatic | Self::Balanced => 1.0,
            Self::Low => 0.65,
            Self::High => 1.35,
        }
    }

    pub fn mote_factor(self) -> f32 {
        match self {
            Self::Automatic | Self::Balanced => 1.0,
            Self::Low => 0.5,
            Self::High => 1.25,
        }
    }

    pub fn glow_factor(self) -> f32 {
        match self {
            Self::Automatic | Self::Balanced => 1.0,
            Self::Low => 2.0,
            Self::High => 0.75,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BackgroundSettings {
    pub speed: u32,
    pub intensity: u32,
    pub density: u32,
    pub quality: BackgroundQuality,
    pub dimming: u32,
}

impl Default for BackgroundSettings {
    fn default() -> Self {
        Self {
            speed: DEFAULT_BACKGROUND_SPEED,
            intensity: DEFAULT_BACKGROUND_INTENSITY,
            density: DEFAULT_BACKGROUND_DENSITY,
            quality: BackgroundQuality::default(),
            dimming: DEFAULT_BACKGROUND_EFFECT_DIMMING,
        }
    }
}

impl BackgroundSettings {
    pub fn speed_factor(self) -> f32 {
        self.speed as f32 / 100.0
    }

    pub fn intensity_factor(self) -> f32 {
        self.intensity as f32 / 100.0
    }

    pub fn density_factor(self) -> f32 {
        self.density as f32 / 100.0
    }

    pub fn dimming_alpha(self) -> f32 {
        self.dimming as f32 / 100.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackgroundProfile {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub animation: BackgroundAnimation,
    #[serde(default)]
    pub colors: Vec<String>,
    #[serde(default = "default_speed")]
    pub speed: u32,
    #[serde(default = "default_intensity")]
    pub intensity: u32,
    #[serde(default = "default_density")]
    pub density: u32,
    #[serde(default)]
    pub quality: BackgroundQuality,
    #[serde(default = "default_dimming")]
    pub dimming: u32,
}

fn default_speed() -> u32 {
    DEFAULT_BACKGROUND_SPEED
}

fn default_intensity() -> u32 {
    DEFAULT_BACKGROUND_INTENSITY
}

fn default_density() -> u32 {
    DEFAULT_BACKGROUND_DENSITY
}

fn default_dimming() -> u32 {
    DEFAULT_BACKGROUND_EFFECT_DIMMING
}

impl BackgroundProfile {
    pub fn new(name: impl Into<String>, animation: BackgroundAnimation) -> Self {
        Self {
            id: fresh_id(&[]),
            name: cleaned_name(name.into(), animation),
            animation,
            colors: Vec::new(),
            speed: DEFAULT_BACKGROUND_SPEED,
            intensity: DEFAULT_BACKGROUND_INTENSITY,
            density: DEFAULT_BACKGROUND_DENSITY,
            quality: BackgroundQuality::default(),
            dimming: DEFAULT_BACKGROUND_EFFECT_DIMMING,
        }
    }

    pub fn clamped(mut self) -> Self {
        self.name = cleaned_name(self.name, self.animation);
        self.colors = normalized_colors(self.colors);
        self.speed = clamp(self.speed, &BACKGROUND_SPEEDS);
        self.intensity = clamp(self.intensity, &BACKGROUND_INTENSITIES);
        self.density = clamp(self.density, &BACKGROUND_DENSITIES);
        self.dimming = clamp(self.dimming, &BACKGROUND_EFFECT_DIMMINGS);
        self
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BackgroundProfiles(pub Vec<BackgroundProfile>);

impl BackgroundProfiles {
    pub fn profiles(&self) -> &[BackgroundProfile] {
        &self.0
    }

    pub fn find(&self, id: &str) -> Option<&BackgroundProfile> {
        self.0.iter().find(|profile| profile.id == id)
    }

    pub fn add(&mut self, mut profile: BackgroundProfile) -> Option<&BackgroundProfile> {
        if self.0.len() >= MAX_BACKGROUND_PROFILES {
            return None;
        }
        profile = profile.clamped();
        if profile.id.is_empty() || self.find(&profile.id).is_some() {
            profile.id = fresh_id(&self.0);
        }
        profile.name = unique_name(&self.0, &profile.name);
        self.0.push(profile);
        self.0.last()
    }

    pub fn rename(&mut self, id: &str, name: &str) {
        let Some(animation) = self.find(id).map(|profile| profile.animation) else {
            return;
        };
        let name = unique_name_except(&self.0, &cleaned_name(name.to_owned(), animation), Some(id));
        if let Some(profile) = self.0.iter_mut().find(|profile| profile.id == id) {
            profile.name = name;
        }
    }

    pub fn duplicate(&mut self, id: &str) -> Option<String> {
        if self.0.len() >= MAX_BACKGROUND_PROFILES {
            return None;
        }
        let original = self.find(id)?.clone();
        let name = format!("{} copy", original.name);
        let mut copy = original.clamped();
        copy.id = fresh_id(&self.0);
        copy.name = unique_name(&self.0, &name);
        self.0.push(copy);
        self.0.last().map(|profile| profile.id.clone())
    }

    pub fn remove(&mut self, id: &str) {
        self.0.retain(|profile| profile.id != id);
    }

    pub fn merge(&mut self, imported: BackgroundProfiles) {
        for profile in imported.0 {
            if self.0.len() >= MAX_BACKGROUND_PROFILES {
                break;
            }
            self.add(profile);
        }
    }

    pub fn clamped(self) -> Self {
        let mut cleaned: Vec<BackgroundProfile> = Vec::new();
        for profile in self.0.into_iter().take(MAX_BACKGROUND_PROFILES) {
            let mut profile = profile.clamped();
            profile.name = unique_name(&cleaned, &profile.name);
            if profile.id.is_empty() || cleaned.iter().any(|kept| kept.id == profile.id) {
                let ids: Vec<String> = cleaned.iter().map(|kept| kept.id.clone()).collect();
                profile.id = fresh_id_from_ids(&ids);
            }
            cleaned.push(profile);
        }
        Self(cleaned)
    }
}

fn cleaned_name(name: String, animation: BackgroundAnimation) -> String {
    let name = name.trim();
    let name = if name.is_empty() {
        animation.label()
    } else {
        name
    };
    name.chars().take(MAX_BACKGROUND_PROFILE_NAME).collect()
}

fn unique_name(profiles: &[BackgroundProfile], name: &str) -> String {
    unique_name_except(profiles, name, None)
}

fn unique_name_except(profiles: &[BackgroundProfile], name: &str, except: Option<&str>) -> String {
    let name: String = name.chars().take(MAX_BACKGROUND_PROFILE_NAME).collect();
    let is_free = |candidate: &str| {
        !profiles
            .iter()
            .any(|profile| profile.name == candidate && Some(profile.id.as_str()) != except)
    };
    if is_free(&name) {
        return name;
    }
    for number in 2.. {
        let suffix = format!(" {number}");
        let room = MAX_BACKGROUND_PROFILE_NAME.saturating_sub(suffix.chars().count());
        let stem: String = name.chars().take(room).collect();
        let candidate = format!("{stem}{suffix}");
        if is_free(&candidate) {
            return candidate;
        }
    }
    name
}

fn fresh_id(profiles: &[BackgroundProfile]) -> String {
    let ids: Vec<String> = profiles.iter().map(|profile| profile.id.clone()).collect();
    fresh_id_from_ids(&ids)
}

fn fresh_id_from_ids(taken: &[String]) -> String {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_nanos());
    for offset in 0.. {
        let id = format!("bg-{:x}", seed + offset);
        if !taken.contains(&id) {
            return id;
        }
    }
    "bg".to_owned()
}

fn clamp(value: u32, range: &RangeInclusive<u32>) -> u32 {
    value.clamp(*range.start(), *range.end())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(name: &str) -> BackgroundProfile {
        BackgroundProfile::new(name, BackgroundAnimation::Warp)
    }

    #[test]
    fn new_profiles_get_a_stable_id_and_defaults() {
        let profile = profile("Blue Warp");
        assert!(profile.id.starts_with("bg-"));
        assert_eq!(profile.name, "Blue Warp");
        assert_eq!(profile.speed, DEFAULT_BACKGROUND_SPEED);
        assert_eq!(profile.quality, BackgroundQuality::Automatic);
    }

    #[test]
    fn profiles_can_be_renamed_duplicated_and_removed() {
        let mut profiles = BackgroundProfiles::default();
        let id = profiles.add(profile("My Blue Warp")).unwrap().id.clone();
        profiles.rename(&id, "Deep Space");
        assert_eq!(profiles.find(&id).unwrap().name, "Deep Space");

        let copy = profiles.duplicate(&id).unwrap();
        assert_ne!(copy, id);
        assert_eq!(profiles.find(&copy).unwrap().name, "Deep Space copy");

        profiles.remove(&id);
        assert!(profiles.find(&id).is_none());
        assert_eq!(profiles.profiles().len(), 1);
    }

    #[test]
    fn names_are_unique_and_bounded() {
        let mut profiles = BackgroundProfiles::default();
        profiles.add(profile("Silk"));
        profiles.add(profile("Silk"));
        assert_eq!(profiles.profiles()[1].name, "Silk 2");

        let second = profiles.profiles()[1].id.clone();
        let long_name = "x".repeat(200);
        profiles.rename(&second, &long_name);
        assert_eq!(
            profiles.profiles()[1].name.chars().count(),
            MAX_BACKGROUND_PROFILE_NAME
        );
    }

    #[test]
    fn profiles_are_limited_and_clamped() {
        let mut profiles = BackgroundProfiles::default();
        for index in 0..MAX_BACKGROUND_PROFILES {
            assert!(profiles.add(profile(&format!("Preset {index}"))).is_some());
        }
        assert!(profiles.add(profile("Too many")).is_none());

        let clamped = BackgroundProfile {
            speed: 999,
            intensity: 1,
            density: 999,
            dimming: 999,
            colors: vec!["#fff".to_owned(); 8],
            ..profile("Clamped")
        }
        .clamped();
        assert_eq!(clamped.speed, *BACKGROUND_SPEEDS.end());
        assert_eq!(clamped.intensity, *BACKGROUND_INTENSITIES.start());
        assert_eq!(clamped.density, *BACKGROUND_DENSITIES.end());
        assert_eq!(clamped.dimming, *BACKGROUND_EFFECT_DIMMINGS.end());
        assert_eq!(clamped.colors.len(), MAX_BACKGROUND_PROFILE_COLORS);

        let transparent = BackgroundProfile {
            dimming: 0,
            ..profile("Readable floor")
        }
        .clamped();
        assert_eq!(transparent.dimming, *BACKGROUND_EFFECT_DIMMINGS.start());
    }

    #[test]
    fn loaded_palettes_drop_empty_effects_and_clamp_the_rest() {
        let mut palettes = std::collections::BTreeMap::new();
        palettes.insert("warp".to_owned(), vec!["#fff".to_owned(); 6]);
        palettes.insert("lava".to_owned(), Vec::new());
        let palettes = normalized_palettes(palettes);
        assert_eq!(palettes.len(), 1);
        assert_eq!(palettes["warp"].len(), MAX_BACKGROUND_PROFILE_COLORS);
    }

    #[test]
    fn palettes_keep_at_most_three_colors_and_forty_characters() {
        let colors = normalized_colors(vec![
            format!("{}é", "#".repeat(MAX_COLOR_TEXT - 1)),
            "#ffffff".to_owned(),
            "#000000".to_owned(),
            "#111111".to_owned(),
        ]);
        assert_eq!(colors.len(), MAX_BACKGROUND_PROFILE_COLORS);
        assert_eq!(colors[0].chars().count(), MAX_COLOR_TEXT);
    }

    #[test]
    fn profile_colors_truncate_on_character_boundaries() {
        let profile = BackgroundProfile {
            colors: vec![format!("{}é", "#".repeat(MAX_COLOR_TEXT - 1))],
            ..profile("Unicode")
        }
        .clamped();
        assert_eq!(profile.colors[0].chars().count(), MAX_COLOR_TEXT);
        assert!(profile.colors[0].ends_with('é'));
    }

    #[test]
    fn renamed_and_duplicated_names_stay_unique_and_bounded() {
        let mut profiles = BackgroundProfiles::default();
        let first = profiles.add(profile("Silk")).unwrap().id.clone();
        let second = profiles.add(profile("Warp")).unwrap().id.clone();
        profiles.rename(&second, "Silk");
        assert_eq!(profiles.find(&first).unwrap().name, "Silk");
        assert_eq!(profiles.find(&second).unwrap().name, "Silk 2");

        let long = "x".repeat(MAX_BACKGROUND_PROFILE_NAME);
        let third = profiles.add(profile(&long)).unwrap().id.clone();
        let fourth = profiles.add(profile(&long)).unwrap().id.clone();
        assert_ne!(
            profiles.find(&third).unwrap().name,
            profiles.find(&fourth).unwrap().name
        );
        assert!(
            profiles.find(&fourth).unwrap().name.chars().count() <= MAX_BACKGROUND_PROFILE_NAME
        );

        let copy = profiles.duplicate(&fourth).unwrap();
        assert!(profiles.find(&copy).unwrap().name.chars().count() <= MAX_BACKGROUND_PROFILE_NAME);
    }

    #[test]
    fn loaded_profiles_deduplicate_names() {
        let mut first = profile("Silk");
        first.id = "bg-1".to_owned();
        let mut second = profile("Silk");
        second.id = "bg-2".to_owned();
        let profiles = BackgroundProfiles(vec![first, second]).clamped();
        assert_ne!(profiles.profiles()[0].name, profiles.profiles()[1].name);
    }

    #[test]
    fn saved_profiles_round_trip_through_json() {
        let mut profiles = BackgroundProfiles::default();
        let mut profile = profile("Neon Horizon");
        profile.animation = BackgroundAnimation::Horizon;
        profile.colors = vec!["#ff3df2".to_owned(), "rgb(255, 176, 58)".to_owned()];
        profile.speed = 145;
        profile.quality = BackgroundQuality::High;
        profiles.add(profile);

        let json = serde_json::to_string(&profiles).unwrap();
        let parsed: BackgroundProfiles = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, profiles);
    }
}
