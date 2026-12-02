use crate::{ThemePreset, ThemeSettings};

pub const PANEL: &str = "#191a1f";
pub const HEADER: &str = "#121215";
pub const SURFACE: &str = "#1f2027";
pub const ELEVATED: &str = "#2a2b32";
pub const TEXT: &str = "#f7f7f8";
pub const TEXT_SECONDARY: &str = "#bcbec8";
pub const TEXT_DISABLED: &str = "#9aa0af";
pub const ACCENT: &str = "#70a0ff";
pub const BORDER: &str = "#494d5a";
pub const BUTTON: &str = "#2a2b32";
pub const BUTTON_HOVER: &str = "#35363d";
pub const DOCK: &str = "#121215";
pub const NOTIFICATION: &str = "#1f2027";
pub const SHADOW: &str = "#000000";

pub const CORNER_RADIUS: f32 = 8.0;
pub const BORDER_WIDTH: f32 = 1.0;
pub const SPACING: f32 = 8.0;
pub const ELEVATION: f32 = 4.0;

fn legacy_theme() -> ThemeSettings {
    ThemeSettings {
        preset: ThemePreset::Roblox,
        panel: "#202020".to_owned(),
        card: "#2d2d2d".to_owned(),
        border: "#6b6b6b".to_owned(),
        text: "#ffffff".to_owned(),
        secondary_text: "#c7c7c7".to_owned(),
        accent: "#3b8f6a".to_owned(),
        button: "#323232".to_owned(),
        button_hover: "#3e3e3e".to_owned(),
        dock: "#181818".to_owned(),
        notification: "#262626".to_owned(),
        shadow: "#000000".to_owned(),
    }
}

pub fn theme() -> ThemeSettings {
    ThemeSettings {
        preset: ThemePreset::Roblox,
        panel: PANEL.to_owned(),
        card: SURFACE.to_owned(),
        border: BORDER.to_owned(),
        text: TEXT.to_owned(),
        secondary_text: TEXT_SECONDARY.to_owned(),
        accent: ACCENT.to_owned(),
        button: BUTTON.to_owned(),
        button_hover: BUTTON_HOVER.to_owned(),
        dock: DOCK.to_owned(),
        notification: NOTIFICATION.to_owned(),
        shadow: SHADOW.to_owned(),
    }
}

pub fn is_stock(value: &ThemeSettings) -> bool {
    value == &theme()
}

pub(crate) fn is_legacy_stock(value: &ThemeSettings) -> bool {
    let legacy = legacy_theme();
    value.panel == legacy.panel
        && value.card == legacy.card
        && value.border == legacy.border
        && value.text == legacy.text
        && value.secondary_text == legacy.secondary_text
        && value.accent == legacy.accent
        && value.button == legacy.button
        && value.button_hover == legacy.button_hover
        && value.dock == legacy.dock
        && value.notification == legacy.notification
        && value.shadow == legacy.shadow
}
