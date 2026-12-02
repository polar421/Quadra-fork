use super::SettingsMessage;
use super::bound_rows::switch;
use crate::backend;
use crate::components::file_dialog;
use crate::components::icon::Symbol;
use crate::components::imported_theme::parse_color;
use crate::components::picker::{Card, picker_card, picker_grid};
use crate::components::preferences::{icon_button, preference_group, preference_row};
use crate::components::style::{self, Emphasis, Look};
use crate::quadra::Message;
use crate::state::{AppState, Theme};
use crate::utils::lasting_name;
use iced::gradient::Linear;
use iced::widget::{Space, button, column, container, pick_list, row, stack, text, text_input};
use iced::{
    Alignment, Background, Border, Color, Element, Font, Length, Padding, Radians, Shadow, Task,
    Vector,
};
use overlay_config::{
    AnimationSettings, AnimationStyle, Appearance, DockAnimation, DockPosition, Easing,
    OverlaySettings, OverlayThemeExport, ThemePreset, ThemeSettings, ToastAnimation,
};
use std::path::PathBuf;
use std::time::SystemTime;

const CARD_HEIGHT: f32 = 78.0;
const PREVIEW_HEIGHT: f32 = 274.0;
const SWATCH: f32 = 18.0;
const COLOR_INPUT: f32 = 116.0;
const BUNDLED_FONT: &str = "Inter (bundled)";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSlot {
    Panel,
    Card,
    Border,
    Text,
    SecondaryText,
    Accent,
    Button,
    ButtonHover,
    Dock,
    Notification,
    Shadow,
}

impl ColorSlot {
    pub const ALL: [ColorSlot; 11] = [
        ColorSlot::Panel,
        ColorSlot::Card,
        ColorSlot::Border,
        ColorSlot::Text,
        ColorSlot::SecondaryText,
        ColorSlot::Accent,
        ColorSlot::Button,
        ColorSlot::ButtonHover,
        ColorSlot::Dock,
        ColorSlot::Notification,
        ColorSlot::Shadow,
    ];

    fn label(self) -> &'static str {
        match self {
            ColorSlot::Panel => "Panel background",
            ColorSlot::Card => "Card background",
            ColorSlot::Border => "Panel border",
            ColorSlot::Text => "Text",
            ColorSlot::SecondaryText => "Secondary text",
            ColorSlot::Accent => "Accent",
            ColorSlot::Button => "Button background",
            ColorSlot::ButtonHover => "Button hover",
            ColorSlot::Dock => "Dock background",
            ColorSlot::Notification => "Notification background",
            ColorSlot::Shadow => "Shadow",
        }
    }

    fn get(self, theme: &ThemeSettings) -> &str {
        match self {
            ColorSlot::Panel => &theme.panel,
            ColorSlot::Card => &theme.card,
            ColorSlot::Border => &theme.border,
            ColorSlot::Text => &theme.text,
            ColorSlot::SecondaryText => &theme.secondary_text,
            ColorSlot::Accent => &theme.accent,
            ColorSlot::Button => &theme.button,
            ColorSlot::ButtonHover => &theme.button_hover,
            ColorSlot::Dock => &theme.dock,
            ColorSlot::Notification => &theme.notification,
            ColorSlot::Shadow => &theme.shadow,
        }
    }

    fn set(self, theme: &mut ThemeSettings, value: String) {
        match self {
            ColorSlot::Panel => theme.panel = value,
            ColorSlot::Card => theme.card = value,
            ColorSlot::Border => theme.border = value,
            ColorSlot::Text => theme.text = value,
            ColorSlot::SecondaryText => theme.secondary_text = value,
            ColorSlot::Accent => theme.accent = value,
            ColorSlot::Button => theme.button = value,
            ColorSlot::ButtonHover => theme.button_hover = value,
            ColorSlot::Dock => theme.dock = value,
            ColorSlot::Notification => theme.notification = value,
            ColorSlot::Shadow => theme.shadow = value,
        }
    }
}

#[derive(Debug, Clone)]
pub enum OverlayMessage {
    Preset(ThemePreset),
    ColorEdited(ColorSlot, String),
    ColorChannel(ColorSlot, usize, i16),
    ExpandedColor(Option<ColorSlot>),
    PanelOpacity(f32),
    PanelRadius(f32),
    BorderWidth(f32),
    BorderOpacity(f32),
    TextScale(f32),
    HeaderHeight(f32),
    Acrylic(bool),
    Shadow(bool),
    BlurIntensity(f32),
    FontFamily(String),
    DockOpacity(f32),
    DockScale(f32),
    DockRadius(f32),
    DockPosition(DockPosition),
    DockAnimation(DockAnimation),
    DockWidth(f32),
    DockHeight(f32),
    DockIconSize(f32),
    DockSpacing(f32),
    Animations(bool),
    OpenStyle(AnimationStyle),
    CloseStyle(AnimationStyle),
    Duration(u32),
    Easing(Easing),
    Stagger(bool),
    StaggerDelay(u32),
    ReducedMotion(bool),
    Hover(bool),
    HoverButtons(bool),
    HoverDock(bool),
    HoverNotifications(bool),
    HoverIntensity(f32),
    ToastOpacity(f32),
    ToastScale(f32),
    ToastDuration(u32),
    ToastAnimation(ToastAnimation),
    Apply,
    Cancel,
    Reset,
    ResetTheme,
    ResetAnimations,
    Import,
    Export,
    ImportPath(Option<PathBuf>),
    ExportPath(Option<PathBuf>),
    Preview,
    ShowOverlay,
    InstallScript,
    Reload,
}

pub struct OverlayPage {
    draft: OverlaySettings,
    applied: OverlaySettings,
    expanded_color: Option<ColorSlot>,
    system_fonts: Vec<String>,
    status: Option<String>,
    script_status: Option<String>,
    dirty: bool,
    stamp: Option<SystemTime>,
}

impl Default for OverlayPage {
    fn default() -> Self {
        let settings = OverlaySettings::default();
        Self {
            draft: settings.clone(),
            applied: settings,
            expanded_color: None,
            system_fonts: Vec::new(),
            status: None,
            script_status: None,
            dirty: false,
            stamp: None,
        }
    }
}

impl OverlayPage {
    pub fn opened(&mut self, state: &AppState) {
        self.reload(state);
    }

    fn reload(&mut self, state: &AppState) {
        self.applied = backend::overlay_settings();
        if !self.applied.animation.reduced_motion && state.system_reduces_motion() {
            self.applied.animation.reduced_motion = true;
        }
        self.draft = self.applied.clone();
        self.system_fonts = backend::system_families();
        self.stamp = backend::overlay_settings_stamp();
        self.status = None;
        self.script_status = None;
        self.dirty = false;
        self.expanded_color = None;
    }

    pub fn sync(&mut self) {
        if self.dirty {
            return;
        }
        let stamp = backend::overlay_settings_stamp();
        if stamp.is_some() && stamp != self.stamp {
            self.applied = backend::overlay_settings();
            self.draft = self.applied.clone();
            self.stamp = stamp;
            self.status = Some("Reloaded changes made inside the overlay.".to_owned());
        }
    }

    fn touched(&mut self) {
        self.dirty = true;
        self.status = None;
    }

    pub fn update(&mut self, state: &AppState, message: OverlayMessage) -> Task<Message> {
        match message {
            OverlayMessage::Preset(preset) => {
                self.draft.theme = preset_theme(state, preset, &self.draft.theme);
                self.touched();
            }
            OverlayMessage::ColorEdited(slot, value) => {
                slot.set(&mut self.draft.theme, value);
                self.draft.theme.preset = ThemePreset::Custom;
                self.touched();
            }
            OverlayMessage::ColorChannel(slot, channel, delta) => {
                adjust_channel(&mut self.draft.theme, slot, channel, delta);
                self.draft.theme.preset = ThemePreset::Custom;
                self.touched();
            }
            OverlayMessage::ExpandedColor(slot) => {
                self.expanded_color = if self.expanded_color == slot {
                    None
                } else {
                    slot
                };
            }
            OverlayMessage::PanelOpacity(value) => {
                self.draft.appearance.opacity = value;
                self.touched();
            }
            OverlayMessage::PanelRadius(value) => {
                self.draft.appearance.corner_radius = value;
                self.touched();
            }
            OverlayMessage::BorderWidth(value) => {
                self.draft.appearance.border_width = value;
                self.touched();
            }
            OverlayMessage::BorderOpacity(value) => {
                self.draft.appearance.border_opacity = value;
                self.touched();
            }
            OverlayMessage::TextScale(value) => {
                self.draft.appearance.text_scale = value;
                self.touched();
            }
            OverlayMessage::HeaderHeight(value) => {
                self.draft.appearance.header_height = value;
                self.touched();
            }
            OverlayMessage::Acrylic(on) => {
                self.draft.appearance.acrylic = on;
                self.touched();
            }
            OverlayMessage::Shadow(on) => {
                self.draft.appearance.shadow = on;
                self.touched();
            }
            OverlayMessage::BlurIntensity(value) => {
                self.draft.appearance.blur_intensity = value / 100.0;
                self.touched();
            }
            OverlayMessage::FontFamily(family) => {
                self.draft.appearance.font_family = family;
                self.touched();
            }
            OverlayMessage::DockOpacity(value) => {
                self.draft.dock.opacity = value;
                self.touched();
            }
            OverlayMessage::DockScale(value) => {
                self.draft.dock.scale = value;
                self.touched();
            }
            OverlayMessage::DockRadius(value) => {
                self.draft.dock.radius = value;
                self.touched();
            }
            OverlayMessage::DockPosition(position) => {
                self.draft.dock.position = position;
                self.touched();
            }
            OverlayMessage::DockAnimation(animation) => {
                self.draft.animation.dock = animation;
                self.touched();
            }
            OverlayMessage::DockWidth(value) => {
                self.draft.dock.width = value;
                self.touched();
            }
            OverlayMessage::DockHeight(value) => {
                self.draft.dock.height = value;
                self.touched();
            }
            OverlayMessage::DockIconSize(value) => {
                self.draft.dock.icon_size = value;
                self.touched();
            }
            OverlayMessage::DockSpacing(value) => {
                self.draft.dock.spacing = value;
                self.touched();
            }
            OverlayMessage::Animations(on) => {
                self.draft.animation.enabled = on;
                self.draft.appearance.animations = on;
                self.touched();
            }
            OverlayMessage::OpenStyle(style) => {
                self.draft.animation.open = style;
                self.touched();
            }
            OverlayMessage::CloseStyle(style) => {
                self.draft.animation.close = style;
                self.touched();
            }
            OverlayMessage::Duration(value) => {
                self.draft.animation.duration_ms = value;
                self.touched();
            }
            OverlayMessage::Easing(easing) => {
                self.draft.animation.easing = easing;
                self.touched();
            }
            OverlayMessage::Stagger(on) => {
                self.draft.animation.stagger = on;
                self.touched();
            }
            OverlayMessage::StaggerDelay(value) => {
                self.draft.animation.stagger_ms = value;
                self.touched();
            }
            OverlayMessage::ReducedMotion(on) => {
                self.draft.animation.reduced_motion = on;
                self.touched();
            }
            OverlayMessage::Hover(on) => {
                self.draft.animation.hover = on;
                self.touched();
            }
            OverlayMessage::HoverButtons(on) => {
                self.draft.animation.hover_buttons = on;
                self.touched();
            }
            OverlayMessage::HoverDock(on) => {
                self.draft.animation.hover_dock = on;
                self.touched();
            }
            OverlayMessage::HoverNotifications(on) => {
                self.draft.animation.hover_notifications = on;
                self.touched();
            }
            OverlayMessage::HoverIntensity(value) => {
                self.draft.animation.hover_intensity = value / 100.0;
                self.touched();
            }
            OverlayMessage::ToastOpacity(value) => {
                self.draft.toast.opacity = value;
                self.touched();
            }
            OverlayMessage::ToastScale(value) => {
                self.draft.toast.scale = value;
                self.touched();
            }
            OverlayMessage::ToastDuration(value) => {
                self.draft.toast.duration_seconds = value;
                self.touched();
            }
            OverlayMessage::ToastAnimation(animation) => {
                self.draft.toast.animation = animation;
                self.touched();
            }
            OverlayMessage::Apply => {
                self.apply();
            }
            OverlayMessage::Cancel => {
                self.draft = self.applied.clone();
                self.dirty = false;
                self.status = Some("Discarded the unsaved overlay changes.".to_owned());
            }
            OverlayMessage::Reset => {
                let defaults = OverlaySettings::default();
                self.draft.appearance = defaults.appearance;
                self.draft.theme = defaults.theme;
                self.draft.animation = defaults.animation;
                self.draft.dock = defaults.dock;
                self.draft.toast = defaults.toast;
                self.touched();
            }
            OverlayMessage::ResetTheme => {
                self.draft.theme = ThemeSettings::default();
                self.touched();
            }
            OverlayMessage::ResetAnimations => {
                self.draft.animation = AnimationSettings::default();
                self.touched();
            }
            OverlayMessage::Import => {
                return file_dialog::pick_file("Import an overlay theme", &["toml"]).map(|path| {
                    Message::Settings(SettingsMessage::Overlay(OverlayMessage::ImportPath(path)))
                });
            }
            OverlayMessage::Export => {
                return file_dialog::save_file("Export overlay theme", "quadra-overlay-theme.toml")
                    .map(|path| {
                        Message::Settings(SettingsMessage::Overlay(OverlayMessage::ExportPath(
                            path,
                        )))
                    });
            }
            OverlayMessage::ImportPath(path) => {
                if let Some(path) = path {
                    match backend::read_overlay_theme(&path) {
                        Ok(theme) => {
                            theme.apply_to(&mut self.draft);
                            self.dirty = true;
                            self.status = Some(format!(
                                "Imported {}. Apply to send it to the overlay.",
                                path.file_name().map_or_else(
                                    || "theme".to_owned(),
                                    |name| name.to_string_lossy().into_owned()
                                )
                            ));
                        }
                        Err(error) => self.status = Some(error),
                    }
                }
            }
            OverlayMessage::ExportPath(path) => {
                if let Some(path) = path {
                    let mut settings = self.draft.clone();
                    settings.migrate();
                    let export = OverlayThemeExport::from_settings(&settings);
                    match backend::export_overlay_theme(&path, &export) {
                        Ok(()) => {
                            self.status = Some(format!("Theme exported to {}.", path.display()))
                        }
                        Err(error) => self.status = Some(error),
                    }
                }
            }
            OverlayMessage::Preview => {
                self.apply();
                match backend::preview_overlay() {
                    Ok("preview") => {
                        self.status =
                            Some("The overlay preview is opening with sample data.".to_owned())
                    }
                    Ok(_) => {
                        self.status = Some(
                            "The live overlay is showing. Close it to open a sample-data preview."
                                .to_owned(),
                        )
                    }
                    Err(error) => self.status = Some(error),
                }
            }
            OverlayMessage::ShowOverlay => {
                self.apply();
                backend::open_overlay();
                self.status = Some("Opening the Quadra overlay.".to_owned());
            }
            OverlayMessage::InstallScript => match backend::install_overlay_kwin_script() {
                Ok(path) => {
                    self.script_status = Some(format!(
                        "Installed to {}. Enable Quadra Overlay in System Settings → KWin Scripts.",
                        path.display()
                    ));
                }
                Err(error) => self.script_status = Some(error),
            },
            OverlayMessage::Reload => {
                if self.dirty {
                    self.status = Some("Apply or cancel your changes before reloading.".to_owned());
                } else {
                    self.reload(state);
                    self.status = Some("Reloaded the overlay settings file.".to_owned());
                }
            }
        }
        Task::none()
    }

    fn apply(&mut self) {
        let running = backend::overlay_running();
        let mut settings = self.draft.clone();
        settings.migrate();
        match backend::apply_overlay_settings(&settings) {
            Ok(()) => {
                self.applied = settings.clone();
                self.draft = settings;
                self.dirty = false;
                self.stamp = backend::overlay_settings_stamp();
                self.status = Some(if running {
                    "Applied to the overlay and saved.".to_owned()
                } else {
                    "Saved. The overlay will use these settings when it opens.".to_owned()
                });
            }
            Err(error) => self.status = Some(error),
        }
    }

    pub fn sections<'a>(&'a self, state: &AppState, look: Look) -> Vec<Element<'a, Message>> {
        vec![
            self.desktop_group(look),
            self.theme_group(state, look),
            self.panel_group(look),
            self.text_group(look),
            self.dock_group(look),
            self.animation_group(look),
            self.notification_group(look),
            self.color_group(look),
            self.utility_group(look),
        ]
    }

    fn desktop_group<'a>(&'a self, look: Look) -> Element<'a, Message> {
        let install = crate::components::preferences::push_button(
            look,
            "Install KWin script",
            Emphasis::Normal,
        )
        .on_press(ov(OverlayMessage::InstallScript));
        let note = self.script_status.as_deref().unwrap_or(
            "Uses the overlay shortcut and display saved in the overlay. After installing, enable Quadra Overlay in System Settings → KWin Scripts.",
        );
        preference_group(look)
            .title("Desktop integration")
            .description(
                "The KWin script binds the overlay shortcut, keeps the overlay above Roblox and places it on the selected display.",
            )
            .push(
                preference_row(look, "KWin script")
                    .subtitle("Install or update the desktop helper from this app")
                    .suffix(install),
            )
            .push(crate::components::preferences::caption(look, note))
            .into()
    }

    fn theme_group<'a>(&'a self, state: &AppState, look: Look) -> Element<'a, Message> {
        let chosen = self.draft.theme.preset;
        let cards = ThemePreset::ALL.into_iter().map(|preset| {
            let is_chosen = preset == chosen;
            let preview_theme = preset_theme(state, preset, &self.draft.theme);
            let preview = mini_preview(&preview_theme, &self.draft.appearance, look);
            picker_card(
                look,
                Card {
                    preview,
                    preview_height: CARD_HEIGHT,
                    preview_background: Background::Color(Color::from_rgb(0.08, 0.09, 0.11)),
                    label: if preset == ThemePreset::FollowQuadra {
                        "Follow Quadra theme".to_owned()
                    } else {
                        preset.label().to_owned()
                    },
                    is_chosen,
                    on_press: ov(OverlayMessage::Preset(preset)),
                    trailing: None,
                },
            )
        });
        let gallery = picker_grid(cards, 3);
        let preview = live_preview(&self.draft, look);
        let status = match &self.status {
            Some(status) => status.as_str(),
            None if self.dirty => "Unsaved changes. Apply to update the overlay.",
            None => "The overlay uses the applied settings.",
        };
        let controls = column![
            row![
                crate::components::preferences::push_button(look, "Apply", Emphasis::Suggested)
                    .on_press(ov(OverlayMessage::Apply)),
                crate::components::preferences::push_button(look, "Cancel", Emphasis::Normal)
                    .on_press(ov(OverlayMessage::Cancel)),
                crate::components::preferences::push_button(
                    look,
                    "Reset appearance",
                    Emphasis::Normal
                )
                .on_press(ov(OverlayMessage::Reset)),
            ]
            .spacing(8),
            crate::components::preferences::caption(look, status),
        ]
        .spacing(7);

        preference_group(look)
            .title("Overlay Appearance")
            .description(
                "Themes, panel styling and animation for the in-game overlay. These settings are separate from Quadra's own theme.",
            )
            .push(gallery)
            .push(preview)
            .push(controls)
            .into()
    }

    fn panel_group<'a>(&'a self, look: Look) -> Element<'a, Message> {
        let appearance = &self.draft.appearance;
        let group = preference_group(look)
            .title("Panels")
            .description("Panel transparency, shape and spacing. The game remains visible behind the panels.")
            .push(number_row(
                look,
                "Opacity",
                "Lower values show more of the game",
                appearance.opacity * 100.0,NumberLimits { step: 2.0, low: 35.0, high: 100.0 },
                |value| format!("{value:.0}%"),
                |value| OverlayMessage::PanelOpacity(value / 100.0),
            ))
            .push(number_row(
                look,
                "Corner radius",
                "Rounded panel corners",
                appearance.corner_radius,NumberLimits { step: 1.0, low: 0.0, high: 20.0 },
                |value| format!("{value:.0} px"),
                OverlayMessage::PanelRadius,
            ))
            .push(number_row(
                look,
                "Border thickness",
                "0 hides the panel border",
                appearance.border_width,NumberLimits { step: 1.0, low: 0.0, high: 4.0 },
                |value| format!("{value:.0} px"),
                OverlayMessage::BorderWidth,
            ))
            .push(number_row(
                look,
                "Border opacity",
                "How strongly the border shows against the game",
                appearance.border_opacity * 100.0,NumberLimits { step: 5.0, low: 0.0, high: 100.0 },
                |value| format!("{value:.0}%"),
                |value| OverlayMessage::BorderOpacity(value / 100.0),
            ))
            .push(number_row(
                look,
                "Header height",
                "The title row at the top of each panel",
                appearance.header_height,NumberLimits { step: 2.0, low: 22.0, high: 56.0 },
                |value| format!("{value:.0} px"),
                OverlayMessage::HeaderHeight,
            ))
            .push(
                preference_row(look, "Acrylic gradient")
                    .subtitle("A soft translucent gradient instead of a flat panel")
                    .suffix(switch(look, appearance.acrylic, true, |on| {
                        ov(OverlayMessage::Acrylic(on))
                    })),
            )
            .push(
                preference_row(look, "Panel shadow")
                    .subtitle("A soft drop shadow lifts panels off the game")
                    .suffix(switch(look, appearance.shadow, true, |on| {
                        ov(OverlayMessage::Shadow(on))
                    })),
            )
            .push(number_row(
                look,
                "Acrylic blur intensity",
                "Softens the translucent panel wash. KWin controls real backdrop blur on or off.",
                appearance.blur_intensity * 100.0,NumberLimits { step: 5.0, low: 0.0, high: 100.0 },
                |value| format!("{value:.0}%"),
                |value| OverlayMessage::BlurIntensity(value / 100.0),
            ));
        group.into()
    }

    fn text_group<'a>(&'a self, look: Look) -> Element<'a, Message> {
        let appearance = &self.draft.appearance;
        let family = &appearance.font_family;
        let installed = family.is_empty()
            || self
                .system_fonts
                .iter()
                .any(|name| name.eq_ignore_ascii_case(family));
        let selected = if family.is_empty() {
            BUNDLED_FONT.to_owned()
        } else {
            self.system_fonts
                .iter()
                .find(|name| name.eq_ignore_ascii_case(family))
                .cloned()
                .unwrap_or_else(|| family.clone())
        };
        let mut options = vec![BUNDLED_FONT.to_owned()];
        options.extend(self.system_fonts.iter().cloned());
        if !family.is_empty() && !installed {
            options.push(family.clone());
        }
        let picker = pick_list(options, Some(selected), move |choice| {
            let family = if choice == BUNDLED_FONT {
                String::new()
            } else {
                choice
            };
            ov(OverlayMessage::FontFamily(family))
        })
        .font(look.font)
        .text_size(look.sized(13.0))
        .style(style::choice(look))
        .menu_style(style::menu(look));
        let note = if family.is_empty() {
            "Inter is bundled with the overlay and is always available."
        } else if installed {
            "The overlay uses this system font directly and falls back for missing glyphs."
        } else {
            "This font isn't installed, so the overlay falls back to Inter."
        };
        preference_group(look)
            .title("Text")
            .description("Type used by panels, the dock and notifications.")
            .push(
                preference_row(look, "System font")
                    .subtitle(note)
                    .suffix(picker),
            )
            .push(number_row(
                look,
                "Text scale",
                "Scales labels, icons and controls inside the overlay",
                appearance.text_scale * 100.0,
                NumberLimits {
                    step: 5.0,
                    low: 85.0,
                    high: 125.0,
                },
                |value| format!("{value:.0}%"),
                |value| OverlayMessage::TextScale(value / 100.0),
            ))
            .into()
    }

    fn dock_group<'a>(&'a self, look: Look) -> Element<'a, Message> {
        let dock = &self.draft.dock;
        preference_group(look)
            .title("Bottom dock")
            .description("The player bar at the bottom of the overlay.")
            .push(number_row(
                look,
                "Dock opacity",
                "Keep the game visible behind the dock",
                dock.opacity * 100.0,
                NumberLimits {
                    step: 2.0,
                    low: 20.0,
                    high: 100.0,
                },
                |value| format!("{value:.0}%"),
                |value| OverlayMessage::DockOpacity(value / 100.0),
            ))
            .push(number_row(
                look,
                "Dock scale",
                "Makes the whole dock larger or smaller",
                dock.scale * 100.0,
                NumberLimits {
                    step: 5.0,
                    low: 75.0,
                    high: 130.0,
                },
                |value| format!("{value:.0}%"),
                |value| OverlayMessage::DockScale(value / 100.0),
            ))
            .push(number_row(
                look,
                "Dock width",
                "Sets the dock width; Auto fits the dock's contents",
                dock.width,
                NumberLimits {
                    step: 25.0,
                    low: 0.0,
                    high: 1200.0,
                },
                |value| {
                    if value < 1.0 {
                        "Auto".to_owned()
                    } else {
                        format!("{value:.0} px")
                    }
                },
                OverlayMessage::DockWidth,
            ))
            .push(number_row(
                look,
                "Dock height",
                "Sets the dock height; Auto fits the dock's contents",
                dock.height,
                NumberLimits {
                    step: 2.0,
                    low: 0.0,
                    high: 120.0,
                },
                |value| {
                    if value < 1.0 {
                        "Auto".to_owned()
                    } else {
                        format!("{value:.0} px")
                    }
                },
                OverlayMessage::DockHeight,
            ))
            .push(number_row(
                look,
                "Dock icon size",
                "Avatars, place art and dock action buttons",
                dock.icon_size,
                NumberLimits {
                    step: 1.0,
                    low: 18.0,
                    high: 40.0,
                },
                |value| format!("{value:.0} px"),
                OverlayMessage::DockIconSize,
            ))
            .push(number_row(
                look,
                "Dock spacing",
                "Gap between dock sections",
                dock.spacing,
                NumberLimits {
                    step: 1.0,
                    low: 2.0,
                    high: 24.0,
                },
                |value| format!("{value:.0} px"),
                OverlayMessage::DockSpacing,
            ))
            .push(number_row(
                look,
                "Corner radius",
                "A pill-shaped dock is the default",
                if dock.radius >= 100.0 {
                    0.0
                } else {
                    dock.radius
                },
                NumberLimits {
                    step: 4.0,
                    low: 0.0,
                    high: 40.0,
                },
                |value| {
                    if self.draft.dock.radius >= 100.0 {
                        "Pill".to_owned()
                    } else {
                        format!("{value:.0} px")
                    }
                },
                |value| {
                    if self.draft.dock.radius >= 100.0 && value <= 0.0 {
                        OverlayMessage::DockRadius(12.0)
                    } else {
                        OverlayMessage::DockRadius(value)
                    }
                },
            ))
            .push(choice_row(
                look,
                "Dock position",
                "Where the dock sits on the screen",
                vec!["Bottom", "Top"],
                if dock.position == DockPosition::Top {
                    1
                } else {
                    0
                },
                |index| {
                    OverlayMessage::DockPosition(if index == 0 {
                        DockPosition::Bottom
                    } else {
                        DockPosition::Top
                    })
                },
            ))
            .push(choice_row(
                look,
                "Dock animation",
                "How the dock appears and disappears",
                DockAnimation::ALL
                    .iter()
                    .map(|value| value.label())
                    .collect(),
                DockAnimation::ALL
                    .iter()
                    .position(|value| *value == self.draft.animation.dock)
                    .unwrap_or(0),
                |index| OverlayMessage::DockAnimation(DockAnimation::ALL[index]),
            ))
            .into()
    }

    fn animation_group<'a>(&'a self, look: Look) -> Element<'a, Message> {
        let animation = &self.draft.animation;
        preference_group(look)
            .title("Animations")
            .description("Smooth motion when the overlay opens and closes. Animation runs only while it is visible.")
            .push(
                preference_row(look, "Enable overlay animations")
                    .subtitle(if animation.reduced_motion {
                        "Reduced motion is on, so motion is disabled"
                    } else {
                        "Panels and the dock animate into place"
                    })
                    .suffix(switch(look, animation.enabled, true, |on| {
                        ov(OverlayMessage::Animations(on))
                    })),
            )
            .push(choice_row(
                look,
                "Opening style",
                "Choose how the overlay enters and leaves the screen",
                AnimationStyle::ALL
                    .iter()
                    .map(|style| style.label())
                    .collect(),
                AnimationStyle::ALL
                    .iter()
                    .position(|style| *style == animation.open)
                    .unwrap_or(7),
                |index| OverlayMessage::OpenStyle(AnimationStyle::ALL[index]),
            ))
            .push(choice_row(
                look,
                "Closing style",
                "How panels leave when the overlay closes",
                AnimationStyle::ALL
                    .iter()
                    .map(|style| style.label())
                    .collect(),
                AnimationStyle::ALL
                    .iter()
                    .position(|style| *style == animation.close)
                    .unwrap_or(7),
                |index| OverlayMessage::CloseStyle(AnimationStyle::ALL[index]),
            ))
            .push(number_row(
                look,
                "Duration",
                "Suggested: 120, 180, 240, 320 or 450 ms",
                animation.duration_ms as f32,NumberLimits { step: 20.0, low: 40.0, high: 900.0 },
                |value| format!("{value:.0} ms"),
                |value| OverlayMessage::Duration(value.round() as u32),
            ))
            .push(choice_row(
                look,
                "Easing",
                "How quickly the motion starts and settles",
                Easing::ALL.iter().map(|easing| easing.label()).collect(),
                Easing::ALL
                    .iter()
                    .position(|easing| *easing == animation.easing)
                    .unwrap_or(1),
                |index| OverlayMessage::Easing(Easing::ALL[index]),
            ))
            .push(
                preference_row(look, "Staggered panels")
                    .subtitle("Panels follow one another instead of appearing together")
                    .suffix(switch(look, animation.stagger, true, |on| {
                        ov(OverlayMessage::Stagger(on))
                    })),
            )
            .push(number_row(
                look,
                "Stagger delay",
                "A small delay between each panel and the dock",
                animation.stagger_ms as f32,NumberLimits { step: 5.0, low: 0.0, high: 120.0 },
                |value| format!("{value:.0} ms"),
                |value| OverlayMessage::StaggerDelay(value.round() as u32),
            ))
            .push(
                preference_row(look, "Reduced motion")
                    .subtitle("Disable nonessential motion, including panel and dock animations")
                    .suffix(switch(look, animation.reduced_motion, true, |on| {
                        ov(OverlayMessage::ReducedMotion(on))
                    })),
            )
            .push(
                preference_row(look, "Hover effects")
                    .subtitle("Highlight controls under the pointer")
                    .suffix(switch(look, animation.hover, true, |on| {
                        ov(OverlayMessage::Hover(on))
                    })),
            )
            .push(
                preference_row(look, "Buttons and controls")
                    .subtitle("Panel buttons, tabs and segmented choices")
                    .suffix(switch(look, animation.hover_buttons, true, |on| {
                        ov(OverlayMessage::HoverButtons(on))
                    })),
            )
            .push(
                preference_row(look, "Dock controls")
                    .subtitle("Dock actions highlight independently")
                    .suffix(switch(look, animation.hover_dock, true, |on| {
                        ov(OverlayMessage::HoverDock(on))
                    })),
            )
            .push(
                preference_row(look, "Notification actions")
                    .subtitle("Close buttons on toasts")
                    .suffix(switch(look, animation.hover_notifications, true, |on| {
                        ov(OverlayMessage::HoverNotifications(on))
                    })),
            )
            .push(number_row(
                look,
                "Hover strength",
                "How strongly hover highlights tint the control",
                animation.hover_intensity * 100.0,NumberLimits { step: 5.0, low: 0.0, high: 150.0 },
                |value| format!("{value:.0}%"),
                |value| OverlayMessage::HoverIntensity(value / 100.0),
            ))
            .into()
    }

    fn notification_group<'a>(&'a self, look: Look) -> Element<'a, Message> {
        let toast = &self.draft.toast;
        preference_group(look)
            .title("Notifications")
            .description("Toasts shown inside the overlay for server changes, friends and hints.")
            .push(number_row(
                look,
                "Notification opacity",
                "Background transparency of each toast",
                toast.opacity * 100.0,
                NumberLimits {
                    step: 2.0,
                    low: 35.0,
                    high: 100.0,
                },
                |value| format!("{value:.0}%"),
                |value| OverlayMessage::ToastOpacity(value / 100.0),
            ))
            .push(choice_row(
                look,
                "Notification animation",
                "How toasts enter and leave",
                ToastAnimation::ALL
                    .iter()
                    .map(|animation| animation.label())
                    .collect(),
                ToastAnimation::ALL
                    .iter()
                    .position(|animation| *animation == toast.animation)
                    .unwrap_or(0),
                |index| OverlayMessage::ToastAnimation(ToastAnimation::ALL[index]),
            ))
            .push(number_row(
                look,
                "Notification size",
                "Scale of the toast card",
                toast.scale * 100.0,
                NumberLimits {
                    step: 5.0,
                    low: 80.0,
                    high: 140.0,
                },
                |value| format!("{value:.0}%"),
                |value| OverlayMessage::ToastScale(value / 100.0),
            ))
            .push(number_row(
                look,
                "Notification duration",
                "How long each toast stays visible",
                toast.duration_seconds as f32,
                NumberLimits {
                    step: 1.0,
                    low: 3.0,
                    high: 15.0,
                },
                |value| format!("{value:.0} s"),
                |value| OverlayMessage::ToastDuration(value.round() as u32),
            ))
            .into()
    }

    fn color_group<'a>(&'a self, look: Look) -> Element<'a, Message> {
        let mut group = preference_group(look).title("Custom colours").description(
            "Leave a preset selected by editing a value below. Colours use #rrggbb or #rrggbbaa.",
        );
        for slot in ColorSlot::ALL {
            group = group.push(self.color_row(slot, look));
        }
        group
            .push(
                row![
                    crate::components::preferences::push_button(
                        look,
                        "Reset theme",
                        Emphasis::Normal
                    )
                    .on_press(ov(OverlayMessage::ResetTheme)),
                    crate::components::preferences::push_button(
                        look,
                        "Reset animations",
                        Emphasis::Normal
                    )
                    .on_press(ov(OverlayMessage::ResetAnimations)),
                ]
                .spacing(8),
            )
            .into()
    }

    fn color_row<'a>(&'a self, slot: ColorSlot, look: Look) -> Element<'a, Message> {
        let value = slot.get(&self.draft.theme);
        let parsed = parse_color(value);
        let swatch =
            container(Space::new().width(SWATCH).height(SWATCH)).style(move |_| container::Style {
                background: Some(Background::Color(parsed.unwrap_or(Color::TRANSPARENT))),
                border: Border {
                    color: look.strong_border,
                    width: 1.0,
                    radius: (SWATCH / 2.0).into(),
                },
                ..container::Style::default()
            });
        let input = text_input("#rrggbb", value)
            .font(look.mono)
            .size(look.sized(12.0))
            .width(COLOR_INPUT)
            .padding([5, 8])
            .style(style::input(look, parsed.is_some()))
            .on_input(move |text| ov(OverlayMessage::ColorEdited(slot, text)));
        let expanded = self.expanded_color == Some(slot);
        let edit = icon_button(
            look,
            if expanded {
                Symbol::Collapse
            } else {
                Symbol::Expand
            },
            "Adjust this colour with sliders",
            Some(ov(OverlayMessage::ExpandedColor(Some(slot)))),
        );
        let base = preference_row(look, slot.label()).suffix(
            row![swatch, input, edit]
                .spacing(7)
                .align_y(Alignment::Center),
        );
        if !expanded {
            return base.into();
        }
        let editor = color_editor(slot, &self.draft.theme, look);
        column![base, editor].spacing(4).into()
    }

    fn utility_group<'a>(&'a self, look: Look) -> Element<'a, Message> {
        let buttons = row![
            crate::components::preferences::push_button(
                look,
                "Preview overlay",
                Emphasis::Suggested
            )
            .on_press(ov(OverlayMessage::Preview)),
            crate::components::preferences::push_button(look, "Show overlay", Emphasis::Normal)
                .on_press(ov(OverlayMessage::ShowOverlay)),
            crate::components::preferences::push_button(look, "Import theme", Emphasis::Normal)
                .on_press(ov(OverlayMessage::Import)),
            crate::components::preferences::push_button(look, "Export theme", Emphasis::Normal)
                .on_press(ov(OverlayMessage::Export)),
            crate::components::preferences::push_button(look, "Reload from file", Emphasis::Flat)
                .on_press(ov(OverlayMessage::Reload)),
        ]
        .spacing(8)
        .wrap();
        let note = if let Some(status) = &self.status {
            status.as_str()
        } else {
            "Theme exports contain appearance and animation settings only, never account or session data."
        };
        preference_group(look)
            .title("Theme files")
            .description("Preview without Roblox, or move appearance settings between computers.")
            .push(buttons)
            .push(crate::components::preferences::caption(look, note))
            .into()
    }
}

fn ov(message: OverlayMessage) -> Message {
    Message::Settings(SettingsMessage::Overlay(message))
}

fn preset_theme(state: &AppState, preset: ThemePreset, current: &ThemeSettings) -> ThemeSettings {
    if preset == ThemePreset::Custom {
        let mut theme = current.clone();
        theme.preset = ThemePreset::Custom;
        return theme;
    }
    if preset == ThemePreset::Roblox {
        return overlay_config::roblox::theme();
    }
    let Some(look) = preset_look(state, preset) else {
        return current.clone();
    };
    let mut theme = ThemeSettings::default();
    apply_look(&mut theme, look, preset);
    theme
}

fn preset_look(state: &AppState, preset: ThemePreset) -> Option<Look> {
    let theme = match preset {
        ThemePreset::FollowQuadra => return Some(Look::of(state)),
        ThemePreset::Dark => Theme::GridDark,
        ThemePreset::Light => Theme::GridLight,
        ThemePreset::Monochrome => Theme::Monochrome,
        ThemePreset::Aurora => Theme::Aurora,
        ThemePreset::Ember => Theme::Ember,
        ThemePreset::Paper => Theme::Paper,
        ThemePreset::Phosphor => Theme::Phosphor,
        ThemePreset::Prism => Theme::Prism,
        ThemePreset::Roblox | ThemePreset::Custom => return None,
    };
    Some(Look::for_theme(theme))
}

fn apply_look(theme: &mut ThemeSettings, look: Look, preset: ThemePreset) {
    theme.preset = preset;
    theme.panel = hex_alpha(look.window);
    theme.card = hex_alpha(look.card);
    theme.border = hex_alpha(look.border);
    theme.text = hex_alpha(look.text);
    theme.secondary_text = hex_alpha(look.dimmed);
    theme.accent = hex_alpha(look.accent);
    theme.button = hex_alpha(look.raised);
    theme.button_hover = hex_alpha(look.hovered);
    theme.dock = hex_alpha(look.dialog);
    theme.notification = hex_alpha(look.dialog);
    theme.shadow = "#000000".to_owned();
}

fn hex_alpha(color: Color) -> String {
    let [red, green, blue, alpha] = color.into_rgba8();
    if alpha == 255 {
        format!("#{red:02x}{green:02x}{blue:02x}")
    } else {
        format!("#{red:02x}{green:02x}{blue:02x}{alpha:02x}")
    }
}

fn color_of(value: &str, fallback: Color) -> Color {
    parse_color(value).unwrap_or(fallback)
}

fn mini_preview<'a>(
    theme: &ThemeSettings,
    appearance: &Appearance,
    look: Look,
) -> Element<'a, Message> {
    if theme.preset == ThemePreset::Roblox {
        return roblox_preview(theme, look);
    }
    let panel = color_of(&theme.panel, look.window);
    let card = color_of(&theme.card, look.card);
    let border = color_of(&theme.border, look.border);
    let text_color = color_of(&theme.text, look.text);
    let accent = color_of(&theme.accent, look.accent);
    let dock = color_of(&theme.dock, look.dialog);
    let radius = appearance.corner_radius * 0.7;
    let line = |width: f32, color: Color| {
        container(Space::new().width(width).height(3.0)).style(move |_| container::Style {
            background: Some(Background::Color(color)),
            border: Border {
                radius: 2.0.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
    };
    let body = row![
        container(
            column![
                line(34.0, text_color),
                line(
                    54.0,
                    Color {
                        a: 0.45,
                        ..text_color
                    }
                ),
                line(
                    44.0,
                    Color {
                        a: 0.28,
                        ..text_color
                    }
                ),
                Space::new().height(Length::Fill),
                line(22.0, accent),
            ]
            .spacing(5)
            .padding(8),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(card)),
            border: Border {
                color: border,
                width: 1.0,
                radius: radius.into(),
            },
            ..container::Style::default()
        }),
        container(
            column![
                line(40.0, text_color),
                line(
                    30.0,
                    Color {
                        a: 0.4,
                        ..text_color
                    }
                ),
                Space::new().height(Length::Fill),
                container(Space::new().width(16.0).height(16.0)).style(move |_| {
                    container::Style {
                        background: Some(Background::Color(accent)),
                        border: Border {
                            radius: 8.0.into(),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    }
                }),
            ]
            .spacing(5)
            .padding(8),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(card)),
            border: Border {
                color: border,
                width: 1.0,
                radius: radius.into(),
            },
            ..container::Style::default()
        }),
    ]
    .spacing(6)
    .padding(7)
    .height(Length::Fill);
    let dock = container(
        row![
            container(Space::new().width(13.0).height(13.0)).style(move |_| container::Style {
                background: Some(Background::Color(Color {
                    a: 0.22,
                    ..text_color
                })),
                border: Border {
                    radius: 7.0.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            }),
            line(
                26.0,
                Color {
                    a: 0.5,
                    ..text_color
                }
            ),
            Space::new().width(Length::Fill),
            container(Space::new().width(18.0).height(7.0)).style(move |_| container::Style {
                background: Some(Background::Color(accent)),
                border: Border {
                    radius: 4.0.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            }),
        ]
        .spacing(5)
        .padding(6)
        .align_y(Alignment::Center),
    )
    .style(move |_| container::Style {
        background: Some(Background::Color(dock)),
        border: Border {
            color: border,
            width: 1.0,
            radius: 12.0.into(),
        },
        ..container::Style::default()
    });
    container(column![body, dock].spacing(6).padding(7))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(panel)),
            border: Border {
                color: border,
                width: 1.0,
                radius: (radius / 0.7).into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn roblox_preview<'a>(theme: &ThemeSettings, look: Look) -> Element<'a, Message> {
    use overlay_config::roblox;

    let panel = color_of(&theme.panel, look.window);
    let card = color_of(&theme.card, look.card);
    let header = color_of(roblox::HEADER, panel);
    let elevated = color_of(roblox::ELEVATED, card);
    let border = color_of(&theme.border, look.border);
    let text_color = color_of(&theme.text, look.text);
    let secondary = color_of(&theme.secondary_text, look.dimmed);
    let disabled = color_of(roblox::TEXT_DISABLED, secondary);
    let accent = color_of(&theme.accent, look.accent);
    let dock = color_of(&theme.dock, look.dialog);
    let shadow = color_of(&theme.shadow, Color::BLACK);
    let radius = roblox::CORNER_RADIUS * 0.7;
    let border_width = roblox::BORDER_WIDTH;
    let line = |width: f32, color: Color| {
        container(Space::new().width(width).height(3.0)).style(move |_| container::Style {
            background: Some(Background::Color(color)),
            border: Border {
                radius: 2.0.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
    };
    let square = |size: f32, color: Color, corner: f32| {
        container(Space::new().width(size).height(size)).style(move |_| container::Style {
            background: Some(Background::Color(color)),
            border: Border {
                radius: corner.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
    };
    let nav = container(
        column![
            line(18.0, accent),
            line(14.0, disabled),
            line(
                16.0,
                Color {
                    a: 0.35,
                    ..text_color
                }
            ),
            Space::new().height(Length::Fill),
            square(
                11.0,
                Color {
                    a: 0.22,
                    ..text_color
                },
                6.0
            ),
        ]
        .spacing(roblox::SPACING * 0.75)
        .padding(roblox::SPACING * 0.75),
    )
    .width(32.0)
    .height(Length::Fill)
    .style(move |_| container::Style {
        background: Some(Background::Color(Color { a: 0.5, ..dock })),
        border: Border {
            color: border,
            width: border_width,
            radius: 6.0.into(),
        },
        ..container::Style::default()
    });
    let title = container(
        row![
            square(12.0, accent, 4.0),
            line(42.0, text_color),
            Space::new().width(Length::Fill),
            line(6.0, secondary),
            line(6.0, secondary),
        ]
        .spacing(5)
        .align_y(Alignment::Center),
    )
    .padding([4, 6])
    .style(move |_| container::Style {
        background: Some(Background::Color(header)),
        border: Border {
            radius: 4.0.into(),
            ..Border::default()
        },
        ..container::Style::default()
    });
    let content = column![
        container(
            column![
                line(56.0, text_color),
                line(
                    38.0,
                    Color {
                        a: 0.45,
                        ..text_color
                    }
                ),
                Space::new().height(Length::Fill),
                container(Space::new().width(22.0).height(6.0)).style(move |_| {
                    container::Style {
                        background: Some(Background::Color(accent)),
                        border: Border {
                            radius: 3.0.into(),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    }
                }),
            ]
            .spacing(roblox::SPACING * 0.625)
            .padding(roblox::SPACING),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(card)),
            border: Border {
                color: border,
                width: border_width,
                radius: radius.into(),
            },
            shadow: Shadow {
                color: Color { a: 0.32, ..shadow },
                offset: Vector::new(0.0, roblox::ELEVATION),
                blur_radius: roblox::ELEVATION * 3.0,
            },
            ..container::Style::default()
        }),
        row![
            container(line(24.0, secondary))
                .width(Length::Fill)
                .padding(roblox::SPACING * 0.75)
                .style(move |_| container::Style {
                    background: Some(Background::Color(elevated)),
                    border: Border {
                        color: border,
                        width: border_width,
                        radius: radius.into(),
                    },
                    ..container::Style::default()
                }),
            container(line(24.0, secondary))
                .width(Length::Fill)
                .padding(roblox::SPACING * 0.75)
                .style(move |_| container::Style {
                    background: Some(Background::Color(elevated)),
                    border: Border {
                        color: border,
                        width: border_width,
                        radius: radius.into(),
                    },
                    ..container::Style::default()
                }),
        ]
        .spacing(roblox::SPACING * 0.625)
        .height(20.0),
    ]
    .spacing(roblox::SPACING * 0.625)
    .height(Length::Fill);
    container(
        column![
            title,
            row![nav, content]
                .spacing(roblox::SPACING * 0.75)
                .height(Length::Fill),
            container(
                row![
                    square(9.0, accent, 5.0),
                    line(28.0, secondary),
                    Space::new().width(Length::Fill),
                    line(16.0, accent),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .padding([3, 6])
            .style(move |_| container::Style {
                background: Some(Background::Color(dock)),
                border: Border {
                    color: border,
                    width: border_width,
                    radius: 10.0.into(),
                },
                ..container::Style::default()
            }),
        ]
        .spacing(roblox::SPACING * 0.5)
        .padding(roblox::SPACING * 0.75),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| container::Style {
        background: Some(Background::Color(panel)),
        border: Border {
            color: border,
            width: border_width,
            radius: (radius + 2.0).into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn live_preview<'a>(settings: &'a OverlaySettings, look: Look) -> Element<'a, Message> {
    let theme = &settings.theme;
    let appearance = &settings.appearance;
    let font = if appearance.font_family.trim().is_empty() {
        Font::with_name("Inter")
    } else {
        Font::with_name(lasting_name(appearance.font_family.trim()))
    };
    let blur = appearance.blur_intensity.clamp(0.0, 1.0);
    let hover_strength = settings.animation.hover_intensity.clamp(0.0, 1.5);
    let dock_icon = settings.dock.icon_size / 28.0;
    let dock_gap = settings.dock.spacing;
    let roblox = theme.preset == ThemePreset::Roblox;
    let panel = color_of(&theme.panel, look.window);
    let card = color_of(&theme.card, look.card);
    let border = color_of(&theme.border, look.border);
    let text_color = color_of(&theme.text, look.text);
    let secondary = color_of(&theme.secondary_text, look.dimmed);
    let header = roblox.then(|| color_of(overlay_config::roblox::HEADER, panel));
    let disabled = if roblox {
        color_of(overlay_config::roblox::TEXT_DISABLED, secondary)
    } else {
        secondary
    };
    let accent = color_of(&theme.accent, look.accent);
    let button_color = if roblox {
        color_of(overlay_config::roblox::ELEVATED, look.raised)
    } else {
        color_of(&theme.button, look.raised)
    };
    let dock_color = color_of(&theme.dock, look.dialog);
    let notification = color_of(&theme.notification, look.dialog);
    let radius = appearance.corner_radius;
    let card_header = move |title: &'static str,
                            detail: &'static str,
                            detail_color: Color|
          -> Element<'a, Message> {
        let content = row![
            text(title).font(font).size(11.0).color(text_color),
            Space::new().width(Length::Fill),
            text(detail).font(font).size(8.0).color(detail_color),
        ]
        .width(Length::Fill);
        match header {
            Some(header) => container(content)
                .width(Length::Fill)
                .padding([4, 7])
                .style(move |_: &iced::Theme| container::Style {
                    background: Some(Background::Color(header)),
                    border: Border {
                        radius: 4.0.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                })
                .into(),
            None => content.into(),
        }
    };
    let panel_card = move || {
        container(
            column![
                card_header("Servers", "LIVE", accent),
                row![
                    container(Space::new().width(24.0).height(24.0)).style(move |_| {
                        container::Style {
                            background: Some(Background::Color(Color {
                                a: 0.18,
                                ..text_color
                            })),
                            border: Border {
                                radius: 5.0.into(),
                                ..Border::default()
                            },
                            ..container::Style::default()
                        }
                    }),
                    column![
                        text("Chicago").font(font).size(10.0).color(text_color),
                        text("12 / 25 players")
                            .font(font)
                            .size(9.0)
                            .color(secondary),
                    ]
                    .spacing(1),
                    Space::new().width(Length::Fill),
                    text("Join").font(font).size(9.0).color(accent),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
                row![
                    container(Space::new().width(24.0).height(24.0)).style(move |_| {
                        container::Style {
                            background: Some(Background::Color(Color {
                                a: 0.10,
                                ..text_color
                            })),
                            border: Border {
                                radius: 5.0.into(),
                                ..Border::default()
                            },
                            ..container::Style::default()
                        }
                    }),
                    column![
                        text("São Paulo").font(font).size(10.0).color(text_color),
                        text("8 / 25 players").font(font).size(9.0).color(secondary),
                    ]
                    .spacing(1),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            ]
            .spacing(8)
            .padding(9)
            .width(Length::Fill),
        )
        .height(Length::Fill)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(card)),
            border: Border {
                color: border,
                width: 1.0,
                radius: (radius - 2.0).max(4.0).into(),
            },
            ..container::Style::default()
        })
    };

    let first = panel_card();
    let second = container(
        column![
            card_header("Games", "Favourites", secondary),
            row![
                button(text("Play").font(font).size(9.0).color(text_color))
                    .padding([4, 9])
                    .style(move |_, _| button::Style {
                        background: Some(Background::Color(button_color)),
                        text_color,
                        border: Border {
                            radius: 4.0.into(),
                            ..Border::default()
                        },
                        ..button::Style::default()
                    }),
                button(text("Details").font(font).size(9.0).color(secondary))
                    .padding([4, 9])
                    .style(move |_, _| button::Style {
                        background: Some(Background::Color(Color {
                            a: 0.10,
                            ..text_color
                        })),
                        text_color: secondary,
                        border: Border {
                            radius: 4.0.into(),
                            ..Border::default()
                        },
                        ..button::Style::default()
                    }),
            ]
            .spacing(5),
            Space::new().height(Length::Fill),
            row![
                text("Ajujutsu Shenanigans")
                    .font(font)
                    .size(10.0)
                    .color(text_color),
                Space::new().width(Length::Fill),
                text("+").font(font).size(13.0).color(accent),
            ],
        ]
        .spacing(8)
        .padding(9)
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| container::Style {
        background: Some(Background::Color(card)),
        border: Border {
            color: border,
            width: 1.0,
            radius: (radius - 2.0).max(4.0).into(),
        },
        ..container::Style::default()
    });

    let panels = row![first, second].spacing(10).height(Length::Fill);
    let panel_surface = container(panels)
        .padding(8)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(preview_panel_background(panel, blur)),
            border: Border {
                color: border,
                width: 1.0,
                radius: radius.into(),
            },
            ..container::Style::default()
        });
    let dock_avatar = 20.0 * dock_icon;
    let dock_button = 22.0 * dock_icon;
    let mut dock_card = container(
        row![
            container(Space::new().width(dock_avatar).height(dock_avatar)).style(move |_| {
                container::Style {
                    background: Some(Background::Color(Color {
                        a: 0.22,
                        ..text_color
                    })),
                    border: Border {
                        radius: (dock_avatar / 2.0).into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }
            }),
            column![
                text("Xaurchark").font(font).size(10.0).color(text_color),
                text("@Xaurchark").font(font).size(8.0).color(secondary),
            ]
            .spacing(0),
            Space::new().width(Length::Fill),
            text("12 / 25").font(font).size(9.0).color(secondary),
            container(Space::new().width(dock_button).height(dock_button)).style(move |_| {
                container::Style {
                    background: Some(Background::Color(Color {
                        a: 0.12,
                        ..text_color
                    })),
                    border: Border {
                        radius: (dock_button / 2.0).into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }
            }),
        ]
        .spacing(dock_gap * 0.7)
        .align_y(Alignment::Center)
        .padding([7, 10]),
    )
    .style(move |_| container::Style {
        background: Some(Background::Color(Color {
            a: settings.dock.opacity,
            ..dock_color
        })),
        border: Border {
            color: border,
            width: 1.0,
            radius: settings.dock.radius.min(60.0).into(),
        },
        ..container::Style::default()
    });
    if settings.dock.width > 0.0 {
        dock_card = dock_card
            .width(Length::Fixed((settings.dock.width * 0.5).min(560.0)))
            .align_x(Alignment::Center);
    }
    if settings.dock.height > 0.0 {
        dock_card = dock_card.height(Length::Fixed(
            (settings.dock.height * 0.7).clamp(28.0, 84.0),
        ));
    }
    let dock = container(dock_card)
        .width(Length::Fill)
        .align_x(Alignment::Center);

    let content = column![
        row![
            text("OVERLAY PREVIEW").font(font).size(8.0).color(accent),
            Space::new().width(Length::Fill),
            text("sample data").font(font).size(8.0).color(secondary),
        ],
        panel_surface,
        dock,
        row![
            text("hover").font(font).size(8.0).color(secondary),
            hover_chip(
                "Buttons",
                settings.animation.hover && settings.animation.hover_buttons,
                hover_strength,
                font,
                text_color,
                disabled,
                border,
            ),
            hover_chip(
                "Dock",
                settings.animation.hover && settings.animation.hover_dock,
                hover_strength,
                font,
                text_color,
                disabled,
                border,
            ),
            hover_chip(
                "Toasts",
                settings.animation.hover && settings.animation.hover_notifications,
                hover_strength,
                font,
                text_color,
                disabled,
                border,
            ),
        ]
        .spacing(4)
        .align_y(Alignment::Center),
    ]
    .spacing(8)
    .padding(12)
    .height(Length::Fill);

    let toast = container(
        column![
            row![
                text("Server joined").font(font).size(9.0).color(accent),
                Space::new().width(Length::Fill),
                text("now").font(font).size(8.0).color(secondary),
            ],
            text("Ajujutsu Shenanigans")
                .font(font)
                .size(11.0)
                .color(text_color),
            text("Chicago · 12 of 25")
                .font(font)
                .size(9.0)
                .color(secondary),
        ]
        .spacing(3)
        .padding(9),
    )
    .width(166)
    .style(move |_| container::Style {
        background: Some(Background::Color(Color {
            a: settings.toast.opacity,
            ..notification
        })),
        border: Border {
            color: border,
            width: 1.0,
            radius: settings.toast.corner_radius.into(),
        },
        ..container::Style::default()
    });
    let toast = container(toast)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: 12.0,
            right: 12.0,
            bottom: 0.0,
            left: 0.0,
        })
        .align_x(Alignment::End)
        .align_y(Alignment::Start);

    let preview = container(stack![panels_preview(content), toast])
        .width(Length::Fill)
        .height(PREVIEW_HEIGHT)
        .clip(true)
        .style(move |_| container::Style {
            background: Some(Background::Color(Color::from_rgb(0.055, 0.06, 0.075))),
            border: Border {
                color: border,
                width: 1.0,
                radius: radius.into(),
            },
            ..container::Style::default()
        });
    preview.into()
}

fn preview_panel_background(panel: Color, blur: f32) -> Background {
    let dark = 0.2126 * panel.r + 0.7152 * panel.g + 0.0722 * panel.b < 0.5;
    let top = tint_toward(
        panel,
        Color::WHITE,
        if dark {
            0.02 + 0.07 * blur
        } else {
            0.18 + 0.28 * blur
        },
    );
    let bottom = tint_toward(
        panel,
        Color::BLACK,
        if dark {
            0.04 + 0.13 * blur
        } else {
            0.01 + 0.04 * blur
        },
    );
    Background::Gradient(iced::Gradient::Linear(
        Linear::new(Radians(std::f32::consts::FRAC_PI_2))
            .add_stop(0.0, top)
            .add_stop(0.4 + 0.2 * blur, panel)
            .add_stop(1.0, bottom),
    ))
}

fn tint_toward(color: Color, toward: Color, amount: f32) -> Color {
    let amount = amount.clamp(0.0, 1.0);
    Color {
        r: color.r + (toward.r - color.r) * amount,
        g: color.g + (toward.g - color.g) * amount,
        b: color.b + (toward.b - color.b) * amount,
        a: color.a,
    }
}

fn hover_chip<'a>(
    label: &'a str,
    enabled: bool,
    strength: f32,
    font: Font,
    text_color: Color,
    dimmed: Color,
    border: Color,
) -> Element<'a, Message> {
    let background = if enabled {
        Color {
            a: (0.22 * strength).clamp(0.0, 1.0),
            ..text_color
        }
    } else {
        Color::TRANSPARENT
    };
    container(
        text(label)
            .font(font)
            .size(8.0)
            .color(if enabled { text_color } else { dimmed }),
    )
    .padding([2, 6])
    .style(move |_| container::Style {
        background: Some(Background::Color(background)),
        border: Border {
            color: border,
            width: 1.0,
            radius: 4.0.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn panels_preview<'a>(content: iced::widget::Column<'a, Message>) -> Element<'a, Message> {
    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn color_editor<'a>(slot: ColorSlot, theme: &ThemeSettings, look: Look) -> Element<'a, Message> {
    let color = color_of(slot.get(theme), Color::WHITE).into_rgba8();
    let mut rows = column![].spacing(4);
    for (index, name) in ["Red", "Green", "Blue", "Opacity"].into_iter().enumerate() {
        let value = color[index];
        rows = rows.push(
            row![
                text(name)
                    .font(look.font)
                    .size(look.sized(11.0))
                    .color(look.dimmed)
                    .width(58),
                button(text("-").font(look.mono).size(12.0))
                    .padding([2, 9])
                    .style(style::emphasized(look, Emphasis::Flat))
                    .on_press(ov(OverlayMessage::ColorChannel(slot, index, -8))),
                text(value.to_string())
                    .font(look.mono)
                    .size(look.sized(11.0))
                    .width(36)
                    .center(),
                button(text("+").font(look.mono).size(12.0))
                    .padding([2, 9])
                    .style(style::emphasized(look, Emphasis::Flat))
                    .on_press(ov(OverlayMessage::ColorChannel(slot, index, 8))),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
        );
    }
    container(rows)
        .padding(Padding {
            top: 6.0,
            right: 12.0,
            bottom: 8.0,
            left: 14.0,
        })
        .style(style::card(look))
        .into()
}

fn adjust_channel(theme: &mut ThemeSettings, slot: ColorSlot, channel: usize, delta: i16) {
    let mut color = color_of(slot.get(theme), Color::WHITE).into_rgba8();
    let value = (color[channel] as i16 + delta).clamp(0, 255) as u8;
    color[channel] = value;
    slot.set(
        theme,
        format!(
            "#{:02x}{:02x}{:02x}{:02x}",
            color[0], color[1], color[2], color[3]
        ),
    );
}

struct NumberLimits {
    step: f32,
    low: f32,
    high: f32,
}

fn number_row<'a>(
    look: Look,
    title: &'a str,
    subtitle: &'a str,
    value: f32,
    limits: NumberLimits,
    display: impl Fn(f32) -> String + 'a,
    set: impl Fn(f32) -> OverlayMessage + 'a,
) -> Element<'a, Message> {
    let NumberLimits { step, low, high } = limits;
    let lower = (value - step).max(low);
    let higher = (value + step).min(high);
    let can_lower = value > low + f32::EPSILON;
    let can_higher = value < high - f32::EPSILON;
    let shown = display(value);
    let lower_message = can_lower.then(|| ov(set(lower)));
    let higher_message = can_higher.then(|| ov(set(higher)));
    let buttons = row![
        icon_button(look, Symbol::Remove, "Decrease", lower_message),
        text(shown)
            .font(look.mono)
            .size(look.sized(12.0))
            .width(64)
            .center(),
        icon_button(look, Symbol::Add, "Increase", higher_message),
    ]
    .spacing(2)
    .align_y(Alignment::Center);
    let mut row = preference_row(look, title).suffix(buttons);
    if !subtitle.is_empty() {
        row = row.subtitle(subtitle);
    }
    row.into()
}

fn choice_row<'a>(
    look: Look,
    title: &'a str,
    subtitle: &'a str,
    labels: Vec<&'static str>,
    selected: usize,
    on_select: impl Fn(usize) -> OverlayMessage + 'a,
) -> Element<'a, Message> {
    let options: Vec<String> = labels.iter().map(|label| (*label).to_owned()).collect();
    let chosen = labels
        .get(selected)
        .map(|label| (*label).to_owned())
        .unwrap_or_default();
    let labels_owned = labels;
    let picker = pick_list(options, Some(chosen), move |chosen| {
        let index = labels_owned
            .iter()
            .position(|label| *label == chosen)
            .unwrap_or(0);
        ov(on_select(index))
    })
    .font(look.font)
    .text_size(look.sized(13.0))
    .style(style::choice(look))
    .menu_style(style::menu(look));
    let mut row = preference_row(look, title).suffix(picker);
    if !subtitle.is_empty() {
        row = row.subtitle(subtitle);
    }
    row.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Choice;

    fn preset_for(theme: Theme) -> ThemePreset {
        match theme {
            Theme::GridDark => ThemePreset::Dark,
            Theme::GridLight => ThemePreset::Light,
            Theme::Monochrome => ThemePreset::Monochrome,
            Theme::Aurora => ThemePreset::Aurora,
            Theme::Ember => ThemePreset::Ember,
            Theme::Paper => ThemePreset::Paper,
            Theme::Phosphor => ThemePreset::Phosphor,
            Theme::Prism => ThemePreset::Prism,
        }
    }

    fn channel_linear(value: f32) -> f32 {
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    }

    fn luminance(color: Color) -> f32 {
        0.2126 * channel_linear(color.r)
            + 0.7152 * channel_linear(color.g)
            + 0.0722 * channel_linear(color.b)
    }

    fn contrast(first: Color, second: Color) -> f32 {
        let first = luminance(first);
        let second = luminance(second);
        (first.max(second) + 0.05) / (first.min(second) + 0.05)
    }

    #[test]
    fn every_built_in_quadra_theme_becomes_a_valid_overlay_palette() {
        let state = AppState::default();
        assert_eq!(ThemePreset::ALL.len(), Theme::ALL.len() + 3);
        assert!(ThemePreset::ALL.contains(&ThemePreset::FollowQuadra));
        assert!(ThemePreset::ALL.contains(&ThemePreset::Roblox));
        assert!(ThemePreset::ALL.contains(&ThemePreset::Custom));
        assert!(preset_look(&state, ThemePreset::FollowQuadra).is_some());
        assert!(preset_look(&state, ThemePreset::Roblox).is_none());
        assert!(preset_look(&state, ThemePreset::Custom).is_none());
        let mut panels = std::collections::HashSet::new();
        for theme in Theme::ALL {
            let preset = preset_for(*theme);
            let look = preset_look(&state, preset).unwrap();
            let mut overlay = ThemeSettings::default();
            apply_look(&mut overlay, look, preset);
            overlay.normalize();
            assert_eq!(overlay.preset, preset);
            for (name, color) in [
                ("panel", &overlay.panel),
                ("card", &overlay.card),
                ("border", &overlay.border),
                ("text", &overlay.text),
                ("secondary text", &overlay.secondary_text),
                ("accent", &overlay.accent),
                ("button", &overlay.button),
                ("button hover", &overlay.button_hover),
                ("dock", &overlay.dock),
                ("notification", &overlay.notification),
                ("shadow", &overlay.shadow),
            ] {
                assert!(
                    overlay_config::valid_color(color),
                    "{} has an invalid {name}: {color}",
                    theme.label()
                );
            }
            assert!(
                panels.insert(overlay.panel.to_ascii_lowercase()),
                "{} shares its panel color with another built-in theme",
                theme.label()
            );
            let panel = parse_color(&overlay.panel).unwrap();
            let text = parse_color(&overlay.text).unwrap();
            let secondary = parse_color(&overlay.secondary_text).unwrap();
            assert!(
                contrast(panel, text) >= 4.5,
                "{} text contrast is {:.2}",
                theme.label(),
                contrast(panel, text)
            );
            assert!(
                contrast(panel, secondary) >= 4.5,
                "{} secondary text contrast is {:.2}",
                theme.label(),
                contrast(panel, secondary)
            );
        }
    }

    #[test]
    fn roblox_is_a_readable_distinct_overlay_palette() {
        let theme = overlay_config::roblox::theme();
        assert_eq!(theme.preset, ThemePreset::Roblox);
        assert_eq!(theme.panel, overlay_config::roblox::PANEL);
        assert_eq!(theme.card, overlay_config::roblox::SURFACE);
        assert_eq!(theme.accent, overlay_config::roblox::ACCENT);
        assert_ne!(theme.panel, ThemeSettings::default().panel);
        assert_ne!(theme.card, ThemeSettings::default().card);
        assert_ne!(theme.accent, ThemeSettings::default().accent);
        for color in [
            &theme.panel,
            &theme.card,
            &theme.border,
            &theme.text,
            &theme.secondary_text,
            &theme.accent,
            &theme.button,
            &theme.button_hover,
            &theme.dock,
            &theme.notification,
            &theme.shadow,
        ] {
            assert!(
                overlay_config::valid_color(color),
                "invalid Roblox color: {color}"
            );
        }
        let panel = parse_color(&theme.panel).unwrap();
        let text = parse_color(&theme.text).unwrap();
        let secondary = parse_color(&theme.secondary_text).unwrap();
        assert!(contrast(panel, text) >= 4.5);
        assert!(contrast(panel, secondary) >= 4.5);
        assert!(contrast(panel, parse_color(&theme.accent).unwrap()) >= 3.0);
    }

    #[test]
    fn switching_themes_keeps_appearance_preferences_and_restores_roblox() {
        let state = AppState::default();
        let mut page = OverlayPage::default();
        page.draft.appearance.corner_radius = 14.0;
        page.draft.appearance.border_width = 3.0;
        let _ = page.update(&state, OverlayMessage::Preset(ThemePreset::Roblox));
        assert_eq!(page.draft.theme.preset, ThemePreset::Roblox);
        assert_eq!(page.draft.theme.accent, overlay_config::roblox::ACCENT);
        assert_eq!(page.draft.appearance.corner_radius, 14.0);
        assert_eq!(page.draft.appearance.border_width, 3.0);
        let roblox = page.draft.theme.clone();
        let _ = page.update(&state, OverlayMessage::Preset(ThemePreset::Dark));
        assert_eq!(page.draft.theme.preset, ThemePreset::Dark);
        assert_ne!(page.draft.theme.accent, roblox.accent);
        assert_eq!(page.draft.appearance.corner_radius, 14.0);
        assert_eq!(page.draft.appearance.border_width, 3.0);
        let _ = page.update(&state, OverlayMessage::Preset(ThemePreset::Roblox));
        assert_eq!(page.draft.theme.preset, ThemePreset::Roblox);
        assert_eq!(page.draft.theme.panel, roblox.panel);
        assert_eq!(page.draft.theme.accent, roblox.accent);
        assert_eq!(page.draft.appearance.corner_radius, 14.0);
        assert_eq!(page.draft.appearance.border_width, 3.0);
    }

    #[test]
    fn custom_colours_and_animation_switches_update_the_draft() {
        let state = AppState::default();
        let mut page = OverlayPage::default();
        let _ = page.update(
            &state,
            OverlayMessage::ColorEdited(ColorSlot::Panel, "#123456".to_owned()),
        );
        assert_eq!(page.draft.theme.preset, ThemePreset::Custom);
        assert_eq!(page.draft.theme.panel, "#123456");
        let _ = page.update(&state, OverlayMessage::Animations(false));
        assert!(!page.draft.animation.enabled);
        assert!(!page.draft.appearance.animations);
        let _ = page.update(&state, OverlayMessage::ReducedMotion(true));
        assert!(page.draft.animation.reduced_motion);
        assert!(!page.draft.animations());
        let _ = page.update(&state, OverlayMessage::Animations(true));
        assert!(page.draft.animation.enabled);
        assert!(page.draft.appearance.animations);
        assert!(!page.draft.animations());
    }

    #[test]
    fn importing_a_theme_keeps_its_animation_switches() {
        let path = std::env::temp_dir().join(format!(
            "quadra-overlay-import-switches-{}.toml",
            std::process::id()
        ));
        let mut settings = OverlaySettings::default();
        settings.appearance.animations = false;
        settings.animation.enabled = true;
        settings.animation.reduced_motion = true;
        let export = OverlayThemeExport::from_settings(&settings);
        backend::export_overlay_theme(&path, &export).unwrap();

        let state = AppState::default();
        let mut page = OverlayPage::default();
        let _ = page.update(&state, OverlayMessage::ImportPath(Some(path.clone())));
        assert!(!page.draft.appearance.animations);
        assert!(page.draft.animation.enabled);
        assert!(page.draft.animation.reduced_motion);
        assert!(!page.draft.animations());
        assert!(page.dirty);
        let _ = std::fs::remove_file(path);
    }
}
