use super::SettingsMessage;
use crate::backend;
use crate::components::built_in_themes::built_in;
use crate::components::file_dialog;
use crate::components::gpu_or::gpu_or;
use crate::components::gradient_backdrop::{Glow, gradient_backdrop};
use crate::components::grid_bulge::grid_bulge;
use crate::components::icon::{self, Symbol};
use crate::components::imported_theme::{Pattern, brightness, hex, parse_color};
use crate::components::line_field_backdrop::line_field_backdrop;
use crate::components::preferences::{
    icon_button, preference_group, preference_row, push_button, searchable,
};
use crate::components::scene_backdrop::Scene;
use crate::components::style::{self, Look};
use crate::quadra::Message;
use crate::state::{AppState, BackgroundAnimation, Choice};
use iced::widget::{
    button, column, container, pick_list, row, space, stack, text, text_input, tooltip,
};
use iced::{Alignment, Background, Border, Color, Degrees, Element, Font, Length, Padding};
use std::fmt;
use std::path::PathBuf;

const COLOR_INPUT_WIDTH: f32 = 104.0;
const SWATCH_SIZE: f32 = 18.0;
const PREVIEW_HEIGHT: f32 = 230.0;
const QUICK_COLORS: [u32; 10] = [
    0xff5f6d, 0xff9f43, 0xffd93d, 0x6bff95, 0x35d0ba, 0x4c6fff, 0x8f7dff, 0xff6fd8, 0xffffff,
    0x9aa6c2,
];
const MOST_ANIMATION_COLORS: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSlot {
    Window,
    Card,
    Border,
    StrongBorder,
    Text,
    Dimmed,
    Accent,
    OnAccent,
    AccentText,
    Raised,
    Hovered,
    Pressed,
    Field,
    Dialog,
    Shade,
    TitleBar,
    Destructive,
    Success,
    Warning,
}

impl ColorSlot {
    const COUNT: usize = 19;

    const ALL: [ColorSlot; Self::COUNT] = [
        Self::Window,
        Self::Card,
        Self::Border,
        Self::StrongBorder,
        Self::Text,
        Self::Dimmed,
        Self::Accent,
        Self::OnAccent,
        Self::AccentText,
        Self::Raised,
        Self::Hovered,
        Self::Pressed,
        Self::Field,
        Self::Dialog,
        Self::Shade,
        Self::TitleBar,
        Self::Destructive,
        Self::Success,
        Self::Warning,
    ];

    fn property(self) -> &'static str {
        match self {
            Self::Window => "window",
            Self::Card => "card",
            Self::Border => "border",
            Self::StrongBorder => "strong-border",
            Self::Text => "text",
            Self::Dimmed => "dimmed",
            Self::Accent => "accent",
            Self::OnAccent => "on-accent",
            Self::AccentText => "accent-text",
            Self::Raised => "raised",
            Self::Hovered => "hovered",
            Self::Pressed => "pressed",
            Self::Field => "field",
            Self::Dialog => "dialog",
            Self::Shade => "shade",
            Self::TitleBar => "title-bar",
            Self::Destructive => "destructive",
            Self::Success => "success",
            Self::Warning => "warning",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Window => "Window",
            Self::Card => "Cards",
            Self::Border => "Borders",
            Self::StrongBorder => "Strong borders",
            Self::Text => "Text",
            Self::Dimmed => "Dimmed text",
            Self::Accent => "Accent",
            Self::OnAccent => "Text on accent",
            Self::AccentText => "Accent text",
            Self::Raised => "Buttons",
            Self::Hovered => "Hovered controls",
            Self::Pressed => "Pressed controls",
            Self::Field => "Input fields",
            Self::Dialog => "Dialogs",
            Self::Shade => "Window shade",
            Self::TitleBar => "Title bar",
            Self::Destructive => "Destructive",
            Self::Success => "Success",
            Self::Warning => "Warning",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Window => "The colour behind every page and the preview",
            Self::Card => "Settings groups, cards and the window preview",
            Self::Border => "Thin lines around controls and surfaces",
            Self::StrongBorder => "Menus, dialogs and focused edges",
            Self::Text => "Normal Quadra text",
            Self::Dimmed => "Captions, hints and disabled text",
            Self::Accent => "Selected tabs, switches and primary buttons",
            Self::OnAccent => "Text and symbols drawn on the accent",
            Self::AccentText => "Accent-coloured text on normal surfaces",
            Self::Raised => "Normal buttons and controls",
            Self::Hovered => "Controls under the pointer",
            Self::Pressed => "Selected and pressed controls",
            Self::Field => "Text inputs, code and search boxes",
            Self::Dialog => "Alert and dialog backgrounds",
            Self::Shade => "The layer that dims the window behind dialogs",
            Self::TitleBar => "The bar at the top of the window",
            Self::Destructive => "Errors and destructive actions",
            Self::Success => "Successful actions and checks",
            Self::Warning => "Warnings that need attention",
        }
    }

    fn surface(self) -> bool {
        matches!(self, Self::Card | Self::Dialog)
    }

    fn of(self, look: &Look) -> Color {
        match self {
            Self::Window => look.window,
            Self::Card => look.card,
            Self::Border => look.border,
            Self::StrongBorder => look.strong_border,
            Self::Text => look.text,
            Self::Dimmed => look.dimmed,
            Self::Accent => look.accent,
            Self::OnAccent => look.on_accent,
            Self::AccentText => look.accent_text,
            Self::Raised => look.raised,
            Self::Hovered => look.hovered,
            Self::Pressed => look.pressed,
            Self::Field => look.field,
            Self::Dialog => look.dialog,
            Self::Shade => look.shade,
            Self::TitleBar => look.bar,
            Self::Destructive => look.destructive,
            Self::Success => look.success,
            Self::Warning => look.warning,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudioTab {
    Colours,
    Surfaces,
    TypeAndBackdrop,
    Motion,
}

impl StudioTab {
    fn label(self) -> &'static str {
        match self {
            Self::Colours => "Colours",
            Self::Surfaces => "Surfaces",
            Self::TypeAndBackdrop => "Type & backdrop",
            Self::Motion => "Motion",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackdropKind {
    None,
    Solid,
    Gradient,
    Pattern,
}

impl BackdropKind {
    const ALL: [BackdropKind; 4] = [Self::None, Self::Solid, Self::Gradient, Self::Pattern];

    fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Solid => "Solid colour",
            Self::Gradient => "Gradient",
            Self::Pattern => "Pattern",
        }
    }
}

impl fmt::Display for BackdropKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatternKind {
    Grid,
    Lines,
    Scanlines,
}

impl PatternKind {
    const ALL: [PatternKind; 3] = [Self::Grid, Self::Lines, Self::Scanlines];

    fn label(self) -> &'static str {
        match self {
            Self::Grid => "Grid",
            Self::Lines => "Lines",
            Self::Scanlines => "Scanlines",
        }
    }

    fn property(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::Lines => "lines",
            Self::Scanlines => "scanlines",
        }
    }

    fn from_pattern(pattern: Pattern) -> Self {
        match pattern {
            Pattern::Grid => Self::Grid,
            Pattern::Lines => Self::Lines,
            Pattern::Scanlines => Self::Scanlines,
        }
    }
}

impl fmt::Display for PatternKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

#[derive(Debug, Clone, Default)]
pub struct ThemeStudio {
    draft: Option<ThemeDraft>,
    clear_overrides_armed: bool,
}

impl ThemeStudio {
    pub fn reload(&mut self, state: &AppState) {
        self.clear_overrides_armed = false;
        let Some(tab) = self.draft.as_ref().map(|draft| draft.tab) else {
            return;
        };
        let mut draft = ThemeDraft::from_state(state);
        draft.tab = tab;
        self.draft = Some(draft);
    }

    pub fn update(&mut self, state: &AppState, message: StudioMessage) -> iced::Task<Message> {
        if !matches!(&message, StudioMessage::ClearOverrides) {
            self.clear_overrides_armed = false;
        }
        match message {
            StudioMessage::Open => {
                self.draft = Some(ThemeDraft::from_state(state));
            }
            StudioMessage::Close => self.draft = None,
            StudioMessage::StartFromCurrent => self.reload(state),
            StudioMessage::ClearOverrides => {
                if self.clear_overrides_armed {
                    state.set_accent_color("");
                    state.set_ui_font("");
                    state.set_background_animation(BackgroundAnimation::ThemeDefault);
                    state.set_background_picture("");
                    state.set_text_size(100u32);
                    self.clear_overrides_armed = false;
                } else {
                    self.clear_overrides_armed = true;
                }
            }
            StudioMessage::CancelClearOverrides => self.clear_overrides_armed = false,
            StudioMessage::Tab(tab) => {
                if let Some(draft) = &mut self.draft {
                    draft.tab = tab;
                    draft.open_color = None;
                }
            }
            StudioMessage::Name(name) => {
                if let Some(draft) = &mut self.draft {
                    draft.name = name;
                }
            }
            StudioMessage::Colour(slot, value) => {
                if let Some(draft) = &mut self.draft {
                    draft.colours[slot as usize] = value.chars().take(40).collect();
                }
            }
            StudioMessage::ToggleColour(slot) => {
                if let Some(draft) = &mut self.draft {
                    draft.open_color = (draft.open_color != Some(slot)).then_some(slot);
                }
            }
            StudioMessage::QuickColour(slot, value) => {
                if let Some(draft) = &mut self.draft {
                    draft.colours[slot as usize] = value;
                    draft.open_color = None;
                }
            }
            StudioMessage::Radius(radius) => {
                if let Some(draft) = &mut self.draft {
                    draft.radius = radius.min(40);
                }
            }
            StudioMessage::BorderWidth(width) => {
                if let Some(draft) = &mut self.draft {
                    draft.border_width = width.min(4);
                }
            }
            StudioMessage::PanelOpacity(opacity) => {
                if let Some(draft) = &mut self.draft {
                    draft.panel_opacity = opacity.min(100);
                }
            }
            StudioMessage::Font(font) => {
                if let Some(draft) = &mut self.draft {
                    draft.font = font.chars().take(60).collect();
                }
            }
            StudioMessage::MonoFont(font) => {
                if let Some(draft) = &mut self.draft {
                    draft.mono_font = font.chars().take(60).collect();
                }
            }
            StudioMessage::FontWeight(weight) => {
                if let Some(draft) = &mut self.draft {
                    draft.font_weight = weight.clamp(100, 900);
                }
            }
            StudioMessage::Backdrop(backdrop) => {
                if let Some(draft) = &mut self.draft {
                    draft.backdrop = backdrop;
                }
            }
            StudioMessage::BackgroundStart(colour) => {
                if let Some(draft) = &mut self.draft {
                    draft.background_start = colour.chars().take(40).collect();
                }
            }
            StudioMessage::BackgroundEnd(colour) => {
                if let Some(draft) = &mut self.draft {
                    draft.background_end = colour.chars().take(40).collect();
                }
            }
            StudioMessage::BackgroundStop(index, colour) => {
                if let Some(draft) = &mut self.draft
                    && let Some(stop) = draft.background_stops.get_mut(index)
                {
                    stop.colour = colour.chars().take(40).collect();
                }
            }
            StudioMessage::AddBackgroundStop => {
                if let Some(draft) = &mut self.draft {
                    draft.add_gradient_stop();
                }
            }
            StudioMessage::RemoveBackgroundStop(index) => {
                if let Some(draft) = &mut self.draft
                    && draft.background_stops.len() > 2
                    && index > 0
                    && index + 1 < draft.background_stops.len()
                {
                    draft.background_stops.remove(index);
                }
            }
            StudioMessage::BackgroundAngle(angle) => {
                if let Some(draft) = &mut self.draft {
                    draft.background_angle = angle.min(360);
                }
            }
            StudioMessage::Pattern(pattern) => {
                if let Some(draft) = &mut self.draft {
                    draft.pattern = pattern;
                }
            }
            StudioMessage::PatternColour(colour) => {
                if let Some(draft) = &mut self.draft {
                    draft.pattern_colour = colour.chars().take(40).collect();
                }
            }
            StudioMessage::Animation(animation) => {
                if let Some(draft) = &mut self.draft {
                    draft.animation = animation;
                }
            }
            StudioMessage::AnimationColour(index, colour) => {
                if let Some(draft) = &mut self.draft
                    && let Some(slot) = draft.animation_colours.get_mut(index)
                {
                    *slot = colour.chars().take(40).collect();
                }
            }
            StudioMessage::Save => self.save(state),
            StudioMessage::Export => return self.export(state),
            StudioMessage::ExportPicked(path) => self.export_picked(state, path),
            StudioMessage::Import => {
                return iced::Task::done(Message::Settings(SettingsMessage::ImportTheme));
            }
        }
        iced::Task::none()
    }

    fn save(&mut self, state: &AppState) {
        let Some(draft) = &self.draft else {
            return;
        };
        let css = match draft.to_css() {
            Ok(css) => css,
            Err(problem) => {
                state.report_error(&format!("Couldn't save the theme: {problem}"));
                return;
            }
        };
        if let Err(error) = backend::save_theme(state, draft.name.trim(), &css) {
            state.report_error(&format!("Couldn't save the theme: {error}"));
        }
    }

    fn export(&self, state: &AppState) -> iced::Task<Message> {
        let Some(draft) = &self.draft else {
            return iced::Task::none();
        };
        if let Err(problem) = draft.to_css() {
            state.report_error(&format!("Couldn't export the theme: {problem}"));
            return iced::Task::none();
        }
        file_dialog::save_file(
            "Export CSS theme",
            &format!("{}.css", backend::theme_file_stem(&draft.name)),
        )
        .map(|path| Message::Settings(SettingsMessage::Studio(StudioMessage::ExportPicked(path))))
    }

    fn export_picked(&mut self, state: &AppState, path: Option<PathBuf>) {
        let Some(path) = path else {
            return;
        };
        let Some(draft) = &self.draft else {
            return;
        };
        match draft.to_css() {
            Ok(css) => {
                if let Err(error) = backend::export_theme(&path, &css) {
                    state.report_error(&format!("Couldn't export the theme: {error}"));
                }
            }
            Err(problem) => {
                state.report_error(&format!("Couldn't export the theme: {problem}"));
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum StudioMessage {
    Open,
    Close,
    StartFromCurrent,
    ClearOverrides,
    CancelClearOverrides,
    Tab(StudioTab),
    Name(String),
    Colour(ColorSlot, String),
    ToggleColour(ColorSlot),
    QuickColour(ColorSlot, String),
    Radius(u32),
    BorderWidth(u32),
    PanelOpacity(u32),
    Font(String),
    MonoFont(String),
    FontWeight(u32),
    Backdrop(BackdropKind),
    BackgroundStart(String),
    BackgroundEnd(String),
    BackgroundStop(usize, String),
    AddBackgroundStop,
    RemoveBackgroundStop(usize),
    BackgroundAngle(u32),
    Pattern(PatternKind),
    PatternColour(String),
    Animation(BackgroundAnimation),
    AnimationColour(usize, String),
    Save,
    Export,
    ExportPicked(Option<PathBuf>),
    Import,
}

#[derive(Debug, Clone)]
struct GradientStop {
    offset: f32,
    colour: String,
}

#[derive(Debug, Clone)]
struct ThemeDraft {
    name: String,
    colours: [String; ColorSlot::COUNT],
    radius: u32,
    border_width: u32,
    panel_opacity: u32,
    font: String,
    mono_font: String,
    font_weight: u32,
    backdrop: BackdropKind,
    background_stops: Vec<GradientStop>,
    preserve_background: bool,
    background_start: String,
    background_end: String,
    background_angle: u32,
    pattern: PatternKind,
    pattern_colour: String,
    animation: BackgroundAnimation,
    animation_colours: [String; MOST_ANIMATION_COLORS],
    tab: StudioTab,
    open_color: Option<ColorSlot>,
}

impl ThemeDraft {
    fn from_state(state: &AppState) -> Self {
        let imported = state.imported_themes();
        let custom = imported.named(&state.imported_theme()).cloned();
        let editing_custom = custom.is_some();
        let theme = custom.unwrap_or_else(|| built_in(state.theme()).clone());
        let name = if editing_custom {
            theme.name.clone()
        } else {
            format!("{} Custom", theme.name)
        };
        Self::from_theme(theme, name)
    }

    fn from_theme(theme: crate::components::imported_theme::ImportedTheme, name: String) -> Self {
        let look = theme.look;
        let colours = std::array::from_fn(|index| css_colour(ColorSlot::ALL[index].of(&look)));
        let backdrop = match (&theme.pattern, &theme.background) {
            (Some(_), _) => BackdropKind::Pattern,
            (None, Some(_)) => BackdropKind::Gradient,
            (None, None) => BackdropKind::None,
        };
        let preserve_background = theme.pattern.is_some() && theme.background.is_some();
        let mut background_stops: Vec<GradientStop> = theme
            .background
            .as_ref()
            .map(|glow| {
                glow.stops()
                    .iter()
                    .map(|&(offset, colour)| GradientStop {
                        offset,
                        colour: css_colour(colour),
                    })
                    .collect()
            })
            .unwrap_or_default();
        if background_stops.len() < 2 {
            background_stops = vec![
                GradientStop {
                    offset: 0.0,
                    colour: css_colour(look.window),
                },
                GradientStop {
                    offset: 1.0,
                    colour: css_colour(look.card),
                },
            ];
        }
        let background_start = background_stops
            .first()
            .map_or_else(|| css_colour(look.window), |stop| stop.colour.clone());
        let background_end = background_stops
            .last()
            .map_or_else(|| css_colour(look.card), |stop| stop.colour.clone());
        let background_angle = theme
            .background
            .as_ref()
            .map_or(180, |glow| glow.angle().round().clamp(0.0, 360.0) as u32);
        let pattern = theme
            .pattern
            .map_or(PatternKind::Grid, PatternKind::from_pattern);
        let pattern_colour = css_colour(theme.pattern_color);
        let mut animation_colours = ["".to_owned(), "".to_owned(), "".to_owned()];
        for (index, colour) in theme.animation_colors.iter().take(3).enumerate() {
            animation_colours[index] = css_colour(*colour);
        }
        Self {
            name,
            colours,
            radius: look.radius.round().clamp(0.0, 40.0) as u32,
            border_width: look.border_width.round().clamp(0.0, 4.0) as u32,
            panel_opacity: 100,
            font: font_family(look.font),
            mono_font: font_family(look.mono),
            font_weight: u32::from(look.font_weight),
            backdrop,
            background_stops,
            preserve_background,
            background_start,
            background_end,
            background_angle,
            pattern,
            pattern_colour,
            animation: theme.animation,
            animation_colours,
            tab: StudioTab::Colours,
            open_color: None,
        }
    }

    fn look(&self) -> Look {
        let window = self
            .colour(ColorSlot::Window)
            .unwrap_or_else(|| Look::fallback(true).window);
        let base = Look::fallback(brightness(window) < 0.5);
        let colour = |slot: ColorSlot| {
            let colour = self.colour(slot).unwrap_or_else(|| slot.of(&base));
            self.fade_surface(slot, colour)
        };
        let text = colour(ColorSlot::Text);
        Look {
            dark: brightness(window) < 0.5,
            window,
            card: colour(ColorSlot::Card),
            border: colour(ColorSlot::Border),
            strong_border: colour(ColorSlot::StrongBorder),
            text,
            dimmed: colour(ColorSlot::Dimmed),
            accent: colour(ColorSlot::Accent),
            on_accent: colour(ColorSlot::OnAccent),
            accent_text: colour(ColorSlot::AccentText),
            raised: colour(ColorSlot::Raised),
            hovered: colour(ColorSlot::Hovered),
            pressed: colour(ColorSlot::Pressed),
            field: colour(ColorSlot::Field),
            dialog: colour(ColorSlot::Dialog),
            shade: colour(ColorSlot::Shade),
            bar: colour(ColorSlot::TitleBar),
            destructive: colour(ColorSlot::Destructive),
            success: colour(ColorSlot::Success),
            warning: colour(ColorSlot::Warning),
            radius: self.radius as f32,
            border_width: self.border_width as f32,
            font: Font {
                weight: style::weight_of(self.font_weight.clamp(100, 900) as u16),
                ..font_named(&self.font).unwrap_or(base.font)
            },
            mono: Font {
                weight: style::weight_of(self.font_weight.clamp(100, 900) as u16),
                ..font_named(&self.mono_font).unwrap_or(base.mono)
            },
            font_weight: self.font_weight.clamp(100, 900) as u16,
            text_scale: 1.0,
            animates: true,
        }
    }

    fn colour(&self, slot: ColorSlot) -> Option<Color> {
        parse_color(&self.colours[slot as usize])
    }

    fn fade_surface(&self, slot: ColorSlot, colour: Color) -> Color {
        if slot.surface() {
            Color {
                a: colour.a * self.panel_opacity as f32 / 100.0,
                ..colour
            }
        } else {
            colour
        }
    }

    fn add_gradient_stop(&mut self) {
        if self.background_stops.len() < 2 {
            self.background_stops = vec![
                GradientStop {
                    offset: 0.0,
                    colour: self.background_start.clone(),
                },
                GradientStop {
                    offset: 1.0,
                    colour: self.background_end.clone(),
                },
            ];
        } else {
            if let Some(first) = self.background_stops.first_mut() {
                first.colour = self.background_start.clone();
            }
            if let Some(last) = self.background_stops.last_mut() {
                last.colour = self.background_end.clone();
            }
        }
        if self.background_stops.len() >= 8 {
            return;
        }
        let last = self
            .background_stops
            .last()
            .cloned()
            .unwrap_or(GradientStop {
                offset: 1.0,
                colour: self.background_end.clone(),
            });
        let previous = self.background_stops[self.background_stops.len() - 2]
            .offset
            .min(last.offset);
        self.background_stops.insert(
            self.background_stops.len() - 1,
            GradientStop {
                offset: (previous + last.offset) / 2.0,
                colour: last.colour,
            },
        );
    }

    fn resolved_gradient_stops(&self) -> Result<Vec<(f32, Color)>, String> {
        let mut stops = if self.background_stops.len() >= 2 {
            self.background_stops.clone()
        } else {
            vec![
                GradientStop {
                    offset: 0.0,
                    colour: self.background_start.clone(),
                },
                GradientStop {
                    offset: 1.0,
                    colour: self.background_end.clone(),
                },
            ]
        };
        if let Some(first) = stops.first_mut() {
            first.colour = self.background_start.clone();
        }
        if let Some(last) = stops.last_mut() {
            last.colour = self.background_end.clone();
        }
        stops
            .into_iter()
            .map(|stop| {
                let colour = parse_color(&stop.colour)
                    .ok_or_else(|| format!("{} isn't a gradient colour", stop.colour))?;
                Ok((stop.offset.clamp(0.0, 1.0), colour))
            })
            .collect()
    }

    fn background_gradient(&self) -> Result<String, String> {
        let stop_list = self
            .resolved_gradient_stops()?
            .into_iter()
            .map(|(offset, colour)| format!("{} {}", css_colour(colour), percentage(offset)))
            .collect::<Vec<_>>()
            .join(", ");
        Ok(format!(
            "linear-gradient({}deg, {stop_list})",
            self.background_angle
        ))
    }

    fn to_css(&self) -> Result<String, String> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err("Give the theme a name".to_owned());
        }
        if !is_plain_label(name) {
            return Err(
                "The theme name can't contain quotes, backslashes, semicolons or braces".to_owned(),
            );
        }
        let mut css = String::from(":root {\n");
        css.push_str(&format!("  --name: \"{name}\";\n"));
        for slot in ColorSlot::ALL {
            let colour = self
                .colour(slot)
                .ok_or_else(|| format!("{} isn't a colour", slot.label()))?;
            let colour = self.fade_surface(slot, colour);
            css.push_str(&format!(
                "  --{}: {};\n",
                slot.property(),
                css_colour(colour)
            ));
        }
        css.push_str(&format!("  --radius: {}px;\n", self.radius));
        css.push_str(&format!("  --border-width: {}px;\n", self.border_width));
        for (property, font) in [
            ("font", self.font.trim()),
            ("mono-font", self.mono_font.trim()),
        ] {
            if font.is_empty() {
                continue;
            }
            if !is_plain_label(font) {
                return Err(
                    "Font names can't contain quotes, backslashes, semicolons or braces".to_owned(),
                );
            }
            css.push_str(&format!("  --{property}: \"{font}\";\n"));
        }
        css.push_str(&format!("  --font-weight: {};\n", self.font_weight));
        match self.backdrop {
            BackdropKind::None => {}
            BackdropKind::Solid => {
                let colour = parse_color(&self.background_start)
                    .ok_or_else(|| "The backdrop colour isn't a colour".to_owned())?;
                css.push_str(&format!("  --background: {};\n", css_colour(colour)));
            }
            BackdropKind::Gradient => {
                css.push_str(&format!(
                    "  --background: {};\n",
                    self.background_gradient()?
                ));
            }
            BackdropKind::Pattern => {
                let colour = parse_color(&self.pattern_colour)
                    .ok_or_else(|| "The pattern colour isn't a colour".to_owned())?;
                css.push_str(&format!("  --pattern: {};\n", self.pattern.property()));
                css.push_str(&format!("  --pattern-color: {};\n", css_colour(colour)));
                if self.preserve_background {
                    css.push_str(&format!(
                        "  --background: {};\n",
                        self.background_gradient()?
                    ));
                }
            }
        }
        if self.animation != BackgroundAnimation::None
            && self.animation != BackgroundAnimation::ThemeDefault
        {
            css.push_str(&format!("  --animation: {};\n", self.animation.key()));
            let colours: Vec<Color> = self
                .animation_colours
                .iter()
                .filter(|colour| !colour.trim().is_empty())
                .map(|colour| {
                    parse_color(colour).ok_or_else(|| format!("{colour} isn't an animation colour"))
                })
                .collect::<Result<_, _>>()?;
            if !colours.is_empty() {
                let colours: Vec<String> = colours.into_iter().map(css_colour).collect();
                css.push_str(&format!("  --animation-colors: {};\n", colours.join(", ")));
            }
        }
        css.push_str("}\n");
        Ok(css)
    }
}

impl ColorSlot {
    fn get(self, draft: &ThemeDraft) -> Color {
        draft.colour(self).unwrap_or_else(|| self.of(&draft.look()))
    }
}

fn percentage(offset: f32) -> String {
    let percent = offset.clamp(0.0, 1.0) * 100.0;
    if percent.fract() == 0.0 {
        format!("{percent:.0}%")
    } else {
        format!("{percent:.1}%")
    }
}

fn css_colour(colour: Color) -> String {
    let [red, green, blue, alpha] = colour.into_rgba8();
    if alpha == 255 {
        format!("#{red:02x}{green:02x}{blue:02x}")
    } else {
        format!("#{red:02x}{green:02x}{blue:02x}{alpha:02x}")
    }
}

fn is_plain_label(value: &str) -> bool {
    !value
        .chars()
        .any(|character| matches!(character, '"' | '\\' | ';' | '{' | '}' | '\n' | '\r' | '\t'))
        && !value.chars().any(char::is_control)
}

fn font_family(font: Font) -> String {
    match font.family {
        iced::font::Family::Name(name) => name.to_owned(),
        iced::font::Family::Monospace => String::new(),
        iced::font::Family::SansSerif
        | iced::font::Family::Serif
        | iced::font::Family::Cursive
        | iced::font::Family::Fantasy => String::new(),
    }
}

fn font_named(family: &str) -> Option<Font> {
    let family = family.trim();
    (!family.is_empty()).then(|| Font::with_name(crate::utils::lasting_name(family)))
}

pub fn studio_group<'a>(
    settings: &'a super::Settings,
    state: &AppState,
    look: Look,
) -> Element<'a, Message> {
    let studio = &settings.studio;
    let mut group = preference_group(look)
        .title("Theme Studio")
        .description(
            "Build a complete theme, watch it update in the preview, then save it to your gallery. Exported CSS files can be shared and imported by anyone.",
        )
        .push(searchable(
            header_row(studio, look),
            "theme studio create custom theme",
        ));
    let Some(draft) = &studio.draft else {
        return group.into();
    };
    if let Some(overrides) = overrides_row(state, look, studio.clear_overrides_armed) {
        group = group.push(searchable(
            overrides,
            "theme studio app-wide overrides accent font animation picture",
        ));
    }
    group = group
        .push(searchable(
            preview(draft, state, look),
            "theme studio preview",
        ))
        .push(searchable(
            identity_row(draft, look),
            "theme studio name rename",
        ))
        .push(searchable(
            tab_row(draft, look),
            "theme studio colours surfaces type backdrop motion",
        ));

    match draft.tab {
        StudioTab::Colours => {
            group = group.extend(colour_rows(draft, look, &colour_tab_slots()));
        }
        StudioTab::Surfaces => {
            group = group
                .extend(colour_rows(draft, look, &surface_tab_slots()))
                .push(searchable(
                    studio_spin_row(
                        look,
                        "Corner radius",
                        "How round cards, buttons and fields are",
                        draft.radius,
                        SpinSpec {
                            range: 0..=40,
                            step: 1,
                            unit: "px",
                        },
                        StudioMessage::Radius,
                    ),
                    "theme studio radius corners shape",
                ))
                .push(searchable(
                    studio_spin_row(
                        look,
                        "Border width",
                        "0 removes borders; up to 4 px draws heavier outlines",
                        draft.border_width,
                        SpinSpec {
                            range: 0..=4,
                            step: 1,
                            unit: "px",
                        },
                        StudioMessage::BorderWidth,
                    ),
                    "theme studio border width outline",
                ))
                .push(searchable(
                    studio_spin_row(
                        look,
                        "Panel opacity",
                        "Fades cards and dialogs so gradients, patterns and shaders show through",
                        draft.panel_opacity,
                        SpinSpec {
                            range: 10..=100,
                            step: 5,
                            unit: "%",
                        },
                        StudioMessage::PanelOpacity,
                    ),
                    "theme studio transparency opacity glass panels window",
                ));
        }
        StudioTab::TypeAndBackdrop => {
            group = group
                .push(searchable(
                    font_row(draft, look),
                    "theme studio typography font typeface",
                ))
                .push(searchable(
                    mono_font_row(draft, look),
                    "theme studio monospace font code numbers",
                ))
                .push(searchable(
                    studio_spin_row(
                        look,
                        "Font weight",
                        "400 is regular, 600 semibold and 700 bold",
                        draft.font_weight,
                        SpinSpec {
                            range: 100..=900,
                            step: 100,
                            unit: "",
                        },
                        StudioMessage::FontWeight,
                    ),
                    "theme studio typography font weight bold light",
                ))
                .push(searchable(
                    backdrop_row(draft, look),
                    "theme studio background backdrop solid gradient pattern",
                ));
            group = group.extend(backdrop_rows(draft, look));
        }
        StudioTab::Motion => {
            group = group
                .push(searchable(
                    animation_row(draft, look),
                    "theme studio shader animation background effect",
                ))
                .extend(animation_rows(draft, look));
        }
    }

    group
        .push(searchable(
            action_row(studio, look),
            "theme studio save export import share",
        ))
        .into()
}

fn overrides_row<'a>(state: &AppState, look: Look, armed: bool) -> Option<Element<'a, Message>> {
    let mut active = Vec::new();
    if !state.accent_color().is_empty() {
        active.push("accent");
    }
    if !state.ui_font().is_empty() {
        active.push("font");
    }
    if state.background_animation() != BackgroundAnimation::ThemeDefault {
        active.push("background animation");
    }
    if !state.background_picture().is_empty() {
        active.push("background picture");
    }
    if state.text_size() != 100 {
        active.push("text size");
    }
    if active.is_empty() {
        return None;
    }
    let actions: Element<'a, Message> = if armed {
        column![
            push_button(look, "Cancel", style::Emphasis::Normal).on_press(Message::Settings(
                SettingsMessage::Studio(StudioMessage::CancelClearOverrides)
            )),
            push_button(
                look,
                "Clear all appearance overrides",
                style::Emphasis::Destructive
            )
            .on_press(Message::Settings(SettingsMessage::Studio(
                StudioMessage::ClearOverrides
            ))),
        ]
        .spacing(8)
        .into()
    } else {
        push_button(look, "Clear appearance overrides", style::Emphasis::Normal)
            .on_press(Message::Settings(SettingsMessage::Studio(
                StudioMessage::ClearOverrides,
            )))
            .into()
    };
    Some(
        preference_row(look, "App-wide appearance overrides")
            .subtitle(if armed {
                format!(
                    "Clicking Clear resets {}. Nothing else changes.",
                    active.join(", ")
                )
            } else {
                format!(
                    "{} still apply after saving, so the app can differ from this preview. Clear them to see the theme alone.",
                    active.join(", ")
                )
            })
            .suffix(actions)
            .stack_suffixes()
            .into(),
    )
}

fn header_row<'a>(studio: &ThemeStudio, look: Look) -> Element<'a, Message> {
    let is_open = studio.draft.is_some();
    let action = if is_open {
        Message::Settings(SettingsMessage::Studio(StudioMessage::Close))
    } else {
        Message::Settings(SettingsMessage::Studio(StudioMessage::Open))
    };
    preference_row(
        look,
        if is_open {
            "Theme editor"
        } else {
            "Create a theme"
        },
    )
    .subtitle(if is_open {
        "Change any value below and watch the preview. Nothing is applied until you save."
    } else {
        "Choose every colour, the shape, type, backdrop and animation, with a live preview"
    })
    .suffix(
        push_button(
            look,
            if is_open {
                "Close studio"
            } else {
                "Open studio"
            },
            style::Emphasis::Suggested,
        )
        .on_press(action),
    )
    .into()
}

fn identity_row<'a>(draft: &ThemeDraft, look: Look) -> Element<'a, Message> {
    let name = text_input("Theme name", &draft.name)
        .font(look.font)
        .size(look.sized(13.0))
        .width(160)
        .padding([6, 10])
        .style(style::input(look, !draft.name.trim().is_empty()))
        .on_input(|name| Message::Settings(SettingsMessage::Studio(StudioMessage::Name(name))));
    preference_row(look, "Theme name")
        .subtitle(
            "Shown in the gallery and written into the CSS file. Reload replaces unsaved edits.",
        )
        .suffix(
            row![
                name,
                push_button(look, "Reload", style::Emphasis::Normal).on_press(Message::Settings(
                    SettingsMessage::Studio(StudioMessage::StartFromCurrent)
                )),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .stack_suffixes()
        .into()
}

fn tab_row<'a>(draft: &ThemeDraft, look: Look) -> Element<'a, Message> {
    let button = |tab: StudioTab| {
        button(text(tab.label()).font(look.font).size(look.sized(12.0)))
            .padding([5, 10])
            .style(style::tab(look, tab == draft.tab))
            .on_press(Message::Settings(SettingsMessage::Studio(
                StudioMessage::Tab(tab),
            )))
    };
    container(
        column![
            row![button(StudioTab::Colours), button(StudioTab::Surfaces)].spacing(4),
            row![
                button(StudioTab::TypeAndBackdrop),
                button(StudioTab::Motion)
            ]
            .spacing(4),
        ]
        .spacing(4),
    )
    .padding([2, 0])
    .width(Length::Fill)
    .into()
}

fn colour_tab_slots() -> [ColorSlot; 9] {
    [
        ColorSlot::Window,
        ColorSlot::Text,
        ColorSlot::Dimmed,
        ColorSlot::Accent,
        ColorSlot::OnAccent,
        ColorSlot::AccentText,
        ColorSlot::Destructive,
        ColorSlot::Success,
        ColorSlot::Warning,
    ]
}

fn surface_tab_slots() -> [ColorSlot; 10] {
    [
        ColorSlot::Card,
        ColorSlot::Field,
        ColorSlot::Dialog,
        ColorSlot::Border,
        ColorSlot::StrongBorder,
        ColorSlot::Raised,
        ColorSlot::Hovered,
        ColorSlot::Pressed,
        ColorSlot::Shade,
        ColorSlot::TitleBar,
    ]
}

fn colour_rows<'a>(
    draft: &ThemeDraft,
    look: Look,
    slots: &[ColorSlot],
) -> Vec<Element<'a, Message>> {
    let mut rows = Vec::new();
    for &slot in slots {
        let typed = &draft.colours[slot as usize];
        let parsed = parse_color(typed);
        let shown = parsed.unwrap_or_else(|| slot.get(draft));
        let open = draft.open_color == Some(slot);
        let input = text_input(&hex(shown), typed)
            .font(look.mono)
            .size(look.sized(13.0))
            .width(COLOR_INPUT_WIDTH)
            .padding([6, 10])
            .style(style::input(look, parsed.is_some()))
            .on_input(move |value| {
                Message::Settings(SettingsMessage::Studio(StudioMessage::Colour(slot, value)))
            });
        let swatch = button(
            container(space().width(SWATCH_SIZE).height(SWATCH_SIZE)).style(move |_| {
                container::Style {
                    background: Some(Background::Color(shown)),
                    border: Border {
                        color: if open {
                            look.accent
                        } else {
                            look.strong_border
                        },
                        width: if open { 2.0 } else { 1.0 },
                        radius: (SWATCH_SIZE / 2.0).into(),
                    },
                    ..container::Style::default()
                }
            }),
        )
        .padding(0)
        .on_press(Message::Settings(SettingsMessage::Studio(
            StudioMessage::ToggleColour(slot),
        )))
        .style(|_, _| button::Style::default());
        rows.push(
            preference_row(look, slot.label())
                .subtitle(slot.description())
                .suffix(row![swatch, input].spacing(8).align_y(Alignment::Center))
                .into(),
        );
        if open {
            rows.push(quick_colours(slot, look));
        }
    }
    rows
}

fn quick_colours<'a>(slot: ColorSlot, look: Look) -> Element<'a, Message> {
    let swatches = column![
        row(QUICK_COLORS[..5]
            .iter()
            .map(|&rgb| quick_swatch(rgb, slot, look)))
        .spacing(6),
        row(QUICK_COLORS[5..]
            .iter()
            .map(|&rgb| quick_swatch(rgb, slot, look)))
        .spacing(6),
    ]
    .spacing(6)
    .align_x(Alignment::End);
    container(
        row![
            text("Quick colours")
                .font(look.font)
                .size(look.sized(12.0))
                .color(look.dimmed),
            space::horizontal(),
            swatches,
        ]
        .align_y(Alignment::Center),
    )
    .padding([0, 14])
    .width(Length::Fill)
    .into()
}

fn quick_swatch<'a>(rgb: u32, slot: ColorSlot, look: Look) -> Element<'a, Message> {
    let colour = Color::from_rgb8(
        (rgb >> 16) as u8,
        ((rgb >> 8) & 0xff) as u8,
        (rgb & 0xff) as u8,
    );
    let value = format!("#{rgb:06x}");
    let label = value.clone();
    let swatch = button(space().width(24).height(24))
        .padding(0)
        .on_press(Message::Settings(SettingsMessage::Studio(
            StudioMessage::QuickColour(slot, value),
        )))
        .style(move |_, _| button::Style {
            background: Some(Background::Color(colour)),
            border: Border {
                color: look.strong_border,
                width: 1.0,
                radius: 12.0.into(),
            },
            ..button::Style::default()
        });
    tooltip(
        swatch,
        container(text(label).font(look.font).size(12.0)).style(style::tooltip(look)),
        tooltip::Position::Top,
    )
    .gap(4)
    .into()
}

struct SpinSpec<'a> {
    range: std::ops::RangeInclusive<u32>,
    step: u32,
    unit: &'a str,
}

fn studio_spin_row<'a>(
    look: Look,
    title: &'a str,
    subtitle: &'a str,
    value: u32,
    spec: SpinSpec<'a>,
    message: impl Fn(u32) -> StudioMessage + 'a,
) -> Element<'a, Message> {
    let SpinSpec { range, step, unit } = spec;
    let (lowest, highest) = (*range.start(), *range.end());
    let lower = value.saturating_sub(step).max(lowest);
    let higher = value.saturating_add(step).min(highest);
    let action = |target: u32| {
        (target != value).then(|| Message::Settings(SettingsMessage::Studio(message(target))))
    };
    preference_row(look, title)
        .subtitle(subtitle)
        .suffix(
            row![
                icon_button(look, Symbol::Remove, "Decrease", action(lower)),
                text(format!("{value}{unit}"))
                    .font(look.mono)
                    .size(look.sized(13.0))
                    .width(54)
                    .center(),
                icon_button(look, Symbol::Add, "Increase", action(higher)),
            ]
            .spacing(2)
            .align_y(Alignment::Center),
        )
        .into()
}

fn font_row<'a>(draft: &ThemeDraft, look: Look) -> Element<'a, Message> {
    let input = text_input("Theme's font", &draft.font)
        .font(look.font)
        .size(look.sized(13.0))
        .width(190)
        .padding([6, 10])
        .style(style::input(look, !draft.font.trim().is_empty()))
        .on_input(|font| Message::Settings(SettingsMessage::Studio(StudioMessage::Font(font))));
    preference_row(look, "Interface font")
        .subtitle("An installed font family. Leave empty for Quadra's default")
        .suffix(input)
        .into()
}

fn mono_font_row<'a>(draft: &ThemeDraft, look: Look) -> Element<'a, Message> {
    let input = text_input("Theme's monospace font", &draft.mono_font)
        .font(look.mono)
        .size(look.sized(13.0))
        .width(190)
        .padding([6, 10])
        .style(style::input(look, !draft.mono_font.trim().is_empty()))
        .on_input(|font| Message::Settings(SettingsMessage::Studio(StudioMessage::MonoFont(font))));
    preference_row(look, "Monospace font")
        .subtitle("Used for code, logs, numbers and colour fields")
        .suffix(input)
        .into()
}

fn backdrop_row<'a>(draft: &ThemeDraft, look: Look) -> Element<'a, Message> {
    let picker = pick_list(BackdropKind::ALL, Some(draft.backdrop), |backdrop| {
        Message::Settings(SettingsMessage::Studio(StudioMessage::Backdrop(backdrop)))
    })
    .font(look.font)
    .text_size(look.sized(13.0))
    .style(style::choice(look))
    .menu_style(style::menu(look));
    preference_row(look, "Backdrop")
        .subtitle("What sits behind the window when no animation is chosen")
        .suffix(picker)
        .into()
}

fn backdrop_rows<'a>(draft: &ThemeDraft, look: Look) -> Vec<Element<'a, Message>> {
    match draft.backdrop {
        BackdropKind::None => Vec::new(),
        BackdropKind::Solid => vec![plain_colour_row(
            look,
            "Backdrop colour",
            "The solid colour behind the window",
            &draft.background_start,
            false,
            StudioMessage::BackgroundStart,
        )],
        BackdropKind::Gradient => {
            let mut rows = vec![plain_colour_row(
                look,
                "Gradient start",
                "The first colour, drawn at the starting edge",
                &draft.background_start,
                false,
                StudioMessage::BackgroundStart,
            )];
            for (index, stop) in draft
                .background_stops
                .iter()
                .enumerate()
                .take(draft.background_stops.len().saturating_sub(1))
                .skip(1)
            {
                rows.push(colour_control_row(
                    look,
                    format!(
                        "Gradient colour {} ({}%)",
                        index + 1,
                        percentage(stop.offset)
                    ),
                    "A middle colour you can edit or remove",
                    &stop.colour,
                    false,
                    move |value| StudioMessage::BackgroundStop(index, value),
                    Some(icon_button(
                        look,
                        Symbol::Remove,
                        "Remove colour",
                        Some(Message::Settings(SettingsMessage::Studio(
                            StudioMessage::RemoveBackgroundStop(index),
                        ))),
                    )),
                ));
            }
            rows.push(plain_colour_row(
                look,
                "Gradient end",
                "The colour the gradient fades into",
                &draft.background_end,
                false,
                StudioMessage::BackgroundEnd,
            ));
            rows.push(
                preference_row(look, "Add gradient colour")
                    .subtitle("Build a gradient with up to eight colours")
                    .suffix(
                        push_button(look, "Add colour", style::Emphasis::Normal).on_press_maybe(
                            (draft.background_stops.len() < 8).then_some(Message::Settings(
                                SettingsMessage::Studio(StudioMessage::AddBackgroundStop),
                            )),
                        ),
                    )
                    .stack_suffixes()
                    .into(),
            );
            rows.push(studio_spin_row(
                look,
                "Gradient angle",
                "0° points up, 180° points down",
                draft.background_angle,
                SpinSpec {
                    range: 0..=360,
                    step: 15,
                    unit: "°",
                },
                StudioMessage::BackgroundAngle,
            ));
            rows
        }
        BackdropKind::Pattern => {
            let mut rows = vec![
                pattern_row(draft, look),
                plain_colour_row(
                    look,
                    "Pattern colour",
                    "Lines are drawn in this colour over the window",
                    &draft.pattern_colour,
                    false,
                    StudioMessage::PatternColour,
                ),
            ];
            if draft.preserve_background {
                rows.push(pattern_background_note(draft, look));
            }
            rows
        }
    }
}

fn pattern_background_note<'a>(draft: &ThemeDraft, look: Look) -> Element<'a, Message> {
    let count = draft.background_stops.len();
    preference_row(look, "Gradient behind the pattern")
        .subtitle(format!(
            "This imported theme also sets a {count}-colour gradient. It stays in the saved file under the pattern."
        ))
        .into()
}

fn pattern_row<'a>(draft: &ThemeDraft, look: Look) -> Element<'a, Message> {
    let picker = pick_list(PatternKind::ALL, Some(draft.pattern), |pattern| {
        Message::Settings(SettingsMessage::Studio(StudioMessage::Pattern(pattern)))
    })
    .font(look.font)
    .text_size(look.sized(13.0))
    .style(style::choice(look))
    .menu_style(style::menu(look));
    preference_row(look, "Pattern")
        .subtitle("The still pattern drawn behind the window")
        .suffix(picker)
        .into()
}

fn plain_colour_row<'a>(
    look: Look,
    title: impl Into<String>,
    subtitle: &'a str,
    value: &str,
    optional: bool,
    message: impl Fn(String) -> StudioMessage + 'a,
) -> Element<'a, Message> {
    colour_control_row(look, title, subtitle, value, optional, message, None)
}

fn colour_control_row<'a>(
    look: Look,
    title: impl Into<String>,
    subtitle: &'a str,
    value: &str,
    optional: bool,
    message: impl Fn(String) -> StudioMessage + 'a,
    trailing: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let parsed = parse_color(value);
    let shown = parsed.unwrap_or(look.window);
    let input = text_input(&hex(shown), value)
        .font(look.mono)
        .size(look.sized(13.0))
        .width(COLOR_INPUT_WIDTH)
        .padding([6, 10])
        .style(style::input(
            look,
            (optional && value.is_empty()) || parsed.is_some(),
        ))
        .on_input(move |value| Message::Settings(SettingsMessage::Studio(message(value))));
    let swatch = container(space().width(SWATCH_SIZE).height(SWATCH_SIZE)).style(move |_| {
        container::Style {
            background: Some(Background::Color(shown)),
            border: Border {
                color: look.strong_border,
                width: 1.0,
                radius: (SWATCH_SIZE / 2.0).into(),
            },
            ..container::Style::default()
        }
    });
    let mut controls = row![swatch, input].spacing(8).align_y(Alignment::Center);
    if let Some(trailing) = trailing {
        controls = controls.push(trailing);
    }
    preference_row(look, title.into())
        .subtitle(subtitle)
        .suffix(controls)
        .into()
}

fn animation_row<'a>(draft: &ThemeDraft, look: Look) -> Element<'a, Message> {
    let options: Vec<AnimationOption> = BackgroundAnimation::ALL
        .iter()
        .copied()
        .filter(|&animation| animation != BackgroundAnimation::ThemeDefault)
        .map(AnimationOption)
        .collect();
    let picker = pick_list(options, Some(AnimationOption(draft.animation)), |option| {
        Message::Settings(SettingsMessage::Studio(StudioMessage::Animation(option.0)))
    })
    .font(look.font)
    .text_size(look.sized(13.0))
    .style(style::choice(look))
    .menu_style(style::menu(look));
    preference_row(look, "Shader background")
        .subtitle("A GPU scene drawn behind the window. The gallery previews every scene")
        .suffix(picker)
        .into()
}

fn animation_rows<'a>(draft: &ThemeDraft, look: Look) -> Vec<Element<'a, Message>> {
    if draft.animation == BackgroundAnimation::None {
        return Vec::new();
    }
    let names = Scene::chosen(draft.animation)
        .map(Scene::light_names)
        .unwrap_or(&[]);
    draft
        .animation_colours
        .iter()
        .enumerate()
        .map(|(index, colour)| {
            let name = names.get(index).copied().unwrap_or("Extra light");
            plain_colour_row(
                look,
                format!("Animation colour: {name}"),
                "Leave empty to use the scene's own light",
                colour,
                true,
                move |value| StudioMessage::AnimationColour(index, value),
            )
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AnimationOption(BackgroundAnimation);

impl fmt::Display for AnimationOption {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0.label())
    }
}

fn action_row<'a>(studio: &ThemeStudio, look: Look) -> Element<'a, Message> {
    let has_draft = studio.draft.is_some();
    preference_row(look, "Save and share")
        .subtitle("Saving a custom theme with its own name replaces it; change the name to keep both. Export writes the same CSS file so you can share it or import it on another computer.")
        .suffix(
            column![
                row![
                    push_button(look, "Import CSS", style::Emphasis::Normal).on_press(
                        Message::Settings(SettingsMessage::Studio(StudioMessage::Import))
                    ),
                    push_button(look, "Export CSS", style::Emphasis::Normal).on_press_maybe(
                        has_draft.then_some(Message::Settings(SettingsMessage::Studio(
                            StudioMessage::Export
                        )))
                    ),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                push_button(look, "Save & apply", style::Emphasis::Suggested).on_press_maybe(
                    has_draft.then_some(Message::Settings(SettingsMessage::Studio(
                        StudioMessage::Save
                    )))
                ),
            ]
            .spacing(8),
        )
        .stack_suffixes()
        .into()
}

fn preview<'a>(draft: &ThemeDraft, state: &AppState, look: Look) -> Element<'a, Message> {
    let preview_look = draft.look();
    let settings = state.background_settings();
    let motion = state.motion();
    let backdrop = preview_backdrop(draft, &preview_look, motion, settings);
    let mock = preview_window(draft, preview_look);
    let dimming =
        if Scene::chosen(draft.animation).is_some() && motion != crate::state::Animations::Off {
            settings.dimming_alpha()
        } else {
            0.0
        };
    let window = preview_look.window;
    let dim = container(space())
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(Color {
                a: dimming,
                ..window
            })),
            ..container::Style::default()
        });
    container(
        stack![
            backdrop,
            dim,
            container(mock)
                .padding(16)
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill),
        ]
        .width(Length::Fill)
        .height(PREVIEW_HEIGHT),
    )
    .height(PREVIEW_HEIGHT)
    .width(Length::Fill)
    .clip(true)
    .style(move |_| container::Style {
        background: Some(Background::Color(preview_look.window)),
        border: Border {
            color: look.border,
            width: look.border_width,
            radius: look.radius.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn preview_backdrop<'a>(
    draft: &ThemeDraft,
    look: &Look,
    motion: crate::state::Animations,
    settings: crate::state::BackgroundSettings,
) -> Element<'a, Message> {
    let window = look.window;
    let solid = || {
        container(space())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(window)),
                ..container::Style::default()
            })
    };
    let still: Element<'a, Message> = match draft.backdrop {
        BackdropKind::None => solid().into(),
        BackdropKind::Solid => {
            let colour = parse_color(&draft.background_start).unwrap_or(look.window);
            container(space())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(colour)),
                    ..container::Style::default()
                })
                .into()
        }
        BackdropKind::Gradient => {
            let stops = draft
                .resolved_gradient_stops()
                .unwrap_or_else(|_| vec![(0.0, look.window), (1.0, look.card)]);
            gradient_backdrop(&Glow::new(Degrees(draft.background_angle as f32), stops))
        }
        BackdropKind::Pattern => {
            let line = parse_color(&draft.pattern_colour).unwrap_or(Color {
                a: 0.08,
                ..look.text
            });
            match draft.pattern {
                PatternKind::Grid => gpu_or(grid_bulge(look.window, line, look.accent), solid()),
                PatternKind::Lines => gpu_or(line_field_backdrop(motion), solid()),
                PatternKind::Scanlines => {
                    let palette = Scene::Scanlines.palette(look.window, &[Some(line)]);
                    gpu_or(Scene::Scanlines.preview(palette, motion, settings), solid())
                }
            }
        }
    };
    let Some(scene) = Scene::chosen(draft.animation).filter(|_| {
        draft.animation != BackgroundAnimation::None && motion != crate::state::Animations::Off
    }) else {
        return still;
    };
    let colours: Vec<Option<Color>> = draft
        .animation_colours
        .iter()
        .map(|colour| parse_color(colour))
        .collect();
    let palette = scene.palette(look.window, &colours);
    gpu_or(scene.preview(palette, motion, settings), still)
}

fn preview_window<'a>(draft: &ThemeDraft, look: Look) -> Element<'a, Message> {
    let name = draft.name.trim().to_owned();
    let nav = column![
        preview_nav_item("Overview", Symbol::Home, true, false, look),
        preview_nav_item("Servers", Symbol::Server, false, true, look),
        preview_nav_item("Settings", Symbol::Settings, false, false, look),
    ]
    .spacing(2);
    let cards = row![
        preview_card("Players", "128", look),
        preview_card("Uptime", "99.9%", look),
    ]
    .spacing(6);
    let body = row![
        container(nav)
            .width(Length::Fixed(105.0))
            .padding(8)
            .style(move |_| container::Style {
                background: Some(Background::Color(look.field)),
                border: Border {
                    color: look.border,
                    width: look.border_width,
                    radius: (look.radius * 0.7).into(),
                },
                ..container::Style::default()
            }),
        column![
            text("Overview")
                .font(Font {
                    weight: iced::font::Weight::Bold,
                    ..look.font
                })
                .size(18.0)
                .color(look.text),
            text("A complete theme, updating as you edit.")
                .font(look.font)
                .size(10.0)
                .color(look.dimmed),
            cards,
            row![
                container(
                    text("Play")
                        .font(look.font)
                        .size(11.0)
                        .color(look.on_accent)
                )
                .padding([5, 14])
                .style(move |_| container::Style {
                    background: Some(Background::Color(look.accent)),
                    border: Border {
                        radius: look.radius.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }),
                container(text("Search").font(look.font).size(11.0).color(look.dimmed))
                    .padding([5, 12])
                    .width(Length::Fill)
                    .style(move |_| container::Style {
                        background: Some(Background::Color(look.field)),
                        border: Border {
                            color: look.border,
                            width: look.border_width,
                            radius: (look.radius * 0.7).into(),
                        },
                        ..container::Style::default()
                    }),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        ]
        .spacing(7)
        .padding(Padding {
            top: 10.0,
            right: 10.0,
            bottom: 10.0,
            left: 10.0,
        })
        .width(Length::Fill),
    ]
    .height(Length::Fill);
    let title_bar = container(
        row![
            text(name)
                .font(Font {
                    weight: iced::font::Weight::Bold,
                    ..look.font
                })
                .size(12.0)
                .color(look.text)
                .width(Length::Fill),
            window_dot(look.success),
            window_dot(look.warning),
            window_dot(look.destructive),
        ]
        .spacing(5)
        .align_y(Alignment::Center),
    )
    .padding([6, 9])
    .style(move |_| container::Style {
        background: Some(Background::Color(look.bar)),
        ..container::Style::default()
    });
    let window = column![title_bar, body].spacing(0);
    container(window)
        .width(Length::Fill)
        .height(Length::Fill)
        .max_width(480)
        .clip(true)
        .style(move |_| container::Style {
            background: Some(Background::Color(look.card)),
            border: Border {
                color: look.strong_border,
                width: look.border_width,
                radius: (look.radius * 1.2).into(),
            },
            text_color: Some(look.text),
            ..container::Style::default()
        })
        .into()
}

fn window_dot<'a>(colour: Color) -> Element<'a, Message> {
    container(space().width(7).height(7))
        .style(move |_| container::Style {
            background: Some(Background::Color(colour)),
            border: Border {
                radius: 4.0.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

fn preview_nav_item<'a>(
    label: &'a str,
    symbol: Symbol,
    active: bool,
    hovered: bool,
    look: Look,
) -> Element<'a, Message> {
    container(
        row![
            icon::tinted(
                symbol,
                if active {
                    look.accent_text
                } else {
                    look.dimmed
                }
            ),
            text(label).font(look.font).size(9.5).color(if active {
                look.text
            } else {
                look.dimmed
            }),
        ]
        .spacing(5)
        .align_y(Alignment::Center),
    )
    .padding([4, 6])
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: if active {
            Some(Background::Color(look.pressed))
        } else if hovered {
            Some(Background::Color(look.hovered))
        } else {
            None
        },
        border: Border {
            radius: (look.radius * 0.5).into(),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}

fn preview_card<'a>(label: &'a str, value: &'a str, look: Look) -> Element<'a, Message> {
    container(
        column![
            text(label).font(look.font).size(9.0).color(look.dimmed),
            text(value)
                .font(Font {
                    weight: iced::font::Weight::Bold,
                    ..look.font
                })
                .size(15.0)
                .color(look.text),
        ]
        .spacing(1),
    )
    .padding([5, 7])
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: Some(Background::Color(look.raised)),
        border: Border {
            color: look.border,
            width: look.border_width,
            radius: (look.radius * 0.7).into(),
        },
        ..container::Style::default()
    })
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::imported_theme::parse_theme;

    fn draft() -> ThemeDraft {
        let look = Look::fallback(true);
        ThemeDraft {
            name: "Studio Test".to_owned(),
            colours: std::array::from_fn(|index| css_colour(ColorSlot::ALL[index].of(&look))),
            radius: 12,
            border_width: 2,
            panel_opacity: 60,
            font: "Archivo".to_owned(),
            mono_font: "JetBrains Mono".to_owned(),
            font_weight: 600,
            backdrop: BackdropKind::Gradient,
            background_stops: vec![
                GradientStop {
                    offset: 0.0,
                    colour: "#101820".to_owned(),
                },
                GradientStop {
                    offset: 0.5,
                    colour: "#182838".to_owned(),
                },
                GradientStop {
                    offset: 1.0,
                    colour: "#203040".to_owned(),
                },
            ],
            preserve_background: false,
            background_start: "#101820".to_owned(),
            background_end: "#203040".to_owned(),
            background_angle: 135,
            pattern: PatternKind::Grid,
            pattern_colour: "#ffffff22".to_owned(),
            animation: BackgroundAnimation::Waves,
            animation_colours: ["#58a6ff".to_owned(), String::new(), String::new()],
            tab: StudioTab::Colours,
            open_color: None,
        }
    }

    #[test]
    fn a_saved_theme_round_trips_through_the_parser() {
        let css = draft().to_css().unwrap();
        let parsed = parse_theme("studio-test", &css).unwrap();
        assert!(parsed.problems.is_empty(), "{:?}", parsed.problems);
        assert_eq!(parsed.name, "Studio Test");
        assert_eq!(parsed.look.radius, 12.0);
        assert_eq!(parsed.look.border_width, 2.0);
        assert_eq!(parsed.look.font_weight, 600);
        assert_eq!(parsed.look.font.weight, iced::font::Weight::Semibold);
        assert_eq!(parsed.animation, BackgroundAnimation::Waves);
        assert_eq!(parsed.animation_colors.len(), 1);
        assert_eq!(parsed.background.as_ref().unwrap().stops().len(), 3);
        assert_eq!(draft().resolved_gradient_stops().unwrap().len(), 3);
    }

    #[test]
    fn panel_opacity_fades_cards_and_dialogs() {
        let base = Look::fallback(true);
        let parsed = parse_theme("studio-test", &draft().to_css().unwrap()).unwrap();
        assert!((parsed.look.card.a - base.card.a * 0.6).abs() < 0.01);
        assert!((parsed.look.dialog.a - base.dialog.a * 0.6).abs() < 0.01);
        assert_eq!(parsed.look.window, base.window);
    }

    #[test]
    fn invalid_colours_and_blank_names_are_refused() {
        let mut broken = draft();
        broken.name = "  ".to_owned();
        assert!(broken.to_css().is_err());
        broken.name = "Good".to_owned();
        broken.colours[ColorSlot::Accent as usize] = "banana".to_owned();
        assert!(broken.to_css().is_err());
        broken.colours[ColorSlot::Accent as usize] = "#ff8800".to_owned();
        broken.background_end = "not a colour".to_owned();
        assert!(broken.to_css().is_err());
    }

    #[test]
    fn css_delimiters_are_refused_in_names() {
        let mut broken = draft();
        broken.name = "Bad;Name".to_owned();
        assert!(broken.to_css().is_err());
        broken.name = "Good".to_owned();
        broken.font = "Bad\"Font".to_owned();
        assert!(broken.to_css().is_err());
        broken.font = "Archivo".to_owned();
        broken.mono_font = "Bad}Font".to_owned();
        assert!(broken.to_css().is_err());
    }

    #[test]
    fn an_empty_required_colour_is_refused() {
        let mut broken = draft();
        broken.colours[ColorSlot::Window as usize].clear();
        assert!(broken.to_css().is_err());
    }

    #[test]
    fn middle_gradient_colours_can_be_added_up_to_eight() {
        let mut gradient = draft();
        gradient.background_start = "#010203".to_owned();
        gradient.background_end = "#f0f0f0".to_owned();
        gradient.add_gradient_stop();
        assert_eq!(gradient.background_stops.len(), 4);
        assert_eq!(gradient.resolved_gradient_stops().unwrap().len(), 4);
        for _ in 0..10 {
            gradient.add_gradient_stop();
        }
        assert_eq!(gradient.background_stops.len(), 8);
        gradient.background_stops.remove(1);
        assert_eq!(gradient.background_stops.len(), 7);
        assert_eq!(gradient.resolved_gradient_stops().unwrap().len(), 7);
    }

    #[test]
    fn a_pattern_keeps_the_gradient_it_was_imported_with() {
        let mut pattern = draft();
        pattern.backdrop = BackdropKind::Pattern;
        pattern.preserve_background = true;
        let parsed = parse_theme("studio-test", &pattern.to_css().unwrap()).unwrap();
        assert_eq!(parsed.pattern, Some(Pattern::Grid));
        assert_eq!(parsed.background.as_ref().unwrap().stops().len(), 3);
    }

    #[test]
    fn importing_a_pattern_over_a_gradient_keeps_both_and_all_stops() {
        let imported = parse_theme(
            "imported",
            ":root { --window: #101010; --background: linear-gradient(90deg, #111 0%, #222 40%, #333 100%); --pattern: grid; }",
        )
        .unwrap();
        let draft = ThemeDraft::from_theme(imported, "Imported".to_owned());
        assert_eq!(draft.background_stops.len(), 3);
        assert!(draft.preserve_background);
        let saved = parse_theme("saved", &draft.to_css().unwrap()).unwrap();
        assert_eq!(saved.pattern, Some(Pattern::Grid));
        assert_eq!(saved.background.as_ref().unwrap().stops().len(), 3);
    }
}
