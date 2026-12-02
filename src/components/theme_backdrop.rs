use super::built_in_themes::built_in;
use super::gradient_backdrop::Glow;
use super::imported_theme::parse_color;
use super::imported_theme::{ImportedTheme, Pattern};
use super::scene_backdrop::{Palette, Scene};
use super::style::Look;
use crate::state::{Animations, AppState, BackgroundAnimation, BackgroundSettings, Theme};
use iced::Color;

#[derive(Debug, Clone, PartialEq)]
pub enum Still {
    Nothing,
    Gradient(Glow),
    Grid(PatternColors),
    LineField,
    Scanlines(PatternColors),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PatternColors {
    pub background: Color,
    pub line: Color,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Backdrop {
    pub still: Still,
    pub scene: Option<(Scene, Palette)>,
    pub motion: Animations,
    pub settings: BackgroundSettings,
}

struct ThemeOwn {
    still: Still,
    scene: Option<Scene>,
    colors: Vec<Color>,
}

fn theme_own(state: &AppState) -> ThemeOwn {
    let imported_name = state.imported_theme();
    let has_import = state.imported_themes().named(&imported_name).is_some();
    let choice = if has_import {
        ThemeChoice::Imported(&imported_name)
    } else {
        ThemeChoice::BuiltIn(state.theme())
    };
    theme_own_for(state, choice)
}

fn theme_own_for(state: &AppState, choice: ThemeChoice<'_>) -> ThemeOwn {
    let imported = state.imported_themes();
    let theme = match choice {
        ThemeChoice::Imported(name) => imported.named(name),
        ThemeChoice::BuiltIn(_) => None,
    };
    let theme = theme.unwrap_or_else(|| {
        built_in(match choice {
            ThemeChoice::BuiltIn(theme) => theme,
            ThemeChoice::Imported(_) => state.theme(),
        })
    });
    own_of(theme)
}

fn own_of(theme: &ImportedTheme) -> ThemeOwn {
    let pattern = PatternColors {
        background: theme.look.window,
        line: theme.pattern_color,
    };
    let still = match (theme.pattern, &theme.background) {
        (Some(Pattern::Grid), _) => Still::Grid(pattern),
        (Some(Pattern::Lines), _) => Still::LineField,
        (Some(Pattern::Scanlines), _) => Still::Scanlines(pattern),
        (None, Some(glow)) => Still::Gradient(glow.clone()),
        (None, None) => Still::Nothing,
    };
    ThemeOwn {
        still,
        scene: Scene::chosen(theme.animation),
        colors: theme.animation_colors.clone(),
    }
}

pub fn theme_has_grid(state: &AppState) -> bool {
    matches!(theme_own(state).still, Still::Grid(_))
}

pub fn chosen_scene(state: &AppState) -> Option<Scene> {
    match state.background_animation() {
        BackgroundAnimation::ThemeDefault => theme_own(state).scene,
        animation => Scene::chosen(animation),
    }
}

pub fn chosen_backdrop(state: &AppState, look: &Look) -> Backdrop {
    backdrop_of(state, theme_own(state), look)
}

pub fn backdrop_for_theme(state: &AppState, theme: ThemeChoice<'_>, look: &Look) -> Backdrop {
    let own = theme_own_for(state, theme);
    let motion = state.motion();
    let settings = state.background_settings();
    let Some(scene) = own.scene.filter(|_| motion != Animations::Off) else {
        return Backdrop {
            still: own.still,
            scene: None,
            motion,
            settings,
        };
    };
    let colors: Vec<Option<Color>> = theme_lights(&own, scene).into_iter().map(Some).collect();
    Backdrop {
        still: behind_scene(own.still),
        scene: Some((scene, scene.palette(look.window, &colors))),
        motion,
        settings,
    }
}

fn behind_scene(still: Still) -> Still {
    match still {
        Still::LineField => Still::Nothing,
        still => still,
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ThemeChoice<'a> {
    BuiltIn(Theme),
    Imported(&'a str),
}

fn backdrop_of(state: &AppState, own: ThemeOwn, look: &Look) -> Backdrop {
    let motion = state.motion();
    let settings = state.background_settings();
    let scene = match state.background_animation() {
        _ if motion == Animations::Off => None,
        BackgroundAnimation::ThemeDefault => own.scene,
        animation => Scene::chosen(animation),
    };
    let Some(scene) = scene else {
        let still = match (state.background_animation(), own.still) {
            (BackgroundAnimation::None, Still::LineField) => Still::Nothing,
            (_, still) => still,
        };
        return Backdrop {
            still,
            scene: None,
            motion,
            settings,
        };
    };

    let palette = palette_for_animation(state, look, state.background_animation(), scene);
    Backdrop {
        still: behind_scene(own.still),
        scene: Some((scene, palette)),
        motion,
        settings,
    }
}

fn theme_lights(own: &ThemeOwn, scene: Scene) -> Vec<Color> {
    let defaults = scene.default_lights();
    (0..defaults.len())
        .map(|index| {
            own.colors
                .get(index)
                .filter(|_| own.scene == Some(scene))
                .copied()
                .unwrap_or(defaults[index])
        })
        .collect()
}

pub fn theme_colors_for(state: &AppState, scene: Scene) -> Vec<Color> {
    theme_lights(&theme_own(state), scene)
}

pub fn stored_colors_for(state: &AppState, animation: BackgroundAnimation) -> Vec<Option<Color>> {
    state
        .animation_colors_for(animation)
        .iter()
        .map(|text| parse_color(text))
        .collect()
}

pub fn palette_for_animation(
    state: &AppState,
    look: &Look,
    animation: BackgroundAnimation,
    scene: Scene,
) -> Palette {
    let theme_colors = theme_colors_for(state, scene);
    let picked = stored_colors_for(state, animation);
    let colors: Vec<Option<Color>> = theme_colors
        .iter()
        .enumerate()
        .map(|(index, &theme_color)| {
            Some(picked.get(index).copied().flatten().unwrap_or(theme_color))
        })
        .collect();
    scene.palette(look.window, &colors)
}
