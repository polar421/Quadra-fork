use super::bound_rows::{SpinRange, choice_row, spin_row, switch_row};
use super::{Settings, SettingsMessage};
use crate::components::file_row::{ChosenPath, Pick, file_row};
use crate::components::gpu_or::gpu_or;
use crate::components::gradient_backdrop::gradient_backdrop;
use crate::components::icon::{self, Symbol};
use crate::components::imported_theme::{hex, parse_color};
use crate::components::layout;
use crate::components::picker::{
    Card, Opener, adding_card, card_button, choosing, picker_card, picker_grid, picker_row,
};
use crate::components::preferences::{
    caption, icon_button, preference_group, preference_row, push_button, searchable, title,
};
use crate::components::scene_backdrop::Scene;
use crate::components::style::{self, ARCHIVO, JETBRAINS_MONO, Look};
use crate::components::theme_backdrop::{
    Still, ThemeChoice, backdrop_for_theme, chosen_scene, palette_for_animation, theme_colors_for,
    theme_has_grid,
};
use crate::quadra::{Message, act};
use crate::state::{
    Animations, AppState, BACKGROUND_DENSITIES, BACKGROUND_DENSITY_STEP, BACKGROUND_DIMMING_STEP,
    BACKGROUND_DIMMINGS, BACKGROUND_EFFECT_DIMMING_STEP, BACKGROUND_EFFECT_DIMMINGS,
    BACKGROUND_INTENSITIES, BACKGROUND_INTENSITY_STEP, BACKGROUND_SPEED_STEP, BACKGROUND_SPEEDS,
    BackgroundAnimation, BackgroundProfile, CURSOR_EFFECT_SIZE_STEP, CURSOR_EFFECT_SIZES, Choice,
    CursorEffect, Layout, MAX_BACKGROUND_PROFILES, Picker, TEXT_SIZE_STEP, TEXT_SIZES, Theme,
};
use crate::utils::{PRESET_FONTS, lasting_name};
use iced::font::Weight;
use iced::widget::{button, column, container, responsive, row, space, stack, text, text_input};
use iced::{Alignment, Background, Border, Color, Element, Font, Length};

const COLOR_INPUT_WIDTH: f32 = 96.0;
const SWATCH_SIZE: f32 = 18.0;
const CARDS_PER_ROW: usize = 3;
const CARD_SPACING: f32 = 10.0;
const PREVIEW_HEIGHT: f32 = 74.0;
const LABEL_HEIGHT: f32 = 30.0;
const ANIMATIONS_PER_ROW: usize = 2;
const ANIMATION_PREVIEW_HEIGHT: f32 = 58.0;
const FONT_PREVIEW_HEIGHT: f32 = 62.0;
const THEMES_OWN_FONT: &str = "Theme's own";
const PICTURE_FILES: &[Pick] = &[Pick::File(&["png", "jpg", "jpeg", "webp"])];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThemeSelection {
    BuiltIn(Theme),
    Imported(String),
}

impl ThemeSelection {
    pub fn apply(self, state: &AppState) {
        match self {
            Self::BuiltIn(theme) => {
                state.set_imported_theme("");
                state.set_theme_follows_system(false);
                state.set_theme(theme);
            }
            Self::Imported(name) => state.set_imported_theme(&name),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ThemeOption {
    BuiltIn(Theme),
    Imported(String),
}

impl ThemeOption {
    fn name(&self) -> &str {
        match self {
            Self::BuiltIn(theme) => theme.label(),
            Self::Imported(name) => name,
        }
    }

    fn choice(&self) -> ThemeChoice<'_> {
        match self {
            Self::BuiltIn(theme) => ThemeChoice::BuiltIn(*theme),
            Self::Imported(name) => ThemeChoice::Imported(name),
        }
    }

    fn look(&self, state: &AppState) -> Look {
        match self {
            Self::BuiltIn(theme) => Look::for_theme(*theme),
            Self::Imported(name) => state
                .imported_themes()
                .named(name)
                .map_or_else(|| Look::of(state), |theme| theme.look),
        }
    }

    fn apply(&self) -> Message {
        Message::Settings(SettingsMessage::ApplyTheme(match self {
            Self::BuiltIn(theme) => ThemeSelection::BuiltIn(*theme),
            Self::Imported(name) => ThemeSelection::Imported(name.clone()),
        }))
    }
}

pub fn appearance_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let group = preference_group(look)
        .title("Appearance")
        .push(searchable(
            column![
                title(look, "Layout", 16.0),
                caption(
                    look,
                    "Choose how Quadra arranges its navigation and pages. Your colour theme and settings stay the same.",
                )
                .size(look.sized(12.0)),
                layout_choices(state, look),
            ]
            .spacing(8),
            "layout appearance quadra bootstrapper modern interface",
        ))
        .push(searchable(
            gallery(state, look),
            "App theme gallery import css",
        ))
        .push(picker_row(
            state,
            look,
            Opener {
                picker: Picker::Animation,
                title: "Background animation",
                subtitle: if has_picture(state) {
                    "Plays over your background picture. Hover one to play it"
                } else {
                    "Pick any animation for any theme. Hover one to play it"
                },
                shown: text(state.background_animation().label())
                    .font(look.font)
                    .size(look.sized(14.0))
                    .into(),
            },
        ))
        .push_maybe((state.open_picker() == Picker::Animation).then(|| {
            searchable(
                animation_picker(state, look),
                "Background animation picker preview",
            )
        }))
        .push(picker_row(
            state,
            look,
            Opener {
                picker: Picker::AppFont,
                title: "Font",
                subtitle: "The font Quadra's own text uses",
                shown: text(app_font_label(state))
                    .font(look.font)
                    .size(look.sized(14.0))
                    .into(),
            },
        ))
        .push_maybe(
            (state.open_picker() == Picker::AppFont)
                .then(|| searchable(app_font_picker(state, look), "Font typeface import font")),
        )
        .push(
            spin_row(
                look,
                "Text size (%)",
                state.text_size(),
                SpinRange {
                    values: TEXT_SIZES,
                    step: TEXT_SIZE_STEP,
                },
                |state, size| state.set_text_size(size),
                true,
            )
            .subtitle("Makes Quadra's text larger or smaller"),
        )
        .push(accent_row(state, look))
        .push(file_row(
            state,
            look,
            ChosenPath::BackgroundPicture,
            "Background picture",
            PICTURE_FILES,
        ))
        .push_maybe(has_picture(state).then(|| {
            spin_row(
                look,
                "Picture dimming (%)",
                state.background_dimming(),
                SpinRange {
                    values: BACKGROUND_DIMMINGS,
                    step: BACKGROUND_DIMMING_STEP,
                },
                |state, dimming| state.set_background_dimming(dimming),
                true,
            )
            .subtitle("Shades the picture in your theme's window colour so text stays readable")
        }))
        .push(
            choice_row(
                look,
                "Animations",
                state.animations(),
                |state, animations| state.set_animations(animations),
            )
            .subtitle(if state.system_reduces_motion() {
                "Your desktop asks for less motion, so Full plays as Reduced"
            } else {
                "Reduced plays slowly and settles sooner, Off keeps backgrounds still"
            }),
        )
        .push(
            choice_row(
                look,
                "Cursor effect",
                state.cursor_effect(),
                |state, effect| state.set_cursor_effect(effect),
            )
            .subtitle(cursor_effect_description(state.cursor_effect())),
        )
        .push(
            spin_row(
                look,
                "Cursor effect size (%)",
                state.cursor_effect_size(),
                SpinRange {
                    values: CURSOR_EFFECT_SIZES,
                    step: CURSOR_EFFECT_SIZE_STEP,
                },
                |state, size| state.set_cursor_effect_size(size),
                state.cursor_effect() != CursorEffect::None,
            )
            .subtitle("How far the effect reaches around the pointer"),
        )
        .push_maybe(uses_grid(state).then(|| {
            switch_row(
                look,
                "Grid bulges around the pointer",
                state.grid_bulge(),
                |state, on| state.set_grid_bulge(on),
            )
            .subtitle("The grid swells under the pointer, unless animations are reduced")
        }));
    group.into()
}

pub fn background_group<'a>(
    settings: &'a Settings,
    state: &AppState,
    look: Look,
) -> Element<'a, Message> {
    let scene = chosen_scene(state);
    let has_effect = scene.is_some();
    let has_particles = scene.is_some_and(Scene::uses_particles);
    let motion_is_off = state.animations() == Animations::Off;

    let mut group = preference_group(look)
        .title("Background effects")
        .push(
            spin_row(
                look,
                "Animation speed (%)",
                state.background_speed(),
                SpinRange {
                    values: BACKGROUND_SPEEDS,
                    step: BACKGROUND_SPEED_STEP,
                },
                |state, speed| state.set_background_speed(speed),
                has_effect,
            )
            .subtitle(if motion_is_off {
                "Animations are off, so effects stay still. Set Animations to Full to see motion"
            } else {
                "How quickly the selected effect moves"
            }),
        )
        .push(
            spin_row(
                look,
                "Effect intensity (%)",
                state.background_intensity(),
                SpinRange {
                    values: BACKGROUND_INTENSITIES,
                    step: BACKGROUND_INTENSITY_STEP,
                },
                |state, intensity| state.set_background_intensity(intensity),
                has_effect,
            )
            .subtitle("How bright the effect's lights and glow are"),
        )
        .push(
            spin_row(
                look,
                "Particle density (%)",
                state.background_density(),
                SpinRange {
                    values: BACKGROUND_DENSITIES,
                    step: BACKGROUND_DENSITY_STEP,
                },
                |state, density| state.set_background_density(density),
                has_particles,
            )
            .subtitle("How many rain, snow, petal, warp or ember particles to draw"),
        )
        .push(
            spin_row(
                look,
                "Effect dimming (%)",
                state.background_effect_dimming(),
                SpinRange {
                    values: BACKGROUND_EFFECT_DIMMINGS,
                    step: BACKGROUND_EFFECT_DIMMING_STEP,
                },
                |state, dimming| state.set_background_effect_dimming(dimming),
                has_effect,
            )
            .subtitle("Shades the effect in your theme's window colour; 30% is the readable minimum, and 80% is a very subtle backdrop"),
        )
        .push(
            choice_row(
                look,
                "Background quality",
                state.background_quality(),
                |state, quality| state.set_background_quality(quality),
            )
            .subtitle(state.background_quality().explanation()),
        )
        .push(
            preference_row(look, "Reset this effect")
                .subtitle("Return its colours, motion, quality and dimming to their defaults")
                .suffix(
                    push_button(look, "Reset", style::Emphasis::Normal)
                        .on_press(Message::Settings(SettingsMessage::ResetBackgroundEffect)),
                )
                .enabled(has_effect),
        )
        .push(searchable(
            profile_save_row(
                settings,
                state.background_profiles().profiles().len() < MAX_BACKGROUND_PROFILES,
                look,
            ),
            "Background preset save name custom configuration",
        ))
        .push(searchable(
            preference_row(look, "Preset files")
                .subtitle(format!(
                    "Import or export up to {MAX_BACKGROUND_PROFILES} saved backgrounds as JSON"
                ))
                .suffix(
                    row![
                        push_button(look, "Import", style::Emphasis::Normal)
                            .on_press(Message::Settings(SettingsMessage::ImportBackgroundProfiles)),
                        push_button(look, "Export", style::Emphasis::Normal)
                            .on_press_maybe(
                                (!state.background_profiles().profiles().is_empty())
                                    .then_some(Message::Settings(
                                        SettingsMessage::ExportBackgroundProfiles
                                    ))
                            ),
                    ]
                    .spacing(8),
                ),
            "Background preset import export json",
        ));

    let profiles = state.background_profiles();
    if profiles.profiles().is_empty() {
        group = group.push(searchable(
            preference_row(look, "No saved backgrounds yet")
                .subtitle("Tune an effect, then save it here to switch back to it later"),
            "Background preset saved none",
        ));
    }
    for profile in profiles.0 {
        group = group.push(searchable(
            profile_row(state, &profile, look),
            "Background preset saved custom configuration",
        ));
        if settings.background_rename_id.as_deref() == Some(profile.id.as_str()) {
            group = group.push(searchable(
                rename_profile_row(settings, look),
                "Background preset rename name",
            ));
        }
    }
    for row in color_rows(settings, state, look) {
        group = group.push(searchable(row, "Background animation colour custom"));
    }
    group.into()
}

fn profile_save_row<'a>(
    settings: &'a Settings,
    has_room: bool,
    look: Look,
) -> Element<'a, Message> {
    let name = text_input("Preset name", &settings.background_profile_name)
        .font(look.font)
        .size(look.sized(13.0))
        .width(170)
        .padding([6, 10])
        .style(style::input(look, true))
        .on_input(|name| Message::Settings(SettingsMessage::BackgroundProfileNameEdited(name)));
    preference_row(look, "Save current background")
        .subtitle(
            "Stores the effect, colours, speed, intensity, density, quality and dimming. Built-in effects never change",
        )
        .suffix(
            row![
                name,
                push_button(look, "Save", style::Emphasis::Suggested)
                    .on_press(Message::Settings(SettingsMessage::SaveBackgroundProfile)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .stack_suffixes()
        .enabled(has_room)
        .into()
}

fn profile_row<'a>(
    state: &AppState,
    profile: &BackgroundProfile,
    look: Look,
) -> Element<'a, Message> {
    let active = background_profile_is_active(state, profile);
    let rename_id = profile.id.clone();
    let apply_id = profile.id.clone();
    let duplicate_id = profile.id.clone();
    let delete_id = profile.id.clone();

    preference_row(look, profile.name.clone())
        .subtitle(format!(
            "{} · {}% speed · {}% intensity · {} quality",
            profile.animation.label(),
            profile.speed,
            profile.intensity,
            profile.quality.label()
        ))
        .prefix(if active {
            icon::tinted(Symbol::Check, look.accent_text)
        } else {
            space().width(16).height(16).into()
        })
        .suffix(row![
            icon_button(
                look,
                Symbol::Check,
                "Use this background",
                Some(Message::Settings(SettingsMessage::ApplyBackgroundProfile(
                    apply_id
                ))),
            ),
            icon_button(
                look,
                Symbol::Edit,
                "Rename this background",
                Some(Message::Settings(
                    SettingsMessage::BeginRenameBackgroundProfile(rename_id)
                )),
            ),
            icon_button(
                look,
                Symbol::Add,
                "Duplicate this background",
                Some(Message::Settings(
                    SettingsMessage::DuplicateBackgroundProfile(duplicate_id)
                )),
            ),
            icon_button(
                look,
                Symbol::Trash,
                "Delete this background",
                Some(Message::Settings(SettingsMessage::DeleteBackgroundProfile(
                    delete_id
                ))),
            ),
        ])
        .into()
}

fn rename_profile_row<'a>(settings: &'a Settings, look: Look) -> Element<'a, Message> {
    let name = text_input("Preset name", &settings.background_rename_name)
        .font(look.font)
        .size(look.sized(13.0))
        .width(160)
        .padding([6, 10])
        .style(style::input(look, true))
        .on_input(|name| Message::Settings(SettingsMessage::BackgroundRenameEdited(name)));
    preference_row(look, "Rename saved background")
        .subtitle("Give this preset a name you'll recognize")
        .suffix(
            row![
                name,
                push_button(look, "Save", style::Emphasis::Suggested).on_press(Message::Settings(
                    SettingsMessage::FinishRenameBackgroundProfile
                )),
                push_button(look, "Cancel", style::Emphasis::Normal).on_press(Message::Settings(
                    SettingsMessage::CancelRenameBackgroundProfile
                )),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .stack_suffixes()
        .into()
}

fn background_profile_is_active(state: &AppState, profile: &BackgroundProfile) -> bool {
    let settings = state.background_settings();
    chosen_scene(state).map(Scene::animation) == Some(profile.animation)
        && state.animation_colors() == profile.colors
        && settings.speed == profile.speed
        && settings.intensity == profile.intensity
        && settings.density == profile.density
        && settings.quality == profile.quality
        && settings.dimming == profile.dimming
}

fn layout_choices(state: &AppState, look: Look) -> Element<'static, Message> {
    let chosen = state.layout();
    responsive(move |size| layout_choices_at(size.width, chosen, look))
        .width(Length::Fill)
        .height(Length::Shrink)
        .into()
}

fn layout_choices_at(width: f32, chosen: Layout, look: Look) -> Element<'static, Message> {
    let cards: Vec<Element<'static, Message>> = Layout::ALL
        .iter()
        .map(|&layout| layout_card(layout, layout == chosen, look))
        .collect();
    if width >= 400.0 {
        return picker_grid(cards, 3);
    }
    let mut cards = cards.into_iter();
    let mut rows = column![].spacing(CARD_SPACING);
    if let (Some(first), Some(second)) = (cards.next(), cards.next()) {
        rows = rows.push(row![first, second].spacing(CARD_SPACING));
    }
    if let Some(last) = cards.next() {
        rows = rows.push(last);
    }
    container(rows).padding(12).width(Length::Fill).into()
}

fn layout_card<'a>(layout: Layout, selected: bool, look: Look) -> Element<'a, Message> {
    let preview = layout::preview(layout, look);
    let marker = selected.then(|| icon::tinted(Symbol::Check, look.accent_text));
    button(
        column![
            container(preview)
                .height(Length::Fixed(78.0))
                .width(Length::Fill)
                .clip(true)
                .style(style::raised(look)),
            row![
                title(look, layout::name(layout), 14.0).width(Length::Fill),
                marker
            ]
            .align_y(Alignment::Center),
            caption(look, layout::description(layout)).size(look.sized(11.0)),
        ]
        .spacing(5),
    )
    .padding(5)
    .width(Length::Fill)
    .style(card_button(look, selected))
    .on_press(Message::Settings(SettingsMessage::ChooseLayout(layout)))
    .into()
}

fn has_picture(state: &AppState) -> bool {
    !state.background_picture().is_empty()
}

fn animation_picker<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let chosen = state.background_animation();
    picker_grid(
        BackgroundAnimation::ALL.iter().map(|&animation| {
            picker_card(
                look,
                Card {
                    preview: animation_scenery(state, look, animation),
                    preview_height: ANIMATION_PREVIEW_HEIGHT,
                    preview_background: Background::Color(look.window),
                    label: animation.label().to_owned(),
                    is_chosen: animation == chosen,
                    on_press: choosing(move |state| state.set_background_animation(animation)),
                    trailing: None,
                },
            )
        }),
        ANIMATIONS_PER_ROW,
    )
}

fn app_font_label(state: &AppState) -> String {
    match state.ui_font().as_str() {
        "" => THEMES_OWN_FONT.to_owned(),
        family => family.to_owned(),
    }
}

fn app_font_picker<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let chosen = state.ui_font();
    let theme_font = Look::of_theme(state).font;
    let imported = state.imported_fonts();
    let built_in = std::iter::once((String::new(), theme_font, false))
        .chain(
            [("Archivo", ARCHIVO), ("JetBrains Mono", JETBRAINS_MONO)]
                .into_iter()
                .map(|(family, font)| (family.to_owned(), font, false)),
        )
        .chain(PRESET_FONTS.iter().map(|preset| {
            (
                preset.family.to_owned(),
                Font::with_name(preset.family),
                false,
            )
        }))
        .chain(imported.0.iter().map(|font| {
            (
                font.family.clone(),
                Font {
                    weight: style::weight_of(font.weight),
                    ..Font::with_name(lasting_name(&font.family))
                },
                true,
            )
        }));
    let mut cards: Vec<Element<'a, Message>> = built_in
        .map(|(family, font, is_imported)| {
            let label = if family.is_empty() {
                THEMES_OWN_FONT.to_owned()
            } else {
                family.clone()
            };
            let trailing = is_imported.then(|| {
                icon_button(
                    look,
                    Symbol::Trash,
                    "Remove this imported font",
                    Some(Message::Settings(SettingsMessage::RemoveFont(
                        family.clone(),
                    ))),
                )
            });
            let is_chosen = family == chosen;
            picker_card(
                look,
                Card {
                    preview: font_sample(font, look),
                    preview_height: FONT_PREVIEW_HEIGHT,
                    preview_background: Background::Color(look.window),
                    label,
                    is_chosen,
                    on_press: choosing(move |state| state.set_ui_font(family.as_str())),
                    trailing,
                },
            )
        })
        .collect();
    cards.push(adding_card(
        look,
        "Import font",
        FONT_PREVIEW_HEIGHT,
        Message::Settings(SettingsMessage::ImportFont),
    ));
    picker_grid(cards, CARDS_PER_ROW)
}

pub fn font_sample<'a>(font: Font, look: Look) -> Element<'a, Message> {
    container(
        column![
            text("Aa")
                .font(font)
                .size(look.sized(24.0))
                .color(look.text),
            text("Quick brown fox")
                .font(font)
                .size(look.sized(13.0))
                .color(look.dimmed)
                .wrapping(text::Wrapping::None),
        ]
        .spacing(2),
    )
    .padding([8, 10])
    .into()
}

fn accent_row<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let typed = state.accent_color();
    let parsed = parse_color(&typed);
    let theme_accent = Look::of_theme(state).accent;
    let shown = parsed.unwrap_or(theme_accent);
    let input = text_input(&hex(theme_accent), &typed)
        .font(look.mono)
        .size(look.sized(13.0))
        .width(COLOR_INPUT_WIDTH)
        .padding([6, 10])
        .style(style::input(look, typed.is_empty() || parsed.is_some()))
        .on_input(|text| Message::Settings(SettingsMessage::AccentEdited(text)));
    let swatch = container(space().width(SWATCH_SIZE).height(SWATCH_SIZE)).style(move |_| {
        container::Style {
            background: Some(Background::Color(shown)),
            border: Border {
                color: look.strong_border,
                width: 1.0,
                radius: (SWATCH_SIZE / 2.0).into(),
            },
            ..container::Style::default()
        }
    });
    let mut accent_row = preference_row(look, "Accent colour")
        .subtitle("Leave empty for the theme's accent. Use #rrggbb or rgb(…)")
        .suffix(row![swatch, input].spacing(8).align_y(Alignment::Center));
    if !typed.is_empty() {
        accent_row = accent_row.suffix(icon_button(
            look,
            Symbol::Clear,
            "Use the theme's accent",
            Some(act(|state| state.set_accent_color(""))),
        ));
    }
    accent_row.into()
}

fn animation_scenery<'a>(
    state: &AppState,
    look: Look,
    animation: BackgroundAnimation,
) -> Element<'a, Message> {
    let own = backdrop_for_theme(state, chosen_option(state).choice(), &look);
    let still: Element<'a, Message> = match &own.still {
        Still::Gradient(glow) => gradient_backdrop(glow),
        Still::Nothing | Still::Grid(_) | Still::LineField | Still::Scanlines(_) => {
            space().width(Length::Fill).height(Length::Fill).into()
        }
    };
    let scene = match animation {
        BackgroundAnimation::None => None,
        BackgroundAnimation::ThemeDefault => own.scene.map(|(scene, _)| scene),
        animation => Scene::chosen(animation),
    };
    let scene_and_palette =
        scene.map(|scene| (scene, palette_for_animation(state, &look, animation, scene)));
    match scene_and_palette {
        Some((scene, palette)) => gpu_or(scene.preview(palette, own.motion, own.settings), still),
        None => still,
    }
}

fn uses_grid(state: &AppState) -> bool {
    theme_has_grid(state)
}

fn cursor_effect_description(effect: CursorEffect) -> &'static str {
    match effect {
        CursorEffect::None => "Nothing follows the pointer",
        CursorEffect::Glow => "A soft light in your theme's accent follows the pointer",
        CursorEffect::Spotlight => "Dims the window outside a circle around the pointer",
        CursorEffect::Ring => "A thin ring in your theme's accent circles the pointer",
        CursorEffect::Ripples => "Clicks send out rings, unless animations are reduced",
        CursorEffect::Trail => {
            "Dots trail behind the moving pointer, unless animations are reduced"
        }
    }
}

fn chosen_option(state: &AppState) -> ThemeOption {
    let imported = state.imported_themes();
    match imported.named(&state.imported_theme()) {
        Some(theme) => ThemeOption::Imported(theme.name.clone()),
        None => ThemeOption::BuiltIn(state.theme()),
    }
}

fn gallery<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let chosen = chosen_option(state);
    let imported = state.imported_themes();
    let mut cards: Vec<Element<'a, Message>> = Theme::ALL
        .iter()
        .copied()
        .map(ThemeOption::BuiltIn)
        .chain(
            imported
                .0
                .iter()
                .map(|theme| ThemeOption::Imported(theme.name.clone())),
        )
        .map(|option| {
            let is_chosen = option == chosen;
            theme_card(state, option, is_chosen, look)
        })
        .collect();
    cards.push(adding_card(
        look,
        "Import CSS theme",
        PREVIEW_HEIGHT,
        Message::Settings(SettingsMessage::ImportTheme),
    ));

    let mut rows = column![].spacing(CARD_SPACING);
    let mut cards = cards.into_iter().peekable();
    while cards.peek().is_some() {
        let mut gallery_row = row![].spacing(CARD_SPACING);
        for _ in 0..CARDS_PER_ROW {
            gallery_row = gallery_row.push(match cards.next() {
                Some(card) => card,
                None => space().width(Length::Fill).into(),
            });
        }
        rows = rows.push(gallery_row);
    }
    container(rows).padding(12).width(Length::Fill).into()
}

fn theme_card<'a>(
    state: &AppState,
    option: ThemeOption,
    is_chosen: bool,
    look: Look,
) -> Element<'a, Message> {
    let card_look = option.look(state);
    let backdrop = backdrop_for_theme(state, option.choice(), &card_look);
    let still: Element<'a, Message> = match &backdrop.still {
        Still::Gradient(glow) => gradient_backdrop(glow),
        Still::Nothing | Still::Grid(_) | Still::LineField | Still::Scanlines(_) => {
            space().width(Length::Fill).height(Length::Fill).into()
        }
    };
    let scenery: Element<'a, Message> = match backdrop.scene {
        Some((scene, palette)) => gpu_or(
            scene.preview(palette, backdrop.motion, backdrop.settings),
            still,
        ),
        None => still,
    };
    let sample = row![
        text("Aa")
            .font(Font {
                weight: Weight::Bold,
                ..card_look.font
            })
            .size(look.sized(18.0))
            .color(card_look.text),
        container(space().width(26).height(10)).style(move |_| container::Style {
            background: Some(Background::Color(card_look.accent)),
            border: Border {
                radius: 5.0.into(),
                ..Border::default()
            },
            ..container::Style::default()
        }),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let preview = container(stack![scenery, container(sample).padding([8, 10])])
        .height(PREVIEW_HEIGHT)
        .width(Length::Fill)
        .clip(true)
        .style(move |_| container::Style {
            background: Some(Background::Color(card_look.window)),
            border: Border {
                radius: (look.radius - 2.0).max(0.0).into(),
                ..Border::default()
            },
            ..container::Style::default()
        });

    let mut label = row![
        text(option.name().to_owned())
            .font(look.font)
            .size(look.sized(13.0))
            .width(Length::Fill)
            .wrapping(text::Wrapping::None)
    ]
    .align_y(Alignment::Center)
    .height(LABEL_HEIGHT);
    if let ThemeOption::Imported(name) = &option {
        label = label.push(icon_button(
            look,
            Symbol::Trash,
            "Remove this imported theme",
            Some(Message::Settings(SettingsMessage::RemoveTheme(
                name.clone(),
            ))),
        ));
    } else if is_chosen {
        label = label.push(icon::tinted(Symbol::Check, look.accent_text));
    }

    button(column![preview, container(label).padding([2, 6])])
        .padding(4)
        .width(Length::Fill)
        .on_press(option.apply())
        .style(card_button(look, is_chosen))
        .into()
}

fn color_rows<'a>(settings: &Settings, state: &AppState, look: Look) -> Vec<Element<'a, Message>> {
    let Some(scene) = chosen_scene(state) else {
        return Vec::new();
    };
    let typed = state.animation_colors();
    let defaults = theme_colors_for(state, scene);
    let names = scene.light_names();
    let anything_typed = typed.iter().any(|color| !color.is_empty());
    let mut rows = Vec::new();

    for (index, &name) in names.iter().enumerate() {
        let text = typed.get(index).cloned().unwrap_or_default();
        let parsed = parse_color(&text);
        let shown = parsed.unwrap_or(defaults[index]);
        let open = settings.open_color == Some(index);
        let input = text_input(&hex(defaults[index]), &text)
            .font(look.mono)
            .size(look.sized(13.0))
            .width(COLOR_INPUT_WIDTH)
            .padding([6, 10])
            .style(style::input(look, text.is_empty() || parsed.is_some()))
            .on_input(move |text| {
                Message::Settings(SettingsMessage::AnimationColorEdited(index, text))
            });
        let swatch = button(
            container(space().width(SWATCH_SIZE).height(SWATCH_SIZE)).style(move |_| {
                container::Style {
                    background: Some(Background::Color(shown)),
                    border: Border {
                        color: if open {
                            look.accent
                        } else {
                            look.strong_border
                        },
                        width: if open { 2.0 } else { 1.0 },
                        radius: (SWATCH_SIZE / 2.0).into(),
                    },
                    ..container::Style::default()
                }
            }),
        )
        .padding(0)
        .on_press(Message::Settings(
            SettingsMessage::ToggleAnimationColorPicker(index),
        ))
        .style(|_, _| button::Style::default());
        let mut color_row = preference_row(look, format!("Animation colour: {name}"))
            .suffix(row![swatch, input].spacing(8).align_y(Alignment::Center));
        if index == 0 {
            color_row = color_row.subtitle(
                "Leave empty for the theme's colour. Click the swatch for quick colours, or type #rrggbb or rgb(…)",
            );
            if anything_typed {
                color_row = color_row.suffix(icon_button(
                    look,
                    Symbol::Clear,
                    "Use the theme's colours",
                    Some(act(|state| state.set_effect_colors(Vec::new()))),
                ));
            }
        }
        rows.push(color_row.into());
        if open {
            rows.push(color_palette(index, shown, look));
        }
    }
    rows
}

const QUICK_COLORS: [u32; 10] = [
    0xff5f6d, 0xff9f43, 0xffd93d, 0x6bff95, 0x35d0ba, 0x4c6fff, 0x8f7dff, 0xff6fd8, 0xffffff,
    0x9aa6c2,
];

fn color_palette<'a>(index: usize, shown: Color, look: Look) -> Element<'a, Message> {
    let swatches = row(QUICK_COLORS.iter().map(|&rgb| {
        let color = Color::from_rgb8(
            (rgb >> 16) as u8,
            ((rgb >> 8) & 0xff) as u8,
            (rgb & 0xff) as u8,
        );
        let hex = format!("#{rgb:06x}");
        let is_shown = color == shown;
        button(space().width(24).height(24))
            .padding(0)
            .on_press(Message::Settings(SettingsMessage::PickAnimationColor(
                index, hex,
            )))
            .style(move |_, _| button::Style {
                background: Some(Background::Color(color)),
                border: Border {
                    color: if is_shown {
                        look.accent
                    } else {
                        look.strong_border
                    },
                    width: if is_shown { 2.0 } else { 1.0 },
                    radius: 12.0.into(),
                },
                ..button::Style::default()
            })
            .into()
    }))
    .spacing(6);
    let header = row![
        text("Quick colours")
            .font(look.font)
            .size(look.sized(12.0))
            .color(look.dimmed),
        space::horizontal(),
        push_button(look, "Theme colour", style::Emphasis::Normal).on_press(Message::Settings(
            SettingsMessage::PickAnimationColor(index, String::new())
        )),
    ]
    .align_y(Alignment::Center);
    container(column![header, swatches].spacing(8))
        .padding([2, 14])
        .width(Length::Fill)
        .into()
}
