use iced::gradient::Linear;
use iced::widget::{Space, column, container, mouse_area, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, Radians};

use crate::app::{LaunchTarget, Message, Overlay};
use crate::data::{self, Auth};
use crate::icons::{Icon, icon};
use crate::mock;
use crate::settings::PanelId;
use crate::style::{self, TEXT, TEXT_SECONDARY, TEXT_TERTIARY};
use crate::widgets::{avatar, avatar_picture, fallback_art, icon_button, picture, sized};

pub fn view<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    let divider = || {
        container(Space::new())
            .width(Length::Fixed(1.0))
            .height(Length::Fixed(sized(24.0, s)))
            .style(|_theme| container::Style {
                background: Some(Background::Color(style::BORDER_STRONG)),
                ..container::Style::default()
            })
    };

    let (player, place, actions) = if app.preview {
        preview_parts(app, s)
    } else {
        live_parts(app, s)
    };

    let content = row![player, divider(), place, divider(), actions]
        .spacing(sized(11.0, s))
        .align_y(Alignment::Center);

    let alpha = (app.settings.appearance.opacity + 0.08).min(1.0);

    container(content)
        .padding(Padding {
            top: sized(9.0, s),
            right: sized(13.0, s),
            bottom: sized(9.0, s),
            left: sized(12.0, s),
        })
        .style(move |_theme| container::Style {
            background: Some(Background::Gradient(iced::Gradient::Linear(
                Linear::new(Radians(std::f32::consts::FRAC_PI_2))
                    .add_stop(0.0, Color::from_rgba(0.135, 0.137, 0.155, alpha))
                    .add_stop(1.0, Color::from_rgba(0.075, 0.077, 0.09, alpha)),
            ))),
            border: Border {
                color: style::BORDER_STRONG,
                width: 1.0,
                radius: 999.0.into(),
            },
            shadow: iced::Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.55),
                offset: iced::Vector::new(0.0, 6.0),
                blur_radius: 26.0,
            },
            ..container::Style::default()
        })
        .into()
}

fn preview_parts<'a>(
    app: &'a Overlay,
    s: f32,
) -> (
    Element<'a, Message>,
    Element<'a, Message>,
    Element<'a, Message>,
) {
    let player = row![
        avatar(
            mock::PLAYER_NAME.chars().take(2).collect::<String>(),
            0x6C5CE7,
            sized(28.0, s),
            Some(Color::from_rgba(1.0, 1.0, 1.0, 0.16)),
        ),
        column![
            text(mock::PLAYER_NAME)
                .font(style::medium())
                .size(sized(11.0, s))
                .color(TEXT),
            text(mock::PLAYER_HANDLE)
                .font(style::FONT)
                .size(sized(9.0, s))
                .color(TEXT_TERTIARY),
        ]
        .spacing(sized(1.0, s)),
    ]
    .spacing(sized(8.0, s))
    .align_y(Alignment::Center)
    .into();

    let place = row![
        place_art(app, Some(mock::PLACE_ID), 0x8A6A2F, s),
        column![
            text(mock::PLACE_NAME)
                .font(style::medium())
                .size(sized(10.5, s))
                .color(TEXT),
            text(format!(
                "Session {} · Server {}",
                mock::SESSION_TIME,
                mock::SERVER_TIME
            ))
            .font(style::FONT)
            .size(sized(8.5, s))
            .color(TEXT_SECONDARY),
        ]
        .spacing(sized(1.0, s)),
    ]
    .spacing(sized(7.0, s))
    .align_y(Alignment::Center)
    .into();

    let mut friends = row![].spacing(sized(3.0, s));
    for avatar_data in mock::SERVER_AVATARS.iter().take(6) {
        friends = friends.push(avatar(
            avatar_data.initials,
            avatar_data.color,
            sized(22.0, s),
            Some(Color::from_rgba(1.0, 1.0, 1.0, 0.22)),
        ));
    }

    let plus = mouse_area(
        container(icon(Icon::Plus, sized(10.0, s), TEXT_SECONDARY))
            .width(Length::Fixed(sized(20.0, s)))
            .height(Length::Fixed(sized(20.0, s)))
            .center_x(Length::Fixed(sized(20.0, s)))
            .center_y(Length::Fixed(sized(20.0, s)))
            .style(|_theme| container::Style {
                background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.10))),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 999.0.into(),
                },
                ..container::Style::default()
            }),
    )
    .on_press(Message::PreviewAction(
        "Friend invites arrive with the Roblox social backend",
    ));

    let actions = row![
        icon_button(
            Icon::Dots,
            sized(11.0, s),
            TEXT_SECONDARY,
            false,
            Message::PreviewAction("More overlay actions aren't implemented yet"),
        ),
        friends,
        plus,
        privacy_button(app, s),
        close_button(s),
    ]
    .spacing(sized(6.0, s))
    .align_y(Alignment::Center)
    .into();

    (player, place, actions)
}

fn live_parts<'a>(
    app: &'a Overlay,
    s: f32,
) -> (
    Element<'a, Message>,
    Element<'a, Message>,
    Element<'a, Message>,
) {
    let (name, handle, initials, color) = match &app.data.auth {
        Auth::SignedIn(user) => (
            user.display_name.clone(),
            format!("@{}", user.name),
            initials_of(&user.display_name),
            0x6C5CE7,
        ),
        Auth::SignedOut => (
            "Not signed in".to_owned(),
            "Open Roblox through Quadra".to_owned(),
            "?".to_owned(),
            0x3B3B44,
        ),
        Auth::Failed(_) => (
            "Account unavailable".to_owned(),
            "Check your Roblox session".to_owned(),
            "!".to_owned(),
            0x6B3A3A,
        ),
    };

    let player_avatar = match app.artwork.avatar() {
        Some(handle) => avatar_picture(
            handle.clone(),
            sized(28.0, s),
            Some(Color::from_rgba(1.0, 1.0, 1.0, 0.16)),
        ),
        None => avatar(
            initials,
            color,
            sized(28.0, s),
            Some(Color::from_rgba(1.0, 1.0, 1.0, 0.16)),
        ),
    };

    let player = row![
        player_avatar,
        column![
            text(name)
                .font(style::medium())
                .size(sized(11.0, s))
                .color(TEXT),
            text(handle)
                .font(style::FONT)
                .size(sized(9.0, s))
                .color(TEXT_TERTIARY),
        ]
        .spacing(sized(1.0, s)),
    ]
    .spacing(sized(8.0, s))
    .align_y(Alignment::Center)
    .into();

    let game_name = app.data.game_name().unwrap_or("No active game");
    let session = app.data.session.as_ref();
    let detail = match session {
        Some(session) => {
            let duration = session
                .started_at
                .map(data::session_duration)
                .unwrap_or_else(|| "now".to_owned());
            match app.data.current_server() {
                Some(server) => format!(
                    "Session {duration} · Ping {} ms · {}/{}",
                    server.ping, server.playing, server.max_players
                ),
                None => match session.job_id.as_deref() {
                    Some(job_id) => {
                        format!("Session {duration} · Server {}", data::short_id(job_id))
                    }
                    None => format!("Session {duration}"),
                },
            }
        }
        None => "No active Roblox session".to_owned(),
    };

    let place_id = app
        .data
        .session
        .as_ref()
        .map(|session| session.place_id)
        .or_else(|| app.data.game.as_ref().map(|game| game.place_id));

    let place = row![
        place_art(app, place_id, color_for(game_name), s),
        column![
            text(game_name)
                .font(style::medium())
                .size(sized(10.5, s))
                .color(TEXT),
            text(detail)
                .font(style::FONT)
                .size(sized(8.5, s))
                .color(TEXT_SECONDARY),
        ]
        .spacing(sized(1.0, s)),
    ]
    .spacing(sized(7.0, s))
    .align_y(Alignment::Center)
    .into();

    let players: Element<'a, Message> = match app.data.current_server() {
        Some(server) => row![
            icon(Icon::Users, sized(11.0, s), TEXT_SECONDARY),
            text(format!("{}/{}", server.playing, server.max_players))
                .font(style::FONT)
                .size(sized(9.5, s))
                .color(TEXT_SECONDARY),
        ]
        .spacing(sized(4.0, s))
        .align_y(Alignment::Center)
        .into(),
        None => row![
            icon(Icon::Users, sized(11.0, s), TEXT_TERTIARY),
            text("No server data")
                .font(style::FONT)
                .size(sized(9.0, s))
                .color(TEXT_TERTIARY),
        ]
        .spacing(sized(4.0, s))
        .align_y(Alignment::Center)
        .into(),
    };

    let online_friends: Vec<&data::Friend> = match &app.data.friends {
        data::Load::Ready(friends) => friends.iter().take(5).collect(),
        _ => Vec::new(),
    };
    let mut actions = row![].spacing(sized(7.0, s)).align_y(Alignment::Center);
    if !online_friends.is_empty() {
        let mut strip = row![].spacing(sized(3.0, s));
        for friend in online_friends {
            let friend_avatar: Element<'a, Message> = match app.artwork.friend(friend.id) {
                Some(handle) => avatar_picture(
                    handle.clone(),
                    sized(21.0, s),
                    Some(Color::from_rgba(1.0, 1.0, 1.0, 0.18)),
                ),
                None => avatar(
                    initials_of(if friend.display_name.is_empty() {
                        &friend.name
                    } else {
                        &friend.display_name
                    }),
                    color_for(&friend.name),
                    sized(21.0, s),
                    Some(Color::from_rgba(1.0, 1.0, 1.0, 0.18)),
                ),
            };
            let target = friend.place_id.map(|place_id| LaunchTarget {
                place_id,
                job_id: friend.job_id.clone(),
                access_code: None,
            });
            let friend_avatar: Element<'a, Message> = iced::widget::tooltip(
                friend_avatar,
                column![
                    text(if friend.display_name.is_empty() {
                        friend.name.clone()
                    } else {
                        friend.display_name.clone()
                    })
                    .font(style::medium())
                    .size(sized(9.0, s))
                    .color(TEXT),
                    text(format!("@{} · {}", friend.name, friend.detail()))
                        .font(style::FONT)
                        .size(sized(8.0, s))
                        .color(TEXT_TERTIARY),
                ]
                .spacing(sized(1.0, s)),
                iced::widget::tooltip::Position::Top,
            )
            .into();
            let friend_avatar: Element<'a, Message> = match target {
                Some(target) => mouse_area(friend_avatar)
                    .on_press(Message::Launch(target))
                    .interaction(iced::mouse::Interaction::Pointer)
                    .into(),
                None => friend_avatar,
            };
            strip = strip.push(friend_avatar);
        }
        actions = actions.push(strip);
    }
    let actions = actions
        .push(players)
        .push(privacy_button(app, s))
        .push(close_button(s))
        .into();

    (player, place, actions)
}

fn place_art<'a>(
    app: &'a Overlay,
    place_id: Option<u64>,
    color: u32,
    s: f32,
) -> Element<'a, Message> {
    if let Some(handle) = place_id.and_then(|id| app.artwork.place(id)) {
        return picture(
            handle.clone(),
            sized(24.0, s),
            sized(24.0, s),
            sized(5.0, s),
        );
    }
    fallback_art(
        Icon::Games,
        Color::from_rgb8(
            ((color >> 16) & 0xFF) as u8,
            ((color >> 8) & 0xFF) as u8,
            (color & 0xFF) as u8,
        ),
        sized(24.0, s),
        sized(24.0, s),
        sized(5.0, s),
    )
}

fn privacy_button<'a>(app: &Overlay, s: f32) -> Element<'a, Message> {
    icon_button(
        Icon::Eye,
        sized(11.0, s),
        TEXT_SECONDARY,
        app.settings.open(PanelId::Privacy),
        Message::TogglePanel(PanelId::Privacy),
    )
}

fn close_button(s: f32) -> Element<'static, Message> {
    icon_button(
        Icon::Close,
        sized(11.0, s),
        TEXT_SECONDARY,
        false,
        Message::CloseOverlay,
    )
}

fn initials_of(name: &str) -> String {
    let mut initials = name
        .chars()
        .filter(|character| character.is_alphanumeric())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect::<String>();
    if initials.is_empty() {
        initials.push('?');
    }
    initials
}

fn color_for(name: &str) -> u32 {
    const COLORS: [u32; 6] = [0x4C6EF5, 0xE8590C, 0x2F9E44, 0x9C36B5, 0xC2255C, 0x1098AD];
    let hash = name.bytes().fold(0u32, |hash, byte| {
        hash.wrapping_mul(31).wrapping_add(u32::from(byte))
    });
    COLORS[hash as usize % COLORS.len()]
}
