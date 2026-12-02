mod background;
mod choice;
mod client;
mod compatibility;
mod environment_variables;
mod fast_flag_configs;
mod fast_flags;
mod graphics;
mod launch_mode;
mod layout;
mod mods;
mod regions;
mod rosemary_options;
mod server_history;

pub use background::{
    BACKGROUND_DENSITIES, BACKGROUND_DENSITY_STEP, BACKGROUND_EFFECT_DIMMING_STEP,
    BACKGROUND_EFFECT_DIMMINGS, BACKGROUND_INTENSITIES, BACKGROUND_INTENSITY_STEP,
    BACKGROUND_SPEED_STEP, BACKGROUND_SPEEDS, BackgroundProfile, BackgroundProfiles,
    BackgroundQuality, BackgroundSettings, DEFAULT_BACKGROUND_DENSITY,
    DEFAULT_BACKGROUND_EFFECT_DIMMING, DEFAULT_BACKGROUND_INTENSITY, DEFAULT_BACKGROUND_SPEED,
    MAX_BACKGROUND_PROFILES,
};
pub use choice::Choice;
pub use client::Client;
pub use compatibility::{
    CompatibilityEntry, CompatibilityGroup, CompatibilityOverview, CompatibilityReport,
    CompatibilityReports, ErrorCategory, HostProfile, LaunchOutcome, SessionLength,
};
pub use environment_variables::{EnvironmentVariable, EnvironmentVariables};
pub use fast_flag_configs::{Difference, FastFlagConfigs, GameFlags, change_summary, differences};
pub use fast_flags::{FastFlagValue, FastFlags};
pub use graphics::{Availability, GraphicsBackend, GraphicsCapabilities, GraphicsReport};
pub use launch_mode::LaunchMode;
pub use layout::Layout;
pub use mods::{CursorStyle, DeathSound, FontStyle, ModGame, ModLibrary, ModProfile};
pub use regions::{Region, Regions, country_and_city_of};
pub use rosemary_options::{CommandKey, PresentationMode, Renderer, SwapInterval, TitleBar};
pub use server_history::{JoinedServer, PlayedGame, ServerHistory};

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::io::ErrorKind;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::backend::{
    BackupEntry, ExtensionsReport, HealthReport, ModReport, VrProfiles, VrReport,
};
use crate::components::imported_theme::ImportedTheme;
use crate::main_loop::{self, Source};
use crate::utils::config_directory;
use serde::{Deserialize, Serialize};

pub const USE_MONITOR_REFRESH_RATE: u32 = 0;
pub const DEFAULT_VR_RENDER_SCALE: u32 = 70;
pub const VR_RENDER_SCALE_RANGE: RangeInclusive<u32> = 40..=150;
pub const QUADRA_RUNNER: &str = "Quadra";
pub const QUADRA_PREFIX: &str = "Quadra";
pub const ROSEMARY_DEFAULT_PREFIX: &str = "Rosemary default";

const SAVE_DELAY_AFTER_LAST_CHANGE: Duration = Duration::from_millis(500);
const SAVED_PROPERTIES: &[&str] = &[
    "launch-mode",
    "run-in-background",
    "discord-rich-presence",
    "runner",
    "custom-runner-path",
    "prefix",
    "renderer",
    "mangohud",
    "refresh-rate",
    "presentation-mode",
    "opengl-swap-interval",
    "title-bar",
    "show-menu-bar",
    "layout",
    "command-key",
    "ctrl-for-edit-shortcuts",
    "plain-ctrl-click",
    "environment-variables",
    "launch-wrapper",
    "fast-flags",
    "fast-flag-configs",
    "preferred-region",
    "vr",
    "vr-mirror",
    "vr-render-scale",
    "vr-zink",
    "vr-profiles",
    "vr-auto-setup",
    "death-sound",
    "custom-death-sound",
    "old-character-sounds",
    "cursor-style",
    "custom-cursor",
    "custom-font",
    "font-style",
    "custom-mods",
    "mod-library",
    "hide-launcher-while-playing",
    "open-after-exit",
    "show-playtime",
    "playtime-seconds",
    "notify-server-location",
    "cpu-core-limit",
    "video-memory-mb",
    "block-telemetry",
    "compatibility-opt-in",
    "web-window",
    "theme",
    "imported-theme",
    "background-animation",
    "animation-colors",
    "background-colors",
    "animations",
    "background-speed",
    "background-intensity",
    "background-density",
    "background-quality",
    "background-effect-dimming",
    "background-profiles",
    "cursor-effect",
    "cursor-effect-size",
    "grid-bulge",
    "background-picture",
    "background-dimming",
    "ui-font",
    "text-size",
    "accent-color",
    "advanced-settings-visible",
    "system-title-bar",
];
const PROPERTIES_THAT_DECIDE_CAN_PLAY: [&str; 4] = [
    "roblox-installed",
    "studio-installed",
    "rosemary-installed",
    "runner",
];

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[serde(rename = "grid-light")]
    GridLight,
    #[default]
    #[serde(rename = "grid-dark", alias = "grid")]
    GridDark,
    Monochrome,
    Aurora,
    Ember,
    Paper,
    Phosphor,
    Prism,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
enum SavedTheme {
    FollowsSystem(FollowsSystem),
    Chosen(Theme),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum FollowsSystem {
    #[serde(alias = "adwaita")]
    System,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BackgroundAnimation {
    #[default]
    ThemeDefault,
    None,
    Aurora,
    Embers,
    Leaves,
    Scanlines,
    Waves,
    Fireflies,
    Bokeh,
    Warp,
    Rain,
    Lava,
    Silk,
    Snow,
    Petals,
    Horizon,
    Lines,
    Facets,
}

impl Choice for BackgroundAnimation {
    const ALL: &'static [Self] = &[
        Self::ThemeDefault,
        Self::None,
        Self::Aurora,
        Self::Embers,
        Self::Leaves,
        Self::Scanlines,
        Self::Waves,
        Self::Fireflies,
        Self::Bokeh,
        Self::Warp,
        Self::Rain,
        Self::Lava,
        Self::Silk,
        Self::Snow,
        Self::Petals,
        Self::Horizon,
        Self::Lines,
        Self::Facets,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::ThemeDefault => "Theme's own",
            Self::None => "None",
            Self::Aurora => "Aurora",
            Self::Embers => "Embers",
            Self::Leaves => "Leaves",
            Self::Scanlines => "Scanlines",
            Self::Waves => "Waves",
            Self::Fireflies => "Fireflies",
            Self::Bokeh => "Bokeh",
            Self::Warp => "Warp",
            Self::Rain => "Rain",
            Self::Lava => "Lava",
            Self::Silk => "Silk",
            Self::Snow => "Snow",
            Self::Petals => "Petals",
            Self::Horizon => "Horizon",
            Self::Lines => "Lines",
            Self::Facets => "Facets",
        }
    }
}

impl BackgroundAnimation {
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|animation| animation.label().eq_ignore_ascii_case(name))
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::ThemeDefault => "theme-default",
            Self::None => "none",
            Self::Aurora => "aurora",
            Self::Embers => "embers",
            Self::Leaves => "leaves",
            Self::Scanlines => "scanlines",
            Self::Waves => "waves",
            Self::Fireflies => "fireflies",
            Self::Bokeh => "bokeh",
            Self::Warp => "warp",
            Self::Rain => "rain",
            Self::Lava => "lava",
            Self::Silk => "silk",
            Self::Snow => "snow",
            Self::Petals => "petals",
            Self::Horizon => "horizon",
            Self::Lines => "lines",
            Self::Facets => "facets",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Animations {
    #[default]
    Full,
    Reduced,
    Off,
}

impl Choice for Animations {
    const ALL: &'static [Self] = &[Self::Full, Self::Reduced, Self::Off];

    fn label(self) -> &'static str {
        match self {
            Self::Full => "Full",
            Self::Reduced => "Reduced",
            Self::Off => "Off",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CursorEffect {
    #[default]
    None,
    Glow,
    Spotlight,
    Ring,
    Ripples,
    Trail,
}

impl Choice for CursorEffect {
    const ALL: &'static [Self] = &[
        Self::None,
        Self::Glow,
        Self::Spotlight,
        Self::Ring,
        Self::Ripples,
        Self::Trail,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Glow => "Glow",
            Self::Spotlight => "Spotlight",
            Self::Ring => "Ring",
            Self::Ripples => "Ripples",
            Self::Trail => "Trail",
        }
    }
}

pub const CURSOR_EFFECT_SIZES: RangeInclusive<u32> = 40..=200;
pub const CURSOR_EFFECT_SIZE_STEP: u32 = 10;
const DEFAULT_CURSOR_EFFECT_SIZE: u32 = 100;

pub const TEXT_SIZES: RangeInclusive<u32> = 80..=150;
pub const TEXT_SIZE_STEP: u32 = 10;
const DEFAULT_TEXT_SIZE: u32 = 100;
pub const BACKGROUND_DIMMINGS: RangeInclusive<u32> = 0..=80;
pub const BACKGROUND_DIMMING_STEP: u32 = 5;
const DEFAULT_BACKGROUND_DIMMING: u32 = 35;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Picker {
    #[default]
    None,
    Animation,
    AppFont,
    GameFont,
    Cursor,
}

#[derive(Debug, Clone)]
pub struct ImportedFont {
    pub family: String,
    pub weight: u16,
    pub file: PathBuf,
    pub bytes: Arc<[u8]>,
}

#[derive(Debug, Clone, Default)]
pub struct ImportedFonts(pub Rc<Vec<ImportedFont>>);

#[derive(Debug, Clone, Default)]
pub struct BackgroundImage(pub Option<iced::widget::image::Handle>);

#[derive(Debug, Clone, Default)]
pub struct ImportedThemes(pub Rc<Vec<ImportedTheme>>);

impl ImportedThemes {
    pub fn named(&self, name: &str) -> Option<&ImportedTheme> {
        self.0.iter().find(|theme| theme.name == name)
    }
}

impl Choice for Theme {
    const ALL: &'static [Self] = &[
        Self::GridLight,
        Self::GridDark,
        Self::Monochrome,
        Self::Aurora,
        Self::Ember,
        Self::Paper,
        Self::Phosphor,
        Self::Prism,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::GridLight => "Grid Light",
            Self::GridDark => "Grid Dark",
            Self::Monochrome => "Monochrome",
            Self::Aurora => "Aurora",
            Self::Ember => "Ember",
            Self::Paper => "Paper",
            Self::Phosphor => "Phosphor",
            Self::Prism => "Prism",
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct SavedSettings {
    launch_mode: LaunchMode,
    run_in_background: bool,
    discord_rich_presence: bool,
    runner: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    custom_runner_path: String,
    prefix: String,
    #[serde(rename = "force_opengl", skip_serializing)]
    legacy_force_opengl: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    renderer: Option<Renderer>,
    mangohud: bool,
    refresh_rate: u32,
    presentation_mode: PresentationMode,
    opengl_swap_interval: SwapInterval,
    title_bar: TitleBar,
    show_menu_bar: bool,
    command_key: CommandKey,
    #[serde(rename = "ctrl_edit_shortcuts")]
    ctrl_for_edit_shortcuts: bool,
    plain_ctrl_click: bool,
    opened_before: bool,
    environment_variables: EnvironmentVariables,
    #[serde(skip_serializing_if = "String::is_empty")]
    launch_wrapper: String,
    fast_flags: FastFlags,
    fast_flag_configs: FastFlagConfigs,
    #[serde(skip_serializing_if = "String::is_empty")]
    preferred_region: String,
    vr: bool,
    vr_mirror: bool,
    vr_render_scale: u32,
    vr_zink: bool,
    vr_profiles: VrProfiles,
    vr_auto_setup: bool,
    death_sound: DeathSound,
    #[serde(skip_serializing_if = "String::is_empty")]
    custom_death_sound: String,
    old_character_sounds: bool,
    cursor_style: CursorStyle,
    #[serde(skip_serializing_if = "String::is_empty")]
    custom_cursor: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    custom_font: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    font_style: Option<FontStyle>,
    custom_mods: bool,
    mod_library: ModLibrary,
    hide_launcher_while_playing: bool,
    open_after_exit: bool,
    show_playtime: bool,
    playtime_seconds: u64,
    notify_server_location: bool,
    cpu_core_limit: u32,
    video_memory_mb: u32,
    block_telemetry: bool,
    compatibility_opt_in: bool,
    web_window: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    theme: Option<SavedTheme>,
    #[serde(skip_serializing_if = "String::is_empty")]
    imported_theme: String,
    background_animation: BackgroundAnimation,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    animation_colors: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    background_colors: BTreeMap<String, Vec<String>>,
    animations: Animations,
    background_speed: u32,
    background_intensity: u32,
    background_density: u32,
    background_quality: BackgroundQuality,
    background_effect_dimming: u32,
    #[serde(default)]
    background_profiles: BackgroundProfiles,
    #[serde(rename = "cursor_glow", skip_serializing)]
    legacy_cursor_glow: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cursor_effect: Option<CursorEffect>,
    cursor_effect_size: u32,
    grid_bulge: bool,
    background_picture: String,
    background_dimming: u32,
    #[serde(skip_serializing_if = "String::is_empty")]
    ui_font: String,
    text_size: u32,
    #[serde(skip_serializing_if = "String::is_empty")]
    accent_color: String,
    advanced_settings_visible: bool,
    system_title_bar: bool,
    layout: Layout,
}

impl Default for SavedSettings {
    fn default() -> Self {
        Self {
            launch_mode: LaunchMode::default(),
            run_in_background: false,
            discord_rich_presence: false,
            runner: QUADRA_RUNNER.to_owned(),
            custom_runner_path: String::new(),
            prefix: QUADRA_PREFIX.to_owned(),
            legacy_force_opengl: false,
            renderer: None,
            mangohud: false,
            refresh_rate: USE_MONITOR_REFRESH_RATE,
            presentation_mode: PresentationMode::default(),
            opengl_swap_interval: SwapInterval::default(),
            title_bar: TitleBar::default(),
            show_menu_bar: true,
            command_key: CommandKey::default(),
            ctrl_for_edit_shortcuts: true,
            plain_ctrl_click: true,
            opened_before: false,
            environment_variables: EnvironmentVariables::default(),
            launch_wrapper: String::new(),
            fast_flags: FastFlags::default(),
            fast_flag_configs: FastFlagConfigs::default(),
            preferred_region: String::new(),
            vr: false,
            vr_mirror: true,
            vr_render_scale: DEFAULT_VR_RENDER_SCALE,
            vr_zink: false,
            vr_profiles: VrProfiles::default(),
            vr_auto_setup: true,
            death_sound: DeathSound::default(),
            custom_death_sound: String::new(),
            old_character_sounds: false,
            cursor_style: CursorStyle::default(),
            custom_cursor: String::new(),
            custom_font: String::new(),
            font_style: None,
            custom_mods: true,
            mod_library: ModLibrary::default(),
            hide_launcher_while_playing: false,
            open_after_exit: false,
            show_playtime: true,
            playtime_seconds: 0,
            notify_server_location: false,
            cpu_core_limit: 0,
            video_memory_mb: 0,
            block_telemetry: false,
            compatibility_opt_in: false,
            web_window: false,
            theme: None,
            imported_theme: String::new(),
            background_animation: BackgroundAnimation::default(),
            animation_colors: Vec::new(),
            background_colors: BTreeMap::new(),
            animations: Animations::default(),
            background_speed: DEFAULT_BACKGROUND_SPEED,
            background_intensity: DEFAULT_BACKGROUND_INTENSITY,
            background_density: DEFAULT_BACKGROUND_DENSITY,
            background_quality: BackgroundQuality::default(),
            background_effect_dimming: DEFAULT_BACKGROUND_EFFECT_DIMMING,
            background_profiles: BackgroundProfiles::default(),
            legacy_cursor_glow: None,
            cursor_effect: None,
            cursor_effect_size: DEFAULT_CURSOR_EFFECT_SIZE,
            grid_bulge: false,
            background_picture: String::new(),
            background_dimming: DEFAULT_BACKGROUND_DIMMING,
            ui_font: String::new(),
            text_size: DEFAULT_TEXT_SIZE,
            accent_color: String::new(),
            advanced_settings_visible: false,
            system_title_bar: false,
            layout: Layout::default(),
        }
    }
}

impl SavedSettings {
    fn chosen_font_style(&self) -> FontStyle {
        match self.font_style {
            Some(style) => style,
            None if self.custom_font.is_empty() => FontStyle::Stock,
            None => FontStyle::Custom,
        }
    }

    fn chosen_cursor_effect(&self) -> CursorEffect {
        match (self.cursor_effect, self.legacy_cursor_glow) {
            (Some(effect), _) => effect,
            (None, Some(true)) => CursorEffect::Glow,
            (None, _) => CursorEffect::default(),
        }
    }

    fn chosen_renderer(&self) -> Renderer {
        match self.renderer {
            Some(renderer) => renderer,
            None if self.legacy_force_opengl => Renderer::OpenGl,
            None if self.vr_zink => Renderer::Automatic,
            None => Renderer::default(),
        }
    }
}

macro_rules! properties {
    ($($getter:ident $setter:ident: $value:ty = $name:literal,)*) => {
        #[derive(Default)]
        struct Properties {
            $($getter: RefCell<$value>,)*
        }

        impl AppState {
            $(
                pub fn $getter(&self) -> $value {
                    self.0.properties.$getter.borrow().clone()
                }

                pub fn $setter(&self, value: impl Into<$value>) {
                    self.0.properties.$getter.replace(value.into());
                    self.notify($name);
                }
            )*
        }
    };
}

properties! {
    launch_mode set_launch_mode: LaunchMode = "launch-mode",
    run_in_background set_run_in_background: bool = "run-in-background",
    discord_rich_presence set_discord_rich_presence: bool = "discord-rich-presence",
    runner set_runner: String = "runner",
    custom_runner_path set_custom_runner_path: String = "custom-runner-path",
    available_runners set_available_runners: Vec<String> = "available-runners",
    prefix set_prefix: String = "prefix",
    available_prefixes set_available_prefixes: Vec<String> = "available-prefixes",
    darwin_base_installed set_darwin_base_installed: bool = "darwin-base-installed",
    newer_darwin_base set_newer_darwin_base: String = "newer-darwin-base",
    newer_quadra_rosemary set_newer_quadra_rosemary: String = "newer-quadra-rosemary",
    renderer set_renderer: Renderer = "renderer",
    mangohud set_mangohud: bool = "mangohud",
    refresh_rate set_refresh_rate: u32 = "refresh-rate",
    presentation_mode set_presentation_mode: PresentationMode = "presentation-mode",
    opengl_swap_interval set_opengl_swap_interval: SwapInterval = "opengl-swap-interval",
    title_bar set_title_bar: TitleBar = "title-bar",
    show_menu_bar set_show_menu_bar: bool = "show-menu-bar",
    command_key set_command_key: CommandKey = "command-key",
    ctrl_for_edit_shortcuts set_ctrl_for_edit_shortcuts: bool = "ctrl-for-edit-shortcuts",
    plain_ctrl_click set_plain_ctrl_click: bool = "plain-ctrl-click",
    environment_variables set_environment_variables: EnvironmentVariables = "environment-variables",
    launch_wrapper set_launch_wrapper: String = "launch-wrapper",
    fast_flags set_fast_flags: FastFlags = "fast-flags",
    fast_flag_configs set_fast_flag_configs: FastFlagConfigs = "fast-flag-configs",
    preferred_region set_preferred_region: String = "preferred-region",
    regions set_regions: Regions = "regions",
    server_history set_server_history: ServerHistory = "server-history",
    vr set_vr: bool = "vr",
    vr_mirror set_vr_mirror: bool = "vr-mirror",
    vr_render_scale set_vr_render_scale: u32 = "vr-render-scale",
    vr_zink set_vr_zink: bool = "vr-zink",
    vr_profiles set_vr_profiles: VrProfiles = "vr-profiles",
    vr_auto_setup set_vr_auto_setup: bool = "vr-auto-setup",
    vr_last_failure set_vr_last_failure: String = "vr-last-failure",
    vr_report set_vr_report: VrReport = "vr-report",
    vr_testing set_vr_testing: String = "vr-testing",
    detected_graphics_capabilities set_detected_graphics_capabilities: GraphicsCapabilities = "detected-graphics-capabilities",
    graphics_report set_graphics_report: GraphicsReport = "graphics-report",
    last_vr_graphics_report set_last_vr_graphics_report: GraphicsReport = "last-vr-graphics-report",
    death_sound set_death_sound: DeathSound = "death-sound",
    custom_death_sound set_custom_death_sound: String = "custom-death-sound",
    old_character_sounds set_old_character_sounds: bool = "old-character-sounds",
    cursor_style set_cursor_style: CursorStyle = "cursor-style",
    custom_cursor set_custom_cursor: String = "custom-cursor",
    custom_font set_custom_font: String = "custom-font",
    font_style set_font_style: FontStyle = "font-style",
    custom_mods set_custom_mods: bool = "custom-mods",
    mod_library set_mod_library: ModLibrary = "mod-library",
    mods_report set_mods_report: ModReport = "mods-report",
    health_report set_health_report: HealthReport = "health-report",
    health_note set_health_note: String = "health-note",
    backups set_backups: Vec<BackupEntry> = "backups",
    backup_note set_backup_note: String = "backup-note",
    extensions set_extensions: ExtensionsReport = "extensions-report",
    extensions_note set_extensions_note: String = "extensions-note",
    hide_launcher_while_playing set_hide_launcher_while_playing: bool = "hide-launcher-while-playing",
    open_after_exit set_open_after_exit: bool = "open-after-exit",
    show_playtime set_show_playtime: bool = "show-playtime",
    playtime_seconds set_playtime_seconds: u64 = "playtime-seconds",
    notify_server_location set_notify_server_location: bool = "notify-server-location",
    cpu_core_limit set_cpu_core_limit: u32 = "cpu-core-limit",
    video_memory_mb set_video_memory_mb: u32 = "video-memory-mb",
    web_window set_web_window: bool = "web-window",
    signed_in set_signed_in: bool = "signed-in",
    block_telemetry set_block_telemetry: bool = "block-telemetry",
    compatibility_opt_in set_compatibility_opt_in: bool = "compatibility-opt-in",
    compatibility_reports set_compatibility_reports: CompatibilityReports = "compatibility-reports",
    compatibility_host set_compatibility_host: HostProfile = "compatibility-host",
    compatibility_status set_compatibility_status: String = "compatibility-status",
    compatibility_community set_compatibility_community: Option<CompatibilityOverview> = "compatibility-community",
    compatibility_community_status set_compatibility_community_status: String = "compatibility-community-status",
    layout set_layout: Layout = "layout",
    advanced_settings_visible set_advanced_settings_visible: bool = "advanced-settings-visible",
    available_update set_available_update: String = "available-update",
    update_status set_update_status: String = "update-status",
    vr_status set_vr_status: String = "vr-status",
    first_launch set_first_launch: bool = "first-launch",
    roblox_version set_roblox_version: String = "roblox-version",
    studio_version set_studio_version: String = "studio-version",
    selected_client set_selected_client: Client = "selected-client",
    running_client set_running_client: Client = "running-client",
    busy set_busy: bool = "busy",
    task_description set_task_description: String = "task-description",
    task_progress set_task_progress: f64 = "task-progress",
    error_message set_error_message: String = "error-message",
    running set_running: bool = "running",
    roblox_graphics_started set_roblox_graphics_started: bool = "roblox-graphics-started",
    stopping set_stopping: bool = "stopping",
    roblox_installed set_roblox_installed: bool = "roblox-installed",
    studio_installed set_studio_installed: bool = "studio-installed",
    rosemary_installed set_rosemary_installed: bool = "rosemary-installed",
    can_play set_can_play: bool = "can-play",
    can_open_studio set_can_open_studio: bool = "can-open-studio",
    theme set_theme: Theme = "theme",
    theme_follows_system set_theme_follows_system: bool = "theme-follows-system",
    imported_theme set_imported_theme: String = "imported-theme",
    imported_themes set_imported_themes: ImportedThemes = "imported-themes",
    background_animation set_background_animation: BackgroundAnimation = "background-animation",
    animation_colors set_animation_colors: Vec<String> = "animation-colors",
    background_colors set_background_colors: BTreeMap<String, Vec<String>> = "background-colors",
    animations set_animations: Animations = "animations",
    background_speed set_background_speed: u32 = "background-speed",
    background_intensity set_background_intensity: u32 = "background-intensity",
    background_density set_background_density: u32 = "background-density",
    background_quality set_background_quality: BackgroundQuality = "background-quality",
    background_effect_dimming set_background_effect_dimming: u32 = "background-effect-dimming",
    background_profiles set_background_profiles: BackgroundProfiles = "background-profiles",
    cursor_effect set_cursor_effect: CursorEffect = "cursor-effect",
    cursor_effect_size set_cursor_effect_size: u32 = "cursor-effect-size",
    grid_bulge set_grid_bulge: bool = "grid-bulge",
    background_picture set_background_picture: String = "background-picture",
    background_dimming set_background_dimming: u32 = "background-dimming",
    background_image set_background_image: BackgroundImage = "background-image",
    open_picker set_open_picker: Picker = "open-picker",
    ui_font set_ui_font: String = "ui-font",
    text_size set_text_size: u32 = "text-size",
    accent_color set_accent_color: String = "accent-color",
    imported_fonts set_imported_fonts: ImportedFonts = "imported-fonts",
    system_reduces_motion set_system_reduces_motion: bool = "system-reduces-motion",
    system_prefers_dark set_system_prefers_dark: bool = "system-prefers-dark",
    window_button_layout set_window_button_layout: String = "window-button-layout",
    system_title_bar set_system_title_bar: bool = "system-title-bar",
}

impl AppState {
    pub fn background_settings(&self) -> BackgroundSettings {
        BackgroundSettings {
            speed: self.background_speed(),
            intensity: self.background_intensity(),
            density: self.background_density(),
            quality: self.background_quality(),
            dimming: self.background_effect_dimming(),
        }
    }

    pub fn animation_colors_for(&self, animation: BackgroundAnimation) -> Vec<String> {
        self.background_colors()
            .get(animation.key())
            .cloned()
            .unwrap_or_default()
    }

    pub fn set_effect_colors(&self, colors: Vec<String>) {
        let colors = background::normalized_colors(colors);
        let animation = self.background_animation();
        let mut palettes = self.background_colors();
        if colors.is_empty() {
            palettes.remove(animation.key());
        } else {
            palettes.insert(animation.key().to_owned(), colors.clone());
        }
        self.set_background_colors(palettes);
        self.set_animation_colors(colors);
    }

    fn load_animation_colors(&self) {
        let colors = self.animation_colors_for(self.background_animation());
        if self.animation_colors() != colors {
            self.set_animation_colors(colors);
        }
    }

    pub fn save_background_profile(&self, name: &str, animation: BackgroundAnimation) -> bool {
        let mut profile = BackgroundProfile::new(name, animation);
        profile.colors = self.animation_colors();
        profile.speed = self.background_speed();
        profile.intensity = self.background_intensity();
        profile.density = self.background_density();
        profile.quality = self.background_quality();
        profile.dimming = self.background_effect_dimming();

        let mut profiles = self.background_profiles();
        let added = profiles.add(profile).is_some();
        if added {
            self.set_background_profiles(profiles);
        }
        added
    }

    pub fn apply_background_profile(&self, profile: &BackgroundProfile) {
        let profile = profile.clone().clamped();
        self.set_background_animation(profile.animation);
        self.set_effect_colors(profile.colors);
        self.set_background_speed(profile.speed);
        self.set_background_intensity(profile.intensity);
        self.set_background_density(profile.density);
        self.set_background_quality(profile.quality);
        self.set_background_effect_dimming(profile.dimming);
    }

    pub fn reset_background_effect(&self) {
        self.set_effect_colors(Vec::new());
        self.set_background_speed(DEFAULT_BACKGROUND_SPEED);
        self.set_background_intensity(DEFAULT_BACKGROUND_INTENSITY);
        self.set_background_density(DEFAULT_BACKGROUND_DENSITY);
        self.set_background_quality(BackgroundQuality::default());
        self.set_background_effect_dimming(DEFAULT_BACKGROUND_EFFECT_DIMMING);
    }
}

pub type HandlerId = u64;

type PropertyHandler = Rc<dyn Fn(&AppState)>;
type LogHandler = Rc<dyn Fn(&AppState, LogChange<'_>)>;

#[derive(Clone, Copy)]
pub enum LogChange<'a> {
    Cleared,
    Appended(&'a str),
}

#[derive(Default)]
struct Handlers {
    next_id: HandlerId,
    property: Vec<(HandlerId, &'static str, PropertyHandler)>,
    log: Vec<(HandlerId, LogHandler)>,
}

impl Handlers {
    fn next_id(&mut self) -> HandlerId {
        self.next_id += 1;
        self.next_id
    }
}

#[derive(Default)]
struct Inner {
    properties: Properties,
    handlers: RefCell<Handlers>,
    pending_save: RefCell<Option<Source>>,
    log: RefCell<String>,
}

#[derive(Clone, Default)]
pub struct AppState(Rc<Inner>);

impl AppState {
    pub fn motion(&self) -> Animations {
        match self.animations() {
            Animations::Full if self.system_reduces_motion() => Animations::Reduced,
            chosen => chosen,
        }
    }

    pub fn load() -> Self {
        let LoadedSettings {
            settings,
            file_existed,
            problem,
            save_repaired_settings,
        } = read_saved_settings();
        let renderer = settings.chosen_renderer();
        let cursor_effect = settings.chosen_cursor_effect();
        let font_style = settings.chosen_font_style();

        let state = Self::default();
        let first_launch = !file_existed && !settings.opened_before;
        let properties = &state.0.properties;
        properties.launch_mode.replace(settings.launch_mode);
        properties
            .run_in_background
            .replace(settings.run_in_background);
        properties
            .discord_rich_presence
            .replace(settings.discord_rich_presence);
        properties.runner.replace(settings.runner);
        properties
            .custom_runner_path
            .replace(settings.custom_runner_path);
        properties
            .available_runners
            .replace(vec![QUADRA_RUNNER.to_owned()]);
        properties.prefix.replace(settings.prefix);
        properties.available_prefixes.replace(vec![
            QUADRA_PREFIX.to_owned(),
            ROSEMARY_DEFAULT_PREFIX.to_owned(),
        ]);
        properties.renderer.replace(renderer);
        properties.mangohud.replace(settings.mangohud);
        properties.refresh_rate.replace(settings.refresh_rate);
        properties
            .presentation_mode
            .replace(settings.presentation_mode);
        properties
            .opengl_swap_interval
            .replace(settings.opengl_swap_interval);
        properties.title_bar.replace(settings.title_bar);
        properties.show_menu_bar.replace(settings.show_menu_bar);
        properties.command_key.replace(settings.command_key);
        properties
            .ctrl_for_edit_shortcuts
            .replace(settings.ctrl_for_edit_shortcuts);
        properties
            .plain_ctrl_click
            .replace(settings.plain_ctrl_click);
        properties
            .environment_variables
            .replace(settings.environment_variables);
        properties.launch_wrapper.replace(settings.launch_wrapper);
        properties.fast_flags.replace(settings.fast_flags);
        properties
            .fast_flag_configs
            .replace(settings.fast_flag_configs);
        properties
            .preferred_region
            .replace(settings.preferred_region);
        properties.vr.replace(settings.vr);
        properties.vr_mirror.replace(settings.vr_mirror);
        properties.vr_render_scale.replace(
            settings
                .vr_render_scale
                .clamp(*VR_RENDER_SCALE_RANGE.start(), *VR_RENDER_SCALE_RANGE.end()),
        );
        properties.vr_zink.replace(settings.vr_zink);
        properties.vr_profiles.replace(settings.vr_profiles);
        properties.vr_auto_setup.replace(settings.vr_auto_setup);
        properties.death_sound.replace(settings.death_sound);
        properties
            .custom_death_sound
            .replace(settings.custom_death_sound);
        properties
            .old_character_sounds
            .replace(settings.old_character_sounds);
        properties.cursor_style.replace(settings.cursor_style);
        properties.custom_cursor.replace(settings.custom_cursor);
        properties.custom_font.replace(settings.custom_font);
        properties.custom_mods.replace(settings.custom_mods);
        properties.mod_library.replace(settings.mod_library);
        properties
            .hide_launcher_while_playing
            .replace(settings.hide_launcher_while_playing);
        properties.open_after_exit.replace(settings.open_after_exit);
        properties.show_playtime.replace(settings.show_playtime);
        properties
            .playtime_seconds
            .replace(settings.playtime_seconds);
        properties
            .notify_server_location
            .replace(settings.notify_server_location);
        properties.cpu_core_limit.replace(settings.cpu_core_limit);
        properties.video_memory_mb.replace(settings.video_memory_mb);
        properties.block_telemetry.replace(settings.block_telemetry);
        properties
            .compatibility_opt_in
            .replace(settings.compatibility_opt_in);
        properties.web_window.replace(settings.web_window);
        properties
            .advanced_settings_visible
            .replace(settings.advanced_settings_visible);
        properties
            .system_title_bar
            .replace(settings.system_title_bar);
        properties.layout.replace(settings.layout);
        properties.first_launch.replace(first_launch);
        properties.cursor_effect.replace(cursor_effect);
        properties.font_style.replace(font_style);
        let follows_system = !matches!(settings.theme, Some(SavedTheme::Chosen(_)));
        properties.theme_follows_system.replace(follows_system);
        if let Some(SavedTheme::Chosen(theme)) = settings.theme {
            properties.theme.replace(theme);
        }
        properties.imported_theme.replace(settings.imported_theme);
        let mut background_colors = background::normalized_palettes(settings.background_colors);
        if background_colors.is_empty() && !settings.animation_colors.is_empty() {
            background_colors.insert(
                settings.background_animation.key().to_owned(),
                background::normalized_colors(settings.animation_colors.clone()),
            );
        }
        properties
            .background_animation
            .replace(settings.background_animation);
        properties.animation_colors.replace(
            background_colors
                .get(settings.background_animation.key())
                .cloned()
                .unwrap_or_else(|| {
                    background::normalized_colors(settings.animation_colors.clone())
                }),
        );
        properties.background_colors.replace(background_colors);
        properties.animations.replace(settings.animations);
        properties.background_speed.replace(
            settings
                .background_speed
                .clamp(*BACKGROUND_SPEEDS.start(), *BACKGROUND_SPEEDS.end()),
        );
        properties
            .background_intensity
            .replace(settings.background_intensity.clamp(
                *BACKGROUND_INTENSITIES.start(),
                *BACKGROUND_INTENSITIES.end(),
            ));
        properties.background_density.replace(
            settings
                .background_density
                .clamp(*BACKGROUND_DENSITIES.start(), *BACKGROUND_DENSITIES.end()),
        );
        properties
            .background_quality
            .replace(settings.background_quality);
        properties
            .background_effect_dimming
            .replace(settings.background_effect_dimming.clamp(
                *BACKGROUND_EFFECT_DIMMINGS.start(),
                *BACKGROUND_EFFECT_DIMMINGS.end(),
            ));
        properties
            .background_profiles
            .replace(settings.background_profiles.clamped());
        properties.cursor_effect_size.replace(
            settings
                .cursor_effect_size
                .clamp(*CURSOR_EFFECT_SIZES.start(), *CURSOR_EFFECT_SIZES.end()),
        );
        properties.grid_bulge.replace(settings.grid_bulge);
        properties
            .background_picture
            .replace(settings.background_picture);
        properties.ui_font.replace(settings.ui_font);
        properties.text_size.replace(
            settings
                .text_size
                .clamp(*TEXT_SIZES.start(), *TEXT_SIZES.end()),
        );
        properties.accent_color.replace(settings.accent_color);
        properties
            .background_dimming
            .replace(settings.background_dimming.min(*BACKGROUND_DIMMINGS.end()));

        state.connect_properties_notify(SAVED_PROPERTIES, Self::schedule_save);
        state.follow_properties(&PROPERTIES_THAT_DECIDE_CAN_PLAY, Self::update_can_play);
        state.follow_properties(&["background-animation"], Self::load_animation_colors);

        if state.first_launch() || save_repaired_settings {
            state.schedule_save();
        }

        if let Some(problem) = problem {
            let state = state.clone();
            main_loop::idle_once(move || state.report_error(&problem));
        }

        state
    }

    fn notify(&self, property: &'static str) {
        let handlers: Vec<PropertyHandler> = self
            .0
            .handlers
            .borrow()
            .property
            .iter()
            .filter(|(_, followed, _)| *followed == property)
            .map(|(_, _, handler)| handler.clone())
            .collect();
        for handler in handlers {
            handler(self);
        }
    }

    pub fn connect_property_notify(
        &self,
        property: &'static str,
        handler: impl Fn(&Self) + 'static,
    ) -> HandlerId {
        let mut handlers = self.0.handlers.borrow_mut();
        let id = handlers.next_id();
        handlers.property.push((id, property, Rc::new(handler)));
        id
    }

    pub fn connect_properties_notify(
        &self,
        properties: &[&'static str],
        handler: impl Fn(&Self) + 'static,
    ) -> Vec<HandlerId> {
        let handler: PropertyHandler = Rc::new(handler);
        let mut handlers = self.0.handlers.borrow_mut();
        properties
            .iter()
            .map(|property| {
                let id = handlers.next_id();
                handlers.property.push((id, property, handler.clone()));
                id
            })
            .collect()
    }

    pub fn follow_properties(
        &self,
        properties: &[&'static str],
        handler: impl Fn(&Self) + 'static,
    ) {
        handler(self);
        self.connect_properties_notify(properties, handler);
    }

    pub fn disconnect(&self, id: HandlerId) {
        let mut handlers = self.0.handlers.borrow_mut();
        handlers
            .property
            .retain(|(handler_id, _, _)| *handler_id != id);
        handlers.log.retain(|(handler_id, _)| *handler_id != id);
    }

    pub fn report_error(&self, message: &str) {
        eprintln!("{message}");
        self.set_error_message(message);
    }

    pub fn log(&self) -> String {
        self.0.log.borrow().clone()
    }

    pub fn clear_log(&self) {
        self.0.log.borrow_mut().clear();
        self.emit_log_change(LogChange::Cleared);
    }

    pub fn append_log(&self, text: &str) {
        self.0.log.borrow_mut().push_str(text);
        self.emit_log_change(LogChange::Appended(text));
    }

    fn emit_log_change(&self, change: LogChange<'_>) {
        let handlers: Vec<LogHandler> = self
            .0
            .handlers
            .borrow()
            .log
            .iter()
            .map(|(_, handler)| handler.clone())
            .collect();
        for handler in handlers {
            handler(self, change);
        }
    }

    pub fn connect_log_changed(
        &self,
        handler: impl Fn(&Self, LogChange<'_>) + 'static,
    ) -> HandlerId {
        let mut handlers = self.0.handlers.borrow_mut();
        let id = handlers.next_id();
        handlers.log.push((id, Rc::new(handler)));
        id
    }

    pub fn connect_log_appended(&self, handler: impl Fn(&Self, &str) + 'static) -> HandlerId {
        self.connect_log_changed(move |state, change| {
            if let LogChange::Appended(text) = change {
                handler(state, text);
            }
        })
    }

    pub fn save_pending_changes(&self) {
        if let Some(pending_save) = self.0.pending_save.take() {
            pending_save.remove();
            self.save();
        }
    }

    pub fn is_installed(&self, client: Client) -> bool {
        match client {
            Client::Player => self.roblox_installed(),
            Client::Studio => self.studio_installed(),
        }
    }

    pub fn version_of(&self, client: Client) -> String {
        match client {
            Client::Player => self.roblox_version(),
            Client::Studio => self.studio_version(),
        }
    }

    pub fn can_start(&self, client: Client) -> bool {
        match client {
            Client::Player => self.can_play(),
            Client::Studio => self.can_open_studio(),
        }
    }

    pub fn is_running(&self, client: Client) -> bool {
        self.running() && self.running_client() == client
    }

    pub fn current_client(&self) -> Client {
        if self.running() {
            self.running_client()
        } else {
            self.selected_client()
        }
    }

    fn update_can_play(&self) {
        let runner_will_be_installed_on_play = self.runner() == QUADRA_RUNNER;
        let runner_is_ready = self.rosemary_installed() || runner_will_be_installed_on_play;

        let can_play = self.roblox_installed() && runner_is_ready;
        if self.can_play() != can_play {
            self.set_can_play(can_play);
        }

        let can_open_studio = self.studio_installed() && runner_is_ready;
        if self.can_open_studio() != can_open_studio {
            self.set_can_open_studio(can_open_studio);
        }
    }

    fn schedule_save(&self) {
        if let Some(previous_save) = self.0.pending_save.take() {
            previous_save.remove();
        }

        let state = self.clone();
        let pending_save = main_loop::timeout_once(SAVE_DELAY_AFTER_LAST_CHANGE, move || {
            state.0.pending_save.take();
            state.save();
        });

        self.0.pending_save.replace(Some(pending_save));
    }

    fn current_settings(&self) -> SavedSettings {
        SavedSettings {
            launch_mode: self.launch_mode(),
            run_in_background: self.run_in_background(),
            discord_rich_presence: self.discord_rich_presence(),
            runner: self.runner(),
            custom_runner_path: self.custom_runner_path(),
            prefix: self.prefix(),
            legacy_force_opengl: false,
            renderer: Some(self.renderer()),
            mangohud: self.mangohud(),
            refresh_rate: self.refresh_rate(),
            presentation_mode: self.presentation_mode(),
            opengl_swap_interval: self.opengl_swap_interval(),
            title_bar: self.title_bar(),
            show_menu_bar: self.show_menu_bar(),
            command_key: self.command_key(),
            ctrl_for_edit_shortcuts: self.ctrl_for_edit_shortcuts(),
            plain_ctrl_click: self.plain_ctrl_click(),
            opened_before: true,
            environment_variables: self.environment_variables(),
            launch_wrapper: self.launch_wrapper(),
            fast_flags: self.fast_flags(),
            fast_flag_configs: self.fast_flag_configs(),
            preferred_region: self.preferred_region(),
            vr: self.vr(),
            vr_mirror: self.vr_mirror(),
            vr_render_scale: self.vr_render_scale(),
            vr_zink: self.vr_zink(),
            vr_profiles: self.vr_profiles(),
            vr_auto_setup: self.vr_auto_setup(),
            death_sound: self.death_sound(),
            custom_death_sound: self.custom_death_sound(),
            old_character_sounds: self.old_character_sounds(),
            cursor_style: self.cursor_style(),
            custom_cursor: self.custom_cursor(),
            custom_font: self.custom_font(),
            font_style: Some(self.font_style()),
            custom_mods: self.custom_mods(),
            mod_library: self.mod_library(),
            hide_launcher_while_playing: self.hide_launcher_while_playing(),
            open_after_exit: self.open_after_exit(),
            show_playtime: self.show_playtime(),
            playtime_seconds: self.playtime_seconds(),
            notify_server_location: self.notify_server_location(),
            cpu_core_limit: self.cpu_core_limit(),
            video_memory_mb: self.video_memory_mb(),
            block_telemetry: self.block_telemetry(),
            compatibility_opt_in: self.compatibility_opt_in(),
            web_window: self.web_window(),
            theme: Some(if self.theme_follows_system() {
                SavedTheme::FollowsSystem(FollowsSystem::System)
            } else {
                SavedTheme::Chosen(self.theme())
            }),
            imported_theme: self.imported_theme(),
            background_animation: self.background_animation(),
            animation_colors: self.animation_colors(),
            background_colors: self.background_colors(),
            animations: self.animations(),
            background_speed: self.background_speed(),
            background_intensity: self.background_intensity(),
            background_density: self.background_density(),
            background_quality: self.background_quality(),
            background_effect_dimming: self.background_effect_dimming(),
            background_profiles: self.background_profiles(),
            legacy_cursor_glow: None,
            cursor_effect: Some(self.cursor_effect()),
            cursor_effect_size: self.cursor_effect_size(),
            grid_bulge: self.grid_bulge(),
            background_picture: self.background_picture(),
            ui_font: self.ui_font(),
            text_size: self.text_size(),
            accent_color: self.accent_color(),
            background_dimming: self.background_dimming(),
            advanced_settings_visible: self.advanced_settings_visible(),
            system_title_bar: self.system_title_bar(),
            layout: self.layout(),
        }
    }

    fn save(&self) {
        let settings = self.current_settings();

        if let Err(error) = write_saved_settings(&settings) {
            eprintln!(
                "Failed to save settings to {}: {error}",
                settings_path().display()
            );
        }
        crate::backend::notify_config_saved(self);
    }

    fn apply_settings_keys(&self, settings: &SavedSettings, keys: &[&str]) {
        for key in keys {
            match *key {
                "launch_mode" => self.set_launch_mode(settings.launch_mode),
                "run_in_background" => self.set_run_in_background(settings.run_in_background),
                "discord_rich_presence" => {
                    self.set_discord_rich_presence(settings.discord_rich_presence)
                }
                "runner" => self.set_runner(settings.runner.clone()),
                "custom_runner_path" => {
                    self.set_custom_runner_path(settings.custom_runner_path.clone())
                }
                "prefix" => self.set_prefix(settings.prefix.clone()),
                "renderer" => self.set_renderer(settings.chosen_renderer()),
                "mangohud" => self.set_mangohud(settings.mangohud),
                "refresh_rate" => self.set_refresh_rate(settings.refresh_rate),
                "presentation_mode" => self.set_presentation_mode(settings.presentation_mode),
                "opengl_swap_interval" => {
                    self.set_opengl_swap_interval(settings.opengl_swap_interval)
                }
                "title_bar" => self.set_title_bar(settings.title_bar),
                "show_menu_bar" => self.set_show_menu_bar(settings.show_menu_bar),
                "command_key" => self.set_command_key(settings.command_key),
                "ctrl_edit_shortcuts" => {
                    self.set_ctrl_for_edit_shortcuts(settings.ctrl_for_edit_shortcuts)
                }
                "plain_ctrl_click" => self.set_plain_ctrl_click(settings.plain_ctrl_click),
                "environment_variables" => {
                    self.set_environment_variables(settings.environment_variables.clone())
                }
                "launch_wrapper" => self.set_launch_wrapper(settings.launch_wrapper.clone()),
                "fast_flags" => self.set_fast_flags(settings.fast_flags.clone()),
                "fast_flag_configs" => {
                    self.set_fast_flag_configs(settings.fast_flag_configs.clone())
                }
                "preferred_region" => self.set_preferred_region(settings.preferred_region.clone()),
                "vr" => {
                    if self.vr() != settings.vr {
                        self.set_vr(settings.vr);
                    }
                }
                "vr_mirror" => self.set_vr_mirror(settings.vr_mirror),
                "vr_render_scale" => self.set_vr_render_scale(
                    settings
                        .vr_render_scale
                        .clamp(*VR_RENDER_SCALE_RANGE.start(), *VR_RENDER_SCALE_RANGE.end()),
                ),
                "vr_zink" => self.set_vr_zink(settings.vr_zink),
                "vr_profiles" => self.set_vr_profiles(settings.vr_profiles.clone()),
                "vr_auto_setup" => self.set_vr_auto_setup(settings.vr_auto_setup),
                "death_sound" => self.set_death_sound(settings.death_sound),
                "custom_death_sound" => {
                    self.set_custom_death_sound(settings.custom_death_sound.clone())
                }
                "old_character_sounds" => {
                    self.set_old_character_sounds(settings.old_character_sounds)
                }
                "cursor_style" => self.set_cursor_style(settings.cursor_style),
                "custom_cursor" => self.set_custom_cursor(settings.custom_cursor.clone()),
                "custom_font" => self.set_custom_font(settings.custom_font.clone()),
                "font_style" => self.set_font_style(settings.chosen_font_style()),
                "custom_mods" => self.set_custom_mods(settings.custom_mods),
                "mod_library" => self.set_mod_library(settings.mod_library.clone()),
                "hide_launcher_while_playing" => {
                    self.set_hide_launcher_while_playing(settings.hide_launcher_while_playing)
                }
                "open_after_exit" => self.set_open_after_exit(settings.open_after_exit),
                "show_playtime" => self.set_show_playtime(settings.show_playtime),
                "playtime_seconds" => self.set_playtime_seconds(settings.playtime_seconds),
                "notify_server_location" => {
                    self.set_notify_server_location(settings.notify_server_location)
                }
                "cpu_core_limit" => self.set_cpu_core_limit(settings.cpu_core_limit),
                "video_memory_mb" => self.set_video_memory_mb(settings.video_memory_mb),
                "block_telemetry" => self.set_block_telemetry(settings.block_telemetry),
                "web_window" => self.set_web_window(settings.web_window),
                "theme" => {
                    self.set_theme_follows_system(!matches!(
                        settings.theme,
                        Some(SavedTheme::Chosen(_))
                    ));
                    if let Some(SavedTheme::Chosen(theme)) = settings.theme {
                        self.set_theme(theme);
                    }
                }
                "imported_theme" => self.set_imported_theme(settings.imported_theme.clone()),
                "background_animation" => {
                    self.set_background_animation(settings.background_animation)
                }
                "animation_colors" => self.set_animation_colors(settings.animation_colors.clone()),
                "animations" => self.set_animations(settings.animations),
                "cursor_effect" => self.set_cursor_effect(settings.chosen_cursor_effect()),
                "cursor_effect_size" => self.set_cursor_effect_size(
                    settings
                        .cursor_effect_size
                        .clamp(*CURSOR_EFFECT_SIZES.start(), *CURSOR_EFFECT_SIZES.end()),
                ),
                "grid_bulge" => self.set_grid_bulge(settings.grid_bulge),
                "background_picture" => {
                    self.set_background_picture(settings.background_picture.clone())
                }
                "background_dimming" => self.set_background_dimming(
                    settings.background_dimming.min(*BACKGROUND_DIMMINGS.end()),
                ),
                "ui_font" => self.set_ui_font(settings.ui_font.clone()),
                "text_size" => self.set_text_size(
                    settings
                        .text_size
                        .clamp(*TEXT_SIZES.start(), *TEXT_SIZES.end()),
                ),
                "accent_color" => self.set_accent_color(settings.accent_color.clone()),
                "advanced_settings_visible" => {
                    self.set_advanced_settings_visible(settings.advanced_settings_visible)
                }
                "system_title_bar" => self.set_system_title_bar(settings.system_title_bar),
                "layout" => self.set_layout(settings.layout),
                "background_speed" => self.set_background_speed(settings.background_speed),
                "background_intensity" => {
                    self.set_background_intensity(settings.background_intensity)
                }
                "background_density" => self.set_background_density(settings.background_density),
                "background_quality" => self.set_background_quality(settings.background_quality),
                "background_effect_dimming" => {
                    self.set_background_effect_dimming(settings.background_effect_dimming)
                }
                "background_profiles" => {
                    self.set_background_profiles(settings.background_profiles.clone())
                }
                "background_colors" => {
                    self.set_background_colors(settings.background_colors.clone())
                }
                "compatibility_opt_in" => {
                    self.set_compatibility_opt_in(settings.compatibility_opt_in)
                }
                _ => {}
            }
        }
    }

    pub fn saved_settings_table(&self) -> toml::Table {
        settings_table(&self.current_settings())
    }

    pub fn apply_restored_settings(
        &self,
        table: toml::Table,
        keys: &[&str],
    ) -> Result<Vec<String>, String> {
        let contents = toml::to_string(&table)
            .map_err(|error| format!("Quadra couldn't read the backup's settings: {error}"))?;
        let (settings, problem) = parse_settings(&contents);
        let warnings = match problem {
            Some(SettingsProblem::Unparsable) => {
                return Err("The backup's settings can't be read.".to_owned());
            }
            Some(SettingsProblem::InvalidValues(names)) => names,
            None => Vec::new(),
        };
        self.apply_settings_keys(&settings, keys);
        if let Some(pending_save) = self.0.pending_save.take() {
            pending_save.remove();
        }
        self.save();
        Ok(warnings)
    }
}

fn settings_table(settings: &SavedSettings) -> toml::Table {
    toml::Value::try_from(settings)
        .ok()
        .and_then(|value| value.as_table().cloned())
        .unwrap_or_default()
}

pub fn settings_problems() -> Vec<String> {
    let Ok(contents) = fs::read_to_string(settings_path()) else {
        return Vec::new();
    };
    match parse_settings(&contents).1 {
        Some(SettingsProblem::Unparsable) => {
            vec!["The settings file can't be read as TOML.".to_owned()]
        }
        Some(SettingsProblem::InvalidValues(values)) => values,
        None => Vec::new(),
    }
}

pub fn settings_path() -> PathBuf {
    config_directory().join("quadra").join("config.toml")
}

enum SettingsProblem {
    Unparsable,
    InvalidValues(Vec<String>),
}

fn parse_settings(contents: &str) -> (SavedSettings, Option<SettingsProblem>) {
    let Ok(table) = toml::from_str::<toml::Table>(contents) else {
        return (SavedSettings::default(), Some(SettingsProblem::Unparsable));
    };
    let table = hidden_title_bar_as_hidden_menu_bar(table);
    if let Ok(settings) = table.clone().try_into::<SavedSettings>() {
        return (settings, None);
    }

    let (readable, unreadable): (toml::Table, toml::Table) =
        table.into_iter().partition(|(name, value)| {
            toml::Table::from_iter([(name.clone(), value.clone())])
                .try_into::<SavedSettings>()
                .is_ok()
        });
    let settings = readable.try_into().unwrap_or_default();
    let names = unreadable.keys().cloned().collect();
    (settings, Some(SettingsProblem::InvalidValues(names)))
}

fn hidden_title_bar_as_hidden_menu_bar(mut table: toml::Table) -> toml::Table {
    let title_bar_is_hidden =
        table.get("title_bar").and_then(toml::Value::as_str) == Some("hidden");
    if title_bar_is_hidden {
        table.insert("title_bar".to_owned(), "system".into());
        table.insert("show_menu_bar".to_owned(), false.into());
    }
    table
}

struct LoadedSettings {
    settings: SavedSettings,
    file_existed: bool,
    problem: Option<String>,
    save_repaired_settings: bool,
}

impl SettingsProblem {
    fn explanation(&self, kept_copy: Option<&Path>) -> String {
        let what_happened = match self {
            Self::Unparsable => {
                "Quadra couldn't read your settings file, so every setting is back to its default."
                    .to_owned()
            }
            Self::InvalidValues(names) => format!(
                "Some of your settings had values Quadra doesn't understand, so they're back to their defaults: {}.",
                names.join(", ")
            ),
        };
        match kept_copy {
            Some(copy) => format!(
                "{what_happened} A copy of the old file is at {}.",
                copy.display()
            ),
            None => what_happened,
        }
    }
}

fn keep_copy_of_damaged_settings(path: &Path) -> Option<PathBuf> {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let copy = path.with_extension(format!("toml.damaged-{seconds}"));
    match fs::copy(path, &copy) {
        Ok(_) => Some(copy),
        Err(error) => {
            eprintln!("Couldn't keep a copy of {}: {error}", path.display());
            None
        }
    }
}

fn read_saved_settings() -> LoadedSettings {
    let path = settings_path();

    let contents = match fs::read_to_string(&path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return LoadedSettings {
                settings: SavedSettings::default(),
                file_existed: false,
                problem: None,
                save_repaired_settings: false,
            };
        }
        Err(error) => {
            return LoadedSettings {
                settings: SavedSettings::default(),
                file_existed: true,
                problem: Some(format!(
                    "Quadra couldn't open your settings file at {} ({error}), so it's using the default settings for now.",
                    path.display()
                )),
                save_repaired_settings: false,
            };
        }
    };

    let (settings, problem) = parse_settings(&contents);
    let kept_copy = problem
        .as_ref()
        .and_then(|_| keep_copy_of_damaged_settings(&path));
    let problem = problem.map(|problem| problem.explanation(kept_copy.as_deref()));
    LoadedSettings {
        settings,
        file_existed: true,
        problem,
        save_repaired_settings: kept_copy.is_some(),
    }
}

fn write_saved_settings(settings: &SavedSettings) -> Result<(), Box<dyn Error>> {
    let path = settings_path();
    let unfinished_path = path.with_extension("toml.partial");

    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)?;
    }
    fs::write(&unfinished_path, toml::to_string_pretty(settings)?)?;
    fs::rename(&unfinished_path, &path)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_and_new_theme_names_load() {
        let theme_of = |value: &str| parse_settings(&format!("theme = \"{value}\"\n")).0.theme;
        let follows_system = Some(SavedTheme::FollowsSystem(FollowsSystem::System));
        assert_eq!(theme_of("adwaita"), follows_system);
        assert_eq!(theme_of("system"), follows_system);
        assert_eq!(theme_of("grid"), Some(SavedTheme::Chosen(Theme::GridDark)));
        assert_eq!(
            theme_of("grid-dark"),
            Some(SavedTheme::Chosen(Theme::GridDark))
        );
        assert_eq!(
            theme_of("grid-light"),
            Some(SavedTheme::Chosen(Theme::GridLight))
        );
        assert_eq!(theme_of("aurora"), Some(SavedTheme::Chosen(Theme::Aurora)));
    }

    #[test]
    fn reads_a_valid_settings_file() {
        let (settings, problem) =
            parse_settings("runner = \"Butter\"\nmangohud = true\nrenderer = \"opengl\"\n");
        assert!(problem.is_none());
        assert_eq!(settings.runner, "Butter");
        assert!(settings.mangohud);
        assert_eq!(settings.renderer, Some(Renderer::OpenGl));
    }

    #[test]
    fn missing_settings_get_their_defaults() {
        let (settings, problem) = parse_settings("mangohud = true\n");
        assert!(problem.is_none());
        assert_eq!(settings.runner, QUADRA_RUNNER);
        assert_eq!(settings.prefix, QUADRA_PREFIX);
        assert!(!settings.discord_rich_presence);
        assert!(settings.vr_mirror);
        assert!(settings.vr_auto_setup);
        assert!(settings.show_menu_bar);
        assert_eq!(settings.vr_render_scale, DEFAULT_VR_RENDER_SCALE);
        assert_eq!(settings.vr_profiles, VrProfiles::default());
        assert!(settings.custom_mods);
        assert!(settings.show_playtime);
    }

    #[test]
    fn keeps_the_settings_it_understands_when_one_value_is_unknown() {
        let (settings, problem) =
            parse_settings("runner = \"Butter\"\nmangohud = true\nrenderer = \"direct3d\"\n");
        assert_eq!(settings.runner, "Butter");
        assert!(settings.mangohud);
        assert_eq!(settings.renderer, None);
        assert!(
            matches!(problem, Some(SettingsProblem::InvalidValues(names)) if names == ["renderer"])
        );
    }

    #[test]
    fn automatic_is_the_default_and_manual_renderers_are_kept() {
        let renderer_of = |value: &str| {
            parse_settings(&format!("renderer = \"{value}\"\n"))
                .0
                .chosen_renderer()
        };
        assert_eq!(parse_settings("").0.chosen_renderer(), Renderer::Automatic);
        assert_eq!(renderer_of("automatic"), Renderer::Automatic);
        assert_eq!(renderer_of("metal"), Renderer::Metal);
        assert_eq!(renderer_of("vulkan"), Renderer::Metal);
        assert_eq!(renderer_of("opengl"), Renderer::OpenGl);
        assert_eq!(renderer_of("zink"), Renderer::Zink);
    }

    #[test]
    fn legacy_vr_zink_becomes_automatic_without_an_explicit_renderer() {
        let (settings, problem) = parse_settings("vr-zink = true\n");
        assert!(problem.is_none());
        assert_eq!(settings.chosen_renderer(), Renderer::Automatic);

        let (explicit, problem) = parse_settings("vr-zink = true\nrenderer = \"opengl\"\n");
        assert!(problem.is_none());
        assert_eq!(explicit.chosen_renderer(), Renderer::OpenGl);
    }

    #[test]
    fn falls_back_to_defaults_when_the_file_is_not_toml() {
        let (settings, problem) = parse_settings("this is = = not toml");
        assert!(matches!(problem, Some(SettingsProblem::Unparsable)));
        assert_eq!(settings.runner, QUADRA_RUNNER);
        assert!(!settings.mangohud);
    }

    #[test]
    fn a_hidden_title_bar_becomes_a_system_title_bar_without_menus() {
        let (settings, problem) = parse_settings("title_bar = \"hidden\"\n");
        assert!(problem.is_none());
        assert_eq!(settings.title_bar, TitleBar::System);
        assert!(!settings.show_menu_bar);
    }

    #[test]
    fn reads_saved_fast_flag_configurations() {
        let (settings, problem) = parse_settings(
            "[[fast_flag_configs.games]]\nplace_id = \"920587237\"\ngame = \"Adopt Me\"\n\n\
             [[fast_flag_configs.history]]\nat = 5\nchange = \"2 added\"\n",
        );

        assert!(problem.is_none());
        assert_eq!(settings.fast_flag_configs.games.len(), 1);
        assert_eq!(settings.fast_flag_configs.games[0].game, "Adopt Me");
        assert_eq!(settings.fast_flag_configs.history.len(), 1);
    }

    #[test]
    fn background_quality_and_profiles_load_from_settings() {
        let (settings, problem) = parse_settings(
            "background_quality = \"high\"\n\
             background_speed = 145\n\
             background_intensity = 80\n\
             background_density = 120\n\
             background_effect_dimming = 35\n\
             [[background_profiles]]\n\
             id = \"bg-1\"\n\
             name = \"Neon Horizon\"\n\
             animation = \"horizon\"\n\
             speed = 160\n\
             quality = \"low\"\n",
        );
        assert!(problem.is_none());
        assert_eq!(settings.background_quality, BackgroundQuality::High);
        assert_eq!(settings.background_speed, 145);
        assert_eq!(settings.background_intensity, 80);
        assert_eq!(settings.background_density, 120);
        assert_eq!(settings.background_effect_dimming, 35);
        let profile = &settings.background_profiles.profiles()[0];
        assert_eq!(profile.name, "Neon Horizon");
        assert_eq!(profile.animation, BackgroundAnimation::Horizon);
        assert_eq!(profile.quality, BackgroundQuality::Low);
    }

    #[test]
    fn compatibility_sharing_is_off_by_default_and_loads_when_enabled() {
        assert!(!SavedSettings::default().compatibility_opt_in);
        let (settings, problem) = parse_settings("compatibility_opt_in = true\n");
        assert!(problem.is_none());
        assert!(settings.compatibility_opt_in);
    }

    #[test]
    fn layout_defaults_to_quadra_and_loads_known_values() {
        assert_eq!(parse_settings("").0.layout, Layout::Quadra);
        assert_eq!(
            parse_settings("layout = \"modern\"\n").0.layout,
            Layout::Modern
        );
        assert_eq!(
            parse_settings("layout = \"bootstrapper\"\n").0.layout,
            Layout::Bootstrapper
        );
    }

    #[test]
    fn changing_layout_keeps_the_theme_and_other_settings() {
        let state = AppState::default();
        let theme = state.theme();
        let text_size = state.text_size();
        let show_playtime = state.show_playtime();
        state.set_layout(Layout::Modern);
        assert_eq!(state.theme(), theme);
        assert_eq!(state.text_size(), text_size);
        assert_eq!(state.show_playtime(), show_playtime);
        state.set_layout(Layout::Bootstrapper);
        assert_eq!(state.theme(), theme);
        assert_eq!(state.layout(), Layout::Bootstrapper);
    }

    #[test]
    fn layout_survives_a_saved_settings_round_trip() {
        let saved = SavedSettings {
            layout: Layout::Bootstrapper,
            ..SavedSettings::default()
        };
        let contents = toml::to_string(&saved).unwrap();
        let (loaded, problem) = parse_settings(&contents);
        assert!(problem.is_none());
        assert_eq!(loaded.layout, Layout::Bootstrapper);
    }

    #[test]
    fn an_unknown_layout_falls_back_without_losing_other_settings() {
        let (settings, problem) = parse_settings("mangohud = true\nlayout = \"neon\"\n");
        assert!(settings.mangohud);
        assert_eq!(settings.layout, Layout::Quadra);
        assert!(
            matches!(problem, Some(SettingsProblem::InvalidValues(names)) if names == ["layout"])
        );
    }

    #[test]
    fn ignores_settings_it_does_not_know_about() {
        let (settings, problem) =
            parse_settings("mangohud = true\nsetting_from_a_newer_quadra = 1\n");
        assert!(problem.is_none());
        assert!(settings.mangohud);
    }

    #[test]
    fn applying_one_category_does_not_touch_other_settings() {
        let state = AppState::default();
        let touched = Rc::new(RefCell::new(Vec::new()));
        for property in ["runner", "prefix"] {
            let touched = touched.clone();
            state.connect_property_notify(property, move |_| touched.borrow_mut().push(property));
        }
        let settings = SavedSettings {
            runner: "not-the-selected-runner".to_owned(),
            prefix: "not-the-prefix".to_owned(),
            renderer: Some(if state.renderer() == Renderer::OpenGl {
                Renderer::Metal
            } else {
                Renderer::OpenGl
            }),
            ..SavedSettings::default()
        };

        state.apply_settings_keys(&settings, crate::backend::BackupCategory::Graphics.keys());

        assert!(touched.borrow().is_empty());
        assert_ne!(state.runner(), settings.runner);
        assert_ne!(state.prefix(), settings.prefix);
        assert_eq!(Some(state.renderer()), settings.renderer);
    }
}
