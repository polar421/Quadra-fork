use super::play_button::play_button;
use crate::components::icon::{Symbol, app_icon};
use crate::components::preferences::{caption, symbol_button, title};
use crate::components::roblox_status::status_text;
use crate::components::style::{self, Emphasis, Look, TITLE_SIZE};
use crate::components::theme_backdrop::chosen_scene;
use crate::quadra::Message;
use crate::state::{Animations, AppState, Client};
use crate::utils::format_playtime;
use iced::widget::{Column, center, column, container, row, space};
use iced::{Alignment, Background, Border, Color, Element, Length};

pub fn client_page<'a>(state: &AppState, look: Look, client: Client) -> Element<'a, Message> {
    let playtime = (client == Client::Player)
        .then(|| playtime_label(state, look))
        .flatten();

    let content = Column::new()
        .push(app_icon(128.0))
        .push(title(look, client.home_title(), TITLE_SIZE))
        .push(
            caption(look, status_text(state, client))
                .center()
                .size(look.sized(14.0)),
        )
        .push(playtime)
        .push(space().height(0))
        .push(
            symbol_button(look, Symbol::Terminal, "Show Logs", Emphasis::Flat)
                .on_press(Message::ShowLogs),
        )
        .push(play_button(state, look, client))
        .spacing(12)
        .align_x(Alignment::Center);

    let content: Element<'a, Message> =
        if chosen_scene(state).is_some() && state.motion() != Animations::Off {
            container(content)
                .padding([26, 34])
                .width(Length::Shrink)
                .style(move |_| container::Style {
                    background: Some(Background::Color(Color {
                        a: 0.62,
                        ..look.window
                    })),
                    border: Border {
                        color: look.border,
                        width: 1.0,
                        radius: (look.radius + 4.0).into(),
                    },
                    ..container::Style::default()
                })
                .into()
        } else {
            content.into()
        };

    center(content).into()
}

pub fn compact_client_page<'a>(
    state: &AppState,
    look: Look,
    client: Client,
) -> Element<'a, Message> {
    let playtime = (client == Client::Player)
        .then(|| playtime_label(state, look))
        .flatten();
    container(
        column![
            row![
                app_icon(64.0),
                column![
                    title(look, client.home_title(), 22.0),
                    caption(look, status_text(state, client)).size(look.sized(12.0)),
                    playtime,
                ]
                .spacing(3)
                .width(Length::Fill),
            ]
            .spacing(14)
            .align_y(Alignment::Center),
            row![
                space::horizontal(),
                symbol_button(look, Symbol::Terminal, "Show Logs", Emphasis::Flat)
                    .on_press(Message::ShowLogs),
                play_button(state, look, client),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        ]
        .spacing(10),
    )
    .padding(14)
    .width(Length::Fill)
    .style(style::raised(look))
    .into()
}

fn playtime_label<'a>(state: &AppState, look: Look) -> Option<iced::widget::Text<'a>> {
    let seconds = state.playtime_seconds();
    (state.show_playtime() && seconds > 0).then(|| {
        caption(look, format!("Played for {}", format_playtime(seconds))).size(look.sized(14.0))
    })
}
