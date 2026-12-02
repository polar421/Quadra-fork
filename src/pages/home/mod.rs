mod client_page;
mod play_button;

use crate::components::preferences::{caption, title};
use crate::components::style::{self, Look};
use crate::quadra::{Message, Page, act};
use crate::state::{AppState, Client, Layout};
use crate::utils::format_playtime;
use client_page::{client_page, compact_client_page};
use iced::widget::{button, column, container, row, text};
use iced::{Element, Length};

pub fn home_page<'a>(state: &AppState, look: Look, layout: Layout) -> Element<'a, Message> {
    let selected = state.selected_client();
    let switcher = client_switcher(look, selected);
    match layout {
        Layout::Quadra => column![
            container(container(switcher).padding(3).style(style::card(look)))
                .center_x(Length::Fill)
                .padding(iced::padding::top(12)),
            client_page(state, look, selected),
        ]
        .into(),
        Layout::Bootstrapper => container(
            column![
                container(switcher).padding(3).style(style::card(look)),
                compact_client_page(state, look, selected),
            ]
            .spacing(12),
        )
        .padding([0, 16])
        .max_width(660)
        .center_x(Length::Fill)
        .into(),
        Layout::Modern => {
            let version = state.version_of(selected);
            let version = if version.is_empty() {
                "Not installed"
            } else {
                &version
            };
            let playtime = if selected == Client::Player {
                format_playtime(state.playtime_seconds())
            } else {
                "Not tracked".to_owned()
            };
            column![
                row![
                    column![
                        caption(look, "ACTIVE CLIENT").size(look.sized(10.0)),
                        title(look, selected.name(), 20.0)
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    switcher,
                ]
                .align_y(iced::Alignment::Center),
                container(compact_client_page(state, look, selected))
                    .padding(4)
                    .style(style::card(look)),
                row![
                    info_card(look, "Runtime", version.to_owned()),
                    info_card(look, "Playtime", playtime.clone()),
                    info_card(look, "Quadra", env!("CARGO_PKG_VERSION").to_owned()),
                ]
                .spacing(10),
                row![
                    quick_link(look, "Servers", Page::Servers),
                    quick_link(look, "Settings", Page::Settings),
                ]
                .spacing(10),
            ]
            .spacing(14)
            .max_width(760)
            .padding([0, 20])
            .into()
        }
    }
}

fn client_switcher<'a>(look: Look, selected: Client) -> Element<'a, Message> {
    row(Client::ALL.map(|client| {
        button(
            text(client.short_name())
                .font(look.font)
                .size(look.sized(14.0)),
        )
        .padding([5, 18])
        .style(style::tab(look, client == selected))
        .on_press(act(move |state| state.set_selected_client(client)))
        .into()
    }))
    .spacing(4)
    .into()
}

fn info_card<'a>(look: Look, label: &'a str, value: String) -> Element<'a, Message> {
    container(
        column![
            caption(look, label).size(look.sized(10.0)),
            text(value).font(look.font).size(look.sized(13.0)),
        ]
        .spacing(2),
    )
    .padding(12)
    .width(Length::Fill)
    .style(style::card(look))
    .into()
}

fn quick_link<'a>(look: Look, label: &'a str, page: Page) -> Element<'a, Message> {
    button(text(label).font(look.font).size(look.sized(13.0)))
        .padding([7, 14])
        .style(style::emphasized(look, style::Emphasis::Normal))
        .on_press(Message::ShowPage(page))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::style::Look;
    use crate::state::Theme;

    #[test]
    fn home_builds_in_every_layout() {
        let state = AppState::default();
        let look = Look::for_theme(Theme::GridDark);
        for layout in Layout::ALL {
            let _ = home_page(&state, look, layout);
        }
    }
}
