use super::icon::{self, Symbol};
use super::preferences::{caption, title};
use super::style::{self, Look};
use crate::quadra::{Message, Page};
use crate::state::{AppState, Layout};
use iced::widget::{button, column, container, row, scrollable, space, text, tooltip};
use iced::{Alignment, Element, Length};

const SIDEBAR_WIDTH: f32 = 190.0;
const MODERN_SIDEBAR_WIDTH: f32 = 220.0;
const NARROW_WIDTH: f32 = 600.0;
const RAIL_WIDTH: f32 = 74.0;

pub fn name(layout: Layout) -> &'static str {
    match layout {
        Layout::Quadra => "Quadra",
        Layout::Bootstrapper => "Bootstrapper",
        Layout::Modern => "Modern",
    }
}

pub fn description(layout: Layout) -> &'static str {
    match layout {
        Layout::Quadra => "The original Quadra interface.",
        Layout::Bootstrapper => {
            "A compact, traditional Roblox bootstrapper layout inspired by Fishstrap."
        }
        Layout::Modern => "A contemporary dashboard-oriented interface.",
    }
}

pub fn content_width(layout: Layout) -> f32 {
    match layout {
        Layout::Quadra => 640.0,
        Layout::Bootstrapper => 760.0,
        Layout::Modern => 940.0,
    }
}

pub fn body<'a>(
    state: &AppState,
    look: Look,
    page: Page,
    pages: &[Page],
    content: Element<'a, Message>,
    window_width: f32,
) -> Element<'a, Message> {
    match state.layout() {
        Layout::Quadra => content,
        Layout::Bootstrapper => shell(
            look,
            page,
            pages,
            content,
            window_width,
            SIDEBAR_WIDTH,
            false,
        ),
        Layout::Modern => shell(
            look,
            page,
            pages,
            content,
            window_width,
            MODERN_SIDEBAR_WIDTH,
            true,
        ),
    }
}

fn shell<'a>(
    look: Look,
    page: Page,
    pages: &[Page],
    content: Element<'a, Message>,
    window_width: f32,
    sidebar_width: f32,
    modern: bool,
) -> Element<'a, Message> {
    let header = page_header(look, page, modern);
    let content = column![header, content].height(Length::Fill);
    let content: Element<'a, Message> = if page == Page::Settings {
        content.into()
    } else {
        scrollable(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(style::scrollbar(look))
            .into()
    };

    if window_width < NARROW_WIDTH {
        return column![top_navigation(look, page, pages), content]
            .height(Length::Fill)
            .into();
    }

    let use_rail = modern && window_width < 820.0;
    let navigation = navigation(look, page, pages, sidebar_width, use_rail, modern);
    row![navigation, content]
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
}

fn navigation<'a>(
    look: Look,
    page: Page,
    pages: &[Page],
    width: f32,
    rail: bool,
    modern: bool,
) -> Element<'a, Message> {
    let width = if rail { RAIL_WIDTH } else { width };
    let mut items = column![].spacing(4);
    if !rail {
        items = items.push(brand(look, modern));
        items = items.push(space().height(8));
    }
    for &item in pages {
        items = items.push(nav_button(look, item, page == item, rail));
    }
    let mut sidebar = column![items, space().height(Length::Fill)];
    if !rail {
        sidebar = sidebar.push(
            caption(look, format!("Quadra {}", env!("CARGO_PKG_VERSION"))).size(look.sized(10.0)),
        );
    }
    container(sidebar)
        .padding(if rail { 8 } else { 12 })
        .width(Length::Fixed(width))
        .height(Length::Fill)
        .style(style::bar(look))
        .into()
}

fn brand<'a>(look: Look, modern: bool) -> Element<'a, Message> {
    let mark = container(
        text("Q")
            .font(look.font)
            .size(look.sized(15.0))
            .color(look.on_accent),
    )
    .padding([4, 8])
    .style(move |_| container::Style {
        background: Some(iced::Background::Color(look.accent)),
        border: iced::Border {
            radius: look.radius.into(),
            ..iced::Border::default()
        },
        ..container::Style::default()
    });
    row![
        mark,
        column![
            title(look, "Quadra", 16.0),
            if modern {
                caption(look, "Desktop launcher").size(look.sized(10.0))
            } else {
                caption(look, "Roblox on Linux").size(look.sized(10.0))
            }
        ]
        .spacing(1)
    ]
    .spacing(9)
    .align_y(Alignment::Center)
    .into()
}

fn nav_button<'a>(look: Look, page: Page, selected: bool, rail: bool) -> Element<'a, Message> {
    let color = if selected {
        look.selected_text()
    } else {
        look.text
    };
    let content = if rail {
        row![icon::tinted(symbol(page), color)].align_y(Alignment::Center)
    } else {
        row![
            icon::tinted(symbol(page), color),
            text(page.title())
                .font(look.font)
                .size(look.sized(13.0))
                .color(color),
            space::horizontal(),
            selected.then(|| icon::tinted(Symbol::Check, color)),
        ]
        .spacing(9)
        .align_y(Alignment::Center)
    };
    let button = button(content)
        .padding([9, 10])
        .width(Length::Fill)
        .style(style::tab(look, selected))
        .on_press(Message::ShowPage(page));
    if rail {
        tooltip(
            button,
            container(caption(look, shortcut_hint(page)))
                .padding([4, 8])
                .style(style::tooltip(look)),
            tooltip::Position::Right,
        )
        .gap(6)
        .into()
    } else {
        button.into()
    }
}

fn shortcut_hint(page: Page) -> &'static str {
    match page {
        Page::Home => "Home (Alt+1)",
        Page::Servers => "Servers (Alt+2)",
        Page::Settings => "Settings (Alt+3)",
    }
}

fn top_navigation<'a>(look: Look, page: Page, pages: &[Page]) -> Element<'a, Message> {
    let items = row(pages
        .iter()
        .map(|&item| nav_button(look, item, page == item, false)))
    .spacing(4)
    .width(Length::Fill);
    container(
        column![
            row![
                title(look, "Quadra", 16.0),
                space::horizontal(),
                caption(look, page.title()).size(look.sized(11.0))
            ]
            .align_y(Alignment::Center),
            scrollable(items)
                .direction(scrollable::Direction::Horizontal(
                    scrollable::Scrollbar::new()
                ))
                .height(Length::Shrink)
                .style(style::scrollbar(look))
        ]
        .spacing(6),
    )
    .padding([8, 10])
    .width(Length::Fill)
    .style(style::bar(look))
    .into()
}

fn page_header<'a>(look: Look, page: Page, modern: bool) -> Element<'a, Message> {
    let (subtitle, size) = match page {
        Page::Home => (
            "Launch Roblox or Studio and keep an eye on the session.",
            28.0,
        ),
        Page::Servers => ("Join a server, a private link or a recent game.", 28.0),
        Page::Settings => ("Tune Quadra without changing how it works.", 28.0),
    };
    let size = if modern { size } else { 21.0 };
    container(
        column![
            title(look, page.title(), size),
            caption(look, subtitle).size(look.sized(if modern { 13.0 } else { 12.0 }))
        ]
        .spacing(3),
    )
    .padding(if modern { [18, 20] } else { [12, 16] })
    .width(Length::Fill)
    .into()
}

fn symbol(page: Page) -> Symbol {
    match page {
        Page::Home => Symbol::Home,
        Page::Servers => Symbol::Server,
        Page::Settings => Symbol::Settings,
    }
}

pub fn preview<'a>(layout: Layout, look: Look) -> Element<'a, Message> {
    let block = |width: Length, height: f32, color: iced::Color| {
        container(space())
            .width(width)
            .height(Length::Fixed(height))
            .style(move |_| container::Style {
                background: Some(iced::Background::Color(color)),
                border: iced::Border {
                    radius: 3.0.into(),
                    ..iced::Border::default()
                },
                ..container::Style::default()
            })
    };
    match layout {
        Layout::Quadra => column![
            block(Length::Fill, 8.0, look.accent),
            row![
                space::horizontal(),
                container(
                    column![
                        block(Length::Fixed(34.0), 34.0, look.accent),
                        block(Length::Fixed(64.0), 5.0, look.text),
                        block(Length::Fixed(46.0), 5.0, look.dimmed),
                        block(Length::Fixed(56.0), 10.0, look.accent),
                    ]
                    .spacing(5)
                    .align_x(Alignment::Center)
                )
                .padding(8)
                .style(style::card(look)),
                space::horizontal()
            ]
            .height(Length::Fill),
        ]
        .spacing(6)
        .padding(7)
        .into(),
        Layout::Bootstrapper => row![
            container(
                column![
                    block(Length::Fill, 7.0, look.accent),
                    block(Length::Fill, 5.0, look.dimmed),
                    block(Length::Fill, 5.0, look.dimmed),
                    block(Length::Fill, 5.0, look.dimmed),
                ]
                .spacing(6)
            )
            .padding(6)
            .width(Length::Fixed(38.0))
            .style(style::bar(look)),
            column![
                block(Length::Fixed(70.0), 6.0, look.text),
                block(Length::Fill, 18.0, look.raised),
                block(Length::Fill, 12.0, look.field),
                block(Length::Fill, 12.0, look.field),
            ]
            .spacing(5)
            .padding(7)
        ]
        .into(),
        Layout::Modern => row![
            container(
                column![
                    block(Length::Fill, 8.0, look.accent),
                    block(Length::Fill, 5.0, look.dimmed),
                    block(Length::Fill, 5.0, look.dimmed),
                ]
                .spacing(7)
            )
            .padding(7)
            .width(Length::Fixed(34.0))
            .style(style::bar(look)),
            column![
                block(Length::Fill, 24.0, look.raised),
                row![
                    block(Length::Fill, 18.0, look.card),
                    block(Length::Fill, 18.0, look.card)
                ]
                .spacing(5)
            ]
            .spacing(5)
            .padding(7)
        ]
        .into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::style::Look;
    use crate::state::Theme;

    #[test]
    fn every_layout_has_a_preview() {
        let look = Look::for_theme(Theme::GridDark);
        for layout in Layout::ALL {
            let _ = preview(layout, look);
        }
    }
}
