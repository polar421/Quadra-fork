mod client_page;
mod play_button;

use crate::components::style::{self, Look};
use crate::quadra::{Message, act};
use crate::state::{AppState, Client};
use client_page::client_page;
use iced::widget::{button, column, container, row, text};
use iced::{Element, Length};

pub fn home_page<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let selected = state.selected_client();
    column![
        container(
            container(client_switcher(look, selected))
                .padding(3)
                .style(style::card(look))
        )
        .center_x(Length::Fill)
        .padding(iced::padding::top(12)),
        client_page(state, look, selected),
    ]
    .into()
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::style::Look;
    use crate::state::Theme;

    #[test]
    fn home_builds() {
        let state = AppState::default();
        let look = Look::for_theme(Theme::GridDark);
        let _ = home_page(&state, look);
    }
}
