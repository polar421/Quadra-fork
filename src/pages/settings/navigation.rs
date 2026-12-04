use super::{SettingsMessage, Tab};
use crate::components::icon::{self, Symbol};
use crate::components::style::{self, Look};
use crate::quadra::Message;
use iced::widget::{button, column, container, row, space, text, text_input};
use iced::{Element, Length};

pub const SEARCH_WIDTH: f32 = 200.0;
pub const TAB_STRIP_PADDING: f32 = 10.0;
const TAB_SPACING: f32 = 4.0;
const TAB_CARD_PADDING: f32 = 3.0;
const TAB_FONT_SIZE: f32 = 12.0;
const TAB_HORIZONTAL_PADDING: f32 = 20.0;
const TAB_GLYPH_RATIO: f32 = 0.62;
const SEARCH_FIELD: &str = "settings-search";

pub fn search_field<'a>(search: &'a str, look: Look, width: Length) -> Element<'a, Message> {
    text_input("Search settings", search)
        .id(SEARCH_FIELD)
        .font(look.font)
        .size(look.sized(13.0))
        .padding([6, 12])
        .width(width)
        .style(style::input(look, true))
        .on_input(|query| Message::Settings(SettingsMessage::Search(query)))
        .into()
}

pub fn navigation<'a>(
    look: Look,
    tabs: &[Tab],
    selected: Tab,
    is_searching: bool,
) -> Element<'a, Message> {
    let mut navigation = column![].spacing(3);
    for &tab in tabs {
        let active = tab == selected && !is_searching;
        let color = if active {
            look.selected_text()
        } else {
            look.text
        };
        navigation = navigation.push(
            button(
                row![
                    icon::tinted(tab_symbol(tab), color),
                    text(tab.title())
                        .font(look.font)
                        .size(look.sized(14.0))
                        .color(color),
                    space::horizontal(),
                ]
                .spacing(11)
                .align_y(iced::Alignment::Center),
            )
            .padding([10, 12])
            .width(Length::Fill)
            .style(style::tab(look, active))
            .on_press(Message::Settings(SettingsMessage::ShowTab(tab))),
        );
    }
    navigation.into()
}

fn tab_symbol(tab: Tab) -> Symbol {
    match tab {
        Tab::General => Symbol::Settings,
        Tab::Mods => Symbol::Folder,
        Tab::Vr => Symbol::Play,
        Tab::Overlay => Symbol::WindowMaximize,
        Tab::Integration => Symbol::Server,
        Tab::Health => Symbol::Check,
        Tab::Backups => Symbol::File,
        Tab::Diagnostics => Symbol::Terminal,
        Tab::Advanced => Symbol::Warning,
    }
}

pub fn tab_strip<'a>(
    tabs: &[Tab],
    selected: Tab,
    is_searching: bool,
    look: Look,
    width: f32,
) -> Element<'a, Message> {
    let rows = column(
        tab_rows(tabs, look, available_width(width))
            .iter()
            .map(|row_tabs| {
                row(row_tabs.iter().map(|&tab| {
                    button(
                        text(tab.title())
                            .font(look.font)
                            .size(look.sized(TAB_FONT_SIZE)),
                    )
                    .padding([5, 9])
                    .style(style::tab(look, tab == selected && !is_searching))
                    .on_press(Message::Settings(SettingsMessage::ShowTab(tab)))
                    .into()
                }))
                .spacing(TAB_SPACING)
                .into()
            }),
    )
    .spacing(TAB_SPACING);
    container(rows)
        .padding(TAB_CARD_PADDING)
        .width(Length::Fill)
        .style(style::card(look))
        .into()
}

fn available_width(window: f32) -> f32 {
    (window - (TAB_STRIP_PADDING + TAB_CARD_PADDING) * 2.0).max(160.0)
}

fn tab_width(tab: Tab, look: Look) -> f32 {
    let size = look.sized(TAB_FONT_SIZE);
    tab.title().chars().count() as f32 * size * TAB_GLYPH_RATIO + TAB_HORIZONTAL_PADDING
}

fn tab_rows(tabs: &[Tab], look: Look, available: f32) -> Vec<Vec<Tab>> {
    let mut rows: Vec<Vec<Tab>> = Vec::new();
    let mut current: Vec<Tab> = Vec::new();
    let mut used = 0.0;
    for &tab in tabs {
        let width = tab_width(tab, look);
        let needed = if current.is_empty() {
            width
        } else {
            TAB_SPACING + width
        };
        let limit = available.max(width);
        if !current.is_empty() && used + needed > limit {
            rows.push(std::mem::take(&mut current));
            used = width;
        } else {
            used += needed;
        }
        current.push(tab);
    }
    if !current.is_empty() {
        rows.push(current);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Theme;

    #[test]
    fn tab_strip_wraps_instead_of_clipping_at_360_px() {
        let look = Look::for_theme(Theme::GridDark);
        let available = available_width(360.0);
        let rows = tab_rows(&Tab::ALL, look, available);
        assert!(rows.len() > 1, "the strip has to wrap at 360 px");
        let mut seen = Vec::new();
        for row_tabs in &rows {
            let used: f32 = row_tabs
                .iter()
                .map(|&tab| tab_width(tab, look))
                .sum::<f32>()
                + TAB_SPACING * row_tabs.len().saturating_sub(1) as f32;
            assert!(used <= available + 0.01, "row is too wide: {used}");
            seen.extend(row_tabs.iter().copied());
        }
        assert_eq!(seen, Tab::ALL);
    }
}
