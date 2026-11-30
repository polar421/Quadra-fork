use iced::widget::{Space, button, column, container, image, mouse_area, row, text, tooltip};
use iced::{Alignment, Background, Border, Color, ContentFit, Element, Length, Padding, Shadow};

use crate::app::{Message, PinStatus, ResizeEdge};
use crate::focus::focusable;
use crate::icons::{Icon, icon, icon_active};
use crate::settings::{Appearance, PanelId};
use crate::style::{self, CAPTION, MICRO};

pub fn sized(base: f32, scale: f32) -> f32 {
    (base * scale * style::text_scale())
        .round()
        .max(base * 0.75)
}

/// An icon-only control whose icon, tooltip label and message are one unit.
///
/// Keeping the three together stops a tooltip from describing a different
/// action than the button actually sends. The tests in this module pin every
/// mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconControl {
    PinPanel(PanelId, bool),
    RetryPin(PanelId),
    ClosePanel(PanelId),
    HideHistory,
    RestoreHistory,
    HideHistoryEntry(u64),
    BrowserBack,
    BrowserForward,
    BrowserReload,
    DockMore,
    FriendInvites,
    DockClose,
    ToastDismiss(u64),
    HideBadge,
    Favorite(u64, bool),
}

#[derive(Debug, Clone)]
pub struct IconAction {
    pub icon: Icon,
    pub label: &'static str,
    pub message: Message,
}

impl IconControl {
    pub fn action(self) -> IconAction {
        match self {
            IconControl::PinPanel(id, pinned) => IconAction {
                icon: Icon::Pin,
                label: if pinned { "Unpin panel" } else { "Pin panel" },
                message: Message::PinPanel(id),
            },
            IconControl::RetryPin(id) => IconAction {
                icon: Icon::Refresh,
                label: "Retry panel pin",
                message: Message::RetryPin(id),
            },
            IconControl::ClosePanel(id) => IconAction {
                icon: Icon::Close,
                label: "Close panel",
                message: Message::ClosePanel(id),
            },
            IconControl::HideHistory => IconAction {
                icon: Icon::Delete,
                label: "Hide history",
                message: Message::ClearHistory,
            },
            IconControl::RestoreHistory => IconAction {
                icon: Icon::Eye,
                label: "Show hidden history",
                message: Message::RestoreHistory,
            },
            IconControl::HideHistoryEntry(place_id) => IconAction {
                icon: Icon::Close,
                label: "Hide from history",
                message: Message::HideHistory(place_id),
            },
            IconControl::BrowserBack => IconAction {
                icon: Icon::Back,
                label: "Go back",
                message: Message::PreviewAction(
                    "Back navigation arrives with the embedded browser",
                ),
            },
            IconControl::BrowserForward => IconAction {
                icon: Icon::Forward,
                label: "Go forward",
                message: Message::PreviewAction(
                    "Forward navigation arrives with the embedded browser",
                ),
            },
            IconControl::BrowserReload => IconAction {
                icon: Icon::Refresh,
                label: "Reload page",
                message: Message::PreviewAction("Reload arrives with the embedded browser"),
            },
            IconControl::DockMore => IconAction {
                icon: Icon::More,
                label: "More actions",
                message: Message::PreviewAction("More overlay actions aren't implemented yet"),
            },
            IconControl::FriendInvites => IconAction {
                icon: Icon::Plus,
                label: "Friend invites",
                message: Message::PreviewAction(
                    "Friend invites arrive with the Roblox social backend",
                ),
            },
            IconControl::DockClose => IconAction {
                icon: Icon::Close,
                label: "Hide overlay",
                message: Message::CloseOverlay,
            },
            IconControl::ToastDismiss(id) => IconAction {
                icon: Icon::Close,
                label: "Dismiss notification",
                message: Message::ToastClose(id),
            },
            IconControl::HideBadge => IconAction {
                icon: Icon::Delete,
                label: "Hide badge",
                message: Message::PreviewAction("Badge hiding isn't implemented yet"),
            },
            IconControl::Favorite(place_id, favorite) => IconAction {
                icon: Icon::Star,
                label: if favorite {
                    "Remove from favorites"
                } else {
                    "Add to favorites"
                },
                message: Message::ToggleFavorite(place_id),
            },
        }
    }
}

pub fn icon_button(
    kind: Icon,
    size: f32,
    color: Color,
    active: bool,
    message: Message,
    label: &'static str,
) -> Element<'static, Message> {
    icon_button_target(
        kind,
        size,
        (size + 16.0).max(32.0),
        color,
        active,
        message,
        style::HoverTarget::Buttons,
        label,
    )
}

pub fn icon_button_target(
    kind: Icon,
    glyph_size: f32,
    box_size: f32,
    color: Color,
    active: bool,
    message: Message,
    target: style::HoverTarget,
    label: &'static str,
) -> Element<'static, Message> {
    icon_button_target_at(
        kind,
        glyph_size,
        box_size,
        color,
        active,
        message,
        target,
        label,
        tooltip::Position::Top,
    )
}

/// Title-bar controls sit against the top edge of some panels; a tooltip
/// above them would be clipped by the window. Place those labels below the
/// button instead.
pub fn icon_button_target_below(
    kind: Icon,
    glyph_size: f32,
    box_size: f32,
    color: Color,
    active: bool,
    message: Message,
    target: style::HoverTarget,
    label: &'static str,
) -> Element<'static, Message> {
    icon_button_target_at(
        kind,
        glyph_size,
        box_size,
        color,
        active,
        message,
        target,
        label,
        tooltip::Position::Bottom,
    )
}

pub fn icon_control_button(
    control: IconControl,
    size: f32,
    color: Color,
    active: bool,
) -> Element<'static, Message> {
    let action = control.action();
    icon_button(
        action.icon,
        size,
        color,
        active,
        action.message,
        action.label,
    )
}

pub fn icon_control_button_target(
    control: IconControl,
    glyph_size: f32,
    box_size: f32,
    color: Color,
    active: bool,
    target: style::HoverTarget,
) -> Element<'static, Message> {
    let action = control.action();
    icon_button_target(
        action.icon,
        glyph_size,
        box_size,
        color,
        active,
        action.message,
        target,
        action.label,
    )
}

pub fn icon_control_button_below(
    control: IconControl,
    glyph_size: f32,
    box_size: f32,
    color: Color,
    active: bool,
    target: style::HoverTarget,
) -> Element<'static, Message> {
    let action = control.action();
    icon_control_button_below_label(
        control,
        glyph_size,
        box_size,
        color,
        active,
        target,
        action.label,
    )
}

/// A dock switch. Its chip stays lit while the window it controls is open, so
/// the bar shows which windows are up without waiting for a hover.
pub fn dock_toggle_button(
    kind: Icon,
    active: bool,
    message: Message,
    label: &'static str,
    glyph_size: f32,
    box_size: f32,
) -> Element<'static, Message> {
    let box_size = box_size.round().max(24.0);
    let control = button(
        container(icon_active(
            kind,
            active,
            glyph_size,
            if active {
                style::accent()
            } else {
                style::text_secondary()
            },
        ))
        .center_x(Length::Fill)
        .center_y(Length::Fill),
    )
    .width(Length::Fixed(box_size))
    .height(Length::Fixed(box_size))
    .padding(Padding::from(0.0))
    .style(style::dock_toggle_style(active))
    .on_press(message.clone());
    icon_tooltip_at(
        focusable(control, message),
        label,
        glyph_size * 0.62,
        tooltip::Position::Top,
    )
}

pub fn icon_control_button_below_label(
    control: IconControl,
    glyph_size: f32,
    box_size: f32,
    color: Color,
    active: bool,
    target: style::HoverTarget,
    label: &'static str,
) -> Element<'static, Message> {
    let action = control.action();
    icon_button_target_below(
        action.icon,
        glyph_size,
        box_size,
        color,
        active,
        action.message,
        target,
        label,
    )
}

fn icon_button_target_at(
    kind: Icon,
    glyph_size: f32,
    box_size: f32,
    color: Color,
    active: bool,
    message: Message,
    target: style::HoverTarget,
    label: &'static str,
    position: tooltip::Position,
) -> Element<'static, Message> {
    let box_size = box_size.round().max(24.0);
    let control = button(
        container(icon_active(
            kind,
            active,
            glyph_size,
            if active { style::accent() } else { color },
        ))
        .center_x(Length::Fill)
        .center_y(Length::Fill),
    )
    .width(Length::Fixed(box_size))
    .height(Length::Fixed(box_size))
    .padding(Padding::from(0.0))
    .style(style::icon_button_style_for(active, target))
    .on_press(message.clone());
    icon_tooltip_at(
        focusable(control, message),
        label,
        glyph_size * 0.62,
        position,
    )
}

pub fn icon_tooltip<'a>(
    content: Element<'a, Message>,
    label: &'static str,
    text_size: f32,
) -> Element<'a, Message> {
    icon_tooltip_at(content, label, text_size, tooltip::Position::Top)
}

fn icon_tooltip_at<'a>(
    content: Element<'a, Message>,
    label: &'static str,
    text_size: f32,
    position: tooltip::Position,
) -> Element<'a, Message> {
    tooltip(
        content,
        text(label)
            .font(style::font())
            .size(text_size.clamp(9.0, 14.0))
            .color(style::text()),
        position,
    )
    .gap(4.0)
    .into()
}

pub fn title_bar(
    id: PanelId,
    kind: Icon,
    title: &'static str,
    pinned: bool,
    pin_status: PinStatus,
    focused: bool,
    scale: f32,
) -> Element<'static, Message> {
    let heading = row![
        icon_active(
            kind,
            pinned || focused,
            sized(20.0, scale),
            style::text_secondary()
        ),
        text(title)
            .font(style::semibold())
            .size(sized(12.0, scale))
            .color(style::text_secondary())
            .width(Length::Fill),
    ]
    .spacing(sized(8.0, scale))
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let pin_applied = pinned && pin_status == PinStatus::Applied;
    let pin_label = match (pinned, pin_status) {
        (true, PinStatus::Failed) => "Unpin panel (pin failed)",
        (true, PinStatus::Pending) => "Unpin panel (pin pending)",
        (true, _) => "Unpin panel",
        _ => "Pin panel",
    };
    let mut buttons = row![icon_control_button_below_label(
        IconControl::PinPanel(id, pinned),
        sized(16.0, scale),
        sized(28.0, scale),
        if pin_applied {
            style::accent()
        } else {
            style::text_tertiary()
        },
        pin_applied,
        style::HoverTarget::Buttons,
        pin_label,
    )]
    .spacing(sized(2.0, scale));
    if pinned && pin_status == PinStatus::Failed {
        buttons = buttons.push(icon_control_button_below(
            IconControl::RetryPin(id),
            sized(16.0, scale),
            sized(28.0, scale),
            style::text_tertiary(),
            false,
            style::HoverTarget::Buttons,
        ));
    }
    buttons = buttons.push(icon_control_button_below(
        IconControl::ClosePanel(id),
        sized(16.0, scale),
        sized(28.0, scale),
        style::text_tertiary(),
        false,
        style::HoverTarget::Buttons,
    ));

    let content = row![heading, buttons]
        .align_y(Alignment::Center)
        .height(Length::Fixed(sized(style::header_height(), scale)));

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

pub fn panel_resize_handles(
    id: PanelId,
    width: f32,
    height: f32,
    scale: f32,
    pinned: bool,
) -> Element<'static, Message> {
    let edge = (8.0 * scale).round().clamp(6.0, 12.0);
    let corner = (12.0 * scale).round().clamp(edge, 18.0);
    let handle =
        |edge_kind: ResizeEdge, width: Length, height: Length| -> Element<'static, Message> {
            let message = if pinned {
                Message::BeginPinnedResize(id, edge_kind)
            } else {
                Message::BeginResize(id, edge_kind)
            };
            mouse_area(Space::new().width(width).height(height))
                .interaction(edge_kind.cursor())
                .on_press(message)
                .into()
        };

    column![
        row![
            handle(
                ResizeEdge::NorthWest,
                Length::Fixed(corner),
                Length::Fixed(corner)
            ),
            handle(ResizeEdge::North, Length::Fill, Length::Fixed(edge)),
            handle(
                ResizeEdge::NorthEast,
                Length::Fixed(corner),
                Length::Fixed(corner)
            ),
        ]
        .align_y(Alignment::Start),
        row![
            handle(ResizeEdge::West, Length::Fixed(edge), Length::Fill),
            Space::new().width(Length::Fill).height(Length::Fill),
            handle(ResizeEdge::East, Length::Fixed(edge), Length::Fill),
        ]
        .height(Length::Fill),
        row![
            handle(
                ResizeEdge::SouthWest,
                Length::Fixed(corner),
                Length::Fixed(corner)
            ),
            handle(ResizeEdge::South, Length::Fill, Length::Fixed(edge)),
            handle(
                ResizeEdge::SouthEast,
                Length::Fixed(corner),
                Length::Fixed(corner)
            ),
        ]
        .align_y(Alignment::End),
    ]
    .width(Length::Fixed(width.max(1.0)))
    .height(Length::Fixed(height.max(1.0)))
    .into()
}

pub fn divider() -> Element<'static, Message> {
    container(Space::new())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(|_theme| container::Style {
            background: Some(Background::Color(style::border())),
            ..container::Style::default()
        })
        .into()
}

pub fn section_title<'a>(label: impl Into<String>, scale: f32) -> Element<'a, Message> {
    text(label.into())
        .font(style::semibold())
        .size(sized(MICRO + 1.0, scale))
        .color(style::text_tertiary())
        .into()
}

pub fn caption<'a>(value: impl Into<String>, scale: f32) -> Element<'a, Message> {
    text(value.into())
        .font(style::font())
        .size(sized(CAPTION, scale))
        .color(style::text_tertiary())
        .into()
}

pub fn chip<'a>(label: impl Into<String>, scale: f32) -> Element<'a, Message> {
    container(
        text(label.into())
            .font(style::font())
            .size(sized(MICRO + 1.0, scale))
            .color(style::text_secondary()),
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
            .font(style::font())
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
                style::text()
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
                .font(style::font())
                .size(sized(11.5, scale))
                .color(if selected {
                    style::text()
                } else {
                    style::text_tertiary()
                }),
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
        text_color: style::text(),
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
                background: Some(Background::Color(style::switch_knob(on))),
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
        background: Some(Background::Color(style::switch_track(on))),
        border: Border {
            color: style::switch_border(on),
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
            color: style::border(),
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
            color: ring.unwrap_or(style::border()),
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
        (height * 0.32).clamp(18.0, 28.0),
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
            color: style::border(),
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
            icon(kind, sized(16.0, scale), style::text_secondary()),
            text(label.into())
                .font(style::font())
                .size(sized(11.0, scale))
                .color(style::text_secondary()),
        ]
        .spacing(sized(6.0, scale))
        .align_y(Alignment::Center),
    )
    .padding(Padding {
        top: sized(5.0, scale),
        right: sized(8.0, scale),
        bottom: sized(5.0, scale),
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn expected(control: IconControl, icon: Icon, label: &'static str) -> Message {
        let action = control.action();
        assert_eq!(action.icon, icon, "{control:?}");
        assert_eq!(action.label, label, "{control:?}");
        action.message
    }

    fn assert_preview(message: Message, expected: &str) {
        match message {
            Message::PreviewAction(actual) => assert_eq!(actual, expected),
            other => panic!("expected a preview action, got {other:?}"),
        }
    }

    #[test]
    fn icon_only_controls_keep_their_original_action_and_tooltip() {
        let panel = PanelId::History;

        assert!(matches!(
            expected(IconControl::PinPanel(panel, false), Icon::Pin, "Pin panel"),
            Message::PinPanel(id) if id == panel
        ));
        assert!(matches!(
            expected(IconControl::PinPanel(panel, true), Icon::Pin, "Unpin panel"),
            Message::PinPanel(id) if id == panel
        ));
        assert!(matches!(
            expected(IconControl::RetryPin(panel), Icon::Refresh, "Retry panel pin"),
            Message::RetryPin(id) if id == panel
        ));
        assert!(matches!(
            expected(IconControl::ClosePanel(panel), Icon::Close, "Close panel"),
            Message::ClosePanel(id) if id == panel
        ));
        assert!(matches!(
            expected(IconControl::HideHistory, Icon::Delete, "Hide history"),
            Message::ClearHistory
        ));
        assert!(matches!(
            expected(
                IconControl::RestoreHistory,
                Icon::Eye,
                "Show hidden history"
            ),
            Message::RestoreHistory
        ));
        assert!(matches!(
            expected(
                IconControl::HideHistoryEntry(42),
                Icon::Close,
                "Hide from history"
            ),
            Message::HideHistory(42)
        ));

        assert_preview(
            expected(IconControl::BrowserBack, Icon::Back, "Go back"),
            "Back navigation arrives with the embedded browser",
        );
        assert_preview(
            expected(IconControl::BrowserForward, Icon::Forward, "Go forward"),
            "Forward navigation arrives with the embedded browser",
        );
        assert_preview(
            expected(IconControl::BrowserReload, Icon::Refresh, "Reload page"),
            "Reload arrives with the embedded browser",
        );
        assert_preview(
            expected(IconControl::DockMore, Icon::More, "More actions"),
            "More overlay actions aren't implemented yet",
        );
        assert_preview(
            expected(IconControl::FriendInvites, Icon::Plus, "Friend invites"),
            "Friend invites arrive with the Roblox social backend",
        );
        assert!(matches!(
            expected(IconControl::DockClose, Icon::Close, "Hide overlay"),
            Message::CloseOverlay
        ));
        assert!(matches!(
            expected(
                IconControl::ToastDismiss(7),
                Icon::Close,
                "Dismiss notification"
            ),
            Message::ToastClose(7)
        ));
        assert_preview(
            expected(IconControl::HideBadge, Icon::Delete, "Hide badge"),
            "Badge hiding isn't implemented yet",
        );
        assert!(matches!(
            expected(
                IconControl::Favorite(42, false),
                Icon::Star,
                "Add to favorites"
            ),
            Message::ToggleFavorite(42)
        ));
        assert!(matches!(
            expected(
                IconControl::Favorite(42, true),
                Icon::Star,
                "Remove from favorites"
            ),
            Message::ToggleFavorite(42)
        ));
    }

    #[test]
    fn icon_only_control_tooltips_are_distinct_and_non_empty() {
        let panel = PanelId::Servers;
        let controls = [
            IconControl::PinPanel(panel, false),
            IconControl::PinPanel(panel, true),
            IconControl::RetryPin(panel),
            IconControl::ClosePanel(panel),
            IconControl::HideHistory,
            IconControl::RestoreHistory,
            IconControl::HideHistoryEntry(1),
            IconControl::BrowserBack,
            IconControl::BrowserForward,
            IconControl::BrowserReload,
            IconControl::DockMore,
            IconControl::FriendInvites,
            IconControl::DockClose,
            IconControl::ToastDismiss(1),
            IconControl::HideBadge,
            IconControl::Favorite(1, false),
            IconControl::Favorite(1, true),
        ];
        let mut labels = HashSet::new();
        for control in controls {
            let action = control.action();
            assert!(
                !action.label.trim().is_empty(),
                "{control:?} has no tooltip"
            );
            assert_eq!(action.label.trim(), action.label, "{control:?} has padding");
            assert!(
                labels.insert(action.label),
                "duplicate tooltip label {:?}",
                action.label
            );
        }
    }
}
