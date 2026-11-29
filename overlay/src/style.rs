use iced::font::Weight;
use iced::gradient::Linear;
use iced::widget::{button, container, text_editor, text_input};
use iced::{Background, Border, Color, Font, Radians, Shadow, Theme, Vector, color};

use crate::settings::Appearance;

pub const FONT: Font = Font::with_name("Inter");
pub const MONO: Font = Font::with_name("JetBrains Mono");

pub const TEXT: Color = color!(0xECECF1);
pub const TEXT_SECONDARY: Color = color!(0xA8A8B3);
pub const TEXT_TERTIARY: Color = color!(0x77777F);
pub const ACCENT: Color = color!(0x6C93FF);
pub const ACCENT_SOFT: Color = Color::from_rgba(0.42, 0.58, 1.0, 0.16);
pub const WARNING: Color = color!(0xF0B357);
pub const SUCCESS: Color = color!(0x7DD3A0);
pub const DANGER: Color = color!(0xF07A7A);

pub const PANEL_BACKGROUND: Color = Color::from_rgba(0.09, 0.091, 0.105, 1.0);
pub const CARD_BACKGROUND: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.05);
pub const CARD_BACKGROUND_STRONG: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.085);
pub const BORDER: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.085);
pub const BORDER_STRONG: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.16);
pub const HOVER: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.07);
pub const PRESSED: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.11);
pub const DIALOG_BACKGROUND: Color = Color::from_rgba(0.075, 0.076, 0.09, 1.0);

pub const CAPTION: f32 = 11.0;
pub const MICRO: f32 = 10.0;

pub fn semibold() -> Font {
    Font {
        weight: Weight::Semibold,
        ..FONT
    }
}

pub fn medium() -> Font {
    Font {
        weight: Weight::Medium,
        ..FONT
    }
}

pub fn panel_radius(appearance: &Appearance) -> f32 {
    appearance.corner_radius
}

pub fn panel_surface(
    appearance: &Appearance,
    active: bool,
    reveal: f32,
) -> impl Fn(&Theme) -> container::Style + use<> {
    let opacity = (appearance.opacity * reveal.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    let radius = panel_radius(appearance);
    let animations = appearance.animations;
    let acrylic = appearance.acrylic;
    move |_theme| container::Style {
        background: Some(if acrylic {
            Background::Gradient(iced::Gradient::Linear(
                Linear::new(Radians(std::f32::consts::FRAC_PI_2))
                    .add_stop(
                        0.0,
                        Color::from_rgba(0.105, 0.108, 0.125, (opacity + 0.035).min(1.0)),
                    )
                    .add_stop(0.52, Color::from_rgba(0.060, 0.062, 0.074, opacity))
                    .add_stop(1.0, Color::from_rgba(0.040, 0.042, 0.052, opacity)),
            ))
        } else {
            Background::Color(Color {
                a: opacity,
                ..PANEL_BACKGROUND
            })
        }),
        border: Border {
            color: if active { BORDER_STRONG } else { BORDER },
            width: 1.0,
            radius: radius.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if animations { 0.58 } else { 0.46 }),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 30.0,
        },
        ..container::Style::default()
    }
}

pub fn title_bar_style() -> impl Fn(&Theme) -> container::Style {
    |_theme| container::Style {
        background: Some(Background::Gradient(iced::Gradient::Linear(
            Linear::new(Radians(std::f32::consts::FRAC_PI_2))
                .add_stop(0.0, Color::from_rgba(1.0, 1.0, 1.0, 0.035))
                .add_stop(1.0, Color::from_rgba(1.0, 1.0, 1.0, 0.008)),
        ))),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 0.0.into(),
        },
        ..container::Style::default()
    }
}

pub fn card_style(radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Gradient(iced::Gradient::Linear(
            Linear::new(Radians(std::f32::consts::FRAC_PI_2))
                .add_stop(0.0, Color::from_rgba(1.0, 1.0, 1.0, 0.065))
                .add_stop(1.0, CARD_BACKGROUND),
        ))),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: radius.into(),
        },
        ..container::Style::default()
    }
}

pub fn field_style(appearance: &Appearance) -> impl Fn(&Theme) -> container::Style + use<> {
    let radius = (panel_radius(appearance) - 2.0).max(4.0);
    move |_theme| container::Style {
        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.25))),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: radius.into(),
        },
        ..container::Style::default()
    }
}

pub fn text_field_style(_theme: &Theme, _status: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.22)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 5.0.into(),
        },
        icon: TEXT_TERTIARY,
        placeholder: TEXT_TERTIARY,
        value: TEXT,
        selection: ACCENT_SOFT,
    }
}

pub fn editor_style(_theme: &Theme, _status: text_editor::Status) -> text_editor::Style {
    text_editor::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        placeholder: TEXT_TERTIARY,
        value: TEXT,
        selection: ACCENT_SOFT,
    }
}

pub fn quiet_button(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => Some(Background::Color(HOVER)),
        button::Status::Pressed => Some(Background::Color(PRESSED)),
        _ => None,
    };
    button::Style {
        background,
        text_color: TEXT_SECONDARY,
        border: Border::default(),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn icon_button_style(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| button::Style {
        background: match status {
            button::Status::Hovered => Some(Background::Color(HOVER)),
            button::Status::Pressed => Some(Background::Color(PRESSED)),
            _ => None,
        },
        text_color: if active { TEXT } else { TEXT_SECONDARY },
        border: Border::default(),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn accent_button(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => color!(0x7DA1FF),
        button::Status::Pressed => color!(0x5B82F0),
        _ => ACCENT,
    };
    button::Style {
        background: Some(Background::Color(background)),
        text_color: color!(0x0B1020),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 5.0.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn light_button(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered => color!(0xF4F4F6),
        button::Status::Pressed => color!(0xD9D9DE),
        _ => color!(0xEDEDF0),
    };
    button::Style {
        background: Some(Background::Color(background)),
        text_color: color!(0x121216),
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
            Some(Background::Color(CARD_BACKGROUND_STRONG))
        } else if matches!(status, button::Status::Hovered) {
            Some(Background::Color(HOVER))
        } else {
            None
        };
        button::Style {
            background,
            text_color: if selected { TEXT } else { TEXT_SECONDARY },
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
    |_theme| container::Style {
        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.28))),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 5.0.into(),
        },
        ..container::Style::default()
    }
}

pub fn app_style(_theme: &iced::Theme) -> iced::theme::Style {
    iced::theme::Style {
        background_color: Color::TRANSPARENT,
        text_color: TEXT,
    }
}

pub fn iced_theme() -> Theme {
    Theme::custom(
        "Quadra overlay",
        iced::theme::Palette {
            background: PANEL_BACKGROUND,
            text: TEXT,
            primary: ACCENT,
            success: SUCCESS,
            warning: WARNING,
            danger: DANGER,
        },
    )
}
