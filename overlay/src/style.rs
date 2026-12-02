use iced::font::Weight;
use iced::gradient::Linear;
use iced::widget::{button, container, slider, text_editor, text_input};
use iced::{Background, Border, Color, Font, Radians, Shadow, Theme, Vector};
use std::sync::{LazyLock, RwLock};

use crate::settings::{AnimationSettings, Appearance, ThemePreset, ThemeSettings};

pub const FONT: Font = Font::with_name("Inter");
pub const MONO: Font = Font::with_name("JetBrains Mono");
pub const CAPTION: f32 = 11.0;
pub const MICRO: f32 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoverTarget {
    Buttons,
    Dock,
    Notifications,
}

#[derive(Debug, Clone)]
struct Palette {
    panel: Color,
    card: Color,
    border: Color,
    border_base: Color,
    text: Color,
    secondary: Color,
    accent: Color,
    button: Color,
    button_hover: Color,
    dock: Color,
    notification: Color,
    shadow: Color,
    header: Option<Color>,
    elevated: Color,
    disabled: Option<Color>,
    samples: [Color; 3],
    appearance: Appearance,
    font: Font,
    hover: bool,
    hover_buttons: bool,
    hover_dock: bool,
    hover_notifications: bool,
    hover_intensity: f32,
}

impl Palette {
    fn from_settings(
        theme: &ThemeSettings,
        appearance: &Appearance,
        animation: &AnimationSettings,
    ) -> Self {
        let border = parse_color(&theme.border).unwrap_or(Color::WHITE);
        let font = if appearance.font_family.trim().is_empty() {
            FONT
        } else {
            Font::with_name(lasting_font_name(appearance.font_family.trim()))
        };
        let panel = parse_color(&theme.panel).unwrap_or(Color::from_rgba(0.09, 0.091, 0.105, 1.0));
        let card = parse_color(&theme.card).unwrap_or(Color::from_rgba(1.0, 1.0, 1.0, 0.05));
        let text = parse_color(&theme.text).unwrap_or(Color::from_rgb(0.925, 0.925, 0.945));
        let secondary =
            parse_color(&theme.secondary_text).unwrap_or(Color::from_rgb(0.66, 0.66, 0.70));
        let roblox = theme.preset == ThemePreset::Roblox;
        let accent = parse_color(&theme.accent).unwrap_or(Color::from_rgb(0.424, 0.576, 1.0));
        let notification =
            parse_color(&theme.notification).unwrap_or(Color::from_rgba(0.075, 0.076, 0.09, 1.0));
        let elevated = if roblox {
            parse_color(overlay_config::roblox::ELEVATED).unwrap_or(card)
        } else {
            Color {
                a: (card.a + 0.04).min(1.0),
                ..card
            }
        };
        let header = roblox.then(|| parse_color(overlay_config::roblox::HEADER).unwrap_or(panel));
        let disabled = roblox.then(|| {
            parse_color(overlay_config::roblox::TEXT_DISABLED)
                .unwrap_or_else(|| tertiary_color(panel, secondary, text))
        });
        let samples = if roblox {
            [accent, elevated, Color { a: 0.55, ..accent }]
        } else {
            [
                Color::from_rgb8(0xD9, 0x8A, 0x38),
                Color::from_rgb8(0x2A, 0x2A, 0x2E),
                Color::from_rgb8(0xE0, 0xBF, 0x5A),
            ]
        };
        Self {
            panel,
            card,
            border: Color {
                a: border.a * appearance.border_opacity,
                ..border
            },
            border_base: border,
            text,
            secondary,
            accent,
            button: parse_color(&theme.button).unwrap_or(Color::from_rgba(1.0, 1.0, 1.0, 0.08)),
            button_hover: parse_color(&theme.button_hover)
                .unwrap_or(Color::from_rgba(1.0, 1.0, 1.0, 0.14)),
            dock: parse_color(&theme.dock).unwrap_or(Color::from_rgba(0.08, 0.08, 0.095, 1.0)),
            notification,
            shadow: parse_color(&theme.shadow).unwrap_or(Color::BLACK),
            header,
            elevated,
            disabled,
            samples,
            appearance: appearance.clone(),
            font,
            hover: animation.hover,
            hover_buttons: animation.hover_buttons,
            hover_dock: animation.hover_dock,
            hover_notifications: animation.hover_notifications,
            hover_intensity: animation.hover_intensity,
        }
    }
}

static PALETTE: LazyLock<RwLock<Palette>> = LazyLock::new(|| {
    RwLock::new(Palette::from_settings(
        &ThemeSettings::default(),
        &Appearance::default(),
        &AnimationSettings::default(),
    ))
});

pub fn install_theme(
    theme: &ThemeSettings,
    appearance: &Appearance,
    animation: &AnimationSettings,
) {
    if let Ok(mut palette) = PALETTE.write() {
        *palette = Palette::from_settings(theme, appearance, animation);
    }
}

fn palette() -> Palette {
    PALETTE
        .read()
        .map(|palette| palette.clone())
        .unwrap_or_else(|_| {
            Palette::from_settings(
                &ThemeSettings::default(),
                &Appearance::default(),
                &AnimationSettings::default(),
            )
        })
}

fn lasting_font_name(name: &str) -> &'static str {
    static NAMES: LazyLock<RwLock<Vec<&'static str>>> = LazyLock::new(|| RwLock::new(Vec::new()));
    let mut names = NAMES
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(&kept) = names.iter().find(|&&kept| kept == name) {
        return kept;
    }
    let kept: &'static str = Box::leak(name.to_owned().into_boxed_str());
    names.push(kept);
    kept
}

pub fn font() -> Font {
    palette().font
}

pub fn text() -> Color {
    palette().text
}

pub fn text_secondary() -> Color {
    palette().secondary
}

pub fn text_tertiary() -> Color {
    let palette = palette();
    tertiary_color(palette.panel, palette.secondary, palette.text)
}

fn tertiary_color(panel: Color, secondary: Color, text: Color) -> Color {
    let secondary = if secondary.a < 1.0 {
        mix(panel, secondary, secondary.a)
    } else {
        secondary
    };
    for amount in [0.26, 0.22, 0.18, 0.14, 0.10, 0.06, 0.0] {
        let candidate = Color {
            a: 1.0,
            ..mix(secondary, panel, amount)
        };
        if contrast_ratio(candidate, panel) >= 4.5 {
            return candidate;
        }
    }
    let text = if text.a < 1.0 {
        mix(panel, text, text.a)
    } else {
        text
    };
    for step in 1..=10 {
        let candidate = Color {
            a: 1.0,
            ..mix(secondary, text, step as f32 / 10.0)
        };
        if contrast_ratio(candidate, panel) >= 4.5 {
            return candidate;
        }
    }
    text
}

fn linear_channel(value: f32) -> f32 {
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn contrast_ratio(first: Color, second: Color) -> f32 {
    let luminance = |color: Color| {
        0.2126 * linear_channel(color.r)
            + 0.7152 * linear_channel(color.g)
            + 0.0722 * linear_channel(color.b)
    };
    let first = luminance(first);
    let second = luminance(second);
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

pub fn switch_track(on: bool) -> Color {
    if on {
        accent()
    } else {
        let palette = palette();
        mix(palette.panel, palette.text, 0.14)
    }
}

pub fn switch_border(on: bool) -> Color {
    if on {
        Color::TRANSPARENT
    } else {
        let palette = palette();
        mix(palette.panel, palette.text, 0.28)
    }
}

pub fn switch_knob(on: bool) -> Color {
    readable_on(switch_track(on))
}

pub fn slider_rail() -> Color {
    let palette = palette();
    mix(palette.panel, palette.text, 0.14)
}

pub fn slider_knob() -> Color {
    readable_on(slider_rail())
}

pub fn slider_style(_theme: &Theme, status: slider::Status) -> slider::Style {
    let rail = slider_rail();
    let filled = match status {
        slider::Status::Dragged => mix(accent(), Color::WHITE, 0.12),
        slider::Status::Hovered => mix(accent(), Color::WHITE, 0.06),
        slider::Status::Active => accent(),
    };
    slider::Style {
        rail: slider::Rail {
            backgrounds: (filled.into(), rail.into()),
            width: 3.0,
            border: Border {
                radius: 1.5.into(),
                width: 0.0,
                color: Color::TRANSPARENT,
            },
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 6.0 },
            background: slider_knob().into(),
            border_width: 1.0,
            border_color: switch_border(false),
        },
    }
}

pub fn accent() -> Color {
    palette().accent
}

pub fn notification_samples() -> [Color; 3] {
    palette().samples
}

pub fn scrim(alpha: f32) -> Color {
    Color {
        a: alpha,
        ..palette().shadow
    }
}

pub fn icon_plate() -> Color {
    Color {
        a: 0.055,
        ..palette().text
    }
}

pub fn success() -> Color {
    Color::from_rgb(0.49, 0.83, 0.63)
}

pub fn warning() -> Color {
    Color::from_rgb(0.94, 0.70, 0.34)
}

pub fn danger() -> Color {
    Color::from_rgb(0.94, 0.48, 0.48)
}

fn accent_soft() -> Color {
    Color {
        a: 0.16,
        ..accent()
    }
}

fn panel_background() -> Color {
    palette().panel
}

pub fn dialog_background() -> Color {
    palette().notification
}

fn elevated() -> Color {
    palette().elevated
}

pub fn border() -> Color {
    palette().border
}

pub fn border_strong() -> Color {
    let border = border();
    Color {
        a: (border.a * 1.9).min(1.0),
        ..border
    }
}

fn hover_target_enabled(target: HoverTarget) -> bool {
    let palette = palette();
    palette.hover
        && match target {
            HoverTarget::Buttons => palette.hover_buttons,
            HoverTarget::Dock => palette.hover_dock,
            HoverTarget::Notifications => palette.hover_notifications,
        }
}

fn hover_tint(target: HoverTarget, strong: bool) -> Color {
    let palette = palette();
    if !hover_target_enabled(target) {
        return Color::TRANSPARENT;
    }
    let base = if strong {
        palette.button_hover
    } else {
        palette.button
    };
    Color {
        a: (base.a * palette.hover_intensity).clamp(0.0, 1.0),
        ..base
    }
}

pub fn text_scale() -> f32 {
    palette().appearance.text_scale
}

pub fn header_height() -> f32 {
    palette().appearance.header_height
}

pub fn dock_color() -> Color {
    palette().dock
}

pub fn semibold() -> Font {
    Font {
        weight: Weight::Semibold,
        ..font()
    }
}

pub fn medium() -> Font {
    Font {
        weight: Weight::Medium,
        ..font()
    }
}

pub fn panel_radius(appearance: &Appearance) -> f32 {
    appearance.corner_radius
}

/// Shared panel-window border tokens. Every panel frame uses this function;
/// keep thickness and contrast changes here instead of in panel bodies.
pub fn panel_border(appearance: &Appearance, active: bool) -> Border {
    if appearance.border_width <= 0.0 || appearance.border_opacity <= 0.0 {
        return Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: panel_radius(appearance).into(),
        };
    }
    const MIN_WIDTH: f32 = 1.5;
    const ACTIVE_EXTRA: f32 = 0.5;
    const MAX_WIDTH: f32 = 4.0;
    let palette = palette();
    let width = if active {
        (appearance.border_width.max(MIN_WIDTH) + ACTIVE_EXTRA).min(MAX_WIDTH)
    } else {
        appearance.border_width.max(MIN_WIDTH).min(MAX_WIDTH)
    };
    let normal = visible_border(palette.panel, palette.border_base, palette.text);
    let color = if active {
        visible_border(
            palette.panel,
            mix(normal, palette.accent, 0.58),
            palette.text,
        )
    } else {
        normal
    };
    // The border opacity setting was historically applied to an already muted
    // theme token, producing a hairline that disappeared on dark panels. Apply
    // it to a contrast-corrected token and give the panel rim a little more
    // presence without overriding the user's explicit 0% setting.
    let opacity =
        (appearance.border_opacity * 1.8 * if active { 1.35 } else { 1.0 }).clamp(0.0, 1.0);
    Border {
        color: with_alpha(color, opacity),
        width,
        radius: panel_radius(appearance).into(),
    }
}

fn visible_border(panel: Color, border: Color, text: Color) -> Color {
    let seed = Color { a: 1.0, ..border };
    for amount in [0.0, 0.16, 0.32, 0.48, 0.64] {
        let candidate = mix(seed, text, amount);
        if contrast_ratio(candidate, panel) >= 1.35 {
            return candidate;
        }
    }
    text
}

pub fn panel_surface(
    appearance: &Appearance,
    active: bool,
    reveal: f32,
) -> impl Fn(&Theme) -> container::Style + use<> {
    let palette = palette();
    let opacity = (appearance.opacity * reveal.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    let acrylic = appearance.acrylic;
    let blur = appearance.blur_intensity.clamp(0.0, 1.0);
    let panel = palette.panel;
    let dark_panel = 0.2126 * panel.r + 0.7152 * panel.g + 0.0722 * panel.b < 0.5;
    let border = panel_border(appearance, active);
    let shadow = palette.shadow;
    let shadow_enabled = appearance.shadow;
    move |_theme| container::Style {
        background: Some(if acrylic {
            let top = if dark_panel {
                mix(panel, Color::WHITE, 0.02 + 0.07 * blur)
            } else {
                mix(panel, Color::WHITE, 0.18 + 0.28 * blur)
            };
            let bottom = if dark_panel {
                mix(panel, Color::BLACK, 0.04 + 0.13 * blur)
            } else {
                mix(panel, Color::BLACK, 0.01 + 0.04 * blur)
            };
            Background::Gradient(iced::Gradient::Linear(
                Linear::new(Radians(std::f32::consts::FRAC_PI_2))
                    .add_stop(0.0, with_alpha(top, opacity + 0.035))
                    .add_stop(0.4 + 0.2 * blur, with_alpha(panel, opacity))
                    .add_stop(1.0, with_alpha(bottom, opacity)),
            ))
        } else {
            Background::Color(with_alpha(panel, opacity))
        }),
        border,
        shadow: Shadow {
            color: Color {
                a: if shadow_enabled { 0.58 } else { 0.0 },
                ..shadow
            },
            offset: Vector::new(0.0, 8.0),
            blur_radius: if shadow_enabled { 30.0 } else { 0.0 },
        },
        ..container::Style::default()
    }
}

pub fn title_bar_style() -> impl Fn(&Theme) -> container::Style {
    move |_theme| {
        let palette = palette();
        let background = match palette.header {
            Some(header) => Background::Color(with_alpha(header, palette.appearance.opacity)),
            None => Background::Gradient(iced::Gradient::Linear(
                Linear::new(Radians(std::f32::consts::FRAC_PI_2))
                    .add_stop(0.0, with_alpha(palette.card, 0.035))
                    .add_stop(1.0, with_alpha(palette.card, 0.008)),
            )),
        };
        container::Style {
            background: Some(background),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 0.0.into(),
            },
            ..container::Style::default()
        }
    }
}

fn disabled_text(status: button::Status, fallback: Color) -> Color {
    if matches!(status, button::Status::Disabled) {
        palette().disabled.unwrap_or(fallback)
    } else {
        fallback
    }
}

pub fn card_style(radius: f32) -> impl Fn(&Theme) -> container::Style {
    let palette = palette();
    move |_theme| container::Style {
        background: Some(Background::Gradient(iced::Gradient::Linear(
            Linear::new(Radians(std::f32::consts::FRAC_PI_2))
                .add_stop(0.0, with_alpha(palette.card, 0.065))
                .add_stop(1.0, palette.card),
        ))),
        border: Border {
            color: palette.border,
            width: 1.0,
            radius: radius.into(),
        },
        ..container::Style::default()
    }
}

pub fn field_style(appearance: &Appearance) -> impl Fn(&Theme) -> container::Style + use<> {
    let radius = (panel_radius(appearance) - 2.0).max(4.0);
    let border = border();
    move |_theme| container::Style {
        background: Some(Background::Color(scrim(0.25))),
        border: Border {
            color: border,
            width: 1.0,
            radius: radius.into(),
        },
        ..container::Style::default()
    }
}

pub fn text_field_style(_theme: &Theme, _status: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: Background::Color(scrim(0.22)),
        border: Border {
            color: border(),
            width: 1.0,
            radius: 5.0.into(),
        },
        icon: text_tertiary(),
        placeholder: text_tertiary(),
        value: text(),
        selection: accent_soft(),
    }
}

pub fn editor_style(_theme: &Theme, _status: text_editor::Status) -> text_editor::Style {
    text_editor::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        placeholder: text_tertiary(),
        value: text(),
        selection: accent_soft(),
    }
}

pub fn quiet_button(theme: &Theme, status: button::Status) -> button::Style {
    quiet_button_for(HoverTarget::Buttons)(theme, status)
}

pub fn quiet_button_for(
    target: HoverTarget,
) -> impl Fn(&Theme, button::Status) -> button::Style + use<> {
    move |_theme, status| {
        let background = match status {
            button::Status::Hovered => Some(Background::Color(hover_tint(target, false))),
            button::Status::Pressed => Some(Background::Color(hover_tint(target, true))),
            _ => None,
        };
        button::Style {
            background,
            text_color: disabled_text(status, text_secondary()),
            border: Border::default(),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn icon_button_style_for(
    active: bool,
    target: HoverTarget,
) -> impl Fn(&Theme, button::Status) -> button::Style + use<> {
    move |_theme, status| button::Style {
        background: match status {
            button::Status::Hovered => Some(Background::Color(hover_tint(target, false))),
            button::Status::Pressed => Some(Background::Color(hover_tint(target, true))),
            _ => None,
        },
        text_color: disabled_text(status, if active { text() } else { text_secondary() }),
        border: Border::default(),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn accent_button(_theme: &Theme, status: button::Status) -> button::Style {
    let palette = palette();
    let background = match status {
        button::Status::Hovered if !hover_target_enabled(HoverTarget::Buttons) => palette.accent,
        button::Status::Hovered => {
            mix(palette.accent, Color::WHITE, 0.14 * palette.hover_intensity)
        }
        button::Status::Pressed => {
            mix(palette.accent, Color::BLACK, 0.16 * palette.hover_intensity)
        }
        _ => palette.accent,
    };
    let text = readable_on(background);
    button::Style {
        background: Some(Background::Color(background)),
        text_color: text,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 5.0.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

/// Dock switches are round chips that glow while their window is open. Hover
/// and press keep the chip's tint so the state does not disappear under the
/// pointer.
pub fn dock_toggle_style(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style + use<> {
    move |_theme, status| {
        let accent = accent();
        let background = match (status, active) {
            (button::Status::Pressed, true) => Some(Background::Color(Color { a: 0.24, ..accent })),
            (button::Status::Pressed, false) => {
                Some(Background::Color(hover_tint(HoverTarget::Dock, true)))
            }
            (button::Status::Hovered, true) => Some(Background::Color(Color { a: 0.20, ..accent })),
            (button::Status::Hovered, false) => {
                Some(Background::Color(hover_tint(HoverTarget::Dock, false)))
            }
            (_, true) => Some(Background::Color(Color { a: 0.14, ..accent })),
            (_, false) => None,
        };
        button::Style {
            background,
            text_color: disabled_text(status, if active { accent } else { text_secondary() }),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 999.0.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn light_button(_theme: &Theme, status: button::Status) -> button::Style {
    let palette = palette();
    let background = match status {
        button::Status::Hovered => hover_tint(HoverTarget::Buttons, true),
        button::Status::Pressed => mix(
            hover_tint(HoverTarget::Buttons, true),
            Color::BLACK,
            0.12 * palette.hover_intensity,
        ),
        _ => palette.button,
    };
    button::Style {
        background: Some(Background::Color(background)),
        text_color: disabled_text(status, palette.text),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 5.0.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn segment(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let background = if selected {
            Some(Background::Color(elevated()))
        } else if matches!(status, button::Status::Hovered) {
            Some(Background::Color(hover_tint(HoverTarget::Buttons, false)))
        } else {
            None
        };
        button::Style {
            background,
            text_color: disabled_text(status, if selected { text() } else { text_secondary() }),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 5.0.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn chip_style() -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(scrim(0.28))),
        border: Border {
            color: border(),
            width: 1.0,
            radius: 5.0.into(),
        },
        ..container::Style::default()
    }
}

pub fn segmented_track_style() -> impl Fn(&Theme) -> container::Style {
    let border = border();
    move |_theme| container::Style {
        background: Some(Background::Color(scrim(0.22))),
        border: Border {
            color: border,
            width: 1.0,
            radius: 6.0.into(),
        },
        ..container::Style::default()
    }
}

pub fn app_style(_theme: &iced::Theme) -> iced::theme::Style {
    iced::theme::Style {
        background_color: Color::TRANSPARENT,
        text_color: text(),
    }
}

pub fn iced_theme() -> Theme {
    let palette = palette();
    Theme::custom(
        "Quadra overlay",
        iced::theme::Palette {
            background: panel_background(),
            text: palette.text,
            primary: palette.accent,
            success: success(),
            warning: warning(),
            danger: danger(),
        },
    )
}

fn parse_color(text: &str) -> Option<Color> {
    let text = text.trim();
    if let Some(hex) = text.strip_prefix('#') {
        let expand = |part: &str| u8::from_str_radix(part, 16).ok();
        return match hex.len() {
            3 => {
                let mut digits = hex.chars();
                let red = digits.next()?.to_digit(16)? as u8 * 17;
                let green = digits.next()?.to_digit(16)? as u8 * 17;
                let blue = digits.next()?.to_digit(16)? as u8 * 17;
                Some(Color::from_rgba8(red, green, blue, 1.0))
            }
            6 => Some(Color::from_rgb8(
                expand(&hex[0..2])?,
                expand(&hex[2..4])?,
                expand(&hex[4..6])?,
            )),
            8 => Some(Color::from_rgba8(
                expand(&hex[0..2])?,
                expand(&hex[2..4])?,
                expand(&hex[4..6])?,
                expand(&hex[6..8])? as f32 / 255.0,
            )),
            _ => None,
        };
    }
    let lower = text.to_ascii_lowercase();
    let inside = lower
        .strip_prefix("rgba(")
        .or_else(|| lower.strip_prefix("rgb("))?
        .strip_suffix(')')?;
    let parts: Vec<&str> = inside.split(',').map(str::trim).collect();
    if parts.len() != 3 && parts.len() != 4 {
        return None;
    }
    let channel = |part: &str| -> Option<u8> {
        Some(part.parse::<f32>().ok()?.clamp(0.0, 255.0).round() as u8)
    };
    let alpha = if parts.len() == 4 {
        parts[3].parse::<f32>().ok()?.clamp(0.0, 1.0)
    } else {
        1.0
    };
    Some(Color::from_rgba8(
        channel(parts[0])?,
        channel(parts[1])?,
        channel(parts[2])?,
        alpha,
    ))
}

fn with_alpha(color: Color, alpha: f32) -> Color {
    Color {
        a: (color.a * alpha.clamp(0.0, 1.0)).clamp(0.0, 1.0),
        ..color
    }
}

fn mix(first: Color, second: Color, amount: f32) -> Color {
    let amount = amount.clamp(0.0, 1.0);
    Color {
        r: first.r + (second.r - first.r) * amount,
        g: first.g + (second.g - first.g) * amount,
        b: first.b + (second.b - first.b) * amount,
        a: first.a + (second.a - first.a) * amount,
    }
}

fn readable_on(background: Color) -> Color {
    let luminance = 0.2126 * background.r + 0.7152 * background.g + 0.0722 * background.b;
    if luminance > 0.58 {
        Color::from_rgb(0.06, 0.06, 0.08)
    } else {
        Color::from_rgb(0.96, 0.96, 0.98)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static THEME_GUARD: Mutex<()> = Mutex::new(());

    fn color(hex: &str) -> Color {
        parse_color(hex).unwrap()
    }

    #[test]
    fn tertiary_text_stays_readable_on_light_and_dark_panels() {
        let light = color("#f3f5f8");
        let light_secondary = color("#536173");
        let light_text = color("#10141b");
        let light_tertiary = tertiary_color(light, light_secondary, light_text);
        assert!(contrast_ratio(light_tertiary, light) >= 4.5);
        assert!(
            contrast_ratio(light_tertiary, light) <= contrast_ratio(light_secondary, light) + 0.01
        );

        let dark = color("#10141b");
        let dark_secondary = color("#acb9ca");
        let dark_text = color("#edf2f8");
        let dark_tertiary = tertiary_color(dark, dark_secondary, dark_text);
        assert!(contrast_ratio(dark_tertiary, dark) >= 4.5);
        assert!(contrast_ratio(dark_tertiary, dark) <= contrast_ratio(dark_secondary, dark) + 0.01);
    }

    fn composite(foreground: Color, background: Color) -> Color {
        let alpha = foreground.a.clamp(0.0, 1.0);
        Color {
            r: foreground.r * alpha + background.r * (1.0 - alpha),
            g: foreground.g * alpha + background.g * (1.0 - alpha),
            b: foreground.b * alpha + background.b * (1.0 - alpha),
            a: 1.0,
        }
    }

    #[test]
    fn panel_border_tokens_meet_the_fluent_targets() {
        let _guard = THEME_GUARD.lock().unwrap();
        let appearance = Appearance::default();
        install_theme(
            &ThemeSettings::default(),
            &appearance,
            &AnimationSettings::default(),
        );
        let normal = panel_border(&appearance, false);
        let active = panel_border(&appearance, true);
        assert!((normal.width - 1.5).abs() < 0.001);
        assert!((active.width - 2.0).abs() < 0.001);
        assert_eq!(panel_radius(&appearance), 10.0);
        assert!(normal.color.a > 0.35);
        assert!(active.color.a > normal.color.a);
        assert!(contrast_ratio(normal.color, palette().panel) > 1.0);
    }

    #[test]
    fn roblox_elevated_and_disabled_tokens_reach_live_controls() {
        let _guard = THEME_GUARD.lock().unwrap();
        install_theme(
            &overlay_config::roblox::theme(),
            &Appearance {
                opacity: 1.0,
                ..Appearance::default()
            },
            &AnimationSettings::default(),
        );
        let disabled = color(overlay_config::roblox::TEXT_DISABLED);
        for (surface, value) in [
            ("panel", overlay_config::roblox::PANEL),
            ("header", overlay_config::roblox::HEADER),
            ("surface", overlay_config::roblox::SURFACE),
            ("elevated", overlay_config::roblox::ELEVATED),
            ("button", overlay_config::roblox::BUTTON),
            ("button hover", overlay_config::roblox::BUTTON_HOVER),
            ("dock", overlay_config::roblox::DOCK),
            ("notification", overlay_config::roblox::NOTIFICATION),
        ] {
            let ratio = contrast_ratio(disabled, color(value));
            assert!(ratio >= 4.5, "{surface} contrast was {ratio}");
        }
        assert_eq!(elevated(), color(overlay_config::roblox::ELEVATED));
        assert_eq!(
            quiet_button(&Theme::Dark, button::Status::Disabled).text_color,
            disabled
        );
        assert_eq!(
            icon_button_style_for(true, HoverTarget::Buttons)(
                &Theme::Dark,
                button::Status::Disabled
            )
            .text_color,
            disabled
        );
        assert_eq!(
            dock_toggle_style(false)(&Theme::Dark, button::Status::Disabled).text_color,
            disabled
        );
        assert_eq!(
            light_button(&Theme::Dark, button::Status::Disabled).text_color,
            disabled
        );
        assert_eq!(
            segment(false)(&Theme::Dark, button::Status::Disabled).text_color,
            disabled
        );
        assert_eq!(
            segment(true)(&Theme::Dark, button::Status::Disabled).text_color,
            disabled
        );
        assert_eq!(
            segment(true)(&Theme::Dark, button::Status::Active).background,
            Some(Background::Color(color(overlay_config::roblox::ELEVATED)))
        );
        assert!(matches!(
            title_bar_style()(&Theme::Dark).background,
            Some(Background::Color(header))
                if header == color(overlay_config::roblox::HEADER)
        ));
    }

    #[test]
    fn roblox_title_strip_fades_with_panel_opacity() {
        let _guard = THEME_GUARD.lock().unwrap();
        install_theme(
            &overlay_config::roblox::theme(),
            &Appearance {
                opacity: 0.35,
                ..Appearance::default()
            },
            &AnimationSettings::default(),
        );
        assert!(matches!(
            title_bar_style()(&Theme::Dark).background,
            Some(Background::Color(header)) if (header.a - 0.35).abs() < 0.001
        ));
    }

    #[test]
    fn notification_samples_follow_roblox_and_keep_the_previous_colors_elsewhere() {
        let _guard = THEME_GUARD.lock().unwrap();
        install_theme(
            &overlay_config::roblox::theme(),
            &Appearance::default(),
            &AnimationSettings::default(),
        );
        let accent = color(overlay_config::roblox::ACCENT);
        assert_eq!(
            notification_samples(),
            [
                accent,
                color(overlay_config::roblox::ELEVATED),
                Color { a: 0.55, ..accent },
            ]
        );
        install_theme(
            &ThemeSettings::default(),
            &Appearance::default(),
            &AnimationSettings::default(),
        );
        assert_eq!(
            notification_samples(),
            [
                Color::from_rgb8(0xD9, 0x8A, 0x38),
                Color::from_rgb8(0x2A, 0x2A, 0x2E),
                Color::from_rgb8(0xE0, 0xBF, 0x5A),
            ]
        );
    }

    #[test]
    fn presets_other_than_roblox_keep_the_previous_disabled_colors() {
        let _guard = THEME_GUARD.lock().unwrap();
        for preset in ThemePreset::ALL {
            if preset == ThemePreset::Roblox {
                continue;
            }
            let theme = ThemeSettings {
                preset,
                ..ThemeSettings::default()
            };
            install_theme(
                &theme,
                &Appearance::default(),
                &AnimationSettings::default(),
            );
            let label = preset.label();
            let disabled = button::Status::Disabled;
            assert_eq!(
                quiet_button(&Theme::Dark, disabled).text_color,
                text_secondary(),
                "{label}"
            );
            assert_eq!(
                icon_button_style_for(true, HoverTarget::Buttons)(&Theme::Dark, disabled)
                    .text_color,
                text(),
                "{label}"
            );
            assert_eq!(
                icon_button_style_for(false, HoverTarget::Buttons)(&Theme::Dark, disabled)
                    .text_color,
                text_secondary(),
                "{label}"
            );
            assert_eq!(
                light_button(&Theme::Dark, disabled).text_color,
                text(),
                "{label}"
            );
            assert_eq!(
                segment(false)(&Theme::Dark, disabled).text_color,
                text_secondary(),
                "{label}"
            );
            assert_eq!(
                segment(true)(&Theme::Dark, disabled).text_color,
                text(),
                "{label}"
            );
            assert_eq!(
                dock_toggle_style(false)(&Theme::Dark, disabled).text_color,
                text_secondary(),
                "{label}"
            );
            assert_eq!(
                dock_toggle_style(true)(&Theme::Dark, disabled).text_color,
                accent(),
                "{label}"
            );
            assert!(
                matches!(
                    title_bar_style()(&Theme::Dark).background,
                    Some(Background::Gradient(_))
                ),
                "{label}"
            );
        }
    }

    #[test]
    fn every_built_in_theme_has_a_visible_rim_and_active_state() {
        let presets = [
            (
                "Follow Quadra / Dark",
                "#10141b",
                "#263343",
                "#edf2f8",
                "#9cc3ff",
            ),
            ("Light", "#f3f5f8", "#d3dae4", "#10141b", "#1f5fbf"),
            ("Monochrome", "#000000", "#1e1e1e", "#e8e8e8", "#f0f0f0"),
            ("Aurora", "#140d24", "#c4a0ff", "#f4eefe", "#ff5fa2"),
            ("Ember", "#16110e", "#2f251e", "#f5ebe3", "#ff8a3d"),
            ("Paper", "#f5f0e6", "#3c2d14", "#2b2620", "#1f6f6b"),
            ("Phosphor", "#030805", "#12361d", "#a6ffbf", "#39ff7a"),
            ("Prism", "#0d0e22", "#969fff", "#e9ebff", "#6f7bff"),
            (
                "Roblox",
                overlay_config::roblox::PANEL,
                overlay_config::roblox::BORDER,
                overlay_config::roblox::TEXT,
                overlay_config::roblox::ACCENT,
            ),
        ];
        for (name, panel, border, text, accent) in presets {
            let panel = color(panel);
            let border = color(border);
            let text = color(text);
            let accent = color(accent);
            let normal = visible_border(panel, border, text);
            let active = visible_border(panel, mix(normal, accent, 0.58), text);
            assert!(
                contrast_ratio(normal, panel) >= 1.35,
                "{name} normal border contrast"
            );
            assert!(
                contrast_ratio(active, panel) >= 1.35,
                "{name} active border contrast"
            );
            let normal_on_screen = composite(with_alpha(normal, 0.432), panel);
            let active_on_screen = composite(with_alpha(active, 0.583), panel);
            assert!(
                contrast_ratio(normal_on_screen, panel) >= 1.10,
                "{name} rendered normal border"
            );
            assert!(
                contrast_ratio(active_on_screen, panel) >= 1.10,
                "{name} rendered active border"
            );
        }
    }
}
