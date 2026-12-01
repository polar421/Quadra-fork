use super::{FastFlagMessage, FastFlagPage};
use crate::backend::{self, FlagAllowlist, fast_flag_presets};
use crate::components::preferences::{preference_group, preference_row};
use crate::components::style::{self, Look};
use crate::quadra::Message;
use crate::state::{AppState, Choice, FastFlags};
use iced::Element;
use iced::widget::pick_list;

const CUSTOM_LABEL: &str = "Custom";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresetChoice {
    Custom,
    Preset(usize),
}

const ALL_CHOICES: [PresetChoice; 6] = [
    PresetChoice::Custom,
    PresetChoice::Preset(0),
    PresetChoice::Preset(1),
    PresetChoice::Preset(2),
    PresetChoice::Preset(3),
    PresetChoice::Preset(4),
];

impl Choice for PresetChoice {
    const ALL: &'static [Self] = &ALL_CHOICES;

    fn label(self) -> &'static str {
        self.preset().map_or(CUSTOM_LABEL, |preset| preset.name)
    }
}

impl std::fmt::Display for PresetChoice {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.label())
    }
}

impl PresetChoice {
    fn preset(self) -> Option<&'static fast_flag_presets::Preset> {
        match self {
            Self::Custom => None,
            Self::Preset(position) => fast_flag_presets::PRESETS.get(position),
        }
    }
}

pub struct ChosenPreset {
    choice: PresetChoice,
    flags_when_chosen: FastFlags,
}

pub fn choose(state: &AppState, choice: PresetChoice) -> ChosenPreset {
    if let Some(preset) = choice.preset() {
        let flags = state.fast_flags();
        if !fast_flag_presets::is_applied(preset, &flags) {
            let applied =
                fast_flag_presets::apply(preset, &flags, backend::flag_allowlist().as_ref());
            state.set_fast_flags(applied);
        }
    }
    ChosenPreset {
        choice,
        flags_when_chosen: state.fast_flags(),
    }
}

fn shown_preset(chosen: Option<&ChosenPreset>, flags: &FastFlags) -> PresetChoice {
    if let Some(chosen) = chosen {
        let flags_are_unchanged = chosen.flags_when_chosen == *flags;
        let preset_is_still_applied = chosen
            .choice
            .preset()
            .is_some_and(|preset| fast_flag_presets::is_applied(preset, flags));
        if flags_are_unchanged || preset_is_still_applied {
            return chosen.choice;
        }
    }

    fast_flag_presets::PRESETS
        .iter()
        .enumerate()
        .filter(|(_, preset)| fast_flag_presets::is_applied(preset, flags))
        .max_by_key(|(_, preset)| preset.flags.len())
        .map_or(PresetChoice::Custom, |(position, _)| {
            PresetChoice::Preset(position)
        })
}

pub fn group<'a>(
    page: &FastFlagPage,
    state: &AppState,
    allowlist: Option<&FlagAllowlist>,
    look: Look,
    stacked: bool,
) -> Element<'a, Message> {
    let flags = state.fast_flags();
    let shown = shown_preset(page.chosen_preset.as_ref(), &flags);
    let picker = pick_list(PresetChoice::ALL, Some(shown), |choice| {
        Message::Settings(super::super::SettingsMessage::FastFlag(
            FastFlagMessage::PresetChosen(choice),
        ))
    })
    .font(look.font)
    .text_size(look.sized(14.0))
    .style(style::choice(look))
    .menu_style(style::menu(look));

    let description = shown.preset().map_or_else(
        || "Your own mix of flags, set in the catalog above.".to_owned(),
        |preset| preset.description.to_owned(),
    );

    let mut group = preference_group(look)
        .title("Presets")
        .description(
            "Ready-made flag sets. Quadra only writes the flags your client still honours, so a \
             preset never claims an effect Roblox has dropped.",
        )
        .push(if stacked {
            preference_row(look, "Preset")
                .subtitle(description)
                .suffix_below(picker)
        } else {
            preference_row(look, "Preset")
                .subtitle(description)
                .suffix(picker)
        });

    for (position, preset) in fast_flag_presets::PRESETS.iter().enumerate() {
        if Some(position) != shown_position(shown) {
            continue;
        }
        let honoured = fast_flag_presets::honoured_count(preset, allowlist);
        let ignored = fast_flag_presets::ignored_names(preset, allowlist);
        let detail = if preset.clears {
            "Removes every flag Quadra writes.".to_owned()
        } else {
            format!(
                "{honoured} of {} flags are honoured by your client",
                preset.flags.len()
            )
        };
        group = group.push(preference_row(look, "What it sets").subtitle(detail));
        if !ignored.is_empty() && !preset.clears {
            group = group.push(
                preference_row(look, "Skipped as unsupported")
                    .subtitle(super::catalog::names(&ignored))
                    .prefix(crate::components::icon::tinted(
                        crate::components::icon::Symbol::Warning,
                        look.warning,
                    )),
            );
        }
    }

    group.into()
}

fn shown_position(choice: PresetChoice) -> Option<usize> {
    match choice {
        PresetChoice::Custom => None,
        PresetChoice::Preset(position) => Some(position),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_has_a_choice() {
        assert_eq!(ALL_CHOICES.len(), fast_flag_presets::PRESETS.len() + 1);
    }
}
