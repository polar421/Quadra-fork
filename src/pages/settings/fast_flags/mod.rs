mod catalog;
mod configs;
mod presets;

use super::Settings;
use super::custom_flags::custom_flags_group;
use crate::backend::{self, fast_flag_catalog};
use crate::components::icon::Symbol;
use crate::components::icon::tinted as tinted_icon;
use crate::components::preferences::{
    caption, preference_group, preference_row, push_button, stacked_below, with_tooltip,
};
use crate::components::style::{self, Emphasis, Look};
use crate::quadra::Message;
use crate::state::{AppState, FastFlagValue, FastFlags};
use iced::Element;
use std::collections::HashMap;

pub const ALLOWLIST_SOURCE: &str =
    "https://devforum.roblox.com/t/allowlist-for-local-client-configuration-via-fast-flags/3966569";

#[derive(Debug, Clone)]
pub enum FastFlagMessage {
    Search(String),
    CategoryChosen(catalog::CategoryChoice),
    ShowIgnoredToggled(bool),
    NumberChanged(&'static str, String),
    ClearFlag(&'static str),
    PresetChosen(presets::PresetChoice),
    PlaceChanged(String),
    GameNameChanged(String),
    SaveGame,
    ApplyGame(String),
    ReplaceGame(String),
    RemoveGame(String),
    CompareGame(String),
    CompareSnapshot(usize),
    RestoreSnapshot(usize),
    StopComparing,
}

pub struct FastFlagPage {
    search: String,
    category: catalog::CategoryChoice,
    show_ignored: bool,
    invalid_numbers: HashMap<&'static str, String>,
    chosen_preset: Option<presets::ChosenPreset>,
    place_id: String,
    game_name: String,
    problem: Option<String>,
    comparison: Option<configs::Comparison>,
}

impl Default for FastFlagPage {
    fn default() -> Self {
        Self {
            search: String::new(),
            category: catalog::CategoryChoice::All,
            show_ignored: true,
            invalid_numbers: HashMap::new(),
            chosen_preset: None,
            place_id: String::new(),
            game_name: String::new(),
            problem: None,
            comparison: None,
        }
    }
}

impl FastFlagPage {
    pub fn update(&mut self, state: &AppState, message: FastFlagMessage) {
        match message {
            FastFlagMessage::Search(query) => self.search = query,
            FastFlagMessage::CategoryChosen(category) => self.category = category,
            FastFlagMessage::ShowIgnoredToggled(show_ignored) => self.show_ignored = show_ignored,
            FastFlagMessage::NumberChanged(name, text) => self.number_changed(state, name, text),
            FastFlagMessage::ClearFlag(name) => set_flag(state, name, None),
            FastFlagMessage::PresetChosen(choice) => {
                self.chosen_preset = Some(presets::choose(state, choice));
            }
            FastFlagMessage::PlaceChanged(text) => {
                self.place_id = text;
                self.problem = None;
            }
            FastFlagMessage::GameNameChanged(text) => self.game_name = text,
            FastFlagMessage::SaveGame => {
                match backend::save_flag_game(state, &self.place_id, &self.game_name) {
                    Ok(()) => {
                        self.place_id.clear();
                        self.game_name.clear();
                        self.problem = None;
                    }
                    Err(problem) => self.problem = Some(problem),
                }
            }
            FastFlagMessage::ApplyGame(place_id) => backend::apply_flag_game(state, &place_id),
            FastFlagMessage::ReplaceGame(place_id) => {
                let game = state
                    .fast_flag_configs()
                    .game(&place_id)
                    .map(|game| game.game.clone())
                    .unwrap_or_default();
                if let Err(problem) = backend::save_flag_game(state, &place_id, &game) {
                    self.problem = Some(problem);
                }
            }
            FastFlagMessage::RemoveGame(place_id) => backend::forget_flag_game(state, &place_id),
            FastFlagMessage::CompareGame(place_id) => {
                self.comparison = Some(configs::compared_with_current(state, &place_id));
            }
            FastFlagMessage::CompareSnapshot(index) => {
                self.comparison = Some(configs::compared_with_snapshot(state, index));
            }
            FastFlagMessage::RestoreSnapshot(index) => {
                backend::restore_flag_snapshot(state, index);
            }
            FastFlagMessage::StopComparing => self.comparison = None,
        }
    }

    fn number_changed(&mut self, state: &AppState, name: &'static str, text: String) {
        let typed = text.trim();
        if typed.is_empty() {
            self.invalid_numbers.remove(name);
            set_flag(state, name, None);
            return;
        }
        let Ok(number) = typed.parse::<i64>() else {
            self.invalid_numbers
                .insert(name, format!("“{typed}” isn't a whole number."));
            return;
        };
        let value = FastFlagValue::Number(number);
        match fast_flag_catalog::validate_value(name, &value) {
            Some(problem) => {
                self.invalid_numbers.insert(name, problem.described());
            }
            None => {
                self.invalid_numbers.remove(name);
                set_flag(state, name, Some(value));
            }
        }
    }
}

pub fn set_flag(state: &AppState, name: &str, value: Option<FastFlagValue>) {
    state.set_fast_flags(state.fast_flags().with(name, value));
}

pub fn fast_flags_section<'a>(
    settings: &'a Settings,
    state: &AppState,
    look: Look,
) -> Vec<Element<'a, Message>> {
    let page = &settings.fast_flags;
    let flags = state.fast_flags();
    let allowlist = backend::flag_allowlist();

    let mut sections = vec![
        about_group(state, &flags, allowlist.as_ref(), look),
        catalog::controls_group(page, allowlist.as_ref(), look),
    ];
    sections.extend(catalog::category_groups(
        page,
        &flags,
        allowlist.as_ref(),
        look,
    ));
    let presets: Element<'a, Message> = {
        let state = state.clone();
        let allowlist = allowlist.clone();
        stacked_below(move |stacked| {
            presets::group(page, &state, allowlist.as_ref(), look, stacked)
        })
    };
    sections.push(presets);
    sections.extend(configs::groups(page, state, look));
    sections.push(validation_group(page, &flags, allowlist.as_ref(), look));
    sections.push(custom_flags_group(&settings.custom_flags, look));
    sections
}

fn about_group<'a>(
    state: &AppState,
    flags: &FastFlags,
    allowlist: Option<&backend::FlagAllowlist>,
    look: Look,
) -> Element<'a, Message> {
    let (functional, ignored, deprecated) = backend::flag_status_counts(flags);
    let client = state.roblox_version();
    let allowlist_detail = allowlist.map_or_else(
        || "Not downloaded yet, so support can only be guessed".to_owned(),
        |allowlist| {
            format!(
                "{} names · checked {}",
                allowlist.allowed.len(),
                configs::ago(allowlist.checked_at)
            )
        },
    );

    let mut group = preference_group(look)
        .title("FastFlags")
        .description(
            "Roblox only reads flag names on its public allowlist, and that list changes between \
             client versions. Quadra writes what you set here to ClientAppSettings.json each time \
             Roblox starts.",
        )
        .header_suffix_beside_title(
            push_button(look, "View the allowlist", Emphasis::Flat)
                .on_press(Message::Open(ALLOWLIST_SOURCE.to_owned())),
        )
        .push(
            preference_row(look, "Your client").subtitle(if client.is_empty() {
                "Roblox is not installed yet, so support describes the next version you install."
                    .to_owned()
            } else {
                format!("Roblox {client}")
            }),
        )
        .push(preference_row(look, "Roblox's allowlist").subtitle(allowlist_detail))
        .push(
            preference_row(look, "Flags Quadra writes")
                .subtitle(format!(
                    "{} set, {functional} honoured by your client",
                    flags.0.len()
                ))
                .prefix(status_icon(look, ignored, deprecated)),
        );

    if ignored > 0 {
        group = group.push(
            preference_row(look, "Ignored by your client")
                .subtitle(format!(
                    "{ignored} of your flags are not on the allowlist, so Roblox does nothing with \
                     them."
                ))
                .prefix(tinted_icon(Symbol::Warning, look.warning)),
        );
    }
    if deprecated > 0 {
        group = group.push(
            preference_row(look, "Deprecated")
                .subtitle(format!(
                    "{deprecated} flags were replaced or dropped by Roblox. The list below says \
                     why."
                ))
                .prefix(tinted_icon(Symbol::Warning, look.destructive)),
        );
    }

    group.into()
}

fn status_icon<'a>(look: Look, ignored: usize, deprecated: usize) -> Element<'a, Message> {
    if deprecated > 0 {
        with_tooltip(
            look,
            tinted_icon(Symbol::Warning, look.destructive),
            "Some flags were replaced or dropped by Roblox.",
        )
    } else if ignored > 0 {
        with_tooltip(
            look,
            tinted_icon(Symbol::Warning, look.warning),
            "Some flags are not on Roblox's allowlist for your client.",
        )
    } else {
        tinted_icon(Symbol::Check, look.success)
    }
}

fn validation_group<'a>(
    page: &FastFlagPage,
    flags: &FastFlags,
    allowlist: Option<&backend::FlagAllowlist>,
    look: Look,
) -> Element<'a, Message> {
    let mut problems: Vec<(String, String)> = Vec::new();

    for (name, typed) in &page.invalid_numbers {
        problems.push((catalog::title_of(name), typed.clone()));
    }
    for (name, value) in &flags.0 {
        let problem = fast_flag_catalog::validate_name(name)
            .or_else(|| fast_flag_catalog::validate_value(name, value));
        if let Some(problem) = problem {
            problems.push((
                catalog::title_of(name),
                format!("{name} is {}: {}", value.as_text(), problem.described()),
            ));
        }
    }
    problems.sort();

    let mut group = preference_group(look).title("Validation").description(
        "Checks your flags against the catalog, the values each flag accepts and Roblox's \
             allowlist.",
    );

    if problems.is_empty() {
        group = group.push(
            preference_row(look, "Every flag checks out")
                .subtitle("The names, types and values Quadra is about to write are all valid.")
                .prefix(tinted_icon(Symbol::Check, look.success)),
        );
    } else {
        for (title, detail) in problems {
            group = group.push(
                preference_row(look, title)
                    .subtitle(detail)
                    .prefix(tinted_icon(Symbol::Warning, look.warning)),
            );
        }
    }

    let mut unknown: Vec<&str> = flags
        .0
        .keys()
        .map(String::as_str)
        .filter(|name| !fast_flag_catalog::contains(name))
        .collect();
    unknown.sort_unstable();
    if !unknown.is_empty() {
        group = group.push(
            preference_row(look, "Not in the catalog")
                .subtitle(format!(
                    "{}: Quadra writes these as custom flags without a description.",
                    catalog::names(&unknown)
                ))
                .prefix(tinted_icon(Symbol::Clear, look.dimmed)),
        );
    }

    if let Some(allowlist) = allowlist {
        let mut ignored: Vec<&str> = flags
            .0
            .keys()
            .map(String::as_str)
            .filter(|name| {
                matches!(
                    fast_flag_catalog::support_of(name, Some(allowlist)),
                    fast_flag_catalog::Support::Ignored
                )
            })
            .collect();
        ignored.sort_unstable();
        if !ignored.is_empty() {
            group = group.push(
                preference_row(look, "Roblox ignores these")
                    .subtitle(catalog::names(&ignored))
                    .prefix(tinted_icon(Symbol::Warning, look.warning)),
            );
        }
    }

    group.into()
}

pub fn support_icon<'a>(look: Look, support: fast_flag_catalog::Support) -> Element<'a, Message> {
    let (symbol, color) = match support {
        fast_flag_catalog::Support::Allowed => (Symbol::Check, look.success),
        fast_flag_catalog::Support::Ignored => (Symbol::Warning, look.warning),
        fast_flag_catalog::Support::Deprecated(_) => (Symbol::Warning, look.destructive),
        fast_flag_catalog::Support::Unchecked => (Symbol::Clear, look.dimmed),
    };
    with_tooltip(look, tinted_icon(symbol, color), support.reason())
}

pub fn support_badge<'a>(look: Look, support: fast_flag_catalog::Support) -> Element<'a, Message> {
    let color = match support {
        fast_flag_catalog::Support::Allowed => look.success,
        fast_flag_catalog::Support::Ignored => look.warning,
        fast_flag_catalog::Support::Deprecated(_) => look.destructive,
        fast_flag_catalog::Support::Unchecked => look.dimmed,
    };
    caption(look, support.label())
        .size(look.sized(10.0))
        .style(style::colored(color))
        .wrapping(iced::widget::text::Wrapping::None)
        .into()
}
