use iced::widget::{
    Space, button, column, container, mouse_area, row, scrollable, slider, text, text_editor,
    text_input,
};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};

use crate::app::{LaunchTarget, Message, Overlay, ServersTab, SliderId};
use crate::data::{self, Auth, Badge, Game, HistoryGame, Load, Server};
use crate::focus::focusable;
use crate::icons::{Icon, icon, icon_active, icon_filled};
use crate::mock;
use crate::settings::{PanelId, ToastAnimation, ToastStyle};
use crate::style;
use crate::widgets::*;

pub fn body<'a>(app: &'a Overlay, id: PanelId) -> Element<'a, Message> {
    match id {
        PanelId::Servers => servers(app),
        PanelId::Badges => badges(app),
        PanelId::Games => games(app),
        PanelId::Notes => notes(app),
        PanelId::History => history(app),
        PanelId::Settings => settings(app),
        PanelId::Privacy => privacy(app),
        PanelId::Browser => browser(app),
    }
}

fn colorful(color: u32) -> Color {
    Color::from_rgb8(
        ((color >> 16) & 0xFF) as u8,
        ((color >> 8) & 0xFF) as u8,
        (color & 0xFF) as u8,
    )
}

fn content_padding(scale: f32) -> Padding {
    Padding {
        top: sized(8.0, scale),
        right: sized(12.0, scale),
        bottom: sized(10.0, scale),
        left: sized(12.0, scale),
    }
}

// ---------------------------------------------------------------- servers

fn servers<'a>(app: &'a Overlay) -> Element<'a, Message> {
    if app.preview {
        servers_preview(app)
    } else {
        servers_live(app)
    }
}

fn servers_preview<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    let tabs = row![
        tab(
            "Public",
            app.servers.tab == ServersTab::Public,
            Message::ServersTab(ServersTab::Public),
            s
        ),
        tab(
            "Private",
            app.servers.tab == ServersTab::Private,
            Message::ServersTab(ServersTab::Private),
            s
        ),
        tab(
            "Recent",
            app.servers.tab == ServersTab::Recent,
            Message::ServersTab(ServersTab::Recent),
            s
        ),
    ]
    .spacing(sized(2.0, s));

    let header = row![
        container(tabs).width(Length::Fill),
        caption("Preview data · RoValra layout", s),
    ]
    .align_y(Alignment::Center);

    let body = match app.servers.tab {
        ServersTab::Public => public_servers_preview(app),
        ServersTab::Private => private_server_preview(app),
        ServersTab::Recent => recent_servers_preview(app),
    };

    container(column![
        container(header).padding(Padding {
            top: sized(6.0, s),
            right: sized(12.0, s),
            bottom: 0.0,
            left: sized(12.0, s),
        }),
        divider(),
        container(body)
            .padding(content_padding(s))
            .height(Length::Fill)
            .width(Length::Fill),
    ])
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn public_servers_preview<'a>(app: &'a Overlay) -> Element<'a, Message> {
    server_grid_preview(app)
}

fn server_grid_preview<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    let count = if app.servers.hide_full {
        mock::TOTAL_PUBLIC_SERVERS - 37
    } else {
        mock::TOTAL_PUBLIC_SERVERS
    };

    let filters = row![
        text("Sort by players")
            .font(style::font())
            .size(sized(9.5, s))
            .color(style::text_tertiary()),
        action_button(
            if app.servers.most_players {
                "Most players"
            } else {
                "Fewest players"
            },
            Message::CycleServerSort,
            s,
            true
        ),
        chip(
            if app.servers.region.is_empty() {
                "All regions"
            } else {
                app.servers.region.as_str()
            },
            s,
        ),
        Space::new().width(Length::Fill),
        text(format!("{count} servers"))
            .font(style::font())
            .size(sized(9.5, s))
            .color(style::text_tertiary()),
        quiet_icon_action(Icon::Refresh, "Refresh", Message::RefreshServers, s),
    ]
    .spacing(sized(7.0, s))
    .align_y(Alignment::Center);

    let full_toggle = row![
        switch(app.servers.hide_full, Message::ToggleHideFull, s),
        text("Hide full servers")
            .font(style::font())
            .size(sized(10.0, s))
            .color(style::text_secondary()),
    ]
    .spacing(sized(7.0, s))
    .align_y(Alignment::Center);

    let mut visible: Vec<_> = mock::SERVERS
        .iter()
        .filter(|server| !app.servers.hide_full || server.players < server.max_players)
        .take(3)
        .collect();
    if !app.servers.most_players {
        visible.reverse();
    }

    let mut cards = column![].spacing(sized(7.0, s));
    for trio in visible.chunks(3) {
        let mut line = row![].spacing(sized(7.0, s));
        for server in trio {
            line = line.push(server_card_preview(app, server));
        }
        if trio.len() == 1 {
            line = line.push(Space::new().width(Length::Fill));
        }
        cards = cards.push(line);
    }

    column![
        filters,
        container(full_toggle).padding(Padding {
            top: sized(5.0, s),
            right: 0.0,
            bottom: sized(6.0, s),
            left: 0.0,
        }),
        cards.height(Length::Fill),
    ]
    .spacing(sized(2.0, s))
    .height(Length::Fill)
    .into()
}

fn server_card_preview<'a>(app: &Overlay, server: &'a mock::ServerCard) -> Element<'a, Message> {
    let s = app.scale;
    let avatar_size = sized(23.0, s);
    let avatars: Vec<&mock::ServerAvatar> = server.avatars.iter().take(7).collect();
    let mut avatar_rows = column![].spacing(sized(4.0, s));
    for (index, chunk) in avatars.chunks(4).enumerate() {
        let mut line = row![].spacing(sized(4.0, s));
        for entry in chunk {
            line = line.push(avatar(entry.initials, entry.color, avatar_size, None));
        }
        if index == 1 {
            line = line.push(extra_badge(server.extra, avatar_size, s));
        }
        avatar_rows = avatar_rows.push(line);
    }

    let players = row![
        text(server.players.to_string())
            .font(style::semibold())
            .size(sized(10.5, s))
            .color(style::text()),
        text(format!(" of {} people max", server.max_players))
            .font(style::font())
            .size(sized(10.0, s))
            .color(style::text_secondary()),
    ];

    let meta = column![
        row![
            icon(Icon::Performance, sized(16.0, s), style::text_tertiary()),
            text(format!("Server Performance {}%", server.performance))
                .font(style::font())
                .size(sized(9.0, s))
                .color(style::text_tertiary()),
        ]
        .spacing(sized(4.0, s))
        .align_y(Alignment::Center),
        row![
            icon(Icon::Uptime, sized(16.0, s), style::text_tertiary()),
            text(server.ping)
                .font(style::font())
                .size(sized(9.5, s))
                .color(style::text_tertiary()),
        ]
        .spacing(sized(4.0, s))
        .align_y(Alignment::Center),
        row![
            icon(Icon::Servers, sized(16.0, s), style::text_tertiary()),
            text(format!("Version {}", server.version))
                .font(style::font())
                .size(sized(9.5, s))
                .color(style::text_tertiary()),
        ]
        .spacing(sized(4.0, s))
        .align_y(Alignment::Center),
    ]
    .spacing(sized(3.0, s));

    mouse_area(
        container(
            column![
                avatar_rows,
                players,
                capacity_bar(
                    server.players,
                    server.max_players,
                    if server.players >= server.max_players {
                        style::warning()
                    } else {
                        style::accent()
                    },
                    s
                ),
                meta,
            ]
            .spacing(sized(6.0, s)),
        )
        .width(Length::Fill)
        .padding(Padding {
            top: sized(9.0, s),
            right: sized(10.0, s),
            bottom: sized(9.0, s),
            left: sized(10.0, s),
        })
        .style(style::card_style(sized(8.0, s))),
    )
    .on_press(Message::PreviewAction(
        "Joining from the overlay isn't implemented yet",
    ))
    .into()
}

fn extra_badge<'a>(count: u32, avatar_size: f32, s: f32) -> Element<'a, Message> {
    container(
        text(format!("+{count}"))
            .font(style::font())
            .size(sized(9.5, s))
            .color(style::text_secondary()),
    )
    .width(Length::Fixed(avatar_size))
    .height(Length::Fixed(avatar_size))
    .center_x(Length::Fixed(avatar_size))
    .center_y(Length::Fixed(avatar_size))
    .style(move |_theme| container::Style {
        background: Some(Background::Color(Color {
            a: 0.08,
            ..style::text()
        })),
        border: Border {
            color: style::border(),
            width: 1.0,
            radius: (avatar_size / 2.0).into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn private_server_preview<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    let label = |value: &'static str| {
        text(value)
            .font(style::font())
            .size(sized(9.5, s))
            .color(style::text_tertiary())
    };
    let value = |value: String, mono: bool| {
        let text = text(value)
            .font(if mono { style::MONO } else { style::font() })
            .size(sized(9.5, s))
            .color(style::text());
        text
    };

    let details = column![
        row![
            label("Type"),
            value("Private server".to_owned(), false),
            Space::new().width(Length::Fill),
            label("Location"),
            value(mock::PRIVATE_SERVER_REGION.to_owned(), false),
        ]
        .spacing(sized(6.0, s))
        .align_y(Alignment::Center),
        row![
            label("Instance ID"),
            value(shorten(mock::PRIVATE_SERVER_INSTANCE, 16), true),
            Space::new().width(Length::Fill),
            label("Uptime"),
            value(mock::PRIVATE_SERVER_UPTIME.to_owned(), false),
        ]
        .spacing(sized(6.0, s))
        .align_y(Alignment::Center),
    ]
    .spacing(sized(5.0, s))
    .width(Length::Fill);

    let top = row![
        details,
        quiet_icon_action(
            Icon::Location,
            "Closest server",
            Message::PreviewAction("Server picking isn't implemented yet"),
            s
        ),
        action_button(
            "Server hop",
            Message::PreviewAction("Server hopping isn't implemented yet"),
            s,
            true
        ),
    ]
    .spacing(sized(8.0, s))
    .align_y(Alignment::Center);

    column![
        top,
        container(divider()).padding(Padding {
            top: sized(7.0, s),
            right: 0.0,
            bottom: sized(7.0, s),
            left: 0.0,
        }),
        server_grid_preview(app),
    ]
    .spacing(sized(2.0, s))
    .height(Length::Fill)
    .into()
}

fn recent_servers_preview<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    let mut rows = column![].spacing(sized(6.0, s));
    for (name, when, kind) in mock::RECENT_GAMES {
        rows = rows.push(
            container(
                row![
                    avatar(
                        name.chars().next().unwrap_or('?').to_string(),
                        (name.len() as u32 * 977) % 0xFFFFFF,
                        sized(26.0, s),
                        None,
                    ),
                    column![
                        text(name)
                            .font(style::medium())
                            .size(sized(11.5, s))
                            .color(style::text()),
                        text(format!("{} · {}", when, kind))
                            .font(style::font())
                            .size(sized(9.5, s))
                            .color(style::text_tertiary()),
                    ]
                    .spacing(sized(2.0, s)),
                    Space::new().width(Length::Fill),
                    action_button(
                        "Rejoin",
                        Message::PreviewAction("Rejoining isn't implemented yet"),
                        s,
                        true
                    ),
                ]
                .spacing(sized(9.0, s))
                .align_y(Alignment::Center),
            )
            .padding(Padding {
                top: sized(7.0, s),
                right: sized(9.0, s),
                bottom: sized(7.0, s),
                left: sized(9.0, s),
            })
            .style(style::card_style(sized(7.0, s))),
        );
    }
    rows.into()
}

// ---------------------------------------------------------------- badges

fn badges<'a>(app: &'a Overlay) -> Element<'a, Message> {
    if app.preview {
        badges_preview(app)
    } else {
        badges_live(app)
    }
}

fn badges_preview<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    let earned = mock::BADGES
        .iter()
        .filter(|badge| badge.earned_on.is_some())
        .count();
    let header = row![
        text(format!("{earned} of {} earned", mock::BADGES.len()))
            .font(style::font())
            .size(sized(10.5, s))
            .color(style::text_secondary()),
        Space::new().width(Length::Fill),
        quiet_icon_action(Icon::Refresh, "Refresh", Message::RefreshBadges, s),
    ]
    .align_y(Alignment::Center);

    let mut list = column![].spacing(sized(6.0, s));
    for badge in mock::BADGES.iter() {
        let icon_tile = match app.artwork.badge(badge.id) {
            Some(handle) => picture(
                handle.clone(),
                sized(34.0, s),
                sized(34.0, s),
                sized(6.0, s),
            ),
            None => fallback_art(
                Icon::Badges,
                colorful(badge.color),
                sized(34.0, s),
                sized(34.0, s),
                sized(6.0, s),
            ),
        };

        let status = match badge.earned_on {
            Some(date) => status_chip(format!("Earned {date}"), style::success(), s),
            None => status_chip("Not earned", style::text_secondary(), s),
        };

        let mut actions = row![status]
            .spacing(sized(4.0, s))
            .align_y(Alignment::Center);
        if badge.earned_on.is_some() {
            actions = actions.push(icon_control_button(
                IconControl::HideBadge,
                sized(16.0, s),
                style::text_tertiary(),
                false,
            ));
        }

        list = list.push(
            container(
                row![
                    icon_tile,
                    column![
                        text(badge.name)
                            .font(style::semibold())
                            .size(sized(11.5, s))
                            .color(style::text()),
                        text(badge.description)
                            .font(style::font())
                            .size(sized(9.5, s))
                            .color(style::text_tertiary()),
                        text(format!(
                            "Rarity {} · {} · Total {}",
                            badge.rarity, badge.earned, badge.total
                        ))
                        .font(style::font())
                        .size(sized(9.0, s))
                        .color(style::text_tertiary()),
                    ]
                    .spacing(sized(2.0, s))
                    .width(Length::Fill),
                    actions,
                ]
                .spacing(sized(9.0, s))
                .align_y(Alignment::Center),
            )
            .padding(Padding {
                top: sized(5.0, s),
                right: sized(4.0, s),
                bottom: sized(5.0, s),
                left: sized(4.0, s),
            })
            .style(style::card_style(sized(7.0, s))),
        );
    }

    column![
        header,
        vertical_spacer(sized(4.0, s)),
        scrollable(list.spacing(sized(5.0, s))).height(Length::Fill),
    ]
    .height(Length::Fill)
    .into()
}

// ---------------------------------------------------------------- games

fn games<'a>(app: &'a Overlay) -> Element<'a, Message> {
    if app.preview {
        games_preview(app)
    } else {
        games_live(app)
    }
}

fn games_preview<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    let search = container(
        row![
            icon(Icon::Search, sized(16.0, s), style::text_tertiary()),
            text_input("Search experiences", &app.games.query)
                .on_input(Message::GameSearch)
                .padding(Padding::from(0.0))
                .size(sized(10.5, s))
                .font(style::font())
                .style(style::text_field_style)
                .width(Length::Fill),
        ]
        .spacing(sized(6.0, s))
        .align_y(Alignment::Center),
    )
    .padding(Padding {
        top: sized(4.0, s),
        right: sized(8.0, s),
        bottom: sized(4.0, s),
        left: sized(8.0, s),
    })
    .style(style::field_style(&app.settings.appearance))
    .width(Length::Fill);

    let favorites = button(
        row![
            icon_active(
                Icon::Star,
                app.games.favorites_only,
                sized(16.0, s),
                if app.games.favorites_only {
                    style::warning()
                } else {
                    style::text_tertiary()
                },
            ),
            text("Favorites")
                .font(style::font())
                .size(sized(10.5, s))
                .color(if app.games.favorites_only {
                    style::text()
                } else {
                    style::text_tertiary()
                }),
        ]
        .spacing(sized(5.0, s))
        .align_y(Alignment::Center),
    )
    .padding(Padding {
        top: sized(5.0, s),
        right: sized(8.0, s),
        bottom: sized(5.0, s),
        left: sized(8.0, s),
    })
    .style(style::segment(app.games.favorites_only))
    .on_press(Message::ToggleFavoritesOnly);

    let header = row![search, favorites]
        .spacing(sized(8.0, s))
        .align_y(Alignment::Center);

    let mut grid = column![].spacing(sized(7.0, s));
    for chunk in mock::GAMES.chunks(5) {
        let mut line = row![].spacing(sized(7.0, s));
        for game in chunk {
            line = line.push(game_tile_preview(app, game));
        }
        while chunk.len() < 5 {
            line = line.push(Space::new().width(Length::Fill));
        }
        grid = grid.push(line);
    }

    column![
        header,
        vertical_spacer(sized(7.0, s)),
        scrollable(grid).height(Length::Fill),
    ]
    .height(Length::Fill)
    .into()
}

fn game_tile_preview<'a>(app: &Overlay, game: &'a mock::GameTile) -> Element<'a, Message> {
    let s = app.scale;
    let favorite = app.games.favorites.contains(&game.id);
    let thumbnail = match app.artwork.place(game.id) {
        Some(handle) => picture(
            handle.clone(),
            sized(88.0, s),
            sized(64.0, s),
            sized(5.0, s),
        ),
        None => fallback_art(
            Icon::Games,
            colorful(game.color),
            sized(88.0, s),
            sized(64.0, s),
            sized(5.0, s),
        ),
    };

    let title = text(shorten(game.name, 26))
        .font(style::font())
        .size(sized(9.0, s))
        .color(style::text_secondary())
        .width(Length::Fixed(sized(88.0, s)))
        .height(Length::Fixed(sized(22.0, s)))
        .wrapping(iced::widget::text::Wrapping::Word);
    let playing = text(game.playing)
        .font(style::font())
        .size(sized(8.5, s))
        .color(style::text_tertiary());

    let IconAction {
        icon: star_icon,
        label: star_label,
        message: star_message,
    } = IconControl::Favorite(game.id, favorite).action();
    let star = icon_tooltip(
        focusable(
            button(icon_active(
                star_icon,
                favorite,
                sized(16.0, s),
                if favorite {
                    style::warning()
                } else {
                    style::text_secondary()
                },
            ))
            .padding(Padding::from(6.0))
            .style(style::quiet_button)
            .on_press(star_message.clone()),
            star_message,
        ),
        star_label,
        sized(9.5, s),
    );

    column![stacked_thumbnail(thumbnail, star), title, playing,]
        .spacing(sized(3.0, s))
        .width(Length::Fill)
        .into()
}

fn stacked_thumbnail<'a>(
    thumbnail: Element<'a, Message>,
    badge: Element<'a, Message>,
) -> Element<'a, Message> {
    use iced::widget::stack;
    stack![
        thumbnail,
        container(badge)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::End)
            .align_y(Alignment::Start)
            .padding(3.0),
    ]
    .into()
}

fn shorten(text: &str, limit: usize) -> String {
    let mut shortened: String = text.chars().take(limit).collect();
    if text.chars().count() > limit {
        shortened.push('…');
    }
    shortened
}

// ---------------------------------------------------------------- live data

fn live_caption(app: &Overlay) -> String {
    if app.data_refreshing {
        return "Refreshing…".to_owned();
    }
    match app.data.auth.user() {
        Some(user) => format!("Live · {}", user.name),
        None => "Live Roblox data".to_owned(),
    }
}

fn data_state<'a>(
    kind: Icon,
    title: &str,
    detail: &str,
    retry: Option<Message>,
    s: f32,
) -> Element<'a, Message> {
    let mut content = column![
        container(icon(kind, sized(36.0, s), style::text_tertiary()))
            .width(Length::Fill)
            .center_x(Length::Fill),
        text(title.to_owned())
            .font(style::medium())
            .size(sized(11.0, s))
            .color(style::text_secondary()),
        text(detail.to_owned())
            .font(style::font())
            .size(sized(9.5, s))
            .color(style::text_tertiary()),
    ]
    .spacing(sized(5.0, s))
    .align_x(Alignment::Center);
    if let Some(retry) = retry {
        content = content.push(vertical_spacer(sized(5.0, s)));
        content = content.push(action_button("Retry", retry, s, false));
    }
    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .padding(Padding {
            top: sized(8.0, s),
            right: sized(12.0, s),
            bottom: sized(8.0, s),
            left: sized(12.0, s),
        })
        .into()
}

fn loading_state<'a>(label: &str, s: f32) -> Element<'a, Message> {
    data_state(Icon::Refresh, "Loading from Roblox", label, None, s)
}

fn error_state<'a>(error: &str, retry: Message, s: f32) -> Element<'a, Message> {
    data_state(Icon::Warning, "Couldn't load this", error, Some(retry), s)
}

fn empty_state<'a>(
    title: &str,
    detail: &str,
    retry: Option<Message>,
    s: f32,
) -> Element<'a, Message> {
    data_state(Icon::Servers, title, detail, retry, s)
}

fn color_for_name(name: &str) -> u32 {
    const COLORS: [u32; 6] = [0x4C6EF5, 0xE8590C, 0x2F9E44, 0x9C36B5, 0xC2255C, 0x1098AD];
    let hash = name.bytes().fold(0u32, |hash, byte| {
        hash.wrapping_mul(31).wrapping_add(u32::from(byte))
    });
    COLORS[hash as usize % COLORS.len()]
}

fn capacity_bar(playing: u32, max_players: u32, color: Color, s: f32) -> Element<'static, Message> {
    let fraction = if max_players == 0 {
        0.0
    } else {
        (playing as f32 / max_players as f32).clamp(0.0, 1.0)
    };
    let filled = ((fraction * 100.0).round() as u16).clamp(1, 99);
    let rest = 100 - filled;
    container(row![
        container(Space::new())
            .width(Length::FillPortion(filled))
            .height(Length::Fixed(sized(3.0, s)))
            .style(move |_theme| container::Style {
                background: Some(Background::Color(color)),
                ..container::Style::default()
            }),
        container(Space::new())
            .width(Length::FillPortion(rest))
            .height(Length::Fixed(sized(3.0, s)))
            .style(|_theme| container::Style {
                background: Some(Background::Color(Color {
                    a: 0.08,
                    ..style::text()
                })),
                ..container::Style::default()
            }),
    ])
    .width(Length::Fill)
    .height(Length::Fixed(sized(3.0, s)))
    .clip(true)
    .style(|_theme| container::Style {
        border: Border {
            radius: 2.0.into(),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}

fn servers_live<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    let tabs = row![
        tab(
            "Public",
            app.servers.tab == ServersTab::Public,
            Message::ServersTab(ServersTab::Public),
            s
        ),
        tab(
            "Private",
            app.servers.tab == ServersTab::Private,
            Message::ServersTab(ServersTab::Private),
            s
        ),
        tab(
            "Recent",
            app.servers.tab == ServersTab::Recent,
            Message::ServersTab(ServersTab::Recent),
            s
        ),
    ]
    .spacing(sized(2.0, s));

    let header = row![
        container(tabs).width(Length::Fill),
        caption(live_caption(app), s),
    ]
    .align_y(Alignment::Center);

    let body = match app.servers.tab {
        ServersTab::Public => public_servers_live(app),
        ServersTab::Private => private_server_live(app),
        ServersTab::Recent => recent_servers_live(app),
    };

    container(column![
        container(header).padding(Padding {
            top: sized(6.0, s),
            right: sized(12.0, s),
            bottom: 0.0,
            left: sized(12.0, s),
        }),
        divider(),
        container(body)
            .padding(content_padding(s))
            .height(Length::Fill)
            .width(Length::Fill),
    ])
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn public_servers_live<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    if app.data.session.is_none() {
        return empty_state(
            "No active game",
            "Join a game through Quadra to see its public servers.",
            Some(Message::RefreshServers),
            s,
        );
    }
    match &app.data.servers {
        Load::Loading => loading_state("Fetching the public server list…", s),
        Load::Failed(error) => error_state(error, Message::RefreshServers, s),
        Load::Ready(page) => server_grid_live(app, page),
    }
}

fn server_grid_live<'a>(app: &'a Overlay, page: &'a data::ServerPage) -> Element<'a, Message> {
    let s = app.scale;
    let mut visible: Vec<&Server> = page
        .servers
        .iter()
        .filter(|server| !app.servers.hide_full || server.playing < server.max_players)
        .collect();
    visible.sort_by_key(|server| server.playing);
    if app.servers.most_players {
        visible.reverse();
    }

    let count = format!("{} live servers", page.servers.len());

    let filters = row![
        text("Sort by players")
            .font(style::font())
            .size(sized(9.5, s))
            .color(style::text_tertiary()),
        action_button(
            if app.servers.most_players {
                "Most players"
            } else {
                "Fewest players"
            },
            Message::CycleServerSort,
            s,
            true
        ),
        Space::new().width(Length::Fill),
        text(count)
            .font(style::font())
            .size(sized(9.5, s))
            .color(style::text_tertiary()),
        quiet_icon_action(Icon::Refresh, "Refresh", Message::RefreshServers, s),
    ]
    .spacing(sized(7.0, s))
    .align_y(Alignment::Center);

    let full_toggle = row![
        switch(app.servers.hide_full, Message::ToggleHideFull, s),
        text("Hide full servers")
            .font(style::font())
            .size(sized(10.0, s))
            .color(style::text_secondary()),
    ]
    .spacing(sized(7.0, s))
    .align_y(Alignment::Center);

    if visible.is_empty() {
        return empty_state(
            "No servers to show",
            "Roblox isn't listing a matching public server right now.",
            Some(Message::RefreshServers),
            s,
        );
    }

    let mut cards = column![].spacing(sized(7.0, s));
    for trio in visible.chunks(3) {
        let mut line = row![].spacing(sized(7.0, s));
        for server in trio {
            line = line.push(server_card_live(
                server,
                app.data
                    .session
                    .as_ref()
                    .map(|session| session.place_id)
                    .unwrap_or_default(),
                s,
            ));
        }
        cards = cards.push(line);
    }

    column![
        filters,
        container(full_toggle).padding(Padding {
            top: sized(5.0, s),
            right: 0.0,
            bottom: sized(6.0, s),
            left: 0.0,
        }),
        scrollable(cards).height(Length::Fill),
    ]
    .spacing(sized(2.0, s))
    .height(Length::Fill)
    .into()
}

fn server_card_live<'a>(server: &'a Server, place_id: u64, s: f32) -> Element<'a, Message> {
    let full = server.playing >= server.max_players;
    let status = if full {
        status_chip("Full", style::warning(), s)
    } else {
        status_chip("Open", style::success(), s)
    };
    let fps = if server.fps > 0.0 {
        format!("{:.0} FPS", server.fps)
    } else {
        "FPS unavailable".to_owned()
    };
    let ping = if server.ping > 0 {
        format!("Ping {} ms", server.ping)
    } else {
        "Ping unavailable".to_owned()
    };

    let card = container(
        column![
            row![
                status,
                icon(Icon::Play, sized(16.0, s), style::text_tertiary()),
                Space::new().width(Length::Fill),
                text(format!("{}/{} players", server.playing, server.max_players))
                    .font(style::semibold())
                    .size(sized(10.5, s))
                    .color(style::text()),
            ]
            .align_y(Alignment::Center),
            capacity_bar(
                server.playing,
                server.max_players,
                if full {
                    style::warning()
                } else {
                    style::accent()
                },
                s
            ),
            row![
                icon(Icon::Performance, sized(16.0, s), style::text_tertiary()),
                text(fps)
                    .font(style::font())
                    .size(sized(9.0, s))
                    .color(style::text_tertiary()),
            ]
            .spacing(sized(4.0, s))
            .align_y(Alignment::Center),
            row![
                icon(Icon::Ping, sized(16.0, s), style::text_tertiary()),
                text(ping)
                    .font(style::font())
                    .size(sized(9.5, s))
                    .color(style::text_tertiary()),
            ]
            .spacing(sized(4.0, s))
            .align_y(Alignment::Center),
            row![
                icon(Icon::Servers, sized(16.0, s), style::text_tertiary()),
                text(format!("Server {}", data::short_id(&server.id)))
                    .font(style::MONO)
                    .size(sized(9.0, s))
                    .color(style::text_tertiary()),
            ]
            .spacing(sized(4.0, s))
            .align_y(Alignment::Center),
        ]
        .spacing(sized(5.0, s)),
    )
    .width(Length::Fixed(sized(158.0, s)))
    .padding(Padding {
        top: sized(9.0, s),
        right: sized(10.0, s),
        bottom: sized(9.0, s),
        left: sized(10.0, s),
    })
    .style(style::card_style(sized(8.0, s)));
    mouse_area(card)
        .on_press(Message::Launch(LaunchTarget {
            place_id,
            job_id: Some(server.id.clone()),
            access_code: None,
        }))
        .interaction(iced::mouse::Interaction::Pointer)
        .into()
}

fn private_server_live<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    if app.data.session.is_none() {
        return empty_state(
            "No active game",
            "Join a game through Quadra to see your private servers.",
            Some(Message::RefreshServers),
            s,
        );
    }
    match &app.data.auth {
        Auth::SignedIn(_) => {}
        Auth::SignedOut => {
            return empty_state(
                "Sign in through Quadra",
                "Private servers need your Roblox session. Open Roblox through Quadra and sign in.",
                Some(Message::RefreshServers),
                s,
            );
        }
        Auth::Failed(error) => return error_state(error, Message::RefreshServers, s),
    }

    match &app.data.private_servers {
        Load::Loading => loading_state("Fetching your private servers…", s),
        Load::Failed(error) => error_state(error, Message::RefreshServers, s),
        Load::Ready(servers) if servers.is_empty() => empty_state(
            "No private servers",
            "Your account doesn't own a private server for this game.",
            Some(Message::RefreshServers),
            s,
        ),
        Load::Ready(servers) => {
            let mut rows = column![].spacing(sized(6.0, s));
            for server in servers {
                rows = rows.push(private_server_row(
                    server,
                    app.data
                        .session
                        .as_ref()
                        .map(|session| session.place_id)
                        .unwrap_or_default(),
                    s,
                ));
            }
            scrollable(
                column![
                    section_title("Your private servers", s),
                    rows,
                    vertical_spacer(sized(6.0, s)),
                    caption(
                        "Roblox access codes stay in memory and are never displayed by the overlay.",
                        s
                    ),
                ]
                .spacing(sized(4.0, s))
                .width(Length::Fill),
            )
            .height(Length::Fill)
            .into()
        }
    }
}

fn private_server_row<'a>(
    server: &'a data::PrivateServer,
    place_id: u64,
    s: f32,
) -> Element<'a, Message> {
    let mut row = row![
        icon(Icon::Lock, sized(18.0, s), style::warning()),
        column![
            text(server.name.clone())
                .font(style::medium())
                .size(sized(11.0, s))
                .color(style::text()),
            text(format!(
                "{}/{} players · {} ms",
                server.playing, server.max_players, server.ping
            ))
            .font(style::font())
            .size(sized(9.0, s))
            .color(style::text_tertiary()),
        ]
        .spacing(sized(2.0, s))
        .width(Length::Fill),
    ]
    .spacing(sized(9.0, s))
    .align_y(Alignment::Center);
    if let Some(access_code) = &server.access_code {
        row = row.push(action_button(
            "Join",
            Message::Launch(LaunchTarget {
                place_id,
                job_id: None,
                access_code: Some(access_code.clone()),
            }),
            s,
            true,
        ));
    } else {
        row = row.push(status_chip("No join link", style::text_tertiary(), s));
    }
    container(row)
        .padding(Padding {
            top: sized(7.0, s),
            right: sized(9.0, s),
            bottom: sized(7.0, s),
            left: sized(9.0, s),
        })
        .style(style::card_style(sized(7.0, s)))
        .into()
}

fn recent_servers_live<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    let history = match &app.data.history {
        Load::Loading => return loading_state("Reading Quadra's game history…", s),
        Load::Failed(error) => return error_state(error, Message::RefreshServers, s),
        Load::Ready(history) => history,
    };
    if history.is_empty() {
        return empty_state(
            "No recent games",
            "Games you join through Quadra will appear here.",
            None,
            s,
        );
    }

    let mut rows = column![].spacing(sized(6.0, s));
    for game in history.iter().take(4) {
        let now = app
            .data
            .session
            .as_ref()
            .is_some_and(|session| session.place_id == game.place_id);
        let art = match app.artwork.place(game.place_id) {
            Some(handle) => picture(
                handle.clone(),
                sized(26.0, s),
                sized(26.0, s),
                sized(5.0, s),
            ),
            None => fallback_art(
                Icon::Games,
                colorful(color_for_name(&game.name)),
                sized(26.0, s),
                sized(26.0, s),
                sized(5.0, s),
            ),
        };
        let card: Element<'a, Message> = container(
            row![
                art,
                column![
                    text(game.name.clone())
                        .font(style::medium())
                        .size(sized(11.5, s))
                        .color(style::text()),
                    text(format!(
                        "{} · {} server{}",
                        data::format_relative(game.last_played_at),
                        game.server_count,
                        if game.server_count == 1 { "" } else { "s" }
                    ))
                    .font(style::font())
                    .size(sized(9.5, s))
                    .color(style::text_tertiary()),
                ]
                .spacing(sized(2.0, s))
                .width(Length::Fill),
                if now {
                    status_chip("Now playing", style::success(), s)
                } else {
                    status_chip("Recent", style::text_secondary(), s)
                },
            ]
            .spacing(sized(9.0, s))
            .align_y(Alignment::Center),
        )
        .padding(Padding {
            top: sized(7.0, s),
            right: sized(9.0, s),
            bottom: sized(7.0, s),
            left: sized(9.0, s),
        })
        .style(style::card_style(sized(7.0, s)))
        .into();
        rows = rows.push(match game.last_job_id.as_ref() {
            Some(job_id) => mouse_area(card)
                .on_press(Message::Launch(LaunchTarget {
                    place_id: game.place_id,
                    job_id: Some(job_id.clone()),
                    access_code: None,
                }))
                .interaction(iced::mouse::Interaction::Pointer)
                .into(),
            None => card,
        });
    }
    rows.into()
}

fn badges_live<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    if app.data.session.is_none() {
        return empty_state(
            "No active game",
            "Join a game through Quadra to see its badges.",
            Some(Message::RefreshBadges),
            s,
        );
    }

    let badges = match &app.data.badges {
        Load::Loading => return loading_state("Fetching this game's badges…", s),
        Load::Failed(error) => return error_state(error, Message::RefreshBadges, s),
        Load::Ready(badges) => badges,
    };
    if badges.is_empty() {
        return empty_state(
            "No badges",
            "This game doesn't have any badges published.",
            Some(Message::RefreshBadges),
            s,
        );
    }

    let earned = badges
        .iter()
        .filter(|badge| badge.awarded_at.is_some())
        .count();
    let summary = if app.data.auth.user().is_some() {
        format!("{earned} of {} earned", badges.len())
    } else {
        format!("{} badges in this game", badges.len())
    };
    let header = row![
        text(summary)
            .font(style::font())
            .size(sized(10.5, s))
            .color(style::text_secondary()),
        Space::new().width(Length::Fill),
        quiet_icon_action(Icon::Refresh, "Refresh", Message::RefreshBadges, s),
    ]
    .align_y(Alignment::Center);

    let mut list = column![].spacing(sized(6.0, s));
    for badge in badges {
        list = list.push(badge_row_live(app, badge, s));
    }
    let mut content = column![header].spacing(sized(4.0, s));
    if let Some(note) = &app.data.badge_awards_error {
        content = content.push(caption(note.clone(), s));
    }
    content
        .push(scrollable(list).height(Length::Fill))
        .height(Length::Fill)
        .into()
}

fn badge_row_live<'a>(app: &'a Overlay, badge: &'a Badge, s: f32) -> Element<'a, Message> {
    let color = color_for_name(&badge.name);
    let icon_tile = match app.artwork.badge(badge.id) {
        Some(handle) => picture(
            handle.clone(),
            sized(34.0, s),
            sized(34.0, s),
            sized(6.0, s),
        ),
        None => fallback_art(
            Icon::Badges,
            colorful(color),
            sized(34.0, s),
            sized(34.0, s),
            sized(6.0, s),
        ),
    };

    let status = match (&badge.awarded_at, app.data.auth.user().is_some()) {
        (Some(date), _) => status_chip(
            format!("Earned {}", data::format_date(date)),
            style::success(),
            s,
        ),
        (None, true) => status_chip("Not earned", style::text_secondary(), s),
        (None, false) => status_chip("Sign in to check", style::text_secondary(), s),
    };

    container(
        row![
            icon_tile,
            column![
                text(badge.name.clone())
                    .font(style::semibold())
                    .size(sized(11.5, s))
                    .color(style::text()),
                text(shorten(&badge.description, 72))
                    .font(style::font())
                    .size(sized(9.5, s))
                    .color(style::text_tertiary()),
                text(format!(
                    "Rarity {:.2}% · Earned by {}",
                    badge.rarity,
                    data::format_count(badge.awarded_count)
                ))
                .font(style::font())
                .size(sized(9.0, s))
                .color(style::text_tertiary()),
            ]
            .spacing(sized(2.0, s))
            .width(Length::Fill),
            status,
        ]
        .spacing(sized(9.0, s))
        .align_y(Alignment::Center),
    )
    .padding(Padding {
        top: sized(5.0, s),
        right: sized(4.0, s),
        bottom: sized(5.0, s),
        left: sized(4.0, s),
    })
    .style(style::card_style(sized(7.0, s)))
    .into()
}

fn games_live<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    let search = container(
        row![
            icon(Icon::Search, sized(16.0, s), style::text_tertiary()),
            text_input("Search experiences", &app.games.query)
                .on_input(Message::GameSearch)
                .padding(Padding::from(0.0))
                .size(sized(10.5, s))
                .font(style::font())
                .style(style::text_field_style)
                .width(Length::Fill),
        ]
        .spacing(sized(6.0, s))
        .align_y(Alignment::Center),
    )
    .padding(Padding {
        top: sized(4.0, s),
        right: sized(8.0, s),
        bottom: sized(4.0, s),
        left: sized(8.0, s),
    })
    .style(style::field_style(&app.settings.appearance))
    .width(Length::Fill);

    let favorites = button(
        row![
            icon_active(
                Icon::Star,
                app.games.favorites_only,
                sized(16.0, s),
                if app.games.favorites_only {
                    style::warning()
                } else {
                    style::text_tertiary()
                },
            ),
            text("Favorites")
                .font(style::font())
                .size(sized(10.5, s))
                .color(if app.games.favorites_only {
                    style::text()
                } else {
                    style::text_tertiary()
                }),
        ]
        .spacing(sized(5.0, s))
        .align_y(Alignment::Center),
    )
    .padding(Padding {
        top: sized(5.0, s),
        right: sized(8.0, s),
        bottom: sized(5.0, s),
        left: sized(8.0, s),
    })
    .style(style::segment(app.games.favorites_only))
    .on_press(Message::ToggleFavoritesOnly);

    let header = row![search, favorites]
        .spacing(sized(8.0, s))
        .align_y(Alignment::Center);

    let query = app.games.query.trim().to_lowercase();
    let searching = query.chars().count() >= 2;
    let source: &[Game] = if searching {
        match &app.games.search {
            Load::Loading => {
                return column![
                    header,
                    vertical_spacer(sized(8.0, s)),
                    loading_state("Searching Roblox experiences…", s),
                ]
                .height(Length::Fill)
                .into();
            }
            Load::Failed(error) => {
                return column![
                    header,
                    vertical_spacer(sized(8.0, s)),
                    error_state(error, Message::RefreshServers, s),
                ]
                .height(Length::Fill)
                .into();
            }
            Load::Ready(games) => games,
        }
    } else {
        match &app.data.games {
            Load::Loading => return loading_state("Fetching your games…", s),
            Load::Failed(error) => return error_state(error, Message::RefreshServers, s),
            Load::Ready(games) => games,
        }
    };

    let filtered: Vec<&Game> = source
        .iter()
        .filter(|game| !app.games.favorites_only || app.games.favorites.contains(&game.place_id))
        .filter(|game| searching || query.is_empty() || game.name.to_lowercase().contains(&query))
        .collect();

    let mut content = column![header].spacing(sized(7.0, s));
    if searching {
        content = content.push(caption("Results from Roblox experience search.", s));
    }
    if let Some(note) = &app.data.games_error {
        content = content.push(caption(note.clone(), s));
    }
    if filtered.is_empty() {
        let (title, detail) = if searching {
            (
                "No search results",
                "Roblox returned no experiences for this search.",
            )
        } else if app.games.favorites_only {
            ("No favorite games", "Star an experience to save it here.")
        } else {
            (
                "No games yet",
                "Favorite a game or play through Quadra to fill this panel.",
            )
        };
        content = content.push(empty_state(title, detail, None, s));
        return content.height(Length::Fill).into();
    }

    let mut grid = column![].spacing(sized(7.0, s));
    for chunk in filtered.chunks(5) {
        let mut line = row![].spacing(sized(7.0, s));
        for game in chunk {
            line = line.push(game_tile_live(app, game, s));
        }
        grid = grid.push(line);
    }
    content
        .push(scrollable(grid).height(Length::Fill))
        .height(Length::Fill)
        .into()
}

fn game_tile_live<'a>(app: &'a Overlay, game: &'a Game, s: f32) -> Element<'a, Message> {
    let color = color_for_name(&game.name);
    let favorite = app.games.favorites.contains(&game.place_id);
    let thumbnail = match app.artwork.place(game.place_id) {
        Some(handle) => picture(
            handle.clone(),
            sized(88.0, s),
            sized(64.0, s),
            sized(5.0, s),
        ),
        None => fallback_art(
            Icon::Games,
            colorful(color),
            sized(88.0, s),
            sized(64.0, s),
            sized(5.0, s),
        ),
    };

    let playing = game
        .playing
        .map(|playing| format!("{} playing", data::format_count(playing)))
        .unwrap_or_else(|| "Recently played".to_owned());
    let title = text(shorten(&game.name, 26))
        .font(style::font())
        .size(sized(9.0, s))
        .color(style::text_secondary())
        .width(Length::Fixed(sized(88.0, s)))
        .height(Length::Fixed(sized(22.0, s)))
        .wrapping(iced::widget::text::Wrapping::Word);
    let subtitle = text(playing)
        .font(style::font())
        .size(sized(8.5, s))
        .color(style::text_tertiary());

    let art = if favorite {
        stacked_thumbnail(
            thumbnail,
            container(icon_filled(Icon::Star, sized(16.0, s), style::warning()))
                .padding(Padding::from(5.0))
                .into(),
        )
    } else {
        thumbnail
    };

    let tile = column![art, title, subtitle]
        .spacing(sized(3.0, s))
        .width(Length::Fixed(sized(88.0, s)));
    mouse_area(tile)
        .on_press(Message::Launch(LaunchTarget {
            place_id: game.place_id,
            job_id: None,
            access_code: None,
        }))
        .interaction(iced::mouse::Interaction::Pointer)
        .into()
}

fn history_live<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    let header = caption("Local session history from Quadra.", s);

    let history = match &app.data.history {
        Load::Loading => return loading_state("Reading Quadra's game history…", s),
        Load::Failed(error) => return error_state(error, Message::RefreshServers, s),
        Load::Ready(history) => history,
    };

    let mut header_row = row![header, Space::new().width(Length::Fill),]
        .spacing(sized(6.0, s))
        .align_y(Alignment::Center);
    if !history.is_empty() {
        header_row = header_row.push(icon_control_button(
            IconControl::HideHistory,
            sized(16.0, s),
            style::text_tertiary(),
            false,
        ));
    }
    if !app.settings.hidden_history.is_empty() {
        header_row = header_row.push(icon_control_button(
            IconControl::RestoreHistory,
            sized(16.0, s),
            style::text_tertiary(),
            false,
        ));
    }
    let mut content = column![header_row].spacing(sized(6.0, s));
    if let Some(session) = &app.data.session {
        let name = app.data.game_name().unwrap_or("Unknown game");
        let art = match app.artwork.place(session.place_id) {
            Some(handle) => picture(
                handle.clone(),
                sized(32.0, s),
                sized(32.0, s),
                sized(6.0, s),
            ),
            None => fallback_art(
                Icon::Games,
                colorful(color_for_name(name)),
                sized(32.0, s),
                sized(32.0, s),
                sized(6.0, s),
            ),
        };
        let duration = session
            .started_at
            .map(data::session_duration)
            .unwrap_or_else(|| "now".to_owned());
        let detail = match app.data.current_server() {
            Some(server) => format!(
                "Session {duration} · {} of {} players · {} ms",
                server.playing, server.max_players, server.ping
            ),
            None => match session.job_id.as_deref() {
                Some(job_id) => format!("Session {duration} · Server {}", data::short_id(job_id)),
                None => format!("Session {duration}"),
            },
        };
        let mut current_row = row![
            art,
            column![
                text(name.to_owned())
                    .font(style::medium())
                    .size(sized(11.0, s))
                    .color(style::text()),
                text(detail)
                    .font(style::font())
                    .size(sized(9.0, s))
                    .color(style::text_tertiary()),
            ]
            .spacing(sized(2.0, s)),
        ]
        .spacing(sized(9.0, s))
        .align_y(Alignment::Center);
        if let Some(job_id) = session.job_id.as_ref() {
            current_row = current_row.push(quiet_icon_action(
                Icon::Play,
                "Rejoin",
                Message::Launch(LaunchTarget {
                    place_id: session.place_id,
                    job_id: Some(job_id.clone()),
                    access_code: None,
                }),
                s,
            ));
        }
        content = content.push(
            container(current_row)
                .padding(Padding {
                    top: sized(7.0, s),
                    right: sized(8.0, s),
                    bottom: sized(7.0, s),
                    left: sized(8.0, s),
                })
                .style(style::card_style(sized(7.0, s))),
        );
    }

    let current_place = app.data.session.as_ref().map(|session| session.place_id);
    let visible: Vec<&HistoryGame> = history
        .iter()
        .filter(|game| !app.settings.hidden_history.contains(&game.place_id))
        .collect();
    let previous: Vec<&HistoryGame> = visible
        .iter()
        .copied()
        .filter(|game| Some(game.place_id) != current_place)
        .take(3)
        .collect();
    if previous.is_empty() {
        if visible.is_empty() && !history.is_empty() {
            content = content.push(empty_state(
                "History hidden",
                "Entries are hidden from the overlay. Quadra's history file is unchanged.",
                Some(Message::RestoreHistory),
                s,
            ));
        } else {
            content = content.push(empty_state(
                if current_place.is_some() {
                    "No earlier games"
                } else {
                    "No games recorded yet"
                },
                "Play a game through Quadra and it will appear here.",
                None,
                s,
            ));
        }
    } else {
        let mut rows = column![].spacing(sized(5.0, s));
        for game in previous {
            let art = match app.artwork.place(game.place_id) {
                Some(handle) => picture(
                    handle.clone(),
                    sized(22.0, s),
                    sized(22.0, s),
                    sized(4.0, s),
                ),
                None => fallback_art(
                    Icon::Games,
                    colorful(color_for_name(&game.name)),
                    sized(22.0, s),
                    sized(22.0, s),
                    sized(4.0, s),
                ),
            };
            let mut line = row![
                art,
                column![
                    text(shorten(&game.name, 36))
                        .font(style::font())
                        .size(sized(10.0, s))
                        .color(style::text_secondary()),
                    text(format!(
                        "{} · {} server{}",
                        data::format_relative(game.last_played_at),
                        game.server_count,
                        if game.server_count == 1 { "" } else { "s" }
                    ))
                    .font(style::font())
                    .size(sized(8.5, s))
                    .color(style::text_tertiary()),
                ]
                .spacing(sized(1.0, s)),
            ]
            .spacing(sized(6.0, s))
            .align_y(Alignment::Center);
            if let Some(job_id) = game.last_job_id.as_ref() {
                line = line.push(quiet_icon_action(
                    Icon::Play,
                    "Rejoin",
                    Message::Launch(LaunchTarget {
                        place_id: game.place_id,
                        job_id: Some(job_id.clone()),
                        access_code: None,
                    }),
                    s,
                ));
            } else {
                line = line.push(status_chip("No rejoin", style::text_tertiary(), s));
            }
            line = line.push(icon_control_button(
                IconControl::HideHistoryEntry(game.place_id),
                sized(16.0, s),
                style::text_tertiary(),
                false,
            ));
            rows = rows.push(line);
        }
        content = content.push(rows);
    }

    content.height(Length::Fill).into()
}

fn privacy_live<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    column![
        text("Roblox controls who can see that you're online. Quadra and this overlay don't change that setting.")
            .font(style::font())
            .size(sized(8.2, s))
            .color(style::text_tertiary()),
        vertical_spacer(sized(4.0, s)),
        quiet_icon_action(
            Icon::External,
            "Roblox privacy settings",
            Message::OpenPrivacySettings,
            s,
        ),
    ]
    .spacing(sized(1.0, s))
    .into()
}

// ---------------------------------------------------------------- notes

fn notes<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    let editor = text_editor(&app.editor)
        .on_action(Message::NotesAction)
        .padding(Padding::from(0.0))
        .size(sized(11.0, s))
        .font(style::font())
        .style(style::editor_style)
        .height(Length::Fill);

    let footer = row![
        quiet_icon_action(Icon::Delete, "Clear", Message::ClearNotes, s),
        Space::new().width(Length::Fill),
        text(app.notes.saved_label())
            .font(style::font())
            .size(sized(9.5, s))
            .color(style::text_tertiary()),
    ]
    .align_y(Alignment::Center);

    column![
        container(editor).height(Length::Fill).width(Length::Fill),
        container(footer).padding(Padding {
            top: sized(6.0, s),
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        }),
    ]
    .spacing(sized(4.0, s))
    .height(Length::Fill)
    .into()
}

// ---------------------------------------------------------------- history

fn history<'a>(app: &'a Overlay) -> Element<'a, Message> {
    if app.preview {
        history_preview(app)
    } else {
        history_live(app)
    }
}

fn history_preview<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    let header = caption(
        "Game history is only recorded for your current Roblox session. Games will appear here as you save them to teleport within them. Not all servers will be rejoinable.",
        s,
    );

    let current = container(
        row![
            match app.artwork.place(mock::PLACE_ID) {
                Some(handle) => picture(
                    handle.clone(),
                    sized(32.0, s),
                    sized(32.0, s),
                    sized(6.0, s),
                ),
                None => fallback_art(
                    Icon::Games,
                    colorful(0x8C6B32),
                    sized(32.0, s),
                    sized(32.0, s),
                    sized(6.0, s),
                ),
            },
            column![
                text(mock::PLACE_NAME)
                    .font(style::medium())
                    .size(sized(11.0, s))
                    .color(style::text()),
                text(format!(
                    "Session {} · Server {}",
                    mock::SESSION_TIME,
                    mock::SERVER_TIME
                ))
                .font(style::font())
                .size(sized(9.0, s))
                .color(style::text_tertiary()),
            ]
            .spacing(sized(2.0, s)),
            Space::new().width(Length::Fill),
            action_button(
                "Rejoin",
                Message::PreviewAction("Rejoining isn't implemented yet"),
                s,
                true
            ),
        ]
        .spacing(sized(9.0, s))
        .align_y(Alignment::Center),
    )
    .padding(Padding {
        top: sized(7.0, s),
        right: sized(8.0, s),
        bottom: sized(7.0, s),
        left: sized(8.0, s),
    })
    .style(style::card_style(sized(7.0, s)));

    let mut previous = column![].spacing(sized(5.0, s));
    for (name, when, kind) in mock::RECENT_GAMES.iter().skip(1) {
        previous = previous.push(
            row![
                text(*name)
                    .font(style::font())
                    .size(sized(10.0, s))
                    .color(style::text_secondary())
                    .width(Length::Fill),
                text(format!(
                    "{} · {}",
                    *when,
                    kind.split(' ').next().unwrap_or(kind)
                ))
                .font(style::font())
                .size(sized(9.0, s))
                .color(style::text_tertiary()),
            ]
            .align_y(Alignment::Center),
        );
    }

    column![
        header,
        vertical_spacer(sized(8.0, s)),
        current,
        vertical_spacer(sized(6.0, s)),
        previous,
    ]
    .height(Length::Fill)
    .into()
}

// ---------------------------------------------------------------- settings

fn settings<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    let settings = &app.settings;
    let mut content = column![].spacing(sized(6.0, s));

    content = content.push(section_title("Overlay", s));
    content = content.push(
        container(
            column![
                row![
                    column![
                        text("Overlay shortcut")
                            .font(style::font())
                            .size(sized(11.0, s))
                            .color(style::text()),
                        text("The key combination that opens the overlay")
                            .font(style::font())
                            .size(sized(8.6, s))
                            .color(style::text_tertiary()),
                    ]
                    .spacing(sized(1.0, s))
                    .width(Length::Fill),
                    container(shortcut_field(app)).width(Length::Fixed(sized(124.0, s))),
                ]
                .align_y(Alignment::Center),
                caption(
                    "Install or update the KWin script from Quadra's Settings → Overlay.",
                    s,
                ),
            ]
            .spacing(sized(3.0, s)),
        )
        .padding(Padding {
            top: sized(6.0, s),
            right: sized(8.0, s),
            bottom: sized(6.0, s),
            left: sized(8.0, s),
        })
        .style(style::card_style(sized(7.0, s))),
    );

    content = content.push(section_title("Display", s));
    content = content.push(
        container(
            column![
                text("Open on")
                    .font(style::font())
                    .size(sized(11.0, s))
                    .color(style::text()),
                caption("Which monitor the overlay opens on", s),
                display_segments(app, s),
                caption(display_hint(app), s),
            ]
            .spacing(sized(3.0, s)),
        )
        .padding(Padding {
            top: sized(6.0, s),
            right: sized(8.0, s),
            bottom: sized(6.0, s),
            left: sized(8.0, s),
        })
        .style(style::card_style(sized(7.0, s))),
    );

    content = content.push(section_title("Appearance", s));
    content = content.push(slider_row(
        SliderId::PanelOpacity,
        "Panel opacity",
        format!("{}%", (settings.appearance.opacity * 100.0).round() as u32),
        (settings.appearance.opacity - 0.5) / 0.5,
        app,
    ));
    content = content.push(caption(
        "Lower values reveal more of the game. Background blur depends on the compositor.",
        s,
    ));

    content = content.push(section_title("Notifications", s));
    content = content.push(notification_preview(app));
    content = content.push(
        container(
            row![
                icon(Icon::Notification, sized(16.0, s), style::text_secondary()),
                column![
                    text("Test notification")
                        .font(style::font())
                        .size(sized(10.5, s))
                        .color(style::text()),
                    text("This is how Fishstrap notifications look.")
                        .font(style::font())
                        .size(sized(9.0, s))
                        .color(style::text_tertiary()),
                ]
                .spacing(sized(1.0, s))
                .width(Length::Fill),
                action_button("Send", Message::TestToast, s, true),
            ]
            .spacing(sized(8.0, s))
            .align_y(Alignment::Center),
        )
        .padding(Padding {
            top: sized(7.0, s),
            right: sized(10.0, s),
            bottom: sized(7.0, s),
            left: sized(10.0, s),
        })
        .style(style::card_style(sized(7.0, s))),
    );

    content = content.push(
        row![
            text("Style")
                .font(style::font())
                .size(sized(10.5, s))
                .color(style::text_secondary())
                .width(Length::Fill),
            segmented(
                &[
                    ("Corner", settings.toast.style == ToastStyle::Corner),
                    ("Floating", settings.toast.style == ToastStyle::Floating)
                ],
                &[
                    Message::SetToastStyle(ToastStyle::Corner),
                    Message::SetToastStyle(ToastStyle::Floating)
                ],
                s,
            ),
        ]
        .align_y(Alignment::Center),
    );

    content = content.push(slider_row(
        SliderId::ToastX,
        "Horizontal",
        format!("{}%", (settings.toast.x * 100.0).round() as u32),
        settings.toast.x,
        app,
    ));
    content = content.push(slider_row(
        SliderId::ToastY,
        "Vertical",
        format!("{}%", (settings.toast.y * 100.0).round() as u32),
        settings.toast.y,
        app,
    ));
    content = content.push(slider_row(
        SliderId::CornerRadius,
        "Corner radius",
        format!("{} px", settings.toast.corner_radius.round() as u32),
        settings.toast.corner_radius / 20.0,
        app,
    ));
    content = content.push(slider_row(
        SliderId::ToastScale,
        "Size",
        format!("{}%", (settings.toast.scale * 100.0).round() as u32),
        (settings.toast.scale - 0.8) / 0.6,
        app,
    ));
    content = content.push(slider_row(
        SliderId::ToastOpacity,
        "Transparency",
        format!("{}%", (settings.toast.opacity * 100.0).round() as u32),
        (settings.toast.opacity - 0.5) / 0.5,
        app,
    ));
    content = content.push(slider_row(
        SliderId::Duration,
        "Duration",
        format!("{}s", settings.toast.duration_seconds),
        (settings.toast.duration_seconds as f32 - 3.0) / 12.0,
        app,
    ));

    content = content.push(
        row![
            text("Animation")
                .font(style::font())
                .size(sized(10.5, s))
                .color(style::text_secondary())
                .width(Length::Fill),
            animation_segments(app, s),
        ]
        .align_y(Alignment::Center),
    );

    content = content.push(
        row![
            quiet_icon_action(Icon::Refresh, "Reset layout", Message::ResetLayout, s),
            Space::new().width(Length::Fill),
            caption(
                if app.preview {
                    "Preview data · RoValra layout"
                } else {
                    "Live Roblox data · Quadra session"
                },
                s,
            ),
        ]
        .align_y(Alignment::Center),
    );

    scrollable(container(content).padding(content_padding(s)))
        .height(Length::Fill)
        .into()
}

fn display_segments<'a>(app: &'a Overlay, s: f32) -> Element<'a, Message> {
    let mut options = vec![("Primary", app.settings.display.is_empty())];
    let mut messages = vec![Message::DisplayChanged(String::new())];
    for output in &app.displays {
        options.push((output.name.as_str(), app.settings.display == output.name));
        messages.push(Message::DisplayChanged(output.name.clone()));
    }
    segmented(&options, &messages, s)
}

fn display_hint(app: &Overlay) -> String {
    if app.settings.display.is_empty() {
        return match app.displays.iter().find(|output| output.primary) {
            Some(output) => format!("Primary display · {}", output.label()),
            None => "Primary display".to_owned(),
        };
    }
    match app
        .displays
        .iter()
        .find(|output| output.name == app.settings.display)
    {
        Some(output) => output.label(),
        None => format!(
            "{} isn't connected; the overlay uses the primary display.",
            app.settings.display
        ),
    }
}

fn shortcut_field(app: &Overlay) -> Element<'_, Message> {
    let s = app.scale;
    text_input("Ctrl+Alt+L", &app.settings.shortcut)
        .on_input(Message::ShortcutChanged)
        .padding(Padding {
            top: sized(5.0, s),
            right: sized(7.0, s),
            bottom: sized(5.0, s),
            left: sized(7.0, s),
        })
        .size(sized(10.5, s))
        .font(style::font())
        .align_x(Alignment::Center)
        .style(style::text_field_style)
        .into()
}

fn notification_preview<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    let style = &app.settings.toast;
    let radius = style.corner_radius;
    container(
        column![
            row![
                container(Space::new())
                    .width(Length::Fill)
                    .height(Length::Fixed(sized(28.0, s)))
                    .style(move |_theme| container::Style {
                        background: Some(Background::Color(Color::from_rgb8(0xD9, 0x8A, 0x38))),
                        border: Border {
                            radius: 4.0.into(),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    }),
                container(Space::new())
                    .width(Length::Fill)
                    .height(Length::Fixed(sized(28.0, s)))
                    .style(move |_theme| container::Style {
                        background: Some(Background::Color(Color::from_rgb8(0x2A, 0x2A, 0x2E))),
                        border: Border {
                            radius: 4.0.into(),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    }),
                container(Space::new())
                    .width(Length::Fill)
                    .height(Length::Fixed(sized(28.0, s)))
                    .style(move |_theme| container::Style {
                        background: Some(Background::Color(Color::from_rgb8(0xE0, 0xBF, 0x5A))),
                        border: Border {
                            radius: 4.0.into(),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    }),
            ]
            .spacing(sized(2.0, s)),
            row![
                container(icon(Icon::Servers, sized(16.0, s), style::success()))
                    .width(Length::Fixed(sized(28.0, s)))
                    .height(Length::Fixed(sized(28.0, s)))
                    .center_x(Length::Fixed(sized(28.0, s)))
                    .center_y(Length::Fixed(sized(28.0, s)))
                    .style(|_theme| container::Style {
                        background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.06))),
                        border: Border {
                            color: style::border(),
                            width: 1.0,
                            radius: 5.0.into(),
                        },
                        ..container::Style::default()
                    }),
                column![
                    text("Server joined")
                        .font(style::semibold())
                        .size(sized(11.0, s))
                        .color(style::text()),
                    text("Chicago, Illinois; 2 minutes; 12 of 25")
                        .font(style::font())
                        .size(sized(9.0, s))
                        .color(style::text_secondary()),
                ]
                .spacing(sized(1.0, s)),
                Space::new().width(Length::Fill),
                icon(Icon::Close, sized(16.0, s), style::text_tertiary()),
            ]
            .spacing(sized(8.0, s))
            .align_y(Alignment::Center),
        ]
        .spacing(sized(7.0, s))
        .padding(Padding {
            top: sized(8.0, s),
            right: sized(10.0, s),
            bottom: sized(8.0, s),
            left: sized(10.0, s),
        }),
    )
    .width(Length::Fill)
    .style(move |_theme| container::Style {
        background: Some(Background::Color(Color {
            a: style.opacity,
            ..style::dialog_background()
        })),
        border: Border {
            color: style::border_strong(),
            width: 1.0,
            radius: radius.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn segmented<'a>(options: &[(&str, bool)], messages: &[Message], s: f32) -> Element<'a, Message> {
    let mut row = row![].spacing(sized(2.0, s));
    for (index, (label, selected)) in options.iter().enumerate() {
        row = row.push(
            button(
                text(label.to_string())
                    .font(style::font())
                    .size(sized(10.0, s))
                    .color(if *selected {
                        style::text()
                    } else {
                        style::text_tertiary()
                    }),
            )
            .padding(Padding {
                top: sized(3.0, s),
                right: sized(9.0, s),
                bottom: sized(3.0, s),
                left: sized(9.0, s),
            })
            .style(style::segment(*selected))
            .on_press(messages[index].clone()),
        );
    }
    container(row)
        .padding(2.0)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.22))),
            border: Border {
                color: style::border(),
                width: 1.0,
                radius: 6.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn animation_segments<'a>(app: &'a Overlay, s: f32) -> Element<'a, Message> {
    let mut row = row![].spacing(sized(2.0, s));
    for animation in ToastAnimation::ALL {
        let selected = app.settings.toast.animation == animation;
        row = row.push(
            button(
                text(animation.label())
                    .font(style::font())
                    .size(sized(9.0, s))
                    .color(if selected {
                        style::text()
                    } else {
                        style::text_tertiary()
                    }),
            )
            .padding(Padding {
                top: sized(3.0, s),
                right: sized(6.0, s),
                bottom: sized(3.0, s),
                left: sized(6.0, s),
            })
            .style(style::segment(selected))
            .on_press(Message::SetToastAnimation(animation)),
        );
    }
    container(row)
        .padding(2.0)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.22))),
            border: Border {
                color: style::border(),
                width: 1.0,
                radius: 6.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn slider_row<'a>(
    id: SliderId,
    label: &'static str,
    value_label: String,
    fraction: f32,
    app: &Overlay,
) -> Element<'a, Message> {
    let s = app.scale;
    const TRACK: f32 = 100.0;
    let width = sized(TRACK, s);
    let interactive = slider(0.0..=1.0, fraction.clamp(0.0, 1.0), move |value| {
        Message::SliderChanged(id, value)
    })
    .step(0.01_f32)
    .width(Length::Fixed(width))
    .height(sized(24.0, s))
    .style(style::slider_style)
    .on_release(Message::SliderReleased);

    row![
        text(label)
            .font(style::font())
            .size(sized(10.5, s))
            .color(style::text_secondary())
            .width(Length::Fill),
        interactive,
        text(value_label)
            .font(style::font())
            .size(sized(9.5, s))
            .color(style::text_tertiary())
            .width(Length::Fixed(sized(38.0, s)))
            .align_x(Alignment::End),
    ]
    .spacing(sized(8.0, s))
    .align_y(Alignment::Center)
    .into()
}

// ---------------------------------------------------------------- privacy

fn privacy<'a>(app: &'a Overlay) -> Element<'a, Message> {
    if app.preview {
        privacy_preview(app)
    } else {
        privacy_live(app)
    }
}

fn privacy_preview<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    let mut options = column![].spacing(sized(1.0, s));
    for (option, selected) in mock::PRIVACY_OPTIONS {
        let check = if selected {
            icon(Icon::Check, sized(16.0, s), style::text())
        } else {
            Space::new().width(Length::Fixed(sized(14.0, s))).into()
        };
        options = options.push(
            container(
                row![
                    text(option)
                        .font(style::font())
                        .size(sized(8.8, s))
                        .color(if selected {
                            style::text()
                        } else {
                            style::text_secondary()
                        })
                        .width(Length::Fill),
                    check,
                ]
                .align_y(Alignment::Center),
            )
            .padding(Padding {
                top: sized(3.5, s),
                right: sized(7.0, s),
                bottom: sized(3.5, s),
                left: sized(7.0, s),
            })
            .style(style::card_style(sized(4.0, s))),
        );
    }

    column![
        text("Changes your Roblox account setting. People who can't see you're online can't join.")
            .font(style::font())
            .size(sized(8.2, s))
            .color(style::text_tertiary()),
        vertical_spacer(sized(4.0, s)),
        options,
        vertical_spacer(sized(3.0, s)),
        quiet_icon_action(
            Icon::External,
            "Roblox privacy settings",
            Message::OpenPrivacySettings,
            s,
        ),
    ]
    .spacing(sized(1.0, s))
    .into()
}

// ---------------------------------------------------------------- browser

fn browser<'a>(app: &'a Overlay) -> Element<'a, Message> {
    let s = app.scale;
    let bar = row![
        icon_control_button(
            IconControl::BrowserBack,
            sized(16.0, s),
            style::text_tertiary(),
            false,
        ),
        icon_control_button(
            IconControl::BrowserForward,
            sized(16.0, s),
            style::text_tertiary(),
            false,
        ),
        icon_control_button(
            IconControl::BrowserReload,
            sized(16.0, s),
            style::text_tertiary(),
            false,
        ),
        container(field(
            text_input("https://www.roblox.com", &app.browser.address)
                .on_input(Message::BrowserAddress)
                .padding(Padding::from(0.0))
                .size(sized(10.0, s))
                .font(style::font())
                .style(style::text_field_style)
                .into(),
            &app.settings.appearance,
        ))
        .width(Length::Fill),
        action_button("Open", Message::OpenBrowser, s, false),
    ]
    .spacing(sized(5.0, s))
    .align_y(Alignment::Center);

    column![
        bar,
        vertical_spacer(sized(8.0, s)),
        container(
            column![
                icon(Icon::Browser, sized(48.0, s), style::text_tertiary()),
                vertical_spacer(sized(8.0, s)),
                text("External browser fallback")
                    .font(style::font())
                    .size(sized(10.0, s))
                    .color(style::text_tertiary()),
                text("The overlay cannot host Quadra's WebKit window without breaking its own surface. Addresses open in your default browser.")
                    .font(style::font())
                    .size(sized(9.0, s))
                    .color(style::text_tertiary()),
            ]
            .spacing(sized(2.0, s))
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(style::card_style(sized(7.0, s))),
    ]
    .height(Length::Fill)
    .into()
}
