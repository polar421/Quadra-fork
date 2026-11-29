use iced::widget::{Space, button, column, container, image, mouse_area, row, text};
use iced::{Alignment, Background, Border, Color, ContentFit, Element, Length, Padding, Shadow};

use crate::app::Message;
use crate::icons::{Icon, icon};
use crate::settings::{Appearance, PanelId};
use crate::style::{self, CAPTION, MICRO, TEXT, TEXT_SECONDARY, TEXT_TERTIARY};

pub fn sized(base: f32, scale: f32) -> f32 {
    (base * scale).round().max(base * 0.75)
}

pub fn icon_button(
    kind: Icon,
    size: f32,
    color: Color,
    active: bool,
    message: Message,
) -> Element<'static, Message> {
    button(
        container(icon(kind, size, if active { style::ACCENT } else { color }))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .width(Length::Fixed(size + 10.0))
    .height(Length::Fixed(size + 10.0))
    .padding(Padding::from(0.0))
    .style(style::icon_button_style(active))
    .on_press(message)
    .into()
}

pub fn title_bar(
    id: PanelId,
    kind: Icon,
    title: &'static str,
    pinned: bool,
    scale: f32,
) -> Element<'static, Message> {
    let heading = row![
        icon(kind, sized(12.0, scale), TEXT_SECONDARY),
        text(title)
            .font(style::semibold())
            .size(sized(12.0, scale))
            .color(TEXT_SECONDARY)
            .width(Length::Fill),
    ]
    .spacing(sized(8.0, scale))
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let buttons = row![
        icon_button(
            Icon::Pin,
            sized(12.0, scale),
            if pinned { style::ACCENT } else { TEXT_TERTIARY },
            pinned,
            Message::PinPanel(id),
        ),
        icon_button(
            Icon::Close,
            sized(12.0, scale),
            TEXT_TERTIARY,
            false,
            Message::ClosePanel(id),
        ),
    ]
    .spacing(sized(2.0, scale));

    let content = row![heading, buttons]
        .align_y(Alignment::Center)
        .height(Length::Fixed(sized(30.0, scale)));

    mouse_area(
        container(content)
            .padding(Padding {
                top: 0.0,
                right: sized(6.0, scale),
                bottom: 0.0,
                left: sized(12.0, scale),
            })
            .style(style::title_bar_style()),
    )
    .on_press(Message::BeginDrag(id))
    .into()
}

pub fn panel_frame<'a>(
    appearance: &Appearance,
    active: bool,
    reveal: f32,
    content: Element<'a, Message>,
) -> Element<'a, Message> {
    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .clip(true)
        .style(style::panel_surface(appearance, active, reveal))
        .into()
}

pub fn divider() -> Element<'static, Message> {
    container(Space::new())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(|_theme| container::Style {
            background: Some(Background::Color(style::BORDER)),
            ..container::Style::default()
        })
        .into()
}

pub fn section_title<'a>(label: impl Into<String>, scale: f32) -> Element<'a, Message> {
    text(label.into())
        .font(style::semibold())
        .size(sized(MICRO + 1.0, scale))
        .color(TEXT_TERTIARY)
        .into()
}

pub fn caption<'a>(value: impl Into<String>, scale: f32) -> Element<'a, Message> {
    text(value.into())
        .font(style::FONT)
        .size(sized(CAPTION, scale))
        .color(TEXT_TERTIARY)
        .into()
}

pub fn chip<'a>(label: impl Into<String>, scale: f32) -> Element<'a, Message> {
    container(
        text(label.into())
            .font(style::FONT)
            .size(sized(MICRO + 1.0, scale))
            .color(TEXT_SECONDARY),
    )
    .padding(Padding {
        top: sized(4.0, scale),
        right: sized(9.0, scale),
        bottom: sized(4.0, scale),
        left: sized(9.0, scale),
    })
    .style(style::chip_style())
    .into()
}

pub fn status_chip<'a>(label: impl Into<String>, color: Color, scale: f32) -> Element<'a, Message> {
    container(
        text(label.into())
            .font(style::FONT)
            .size(sized(MICRO, scale))
            .color(color),
    )
    .padding(Padding {
        top: sized(3.0, scale),
        right: sized(8.0, scale),
        bottom: sized(3.0, scale),
        left: sized(8.0, scale),
    })
    .style(move |_theme| container::Style {
        background: Some(Background::Color(Color { a: 0.08, ..color })),
        border: Border {
            color: Color { a: 0.22, ..color },
            width: 1.0,
            radius: 4.0.into(),
        },
        ..container::Style::default()
    })
    .into()
}

pub fn tab<'a>(
    label: impl Into<String>,
    selected: bool,
    message: Message,
    scale: f32,
) -> Element<'a, Message> {
    let line = container(Space::new())
        .width(Length::Fill)
        .height(Length::Fixed(2.0))
        .style(move |_theme| container::Style {
            background: Some(Background::Color(if selected {
                TEXT
            } else {
                Color::TRANSPARENT
            })),
            border: Border {
                radius: 2.0.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });

    button(
        column![
            text(label.into())
                .font(style::FONT)
                .size(sized(11.5, scale))
                .color(if selected { TEXT } else { TEXT_TERTIARY }),
            container(line).padding(Padding {
                top: sized(5.0, scale),
                right: 0.0,
                bottom: 0.0,
                left: 0.0,
            }),
        ]
        .spacing(0)
        .align_x(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(Padding {
        top: sized(5.0, scale),
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    })
    .style(|_theme, _status| button::Style {
        background: None,
        text_color: TEXT,
        border: Border::default(),
        shadow: Shadow::default(),
        snap: true,
        ..button::Style::default()
    })
    .on_press(message)
    .into()
}

pub fn switch<'a>(on: bool, message: Message, scale: f32) -> Element<'a, Message> {
    let width = sized(30.0, scale);
    let height = sized(16.0, scale);
    let knob = sized(12.0, scale);
    let inset = (height - knob) / 2.0;

    let track = container(
        container(Space::new())
            .width(Length::Fixed(knob))
            .height(Length::Fixed(knob))
            .style(move |_theme| container::Style {
                background: Some(Background::Color(if on {
                    Color::from_rgba(1.0, 1.0, 1.0, 0.95)
                } else {
                    Color::from_rgba(1.0, 1.0, 1.0, 0.55)
                })),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: (knob / 2.0).into(),
                },
                ..container::Style::default()
            }),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(Padding {
        top: inset,
        right: 0.0,
        bottom: inset,
        left: if on { width - knob - inset } else { inset },
    })
    .style(move |_theme| container::Style {
        background: Some(Background::Color(if on {
            style::ACCENT
        } else {
            Color::from_rgba(1.0, 1.0, 1.0, 0.10)
        })),
        border: Border {
            color: if on {
                Color::TRANSPARENT
            } else {
                Color::from_rgba(1.0, 1.0, 1.0, 0.22)
            },
            width: 1.0,
            radius: (height / 2.0).into(),
        },
        ..container::Style::default()
    });

    container(
        mouse_area(track)
            .on_press(message)
            .interaction(iced::mouse::Interaction::Pointer),
    )
    .width(Length::Fixed(width))
    .height(Length::Fixed(height))
    .clip(true)
    .into()
}

pub fn avatar<'a>(
    initials: impl Into<String>,
    color: u32,
    size: f32,
    ring: Option<Color>,
) -> Element<'a, Message> {
    let background = Color::from_rgb8(
        ((color >> 16) & 0xFF) as u8,
        ((color >> 8) & 0xFF) as u8,
        (color & 0xFF) as u8,
    );
    let top = Color::from_rgba(
        (background.r * 1.35).min(1.0),
        (background.g * 1.35).min(1.0),
        (background.b * 1.35).min(1.0),
        0.95,
    );

    container(
        text(initials.into())
            .font(style::semibold())
            .size((size * 0.30).max(8.0))
            .color(Color::from_rgba(1.0, 1.0, 1.0, 0.92)),
    )
    .width(Length::Fixed(size))
    .height(Length::Fixed(size))
    .center_x(Length::Fixed(size))
    .center_y(Length::Fixed(size))
    .style(move |_theme| container::Style {
        background: Some(Background::Gradient(iced::Gradient::Linear(
            iced::gradient::Linear::new(iced::Radians(std::f32::consts::FRAC_PI_2))
                .add_stop(0.0, top)
                .add_stop(1.0, background),
        ))),
        border: Border {
            color: ring.unwrap_or(Color::TRANSPARENT),
            width: ring.map_or(0.0, |_| 1.5),
            radius: (size / 2.0).into(),
        },
        ..container::Style::default()
    })
    .into()
}

pub fn picture(
    handle: image::Handle,
    width: f32,
    height: f32,
    radius: f32,
) -> Element<'static, Message> {
    container(
        image(handle)
            .width(Length::Fill)
            .height(Length::Fill)
            .content_fit(ContentFit::Cover),
    )
    .width(Length::Fixed(width))
    .height(Length::Fixed(height))
    .clip(true)
    .style(move |_theme| container::Style {
        border: Border {
            color: style::BORDER,
            width: 1.0,
            radius: radius.into(),
        },
        ..container::Style::default()
    })
    .into()
}

pub fn avatar_picture(
    handle: image::Handle,
    size: f32,
    ring: Option<Color>,
) -> Element<'static, Message> {
    container(
        image(handle)
            .width(Length::Fill)
            .height(Length::Fill)
            .content_fit(ContentFit::Cover),
    )
    .width(Length::Fixed(size))
    .height(Length::Fixed(size))
    .clip(true)
    .style(move |_theme| container::Style {
        border: Border {
            color: ring.unwrap_or(style::BORDER),
            width: 1.0,
            radius: (size / 2.0).into(),
        },
        ..container::Style::default()
    })
    .into()
}

pub fn fallback_art(
    kind: Icon,
    tint: Color,
    width: f32,
    height: f32,
    radius: f32,
) -> Element<'static, Message> {
    let top = Color::from_rgba(
        (tint.r * 1.2).min(1.0),
        (tint.g * 1.2).min(1.0),
        (tint.b * 1.2).min(1.0),
        0.92,
    );
    container(icon(
        kind,
        (height * 0.28).clamp(12.0, 22.0),
        Color::from_rgba(1.0, 1.0, 1.0, 0.62),
    ))
    .width(Length::Fixed(width))
    .height(Length::Fixed(height))
    .center_x(Length::Fixed(width))
    .center_y(Length::Fixed(height))
    .style(move |_theme| container::Style {
        background: Some(Background::Gradient(iced::Gradient::Linear(
            iced::gradient::Linear::new(iced::Radians(std::f32::consts::FRAC_PI_2))
                .add_stop(0.0, top)
                .add_stop(1.0, Color::from_rgba(0.035, 0.035, 0.045, 0.96)),
        ))),
        border: Border {
            color: style::BORDER,
            width: 1.0,
            radius: radius.into(),
        },
        ..container::Style::default()
    })
    .into()
}

pub fn action_button<'a>(
    label: impl Into<String>,
    message: Message,
    scale: f32,
    light: bool,
) -> Element<'a, Message> {
    button(
        text(label.into())
            .font(style::medium())
            .size(sized(11.5, scale)),
    )
    .padding(Padding {
        top: sized(5.0, scale),
        right: sized(12.0, scale),
        bottom: sized(5.0, scale),
        left: sized(12.0, scale),
    })
    .style(if light {
        style::light_button
    } else {
        style::accent_button
    })
    .on_press(message)
    .into()
}

pub fn quiet_icon_action<'a>(
    kind: Icon,
    label: impl Into<String>,
    message: Message,
    scale: f32,
) -> Element<'a, Message> {
    button(
        row![
            icon(kind, sized(12.0, scale), TEXT_SECONDARY),
            text(label.into())
                .font(style::FONT)
                .size(sized(11.0, scale))
                .color(TEXT_SECONDARY),
        ]
        .spacing(sized(6.0, scale))
        .align_y(Alignment::Center),
    )
    .padding(Padding {
        top: sized(4.0, scale),
        right: sized(8.0, scale),
        bottom: sized(4.0, scale),
        left: sized(6.0, scale),
    })
    .style(style::quiet_button)
    .on_press(message)
    .into()
}

pub fn field<'a>(content: Element<'a, Message>, appearance: &Appearance) -> Element<'a, Message> {
    container(content)
        .padding(Padding {
            top: 6.0,
            right: 8.0,
            bottom: 6.0,
            left: 8.0,
        })
        .style(style::field_style(appearance))
        .into()
}

pub fn vertical_spacer<'a>(height: f32) -> Element<'a, Message> {
    Space::new().height(Length::Fixed(height)).into()
}
