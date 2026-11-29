use iced::widget::{Space, button, column, container, mouse_area, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, Shadow, Vector};
use std::time::{Duration, Instant};

use crate::app::Message;
use crate::icons::{Icon, icon};
use crate::settings::{ToastAnimation, ToastSettings};
use crate::style::{self, CAPTION, TEXT, TEXT_SECONDARY, TEXT_TERTIARY};
use crate::widgets::sized;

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
            ToastKind::General | ToastKind::Hint => Icon::Spark,
            ToastKind::Server => Icon::Servers,
            ToastKind::Friend => Icon::Users,
            ToastKind::Badge => Icon::Badges,
        }
    }

    pub fn color(self) -> Color {
        match self {
            ToastKind::General | ToastKind::Hint => style::ACCENT,
            ToastKind::Server => style::SUCCESS,
            ToastKind::Friend => Color::from_rgb(0.55, 0.78, 1.0),
            ToastKind::Badge => style::WARNING,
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
    let background = Color {
        a: settings.opacity,
        ..style::DIALOG_BACKGROUND
    };
    let card_width = 340.0 * toast_scale * pop;

    let header = row![
        container(icon(
            toast.kind.icon(),
            sized(11.0, toast_scale),
            toast.kind.color()
        ))
        .padding(Padding::from(0.0)),
        text(toast.kind.header())
            .font(style::FONT)
            .size(sized(10.0, toast_scale))
            .color(TEXT_TERTIARY),
        Space::new().width(Length::Fill),
        text("just now")
            .font(style::FONT)
            .size(sized(10.0, toast_scale))
            .color(Color {
                a: 0.7,
                ..TEXT_TERTIARY
            }),
    ]
    .spacing(sized(6.0, toast_scale))
    .align_y(Alignment::Center);

    let picture = container(icon(
        toast.kind.icon(),
        sized(18.0, toast_scale),
        toast.kind.color(),
    ))
    .width(Length::Fixed(38.0 * toast_scale))
    .height(Length::Fixed(38.0 * toast_scale))
    .center_x(Length::Fixed(38.0 * toast_scale))
    .center_y(Length::Fixed(38.0 * toast_scale))
    .style(move |_theme| container::Style {
        background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.055))),
        border: Border {
            color: style::BORDER,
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
                .color(TEXT),
            text(&toast.message)
                .font(style::FONT)
                .size(sized(CAPTION, toast_scale))
                .color(TEXT_SECONDARY),
        ]
        .spacing(sized(3.0, toast_scale))
        .width(Length::Fill),
    ]
    .spacing(sized(11.0, toast_scale))
    .align_y(Alignment::Center);

    let close = button(icon(Icon::Close, sized(10.0, toast_scale), TEXT_TERTIARY))
        .padding(Padding::from(2.0))
        .style(style::quiet_button)
        .on_press(Message::ToastClose(toast.id));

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
                color: style::BORDER_STRONG,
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
            text_color: Some(Color { a: opacity, ..TEXT }),
            ..container::Style::default()
        })
        .align_x(Alignment::Start)
        .align_y(Alignment::Start);

    wrapped.into()
}
