use overlay_config::{Appearance, ThemePreset, ThemeSettings};

pub fn preset(preset: ThemePreset, current: &ThemeSettings) -> ThemeSettings {
    overlay_config::theme_preset(preset, current)
}

pub fn css(theme: &ThemeSettings, appearance: &Appearance) -> String {
    let font = if appearance.font_family.trim().is_empty() {
        "Inter, sans-serif".to_owned()
    } else {
        format!(
            "\"{}\", sans-serif",
            appearance.font_family.trim().replace('"', "")
        )
    };
    let shadow = if appearance.shadow {
        "0 6px 24px alpha(@overlay_shadow, 0.55)"
    } else {
        "none"
    };
    format!(
        r#"
@define-color overlay_panel {panel};
@define-color overlay_card {card};
@define-color overlay_border {border};
@define-color overlay_text {text};
@define-color overlay_secondary {secondary};
@define-color overlay_accent {accent};
@define-color overlay_button {button};
@define-color overlay_button_hover {button_hover};
@define-color overlay_dock {dock};
@define-color overlay_notification {notification};
@define-color overlay_shadow {shadow_color};

window.quadra-overlay-root,
window.csd,
window.background.csd {{
  background: transparent;
  box-shadow: none;
  border-radius: 0;
  margin: 0;
  padding: 0;
  border: none;
  box-shadow: none;
  color: @overlay_text;
  font-family: {font};
  font-size: {font_size}pt;
}}
.overlay-panel {{
  background-color: alpha(@overlay_panel, {opacity});
  border: {border_width}px solid alpha(@overlay_border, {border_opacity});
  border-radius: {radius}px;
  box-shadow: {shadow};
}}
.overlay-header {{
  background-color: alpha(@overlay_card, 0.45);
  border-radius: {header_radius}px {header_radius}px 0 0;
  min-height: {header_height}px;
}}
.overlay-dock {{
  background-color: alpha(@overlay_dock, {dock_opacity});
  border: 1px solid alpha(@overlay_border, {border_opacity});
  border-radius: {dock_radius}px;
  box-shadow: {shadow};
}}
.overlay-card {{
  background-color: alpha(@overlay_card, 0.55);
  border-radius: {card_radius}px;
}}
.overlay-button {{
  background-color: @overlay_button;
  color: @overlay_text;
  border-radius: {button_radius}px;
  padding: 4px 9px;
  border: none;
}}
.overlay-button:hover {{ background-color: @overlay_button_hover; }}
.overlay-button:checked {{ background-color: alpha(@overlay_accent, 0.28); color: @overlay_text; }}
.overlay-accent {{ color: @overlay_accent; }}
.overlay-secondary {{ color: @overlay_secondary; }}
.overlay-toast {{
  background-color: alpha(@overlay_notification, {toast_opacity});
  border: 1px solid alpha(@overlay_border, {border_opacity});
  border-radius: {toast_radius}px;
  box-shadow: {shadow};
  padding: 10px 14px;
}}
.overlay-entry {{
  background-color: alpha(@overlay_card, 0.55);
  border: 1px solid alpha(@overlay_border, {border_opacity});
  border-radius: {button_radius}px;
  color: @overlay_text;
  padding: 5px 8px;
}}
.overlay-separator {{ background-color: alpha(@overlay_border, 0.16); min-height: 1px; }}
.overlay-title {{ font-weight: 700; }}
.overlay-caption {{ font-size: 0.85em; color: @overlay_secondary; }}
"#,
        panel = theme.panel,
        card = theme.card,
        border = theme.border,
        text = theme.text,
        secondary = theme.secondary_text,
        accent = theme.accent,
        button = theme.button,
        button_hover = theme.button_hover,
        dock = theme.dock,
        notification = theme.notification,
        shadow_color = theme.shadow,
        font = font,
        font_size = 10.0 * appearance.text_scale,
        opacity = appearance.opacity,
        border_width = appearance.border_width,
        border_opacity = appearance.border_opacity,
        radius = appearance.corner_radius,
        header_radius = (appearance.corner_radius - 1.0).max(0.0),
        header_height = appearance.header_height,
        dock_opacity = 0.92,
        dock_radius = 14.0,
        card_radius = (appearance.corner_radius - 2.0).max(0.0),
        button_radius = 6.0,
        toast_opacity = 0.92,
        toast_radius = appearance.corner_radius,
        shadow = shadow,
    )
}
