use super::{FastFlagMessage, FastFlagPage};
use crate::backend;
use crate::components::icon::Symbol;
use crate::components::icon::tinted as tinted_icon;
use crate::components::preferences::{
    icon_button, preference_group, preference_row, push_button, stacked_below,
};
use crate::components::style::{self, Emphasis, Look};
use crate::quadra::{Message, act};
use crate::state::{AppState, Difference, differences};
use iced::widget::{row, text_input};
use iced::{Alignment, Element};
use std::time::{SystemTime, UNIX_EPOCH};

const PLACE_INPUT_WIDTH: f32 = 100.0;
const GAME_INPUT_WIDTH: f32 = 125.0;
const COMPARISON_ROWS: usize = 40;
const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;

pub struct Comparison {
    pub title: String,
    pub hint: String,
    pub differences: Vec<Difference>,
}

pub fn groups<'a>(
    page: &'a FastFlagPage,
    state: &AppState,
    look: Look,
) -> Vec<Element<'a, Message>> {
    let games_state = state.clone();
    let history_state = state.clone();
    let games: Element<'a, Message> =
        stacked_below(move |stacked| games_group(page, &games_state, look, stacked));
    let history: Element<'a, Message> =
        stacked_below(move |stacked| history_group(&history_state, look, stacked));
    let mut sections = vec![games, history];
    if let Some(comparison) = &page.comparison {
        sections.push(comparison_group(comparison, look));
    }
    sections
}

fn games_group<'a>(
    page: &'a FastFlagPage,
    state: &AppState,
    look: Look,
    stacked: bool,
) -> Element<'a, Message> {
    let configs = state.fast_flag_configs();
    let mut group = preference_group(look)
        .title("Per-game configurations")
        .description(
            "A game's configuration replaces the flags Quadra writes when that place is opened \
             from a link, and you can load it here at any time.",
        );

    if configs.games.is_empty() {
        group = group.push(
            preference_row(look, "No game configurations yet")
                .subtitle("Tune the flags above, then save them for a place id below."),
        );
    }

    for game in &configs.games {
        let (honoured, ignored, _) = backend::flag_status_counts(&game.flags);
        let mut detail = format!(
            "Place {} · {} flags · {honoured} honoured",
            game.place_id,
            game.flags.0.len()
        );
        if ignored > 0 {
            detail.push_str(&format!(" · {ignored} ignored"));
        }

        let place_id = game.place_id.clone();
        let use_it = push_button(look, "Use", Emphasis::Flat)
            .on_press(act(move |state| backend::apply_flag_game(state, &place_id)));

        let place_id = game.place_id.clone();
        let replace = push_button(look, "Replace", Emphasis::Flat)
            .on_press(message(FastFlagMessage::ReplaceGame(place_id)));

        let place_id = game.place_id.clone();
        let compare = push_button(look, "Compare", Emphasis::Flat)
            .on_press(message(FastFlagMessage::CompareGame(place_id)));

        let place_id = game.place_id.clone();
        let remove = icon_button(
            look,
            Symbol::Trash,
            "Remove this configuration",
            Some(message(FastFlagMessage::RemoveGame(place_id))),
        );

        let actions = row![use_it, replace, compare, remove]
            .spacing(6)
            .align_y(Alignment::Center);
        let row = preference_row(look, game.title()).subtitle(detail);
        group = group.push(if stacked {
            row.suffix_below(actions)
        } else {
            row.suffix(actions)
        });
    }

    let place = text_input("Place ID", &page.place_id)
        .font(look.mono)
        .size(look.sized(13.0))
        .width(PLACE_INPUT_WIDTH)
        .padding([6, 10])
        .style(style::input(look, page.problem.is_none()))
        .on_input(|text| message(FastFlagMessage::PlaceChanged(text)));
    let name = text_input("Game name", &page.game_name)
        .font(look.font)
        .size(look.sized(13.0))
        .width(GAME_INPUT_WIDTH)
        .padding([6, 10])
        .style(style::input(look, true))
        .on_input(|text| message(FastFlagMessage::GameNameChanged(text)));
    let save =
        push_button(look, "Save", Emphasis::Normal).on_press(message(FastFlagMessage::SaveGame));
    let form = row![place, name, save]
        .spacing(6)
        .align_y(Alignment::Center);

    let mut row = preference_row(look, "Save the flags above for a game")
        .subtitle("The place id is the number in the game's address, like 920587237.");
    row = if stacked {
        row.suffix_below(form)
    } else {
        row.suffix(form)
    };
    if let Some(problem) = &page.problem {
        row = row.subtitle(problem.clone());
    }
    group.push(row).into()
}

fn history_group<'a>(state: &AppState, look: Look, stacked: bool) -> Element<'a, Message> {
    let configs = state.fast_flag_configs();
    let mut group = preference_group(look).title("Change history").description(
        "Quadra records each change you make to your flags, newest first, and keeps the last \
             40 changes so you can compare or go back to any of them.",
    );

    if configs.history.is_empty() {
        group = group.push(
            preference_row(look, "Nothing recorded yet")
                .subtitle("Change a flag and it shows up here a couple of seconds later."),
        );
    }

    for (index, snapshot) in configs.history.iter().enumerate().rev() {
        let change = if snapshot.change.is_empty() {
            "Recorded change".to_owned()
        } else {
            snapshot.change.clone()
        };
        let compare = push_button(look, "Compare", Emphasis::Flat)
            .on_press(message(FastFlagMessage::CompareSnapshot(index)));
        let restore = push_button(look, "Restore", Emphasis::Normal)
            .on_press(message(FastFlagMessage::RestoreSnapshot(index)));
        let actions = row![compare, restore].spacing(6).align_y(Alignment::Center);
        let row = preference_row(look, ago(snapshot.at))
            .subtitle(format!("{change} · {} flags", snapshot.flags.0.len()));
        group = group.push(if stacked {
            row.suffix_below(actions)
        } else {
            row.suffix(actions)
        });
    }

    group.into()
}

fn comparison_group<'a>(comparison: &'a Comparison, look: Look) -> Element<'a, Message> {
    let mut group = preference_group(look)
        .title(format!("Comparing {}", comparison.title))
        .description(format!(
            "{} differences. {}",
            comparison.differences.len(),
            comparison.hint
        ))
        .header_suffix_below(
            push_button(look, "Done", Emphasis::Flat)
                .on_press(message(FastFlagMessage::StopComparing)),
        );

    if comparison.differences.is_empty() {
        group = group.push(
            preference_row(look, "No differences")
                .subtitle("These flags are identical.")
                .prefix(tinted_icon(Symbol::Check, look.success)),
        );
    }

    for difference in comparison.differences.iter().take(COMPARISON_ROWS) {
        group = group.push(
            preference_row(look, title_of(&difference.name))
                .monospace_subtitle(difference.name.clone())
                .suffix(
                    crate::components::preferences::caption(look, difference.described())
                        .style(style::colored(look.text)),
                ),
        );
    }
    if comparison.differences.len() > COMPARISON_ROWS {
        group = group.push(preference_row(
            look,
            format!(
                "and {} more",
                comparison.differences.len() - COMPARISON_ROWS
            ),
        ));
    }

    group.into()
}

pub fn compared_with_current(state: &AppState, place_id: &str) -> Comparison {
    let current = state.fast_flags();
    match state.fast_flag_configs().game(place_id) {
        Some(game) => Comparison {
            title: format!("“{}” with your flags", game.title()),
            hint: "The first value is yours; the second is what this configuration would set."
                .to_owned(),
            differences: differences(&current, &game.flags),
        },
        None => Comparison {
            title: "a configuration that no longer exists".to_owned(),
            hint: String::new(),
            differences: Vec::new(),
        },
    }
}

pub fn compared_with_snapshot(state: &AppState, index: usize) -> Comparison {
    let current = state.fast_flags();
    match state.fast_flag_configs().snapshot(index) {
        Some(snapshot) => Comparison {
            title: format!("your flags {}", ago(snapshot.at)),
            hint: "The first value is yours; the second is what restoring this change would use."
                .to_owned(),
            differences: differences(&current, &snapshot.flags),
        },
        None => Comparison {
            title: "a change that is no longer in the history".to_owned(),
            hint: String::new(),
            differences: Vec::new(),
        },
    }
}

fn title_of(name: &str) -> String {
    super::catalog::title_of(name)
}

pub fn ago(at: u64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(at, |elapsed| elapsed.as_secs());
    let seconds = now.saturating_sub(at);
    match seconds {
        0..MINUTE => "just now".to_owned(),
        MINUTE..HOUR => format!("{} min ago", seconds / MINUTE),
        HOUR..DAY => format!("{} h ago", seconds / HOUR),
        DAY.. => match seconds / DAY {
            1 => "1 day ago".to_owned(),
            days => format!("{days} days ago"),
        },
    }
}

fn message(message: FastFlagMessage) -> Message {
    Message::Settings(crate::pages::settings::SettingsMessage::FastFlag(message))
}
