mod account;
mod advanced;
pub mod appearance;
mod backups;
mod bound_rows;
mod butter_access;
mod controller_access;
mod custom_flags;
mod diagnostics;
mod discord_access;
mod environment_variables;
mod extensions;
mod fast_flags;
mod general;
mod health;
mod integration;
mod launch_wrapper;
mod mangohud;
mod mods;
mod network;
mod overlay;
mod privacy;
mod rosemary_options;
mod rosemary_runtime;
mod runtime;
mod session;
mod support;
mod theme_studio;
mod updates;
mod vr;
mod vr_access;

use crate::backend::{self, Handler, Shortcut};
use crate::components::file_dialog;
use crate::components::icon::{self, Symbol};
use crate::components::layout;
use crate::components::preferences::{
    MAXIMUM_CONTENT_WIDTH, caption, heading, page, page_in, searching,
};
use crate::components::scene_backdrop::Scene;
use crate::components::style::{self, Look};
use crate::components::theme_backdrop::chosen_scene;
use crate::quadra::Message;
use crate::state::{AppState, Client, Layout, QUADRA_PREFIX};
use crate::utils::is_running_in_flatpak;
use bound_rows::keep_named_choice_valid;
use custom_flags::CustomFlags;
use environment_variables::EnvironmentVariableRows;
use iced::widget::{
    button, column, container, responsive, row, scrollable, space, text, text_input,
};
use iced::{Element, Length, Task};
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

pub use custom_flags::{EXPORT_FILE_NAME, export_dialog, import_flags, save_exported};

pub const SEARCH_WIDTH: f32 = 200.0;
const TAB_SPACING: f32 = 4.0;
const TAB_HORIZONTAL_PADDING: f32 = 20.0;
const TAB_GLYPH_RATIO: f32 = 0.62;
const HEADER_INSET: f32 = 38.0;
const SEARCH_FIELD: &str = "settings-search";
const SCROLLER: &str = "settings-scroller";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    General,
    Mods,
    Vr,
    Overlay,
    Integration,
    Health,
    Backups,
    Extensions,
    Diagnostics,
    Advanced,
}

impl Tab {
    fn title(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Mods => "Mods",
            Self::Vr => "VR",
            Self::Overlay => "Overlay",
            Self::Integration => "Integration",
            Self::Health => "Health",
            Self::Backups => "Backups",
            Self::Extensions => "Extensions",
            Self::Diagnostics => "Diagnostics",
            Self::Advanced => "Advanced",
        }
    }

    fn is_shown(self, state: &AppState) -> bool {
        match self {
            Self::General => true,
            Self::Mods | Self::Vr => state.selected_client() == Client::Player,
            Self::Overlay => true,
            Self::Integration => !is_running_in_flatpak(),
            Self::Health => true,
            Self::Backups => true,
            Self::Extensions => true,
            Self::Diagnostics => true,
            Self::Advanced => state.advanced_settings_visible(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum SettingsMessage {
    ShowTab(Tab),
    DiscordPresenceToggled(bool),
    MangoHudToggled(bool),
    LaunchWrapperChanged(String),
    RefreshRateChanged(String),
    FastFlag(fast_flags::FastFlagMessage),
    CustomFlag(custom_flags::CustomFlagMessage),
    EnvironmentVariable(environment_variables::VariableMessage),
    PickRunner,
    RunnerPicked(Option<PathBuf>),
    ClearCache,
    Mods(mods::ModsPageMessage),
    Health(health::HealthMessage),
    Backups(backups::BackupsMessage),
    Extensions(extensions::ExtensionsMessage),
    ToggleShortcut(Shortcut),
    ToggleHandler(Handler, bool),
    Studio(theme_studio::StudioMessage),
    VrToggled(bool),
    ControllerAccessToggled(bool),
    ApplyTheme(appearance::ThemeSelection),
    ImportTheme,
    ThemeFilePicked(Option<PathBuf>),
    RemoveTheme(String),
    ImportFont,
    FontFilePicked(Option<PathBuf>),
    RemoveFont(String),
    AccentEdited(String),
    AnimationColorEdited(usize, String),
    ToggleAnimationColorPicker(usize),
    PickAnimationColor(usize, String),
    ResetBackgroundEffect,
    BackgroundProfileNameEdited(String),
    SaveBackgroundProfile,
    ApplyBackgroundProfile(String),
    BeginRenameBackgroundProfile(String),
    BackgroundRenameEdited(String),
    FinishRenameBackgroundProfile,
    CancelRenameBackgroundProfile,
    DuplicateBackgroundProfile(String),
    DeleteBackgroundProfile(String),
    ExportBackgroundProfiles,
    ExportBackgroundProfilesPicked(Option<PathBuf>),
    ImportBackgroundProfiles,
    ImportBackgroundProfilesPicked(Option<PathBuf>),
    ChooseLayout(Layout),
    Overlay(overlay::OverlayMessage),
    Diagnostics(diagnostics::DiagnosticsMessage),
    OverlaySyncTick,
    Search(String),
}

pub struct Settings {
    tab: Tab,
    search: String,
    custom_flags: CustomFlags,
    variables: EnvironmentVariableRows,
    fast_flags: fast_flags::FastFlagPage,
    invalid_refresh_rate: Option<String>,
    launch_wrapper_problem: Option<String>,
    cleared_cache_bytes: Rc<Cell<Option<u64>>>,
    mods: mods::ModsPage,
    backups: backups::BackupsPage,
    extensions: extensions::ExtensionsPage,
    added_shortcuts: Vec<Shortcut>,
    enabled_handlers: Vec<Handler>,
    butter_access_command: Option<String>,
    allows_controllers: bool,
    background_profile_name: String,
    open_color: Option<usize>,
    background_rename_id: Option<String>,
    background_rename_name: String,
    pub(super) studio: theme_studio::ThemeStudio,
    diagnostics: diagnostics::DiagnosticsPage,
    overlay: overlay::OverlayPage,
}

impl Settings {
    pub fn new(state: &AppState) -> Self {
        Self {
            tab: Tab::default(),
            search: String::new(),
            custom_flags: CustomFlags::from_state(state),
            variables: EnvironmentVariableRows::from_state(state),
            fast_flags: fast_flags::FastFlagPage::default(),
            invalid_refresh_rate: None,
            launch_wrapper_problem: backend::launch_wrapper_problem(&state.launch_wrapper()),
            cleared_cache_bytes: Rc::default(),
            mods: mods::ModsPage::default(),
            backups: backups::BackupsPage::default(),
            extensions: extensions::ExtensionsPage::default(),
            added_shortcuts: Vec::new(),
            enabled_handlers: Vec::new(),
            butter_access_command: backend::missing_butter_access(),
            allows_controllers: backend::controller_access_is_granted(),
            background_profile_name: String::new(),
            open_color: None,
            background_rename_id: None,
            background_rename_name: String::new(),
            studio: theme_studio::ThemeStudio::default(),
            diagnostics: diagnostics::DiagnosticsPage::default(),
            overlay: overlay::OverlayPage::default(),
        }
    }

    pub fn reload_custom_flags(&mut self, state: &AppState) {
        self.custom_flags = CustomFlags::from_state(state);
    }

    fn shown_tab(&self, state: &AppState) -> Tab {
        if self.tab.is_shown(state) {
            self.tab
        } else {
            Tab::General
        }
    }

    pub fn update(&mut self, state: &AppState, message: SettingsMessage) -> Task<Message> {
        match message {
            SettingsMessage::Search(query) => {
                self.search = query;
            }
            SettingsMessage::ShowTab(tab) => {
                self.search.clear();
                self.open_color = None;
                self.tab = tab;
                match tab {
                    Tab::Mods => backend::refresh_mods_report(state),
                    Tab::Integration => self.refresh_integration(),
                    Tab::Overlay => self.overlay.opened(state),
                    Tab::Vr => backend::refresh_vr_report(state),
                    Tab::Health => backend::refresh_health(state),
                    Tab::Backups => backend::refresh_backups(state),
                    Tab::Extensions => backend::refresh_extensions(state),
                    Tab::Diagnostics => self.diagnostics.opened(),
                    Tab::General | Tab::Advanced => {}
                }
            }
            SettingsMessage::DiscordPresenceToggled(on) => {
                state.set_discord_rich_presence(on);
                if let Some(dialog) = on.then(discord_access::dialog_if_needed).flatten() {
                    return Task::done(Message::Alert(dialog));
                }
            }
            SettingsMessage::MangoHudToggled(on) => {
                state.set_mangohud(on);
                if on && let Some(dialog) = mangohud::dialog_if_needed() {
                    return Task::done(Message::Alert(dialog));
                }
            }
            SettingsMessage::LaunchWrapperChanged(wrapper) => {
                self.launch_wrapper_problem = backend::launch_wrapper_problem(&wrapper);
                state.set_launch_wrapper(wrapper);
            }
            SettingsMessage::RefreshRateChanged(text) => {
                match rosemary_options::refresh_rate_from_text(&text) {
                    Some(rate) => {
                        self.invalid_refresh_rate = None;
                        state.set_refresh_rate(rate);
                    }
                    None => self.invalid_refresh_rate = Some(text),
                }
            }
            SettingsMessage::FastFlag(message) => self.fast_flags.update(state, message),
            SettingsMessage::CustomFlag(message) => {
                return self.custom_flags.update(state, message);
            }
            SettingsMessage::EnvironmentVariable(message) => {
                return self.variables.update(state, message);
            }
            SettingsMessage::PickRunner => {
                return file_dialog::pick_file("Choose a Rosemary runner", &[])
                    .map(|chosen| Message::Settings(SettingsMessage::RunnerPicked(chosen)));
            }
            SettingsMessage::RunnerPicked(chosen) => {
                if let Some(executable) = chosen {
                    backend::use_custom_runner(state, &executable);
                }
            }
            SettingsMessage::ApplyTheme(selection) => {
                selection.apply(state);
                self.studio.reload(state);
            }
            SettingsMessage::ImportTheme => {
                return file_dialog::pick_file("Choose a CSS theme", &["css"])
                    .map(|chosen| Message::Settings(SettingsMessage::ThemeFilePicked(chosen)));
            }
            SettingsMessage::ThemeFilePicked(chosen) => {
                if let Some(file) = chosen
                    && backend::import_theme(state, &file)
                {
                    self.studio.reload(state);
                }
            }
            SettingsMessage::RemoveTheme(name) => backend::remove_theme(state, &name),
            SettingsMessage::ImportFont => {
                return file_dialog::pick_file("Choose a font", &["ttf", "otf"])
                    .map(|chosen| Message::Settings(SettingsMessage::FontFilePicked(chosen)));
            }
            SettingsMessage::FontFilePicked(chosen) => {
                if let Some(file) = chosen {
                    backend::import_font(state, &file);
                }
            }
            SettingsMessage::RemoveFont(family) => backend::remove_font(state, &family),
            SettingsMessage::ChooseLayout(layout) => state.set_layout(layout),
            SettingsMessage::Studio(message) => return self.studio.update(state, message),
            SettingsMessage::Diagnostics(message) => {
                return self.diagnostics.update(state, message);
            }
            SettingsMessage::AccentEdited(text) => state.set_accent_color(text.trim()),
            SettingsMessage::Overlay(message) => {
                return self.overlay.update(state, message);
            }
            SettingsMessage::OverlaySyncTick => self.overlay.sync(),
            SettingsMessage::AnimationColorEdited(index, text) => {
                set_animation_color(state, index, &text);
            }
            SettingsMessage::ToggleAnimationColorPicker(index) => {
                self.open_color = (self.open_color != Some(index)).then_some(index);
            }
            SettingsMessage::PickAnimationColor(index, color) => {
                set_animation_color(state, index, &color);
                self.open_color = None;
            }
            SettingsMessage::ResetBackgroundEffect => state.reset_background_effect(),
            SettingsMessage::BackgroundProfileNameEdited(name) => {
                self.background_profile_name = name;
            }
            SettingsMessage::SaveBackgroundProfile => {
                let animation = chosen_scene(state)
                    .map(Scene::animation)
                    .unwrap_or_else(|| state.background_animation());
                if state.save_background_profile(&self.background_profile_name, animation) {
                    self.background_profile_name.clear();
                } else {
                    state.report_error(
                        "Quadra can keep 24 background presets. Delete one before saving another.",
                    );
                }
            }
            SettingsMessage::ApplyBackgroundProfile(id) => {
                if let Some(profile) = state.background_profiles().find(&id).cloned() {
                    state.apply_background_profile(&profile);
                }
            }
            SettingsMessage::BeginRenameBackgroundProfile(id) => {
                if let Some(profile) = state.background_profiles().find(&id) {
                    self.background_rename_name = profile.name.clone();
                    self.background_rename_id = Some(id);
                }
            }
            SettingsMessage::BackgroundRenameEdited(name) => {
                self.background_rename_name = name;
            }
            SettingsMessage::FinishRenameBackgroundProfile => {
                if let Some(id) = self.background_rename_id.take() {
                    let mut profiles = state.background_profiles();
                    profiles.rename(&id, &self.background_rename_name);
                    state.set_background_profiles(profiles);
                }
            }
            SettingsMessage::CancelRenameBackgroundProfile => {
                self.background_rename_id = None;
            }
            SettingsMessage::DuplicateBackgroundProfile(id) => {
                let mut profiles = state.background_profiles();
                if profiles.duplicate(&id).is_none() {
                    state.report_error(
                        "Quadra can keep 24 background presets. Delete one before adding another.",
                    );
                    return Task::none();
                }
                state.set_background_profiles(profiles);
            }
            SettingsMessage::DeleteBackgroundProfile(id) => {
                let mut profiles = state.background_profiles();
                profiles.remove(&id);
                state.set_background_profiles(profiles);
            }
            SettingsMessage::ExportBackgroundProfiles => {
                return file_dialog::save_file(
                    "Export background presets",
                    "quadra-backgrounds.json",
                )
                .map(|path| {
                    Message::Settings(SettingsMessage::ExportBackgroundProfilesPicked(path))
                });
            }
            SettingsMessage::ExportBackgroundProfilesPicked(path) => {
                if let Some(path) = path
                    && let Err(error) =
                        backend::export_background_profiles(&path, &state.background_profiles())
                {
                    state.report_error(&format!("Couldn't export background presets: {error}"));
                }
            }
            SettingsMessage::ImportBackgroundProfiles => {
                return file_dialog::pick_file("Import background presets", &["json"]).map(
                    |path| Message::Settings(SettingsMessage::ImportBackgroundProfilesPicked(path)),
                );
            }
            SettingsMessage::ImportBackgroundProfilesPicked(path) => {
                if let Some(path) = path {
                    match backend::import_background_profiles(&path) {
                        Ok(imported) => {
                            let mut profiles = state.background_profiles();
                            profiles.merge(imported);
                            state.set_background_profiles(profiles);
                        }
                        Err(error) => state
                            .report_error(&format!("Couldn't import background presets: {error}")),
                    }
                }
            }
            SettingsMessage::ClearCache => {
                let cleared = self.cleared_cache_bytes.clone();
                backend::clear_roblox_cache(state, move |freed| cleared.set(Some(freed)));
            }
            SettingsMessage::Mods(message) => return self.mods.update(state, message),
            SettingsMessage::Health(message) => return health::update(state, message),
            SettingsMessage::Backups(message) => {
                return backups::update(&mut self.backups, state, message);
            }
            SettingsMessage::Extensions(message) => {
                return extensions::update(&mut self.extensions, state, message);
            }
            SettingsMessage::ToggleShortcut(shortcut) => {
                if backend::has_shortcut(shortcut) {
                    backend::remove_shortcut(state, shortcut);
                } else {
                    backend::add_shortcut(state, shortcut);
                }
                self.refresh_integration();
            }
            SettingsMessage::VrToggled(on) => {
                state.set_vr(on);
                if let Some(dialog) = on.then(vr_access::dialog_if_needed).flatten() {
                    return Task::done(Message::Alert(dialog));
                }
            }
            SettingsMessage::ControllerAccessToggled(allow) => {
                self.allows_controllers = allow;
                if let Some(dialog) = controller_access::dialog_if_needed(allow) {
                    return Task::done(Message::Alert(dialog));
                }
            }
            SettingsMessage::ToggleHandler(handler, enabled) => {
                if enabled != backend::handler_is_enabled(handler) {
                    backend::set_handler_enabled(state, handler, enabled);
                }
                self.refresh_integration();
            }
        }
        Task::none()
    }

    fn refresh_integration(&mut self) {
        self.added_shortcuts = Shortcut::ALL
            .into_iter()
            .filter(|&shortcut| backend::has_shortcut(shortcut))
            .collect();
        self.enabled_handlers = Handler::ALL
            .into_iter()
            .filter(|&handler| backend::handler_is_enabled(handler))
            .collect();
    }

    pub fn view<'a>(&'a self, state: &AppState, look: Look) -> Element<'a, Message> {
        let state = state.clone();
        responsive(move |size| self.view_at(size.width, &state, look)).into()
    }

    fn view_at<'a>(&'a self, width: f32, state: &AppState, look: Look) -> Element<'a, Message> {
        let shown_tab = self.shown_tab(state);
        let is_searching = !self.search.trim().is_empty();
        let shown_tabs: Vec<Tab> = [
            Tab::General,
            Tab::Mods,
            Tab::Vr,
            Tab::Overlay,
            Tab::Integration,
            Tab::Health,
            Tab::Backups,
            Tab::Extensions,
            Tab::Diagnostics,
            Tab::Advanced,
        ]
        .into_iter()
        .filter(|tab| tab.is_shown(state))
        .collect();
        if state.layout() != Layout::Quadra {
            return self.layout_view_at(width, state, look, shown_tab, is_searching, &shown_tabs);
        }
        let available = (width.min(MAXIMUM_CONTENT_WIDTH) - HEADER_INSET).max(160.0);
        let rows = column(
            tab_rows(&shown_tabs, look, available)
                .iter()
                .map(|row_tabs| {
                    row(row_tabs.iter().map(|&tab| {
                        button(text(tab.title()).font(look.font).size(look.sized(13.0)))
                            .padding([5, 10])
                            .style(style::tab(look, tab == shown_tab && !is_searching))
                            .on_press(Message::Settings(SettingsMessage::ShowTab(tab)))
                            .into()
                    }))
                    .spacing(TAB_SPACING)
                    .into()
                }),
        )
        .spacing(TAB_SPACING);
        let tabs: Element<'a, Message> = container(rows).padding(3).style(style::card(look)).into();
        let search = text_input("Search settings", &self.search)
            .id(SEARCH_FIELD)
            .font(look.font)
            .size(look.sized(13.0))
            .padding([6, 12])
            .width(Length::Fixed(SEARCH_WIDTH))
            .style(style::input(look, true))
            .on_input(|query| Message::Settings(SettingsMessage::Search(query)));
        let header: Element<'a, Message> = column![
            tabs,
            row![space::horizontal(), search].align_y(iced::Alignment::Center),
        ]
        .spacing(8)
        .into();
        let header = container(
            container(header)
                .max_width(MAXIMUM_CONTENT_WIDTH)
                .padding(iced::padding::top(12).left(16).right(16)),
        )
        .center_x(Length::Fill);

        let sections = self.visible_sections(state, look, shown_tab, &shown_tabs, is_searching);

        column![
            header,
            scrollable(page(sections))
                .id(SCROLLER)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(style::scrollbar(look))
        ]
        .into()
    }
}

impl Settings {
    fn visible_sections<'a>(
        &'a self,
        state: &AppState,
        look: Look,
        shown_tab: Tab,
        shown_tabs: &[Tab],
        is_searching: bool,
    ) -> Vec<Element<'a, Message>> {
        if is_searching {
            let mut matches: Vec<Element<'a, Message>> = Vec::new();
            for &tab in shown_tabs {
                let (mut sections, found) =
                    searching(&self.search, || self.sections_of(tab, state, look));
                if found {
                    matches.push(heading(look, format!("In {}", tab.title())).into());
                    matches.append(&mut sections);
                }
            }
            if matches.is_empty() {
                matches.push(
                    container(caption(
                        look,
                        format!("No settings match “{}”", self.search.trim()),
                    ))
                    .center_x(Length::Fill)
                    .into(),
                );
            }
            matches
        } else {
            self.sections_of(shown_tab, state, look)
        }
    }

    fn layout_view_at<'a>(
        &'a self,
        width: f32,
        state: &AppState,
        look: Look,
        shown_tab: Tab,
        is_searching: bool,
        shown_tabs: &[Tab],
    ) -> Element<'a, Message> {
        let sections = self.visible_sections(state, look, shown_tab, shown_tabs, is_searching);

        let search = text_input("Search settings", &self.search)
            .id(SEARCH_FIELD)
            .font(look.font)
            .size(look.sized(13.0))
            .padding([6, 12])
            .width(Length::Fill)
            .style(style::input(look, true))
            .on_input(|query| Message::Settings(SettingsMessage::Search(query)));

        let navigation: Element<'a, Message> = if width >= 700.0 {
            let mut items = column![caption(look, "SETTINGS").size(look.sized(10.0))].spacing(3);
            for &tab in shown_tabs {
                let selected = tab == shown_tab && !is_searching;
                items = items.push(
                    button(
                        row![
                            text(tab.title()).font(look.font).size(look.sized(13.0)),
                            space::horizontal(),
                            selected.then(|| icon::tinted(Symbol::Check, look.selected_text())),
                        ]
                        .align_y(iced::Alignment::Center),
                    )
                    .padding([8, 10])
                    .width(Length::Fill)
                    .style(style::tab(look, selected))
                    .on_press(Message::Settings(SettingsMessage::ShowTab(tab))),
                );
            }
            container(items)
                .padding(8)
                .width(Length::Fixed(190.0))
                .style(style::card(look))
                .into()
        } else {
            let available = (width - 52.0).max(160.0);
            let tabs = column(
                tab_rows(shown_tabs, look, available)
                    .iter()
                    .map(|row_tabs| {
                        row(row_tabs.iter().map(|&tab| {
                            let selected = tab == shown_tab && !is_searching;
                            button(
                                row![
                                    text(tab.title()).font(look.font).size(look.sized(12.0)),
                                    selected.then(|| {
                                        icon::tinted(Symbol::Check, look.selected_text())
                                    }),
                                ]
                                .spacing(4)
                                .align_y(iced::Alignment::Center),
                            )
                            .padding([5, 9])
                            .style(style::tab(look, selected))
                            .on_press(Message::Settings(SettingsMessage::ShowTab(tab)))
                            .into()
                        }))
                        .spacing(TAB_SPACING)
                        .into()
                    }),
            )
            .spacing(TAB_SPACING);
            container(tabs)
                .padding(3)
                .width(Length::Fill)
                .style(style::card(look))
                .into()
        };

        let content = scrollable(page_in(layout::content_width(state.layout()), sections))
            .id(SCROLLER)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(style::scrollbar(look));

        if width >= 700.0 {
            column![
                container(search)
                    .padding(iced::padding::top(12).left(16).right(16))
                    .max_width(layout::content_width(state.layout())),
                row![navigation, content]
                    .spacing(14)
                    .padding(iced::padding::right(16)),
            ]
            .into()
        } else {
            column![
                container(navigation).padding(iced::padding::top(8).left(10).right(10)),
                container(search).padding(iced::padding::top(8).left(16).right(16)),
                content,
            ]
            .into()
        }
    }

    fn sections_of<'a>(
        &'a self,
        tab: Tab,
        state: &AppState,
        look: Look,
    ) -> Vec<Element<'a, Message>> {
        match tab {
            Tab::General => general::general_section(self, state, look),
            Tab::Mods => mods::mods_section(self, state, look),
            Tab::Vr => vr::vr_section(state, look),
            Tab::Overlay => self.overlay.sections(state, look),
            Tab::Integration => integration::integration_section(self, look),
            Tab::Health => health::health_section(state, look),
            Tab::Backups => backups::backups_section(&self.backups, state, look),
            Tab::Extensions => extensions::extensions_section(state, look),
            Tab::Diagnostics => diagnostics::diagnostics_section(&self.diagnostics, state, look),
            Tab::Advanced => advanced::advanced_section(self, state, look),
        }
    }
}

impl Settings {
    pub fn overlay_tab_open(&self) -> bool {
        self.tab == Tab::Overlay
    }
}

pub fn keep_choices_valid(state: &AppState) {
    keep_named_choice_valid(
        state,
        "available-runners",
        AppState::available_runners,
        AppState::runner,
        |state, runner| state.set_runner(runner),
    );
    keep_named_choice_valid(
        state,
        "available-prefixes",
        AppState::available_prefixes,
        AppState::prefix,
        |state, prefix| state.set_prefix(prefix),
    );
}

fn set_animation_color(state: &AppState, index: usize, text: &str) {
    let mut colors = state.animation_colors();
    if colors.len() <= index {
        colors.resize(index + 1, String::new());
    }
    colors[index] = text.trim().to_owned();
    while colors.last().is_some_and(String::is_empty) {
        colors.pop();
    }
    state.set_effect_colors(colors);
}

fn is_quadra_prefix(state: &AppState) -> bool {
    state.prefix() == QUADRA_PREFIX
}

fn tab_width(tab: Tab, look: Look) -> f32 {
    let size = look.sized(13.0);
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

    fn all_tabs() -> Vec<Tab> {
        vec![
            Tab::General,
            Tab::Mods,
            Tab::Vr,
            Tab::Overlay,
            Tab::Integration,
            Tab::Health,
            Tab::Backups,
            Tab::Extensions,
            Tab::Diagnostics,
            Tab::Advanced,
        ]
    }

    #[test]
    fn tab_strip_wraps_instead_of_clipping_at_360_px() {
        let look = Look::for_theme(Theme::GridDark);
        let available = 360.0 - HEADER_INSET;
        let rows = tab_rows(&all_tabs(), look, available);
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
        assert_eq!(seen, all_tabs());
    }

    #[test]
    fn tab_strip_wraps_within_the_settings_content_width() {
        let look = Look::for_theme(Theme::GridDark);
        let available = (MAXIMUM_CONTENT_WIDTH - HEADER_INSET).max(160.0);
        let rows = tab_rows(&all_tabs(), look, available);
        assert!(rows.len() > 1, "ten tabs cannot fit the content width");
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
        assert_eq!(seen, all_tabs());
    }

    #[test]
    fn every_settings_tab_builds_in_every_layout_and_width() {
        let state = AppState::default();
        let look = Look::for_theme(Theme::GridDark);
        let mut settings = Settings::new(&state);
        for tab in all_tabs() {
            settings.tab = tab;
            for layout in Layout::ALL {
                state.set_layout(layout);
                for width in [360.0, 800.0, 1100.0] {
                    let _ = settings.view_at(width, &state, look);
                }
            }
        }
    }
}
