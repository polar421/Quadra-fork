use iced::widget::{Space, column, container, mouse_area, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, Shadow, Vector};
use std::time::{Duration, Instant};

use crate::app::Message;
use crate::icons::{Icon, icon, icon_filled};
use crate::settings::{ToastAnimation, ToastSettings};
use crate::style::{self, CAPTION};
use crate::widgets::{IconControl, icon_control_button_target, sized};

/// Logical width of one notification card before the toast-window padding.
pub const CARD_WIDTH: f32 = 340.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    General,
    Server,
    #[allow(dead_code)]
    Friend,
    #[allow(dead_code)]
    Badge,
    Hint,
}

impl ToastKind {
    pub fn icon(self) -> Icon {
        match self {
            ToastKind::General | ToastKind::Hint => Icon::Sparkle,
            ToastKind::Server => Icon::Servers,
            ToastKind::Friend => Icon::People,
            ToastKind::Badge => Icon::Badges,
        }
    }

    pub fn color(self) -> Color {
        match self {
            ToastKind::General | ToastKind::Hint => style::accent(),
            ToastKind::Server => style::success(),
            ToastKind::Friend => Color::from_rgb(0.55, 0.78, 1.0),
            ToastKind::Badge => style::warning(),
        }
    }

    pub fn header(self) -> &'static str {
        match self {
            ToastKind::General | ToastKind::Hint => "Quadra",
            ToastKind::Server => "Server joined",
            ToastKind::Friend => "Friends",
            ToastKind::Badge => "Badge earned",
        }
    }
}

pub struct Toast {
    pub id: u64,
    pub title: String,
    pub message: String,
    pub kind: ToastKind,
    pub created: Instant,
    pub duration: Duration,
}

impl Toast {
    pub fn new(
        id: u64,
        title: impl Into<String>,
        message: impl Into<String>,
        kind: ToastKind,
        seconds: u32,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            message: message.into(),
            kind,
            created: Instant::now(),
            duration: Duration::from_secs(seconds as u64),
        }
    }

    pub fn progress(&self, animations: bool) -> f32 {
        if !animations {
            return 1.0;
        }
        (self.created.elapsed().as_secs_f32() / 0.28).clamp(0.0, 1.0)
    }

    pub fn exit_progress(&self, animations: bool) -> f32 {
        if !animations {
            return 1.0;
        }
        let lifetime = self.duration.as_secs_f32();
        let elapsed = self.created.elapsed().as_secs_f32();
        ((lifetime - elapsed) / 0.22).clamp(0.0, 1.0)
    }

    pub fn is_done(&self) -> bool {
        self.created.elapsed() >= self.duration
    }
}

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

pub fn view<'a>(
    toast: &'a Toast,
    settings: &ToastSettings,
    animations: bool,
    scale: f32,
) -> Element<'a, Message> {
    let appear = ease_out_cubic(toast.progress(animations));
    let exit = ease_out_cubic(toast.exit_progress(animations));
    let presence = appear.min(exit);
    let offset = match settings.animation {
        ToastAnimation::Slide => (1.0 - presence) * 18.0,
        ToastAnimation::SideSlide => (1.0 - presence) * 60.0,
        ToastAnimation::Fade | ToastAnimation::None => 0.0,
        ToastAnimation::Pop => 0.0,
    };
    let opacity = match settings.animation {
        ToastAnimation::Fade => presence,
        ToastAnimation::None => 1.0,
        _ => 1.0,
    };
    let pop = if settings.animation == ToastAnimation::Pop {
        0.92 + 0.08 * presence
    } else {
        1.0
    };
    let toast_scale = settings.scale * scale;
    let radius = settings.corner_radius;
    let background_alpha = if settings.animation == ToastAnimation::Fade {
        settings.opacity * presence
    } else {
        settings.opacity
    };
    let background = Color {
        a: background_alpha,
        ..style::dialog_background()
    };
    let card_width = CARD_WIDTH * toast_scale * pop;

    let header = row![
        container(icon(
            toast.kind.icon(),
            sized(16.0, toast_scale),
            toast.kind.color()
        ))
        .padding(Padding::from(0.0)),
        text(toast.kind.header())
            .font(style::font())
            .size(sized(10.0, toast_scale))
            .color(style::text_tertiary()),
        Space::new().width(Length::Fill),
        text("just now")
            .font(style::font())
            .size(sized(10.0, toast_scale))
            .color(Color {
                a: 0.7,
                ..style::text_tertiary()
            }),
    ]
    .spacing(sized(6.0, toast_scale))
    .align_y(Alignment::Center);

    let picture = container(icon_filled(
        toast.kind.icon(),
        sized(24.0, toast_scale),
        toast.kind.color(),
    ))
    .width(Length::Fixed(40.0 * toast_scale))
    .height(Length::Fixed(40.0 * toast_scale))
    .center_x(Length::Fixed(40.0 * toast_scale))
    .center_y(Length::Fixed(40.0 * toast_scale))
    .style(move |_theme| container::Style {
        background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.055))),
        border: Border {
            color: style::border(),
            width: 1.0,
            radius: 6.0.into(),
        },
        ..container::Style::default()
    });

    let body = row![
        picture,
        column![
            text(&toast.title)
                .font(style::semibold())
                .size(sized(13.0, toast_scale))
                .color(style::text()),
            text(&toast.message)
                .font(style::font())
                .size(sized(CAPTION, toast_scale))
                .color(style::text_secondary()),
        ]
        .spacing(sized(3.0, toast_scale))
        .width(Length::Fill),
    ]
    .spacing(sized(11.0, toast_scale))
    .align_y(Alignment::Center);

    let close = icon_control_button_target(
        IconControl::ToastDismiss(toast.id),
        sized(16.0, toast_scale),
        sized(28.0, toast_scale),
        style::text_tertiary(),
        false,
        style::HoverTarget::Notifications,
    );

    let content = column![
        container(header).padding(Padding {
            top: 0.0,
            right: 0.0,
            bottom: sized(8.0, toast_scale),
            left: 0.0,
        }),
        row![
            container(body).width(Length::Fill),
            container(close).padding(Padding {
                top: 0.0,
                right: 0.0,
                bottom: 0.0,
                left: sized(6.0, toast_scale),
            }),
        ]
        .align_y(Alignment::Start),
    ]
    .width(Length::Fill);

    let card = container(content)
        .width(Length::Fixed(card_width))
        .padding(Padding {
            top: sized(11.0, toast_scale),
            right: sized(13.0, toast_scale),
            bottom: sized(11.0, toast_scale),
            left: sized(13.0, toast_scale),
        })
        .style(move |_theme| container::Style {
            background: Some(Background::Color(background)),
            border: Border {
                color: style::border_strong(),
                width: 1.0,
                radius: radius.into(),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.5),
                offset: Vector::new(0.0, 0.0),
                blur_radius: 24.0,
            },
            ..container::Style::default()
        });

    let wrapped = container(mouse_area(card))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: offset,
            right: offset * 0.5,
            bottom: 0.0,
            left: 0.0,
        })
        .style(move |_theme| container::Style {
            text_color: Some(Color {
                a: opacity,
                ..style::text()
            }),
            ..container::Style::default()
        })
        .align_x(Alignment::Start)
        .align_y(Alignment::Start);

    wrapped.into()
}
