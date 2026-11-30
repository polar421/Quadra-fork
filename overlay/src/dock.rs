use iced::widget::{Space, column, container, mouse_area, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};

use crate::app::{LaunchTarget, Message, Overlay, panel_icon};
use crate::data::{self, Auth};
use crate::focus::focusable;
use crate::icons::{Icon, icon};
use crate::mock;
use crate::settings::{DockAnimation, PanelId};
use crate::style;
use crate::widgets::{
    IconAction, IconControl, avatar, avatar_picture, dock_toggle_button, fallback_art,
    icon_control_button_target, icon_tooltip, picture, sized,
};

pub fn view<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale * app.dock_scale();
    let dock = &app.settings.dock;
    let icon_factor = dock.icon_size / 28.0;
    let scaled = |base: f32| sized(base * icon_factor, s);
    let spacing = sized(dock.spacing, s);
    let divider = || {
        container(Space::new())
            .width(Length::Fixed(1.0))
            .height(Length::Fixed(scaled(24.0)))
            .style(|_theme| container::Style {
                background: Some(Background::Color(style::border_strong())),
                ..container::Style::default()
            })
    };

    let (player, place, actions) = if app.preview {
        preview_parts(app, s)
    } else {
        live_parts(app, s)
    };

    let mut content = row![player, divider(), place, divider(), panel_toggles(app, s),];
    if dock.width > 0.0 {
        content = content.push(Space::new().width(Length::Fill));
    }
    let content = content
        .push(divider())
        .push(actions)
        .spacing(spacing)
        .align_y(Alignment::Center);

    let fades = app.settings.animations()
        && matches!(
            app.settings.animation.dock,
            DockAnimation::Fade | DockAnimation::ScaleFade
        );
    let presence = if fades {
        app.settings.dock.opacity * app.dock_presence()
    } else {
        app.settings.dock.opacity
    };
    let alpha = presence.clamp(0.0, 1.0);
    let radius = dock.radius;

    let mut surface = container(content)
        .padding(Padding {
            top: sized(9.0, s),
            right: sized(13.0, s),
            bottom: sized(9.0, s),
            left: sized(12.0, s),
        })
        .style(move |_theme| container::Style {
            background: Some(Background::Color(Color {
                a: alpha,
                ..style::dock_color()
            })),
            border: Border {
                color: style::border_strong(),
                width: 1.0,
                radius: radius.into(),
            },
            shadow: iced::Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.55),
                offset: iced::Vector::new(0.0, 6.0),
                blur_radius: 26.0,
            },
            ..container::Style::default()
        });
    if dock.width > 0.0 {
        surface = surface.width(Length::Fixed(sized(dock.width, s)));
    }
    if dock.height > 0.0 {
        surface = surface
            .height(Length::Fixed(sized(dock.height, s)))
            .align_y(Alignment::Center);
    }
    surface.into()
}

fn preview_parts<'a>(
    app: &'a Overlay,
    s: f32,
) -> (
    Element<'a, Message>,
    Element<'a, Message>,
    Element<'a, Message>,
) {
    let dock = &app.settings.dock;
    let icon_factor = dock.icon_size / 28.0;
    let scaled = |base: f32| sized(base * icon_factor, s);
    let tight = sized(dock.spacing * 0.55, s);
    let strip_gap = (tight * 0.5).max(1.0);
    let player = row![
        avatar(
            mock::PLAYER_NAME.chars().take(2).collect::<String>(),
            0x6C5CE7,
            scaled(28.0),
            Some(Color::from_rgba(1.0, 1.0, 1.0, 0.16)),
        ),
        column![
            text(mock::PLAYER_NAME)
                .font(style::medium())
                .size(sized(11.0, s))
                .color(style::text()),
            text(mock::PLAYER_HANDLE)
                .font(style::font())
                .size(sized(9.0, s))
                .color(style::text_tertiary()),
        ]
        .spacing(sized(1.0, s)),
    ]
    .spacing(tight)
    .align_y(Alignment::Center)
    .into();

    let place = row![
        place_art(app, Some(mock::PLACE_ID), 0x8A6A2F, scaled(24.0)),
        column![
            text(mock::PLACE_NAME)
                .font(style::medium())
                .size(sized(10.5, s))
                .color(style::text()),
            text(format!(
                "Session {} · Server {}",
                mock::SESSION_TIME,
                mock::SERVER_TIME
            ))
            .font(style::font())
            .size(sized(8.5, s))
            .color(style::text_secondary()),
        ]
        .spacing(sized(1.0, s)),
    ]
    .spacing(tight)
    .align_y(Alignment::Center)
    .into();

    let mut friends = row![].spacing(strip_gap);
    for avatar_data in mock::SERVER_AVATARS.iter().take(6) {
        friends = friends.push(avatar(
            avatar_data.initials,
            avatar_data.color,
            scaled(22.0),
            Some(Color::from_rgba(1.0, 1.0, 1.0, 0.22)),
        ));
    }

    let IconAction {
        icon: invite_icon,
        label: invite_label,
        message: invite_message,
    } = IconControl::FriendInvites.action();
    let plus = icon_tooltip(
        focusable(
            mouse_area(
                container(icon(invite_icon, scaled(16.0), style::text_secondary()))
                    .width(Length::Fixed(scaled(28.0)))
                    .height(Length::Fixed(scaled(28.0)))
                    .center_x(Length::Fixed(scaled(28.0)))
                    .center_y(Length::Fixed(scaled(28.0)))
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
            .on_press(invite_message.clone()),
            invite_message,
        ),
        invite_label,
        sized(9.5, s),
    );

    let actions = row![
        icon_control_button_target(
            IconControl::DockMore,
            scaled(16.0),
            scaled(30.0),
            style::text_secondary(),
            false,
            style::HoverTarget::Dock,
        ),
        friends,
        plus,
        privacy_button(app, scaled(16.0), scaled(30.0)),
        close_button(scaled(16.0), scaled(30.0)),
    ]
    .spacing(tight)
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
    let dock = &app.settings.dock;
    let icon_factor = dock.icon_size / 28.0;
    let scaled = |base: f32| sized(base * icon_factor, s);
    let tight = sized(dock.spacing * 0.55, s);
    let strip_gap = (tight * 0.5).max(1.0);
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
            scaled(28.0),
            Some(Color::from_rgba(1.0, 1.0, 1.0, 0.16)),
        ),
        None => avatar(
            initials,
            color,
            scaled(28.0),
            Some(Color::from_rgba(1.0, 1.0, 1.0, 0.16)),
        ),
    };

    let player = row![
        player_avatar,
        column![
            text(name)
                .font(style::medium())
                .size(sized(11.0, s))
                .color(style::text()),
            text(handle)
                .font(style::font())
                .size(sized(9.0, s))
                .color(style::text_tertiary()),
        ]
        .spacing(sized(1.0, s)),
    ]
    .spacing(tight)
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
        place_art(app, place_id, color_for(game_name), scaled(24.0)),
        column![
            text(game_name)
                .font(style::medium())
                .size(sized(10.5, s))
                .color(style::text()),
            text(detail)
                .font(style::font())
                .size(sized(8.5, s))
                .color(style::text_secondary()),
        ]
        .spacing(sized(1.0, s)),
    ]
    .spacing(tight)
    .align_y(Alignment::Center)
    .into();

    let players: Element<'a, Message> = match app.data.current_server() {
        Some(server) => row![
            icon(Icon::People, scaled(16.0), style::text_secondary()),
            text(format!("{}/{}", server.playing, server.max_players))
                .font(style::font())
                .size(sized(9.5, s))
                .color(style::text_secondary()),
        ]
        .spacing((tight * 0.75).max(1.0))
        .align_y(Alignment::Center)
        .into(),
        None => row![
            icon(Icon::People, scaled(16.0), style::text_tertiary()),
            text("No server data")
                .font(style::font())
                .size(sized(9.0, s))
                .color(style::text_tertiary()),
        ]
        .spacing((tight * 0.75).max(1.0))
        .align_y(Alignment::Center)
        .into(),
    };

    let online_friends: Vec<&data::Friend> = match &app.data.friends {
        data::Load::Ready(friends) => friends.iter().take(5).collect(),
        _ => Vec::new(),
    };
    let mut actions = row![].spacing(tight).align_y(Alignment::Center);
    if !online_friends.is_empty() {
        let mut strip = row![].spacing(strip_gap);
        for friend in online_friends {
            let friend_avatar: Element<'a, Message> = match app.artwork.friend(friend.id) {
                Some(handle) => avatar_picture(
                    handle.clone(),
                    scaled(21.0),
                    Some(Color::from_rgba(1.0, 1.0, 1.0, 0.18)),
                ),
                None => avatar(
                    initials_of(if friend.display_name.is_empty() {
                        &friend.name
                    } else {
                        &friend.display_name
                    }),
                    color_for(&friend.name),
                    scaled(21.0),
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
                    .color(style::text()),
                    text(format!("@{} · {}", friend.name, friend.detail()))
                        .font(style::font())
                        .size(sized(8.0, s))
                        .color(style::text_tertiary()),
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
        .push(privacy_button(app, scaled(16.0), scaled(30.0)))
        .push(close_button(scaled(16.0), scaled(30.0)))
        .into();

    (player, place, actions)
}

fn place_art<'a>(
    app: &'a Overlay,
    place_id: Option<u64>,
    color: u32,
    art: f32,
) -> Element<'a, Message> {
    let radius = (art * 5.0 / 24.0).max(2.0);
    if let Some(handle) = place_id.and_then(|id| app.artwork.place(id)) {
        return picture(handle.clone(), art, art, radius);
    }
    fallback_art(
        Icon::Games,
        Color::from_rgb8(
            ((color >> 16) & 0xFF) as u8,
            ((color >> 8) & 0xFF) as u8,
            (color & 0xFF) as u8,
        ),
        art,
        art,
        radius,
    )
}

fn privacy_button<'a>(app: &Overlay, glyph: f32, box_size: f32) -> Element<'a, Message> {
    let open = app.settings.open(PanelId::Privacy);
    dock_toggle_button(
        Icon::Eye,
        open,
        Message::TogglePanel(PanelId::Privacy),
        if open {
            "Close privacy settings"
        } else {
            "Open privacy settings"
        },
        glyph,
        box_size,
    )
}

fn close_button(glyph: f32, box_size: f32) -> Element<'static, Message> {
    icon_control_button_target(
        IconControl::DockClose,
        glyph,
        box_size,
        style::text_secondary(),
        false,
        style::HoverTarget::Dock,
    )
}

/// Panels with their own windows. Privacy is left out because the dock already
/// has a dedicated eye button that toggles it.
const DOCK_PANELS: [PanelId; 7] = [
    PanelId::Servers,
    PanelId::Badges,
    PanelId::Games,
    PanelId::Notes,
    PanelId::History,
    PanelId::Settings,
    PanelId::Browser,
];

/// One button per panel window. The strip is part of the dock, so it stays put
/// when every panel is closed and is always the way back to a closed window.
fn panel_toggles<'a>(app: &'a Overlay, s: f32) -> Element<'a, Message> {
    let dock = &app.settings.dock;
    let icon_factor = dock.icon_size / 28.0;
    let glyph = sized(15.0 * icon_factor, s);
    let button = sized(28.0 * icon_factor, s);
    let gap = sized(dock.spacing * 0.4, s).max(2.0);
    let mut strip = row![].spacing(gap).align_y(Alignment::Center);
    for id in DOCK_PANELS {
        let open = app.settings.open(id);
        strip = strip.push(dock_toggle_button(
            panel_icon(id),
            open,
            Message::TogglePanel(id),
            panel_toggle_label(id, open),
            glyph,
            button,
        ));
    }
    strip.into()
}

fn panel_toggle_label(id: PanelId, open: bool) -> &'static str {
    match (id, open) {
        (PanelId::Servers, false) => "Open servers",
        (PanelId::Servers, true) => "Close servers",
        (PanelId::Badges, false) => "Open badges",
        (PanelId::Badges, true) => "Close badges",
        (PanelId::Games, false) => "Open games",
        (PanelId::Games, true) => "Close games",
        (PanelId::Notes, false) => "Open notes",
        (PanelId::Notes, true) => "Close notes",
        (PanelId::History, false) => "Open game history",
        (PanelId::History, true) => "Close game history",
        (PanelId::Settings, false) => "Open settings",
        (PanelId::Settings, true) => "Close settings",
        (PanelId::Browser, false) => "Open browser",
        (PanelId::Browser, true) => "Close browser",
        (PanelId::Privacy, false) => "Open privacy settings",
        (PanelId::Privacy, true) => "Close privacy settings",
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_panel_window_has_a_dock_toggle() {
        let toggles: HashSet<PanelId> = DOCK_PANELS.iter().copied().collect();
        assert_eq!(
            toggles.len(),
            DOCK_PANELS.len(),
            "a panel appears twice in the dock"
        );
        for id in PanelId::ALL {
            if id == PanelId::Privacy {
                assert!(!toggles.contains(&id), "privacy has a dedicated eye button");
            } else {
                assert!(
                    toggles.contains(&id),
                    "{id:?} cannot be reopened from the dock"
                );
            }
        }
    }

    #[test]
    fn dock_toggle_tooltips_name_the_action() {
        for id in DOCK_PANELS {
            assert!(panel_toggle_label(id, false).starts_with("Open "));
            assert!(panel_toggle_label(id, true).starts_with("Close "));
        }
    }
}
