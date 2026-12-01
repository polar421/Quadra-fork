use super::{FastFlagMessage, FastFlagPage, set_flag, support_badge, support_icon};
use crate::backend::FlagAllowlist;
use crate::backend::fast_flag_catalog::{self, Category, Flag, Kind, Support};
use crate::components::preferences::{
    body, caption, preference_group, preference_row, push_button, searchable, with_tooltip,
};
use crate::components::style::{self, Emphasis, Look};
use crate::pages::settings::bound_rows::{choice as choice_widget, switch};
use crate::quadra::{Message, act};
use crate::state::{Choice, FastFlagValue, FastFlags};
use iced::widget::{column, container, row, text_input};
use iced::{Alignment, Element, Length};

const NUMBER_INPUT_WIDTH: f32 = 96.0;
const ROW_PADDING: [u16; 2] = [8, 12];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CategoryChoice {
    All,
    Only(Category),
}

impl CategoryChoice {
    pub fn matches(self, category: Category) -> bool {
        match self {
            Self::All => true,
            Self::Only(chosen) => chosen == category,
        }
    }
}

impl Choice for CategoryChoice {
    const ALL: &'static [Self] = &[
        Self::All,
        Self::Only(Category::Performance),
        Self::Only(Category::Rendering),
        Self::Only(Category::Geometry),
        Self::Only(Category::Network),
        Self::Only(Category::Interface),
        Self::Only(Category::Debug),
    ];

    fn label(self) -> &'static str {
        match self {
            Self::All => "All categories",
            Self::Only(category) => category.label(),
        }
    }
}

pub fn controls_group<'a>(
    page: &FastFlagPage,
    allowlist: Option<&FlagAllowlist>,
    look: Look,
) -> Element<'a, Message> {
    let (allowed, ignored, deprecated) = catalog_status(allowlist);
    let search = text_input("Search flags", &page.search)
        .font(look.font)
        .size(look.sized(13.0))
        .width(190)
        .padding([6, 10])
        .style(style::input(look, true))
        .on_input(|query| fast_flag_message(FastFlagMessage::Search(query)));
    let category = choice_widget(look, page.category, true, |category| {
        fast_flag_message(FastFlagMessage::CategoryChosen(category))
    });

    preference_group(look)
        .title("Catalog")
        .description(
            "Every flag Quadra knows about, with what it does and whether your client still \
             honours it.",
        )
        .header_suffix_beside_title(search)
        .push(preference_row(look, "Catalog status").subtitle(format!(
            "{allowed} allowed · {ignored} ignored · {deprecated} deprecated, out of {} \
                     known flags",
            fast_flag_catalog::CATALOG.len()
        )))
        .push(preference_row(look, "Category").suffix(category))
        .push(
            preference_row(look, "Show ignored and deprecated")
                .subtitle("Keeps flags your client ignores in the list so you can see why")
                .suffix(switch(look, page.show_ignored, true, move |shown| {
                    fast_flag_message(FastFlagMessage::ShowIgnoredToggled(shown))
                })),
        )
        .into()
}

pub fn category_groups<'a>(
    page: &'a FastFlagPage,
    flags: &FastFlags,
    allowlist: Option<&FlagAllowlist>,
    look: Look,
) -> Vec<Element<'a, Message>> {
    let groups: Vec<Element<'a, Message>> = Category::ALL
        .into_iter()
        .filter(|category| page.category.matches(*category))
        .filter_map(|category| {
            let rows: Vec<Element<'a, Message>> = fast_flag_catalog::in_category(category)
                .filter(|flag| shown(page, flag, allowlist))
                .map(|flag| flag_row(page, flags, flag, allowlist, look))
                .collect();
            if rows.is_empty() {
                return None;
            }
            Some(
                preference_group(look)
                    .title(category.label())
                    .description(category.description())
                    .extend(rows)
                    .into(),
            )
        })
        .collect();

    if groups.is_empty() {
        let searching = !page.search.trim().is_empty();
        let message = if searching {
            format!("No flags match “{}”.", page.search.trim())
        } else {
            "Every flag in this category is hidden by your filters.".to_owned()
        };
        return vec![
            preference_group(look)
                .title("Catalog")
                .description(message)
                .into(),
        ];
    }
    groups
}

fn catalog_status(allowlist: Option<&FlagAllowlist>) -> (usize, usize, usize) {
    let mut allowed = 0;
    let mut ignored = 0;
    let mut deprecated = 0;
    for flag in fast_flag_catalog::CATALOG {
        match fast_flag_catalog::support_of(flag.name, allowlist) {
            Support::Allowed | Support::Unchecked => allowed += 1,
            Support::Ignored => ignored += 1,
            Support::Deprecated(_) => deprecated += 1,
        }
    }
    (allowed, ignored, deprecated)
}

fn shown(page: &FastFlagPage, flag: &Flag, allowlist: Option<&FlagAllowlist>) -> bool {
    if !page.show_ignored && !fast_flag_catalog::support_of(flag.name, allowlist).is_functional() {
        return false;
    }
    words_match(&page.search, flag.category, flag)
}

fn words_match(query: &str, category: Category, flag: &Flag) -> bool {
    let query = query.to_lowercase();
    let haystack = format!(
        "{} {} {} {}",
        flag.name,
        flag.title,
        flag.description,
        category.label()
    )
    .to_lowercase();
    query.split_whitespace().all(|word| haystack.contains(word))
}

fn flag_row<'a>(
    page: &'a FastFlagPage,
    flags: &FastFlags,
    flag: &'static Flag,
    allowlist: Option<&FlagAllowlist>,
    look: Look,
) -> Element<'a, Message> {
    let value = flags.get(flag.name);
    let support = fast_flag_catalog::support_of(flag.name, allowlist);
    let problem = page.invalid_numbers.get(flag.name).cloned().or_else(|| {
        value.as_ref().and_then(|value| {
            fast_flag_catalog::validate_value(flag.name, value).map(|problem| problem.described())
        })
    });

    let mut labels = column![
        row![body(look, flag.title), support_badge(look, support),]
            .spacing(8)
            .align_y(Alignment::Center),
        caption(look, flag.description),
    ]
    .spacing(3)
    .width(Length::Fill);

    if let Some(problem) = problem {
        labels = labels.push(
            caption(look, problem)
                .size(look.sized(11.0))
                .style(style::colored(look.warning)),
        );
    }

    let content = row![
        support_icon(look, support),
        labels,
        control(page, flag, value, support, look)
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let name = caption(look, flag.name)
        .font(look.mono)
        .size(look.sized(11.0))
        .style(style::dimmed(look));

    let row: Element<'a, Message> = container(column![content, name].spacing(4))
        .padding(ROW_PADDING)
        .width(Length::Fill)
        .style(|_| container::Style::default())
        .into();
    searchable(row, &words_of(flag))
}

fn words_of(flag: &Flag) -> String {
    format!(
        "{} {} {} {}",
        flag.name,
        flag.title,
        flag.description,
        flag.category.label()
    )
}

fn control<'a>(
    page: &'a FastFlagPage,
    flag: &'static Flag,
    value: Option<FastFlagValue>,
    support: Support,
    look: Look,
) -> Element<'a, Message> {
    if !support.is_functional() {
        return unfixable(value, flag, look);
    }
    match flag.kind {
        Kind::Toggle => toggle_control(flag, value, look),
        Kind::Number => number_control(page, flag, value, look),
        Kind::Text => text_control(flag, value, look),
    }
}

fn unfixable<'a>(
    value: Option<FastFlagValue>,
    flag: &'static Flag,
    look: Look,
) -> Element<'a, Message> {
    let Some(value) = value else {
        return caption(look, "No effect")
            .size(look.sized(11.0))
            .style(style::dimmed(look))
            .into();
    };
    let shown = caption(look, value.as_text())
        .font(look.mono)
        .size(look.sized(12.0))
        .style(style::dimmed(look));
    let remove = push_button(look, "Remove", Emphasis::Flat)
        .on_press(act(move |state| set_flag(state, flag.name, None)));
    row![shown, remove]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToggleSetting {
    Default,
    On,
    Off,
}

impl Choice for ToggleSetting {
    const ALL: &'static [Self] = &[Self::Default, Self::On, Self::Off];

    fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::On => "On",
            Self::Off => "Off",
        }
    }
}

impl ToggleSetting {
    fn of(value: Option<FastFlagValue>) -> Self {
        match value {
            Some(FastFlagValue::Toggle(true)) => Self::On,
            Some(FastFlagValue::Toggle(false)) => Self::Off,
            _ => Self::Default,
        }
    }

    fn value(self) -> Option<FastFlagValue> {
        match self {
            Self::Default => None,
            Self::On => Some(FastFlagValue::Toggle(true)),
            Self::Off => Some(FastFlagValue::Toggle(false)),
        }
    }
}

fn toggle_control<'a>(
    flag: &'static Flag,
    value: Option<FastFlagValue>,
    look: Look,
) -> Element<'a, Message> {
    choice_widget(look, ToggleSetting::of(value), true, move |setting| {
        act(move |state| set_flag(state, flag.name, setting.value()))
    })
}

fn number_control<'a>(
    page: &'a FastFlagPage,
    flag: &'static Flag,
    value: Option<FastFlagValue>,
    look: Look,
) -> Element<'a, Message> {
    let invalid = page.invalid_numbers.get(flag.name);
    let shown = match (invalid, value) {
        (Some(typed), _) => typed.clone(),
        (None, Some(FastFlagValue::Number(number))) => number.to_string(),
        (None, _) => String::new(),
    };
    let placeholder = flag.default.described();
    let input = text_input(&placeholder, &shown)
        .font(look.mono)
        .size(look.sized(13.0))
        .width(NUMBER_INPUT_WIDTH)
        .align_x(Alignment::End)
        .padding([6, 10])
        .style(style::input(look, invalid.is_none()))
        .on_input(move |text| fast_flag_message(FastFlagMessage::NumberChanged(flag.name, text)));
    with_tooltip(
        look,
        input,
        "A whole number. Leave it empty and Roblox uses its own value.",
    )
}

fn text_control<'a>(
    flag: &'static Flag,
    value: Option<FastFlagValue>,
    look: Look,
) -> Element<'a, Message> {
    let shown = value.map_or_else(String::new, |value| value.as_text());
    text_input("Text", &shown)
        .font(look.mono)
        .size(look.sized(13.0))
        .width(NUMBER_INPUT_WIDTH * 2.0)
        .padding([6, 10])
        .style(style::input(look, true))
        .on_input(move |text| {
            act(move |state| {
                let value = (!text.trim().is_empty()).then(|| FastFlagValue::parse(&text));
                set_flag(state, flag.name, value)
            })
        })
        .into()
}

pub fn title_of(name: &str) -> String {
    fast_flag_catalog::flag(name).map_or_else(|| name.to_owned(), |flag| flag.title.to_owned())
}

pub fn names(names: &[&str]) -> String {
    const SHOWN: usize = 8;
    if names.len() <= SHOWN {
        return names.join(", ");
    }
    format!(
        "{}, and {} more",
        names[..SHOWN].join(", "),
        names.len() - SHOWN
    )
}

fn fast_flag_message(message: FastFlagMessage) -> Message {
    Message::Settings(crate::pages::settings::SettingsMessage::FastFlag(message))
}
