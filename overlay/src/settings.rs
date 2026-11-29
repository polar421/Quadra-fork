use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::PathBuf;

pub const DESIGN_WIDTH: f32 = 1600.0;
pub const DESIGN_HEIGHT: f32 = 900.0;
pub const DEFAULT_SHORTCUT: &str = "Ctrl+Alt+L";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PanelId {
    Servers,
    Badges,
    Games,
    Notes,
    History,
    Settings,
    Browser,
    Privacy,
}

impl PanelId {
    pub fn title(self) -> &'static str {
        match self {
            PanelId::Servers => "Servers",
            PanelId::Badges => "Badges",
            PanelId::Games => "Games",
            PanelId::Notes => "Notes",
            PanelId::History => "Game history",
            PanelId::Settings => "Settings",
            PanelId::Browser => "Browser",
            PanelId::Privacy => "Who can see you're online",
        }
    }

    pub fn has_chrome(self) -> bool {
        self != PanelId::Privacy
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanelState {
    pub id: PanelId,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub open: bool,
    pub pinned: bool,
}

impl PanelState {
    fn new(id: PanelId, x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            id,
            x,
            y,
            width,
            height,
            open: matches!(
                id,
                PanelId::Servers
                    | PanelId::Badges
                    | PanelId::Games
                    | PanelId::Notes
                    | PanelId::History
                    | PanelId::Settings
            ),
            pinned: false,
        }
    }

    pub fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToastStyle {
    Corner,
    Floating,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToastAnimation {
    Slide,
    SideSlide,
    Fade,
    Pop,
    None,
}

impl ToastAnimation {
    pub const ALL: [ToastAnimation; 5] = [
        ToastAnimation::Slide,
        ToastAnimation::SideSlide,
        ToastAnimation::Fade,
        ToastAnimation::Pop,
        ToastAnimation::None,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ToastAnimation::Slide => "Slide",
            ToastAnimation::SideSlide => "Side slide",
            ToastAnimation::Fade => "Fade",
            ToastAnimation::Pop => "Pop",
            ToastAnimation::None => "None",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToastSettings {
    pub style: ToastStyle,
    pub x: f32,
    pub y: f32,
    pub corner_radius: f32,
    pub scale: f32,
    pub opacity: f32,
    pub duration_seconds: u32,
    pub animation: ToastAnimation,
}

impl Default for ToastSettings {
    fn default() -> Self {
        Self {
            style: ToastStyle::Corner,
            x: 1.0,
            y: 1.0,
            corner_radius: 8.0,
            scale: 1.0,
            opacity: 1.0,
            duration_seconds: 6,
            animation: ToastAnimation::Slide,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Appearance {
    pub corner_radius: f32,
    pub scale: f32,
    pub opacity: f32,
    pub acrylic: bool,
    pub animations: bool,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            corner_radius: 8.0,
            scale: 1.0,
            opacity: 0.84,
            acrylic: true,
            animations: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlaySettings {
    pub schema: u32,
    pub shortcut: String,
    #[serde(default)]
    pub favorites: Vec<u64>,
    #[serde(default)]
    pub hidden_history: Vec<u64>,
    pub appearance: Appearance,
    pub toast: ToastSettings,
    pub panels: Vec<PanelState>,
    pub dock_visible: bool,
}

impl Default for OverlaySettings {
    fn default() -> Self {
        Self {
            schema: 4,
            shortcut: DEFAULT_SHORTCUT.to_owned(),
            favorites: Vec::new(),
            hidden_history: Vec::new(),
            appearance: Appearance::default(),
            toast: ToastSettings::default(),
            panels: vec![
                PanelState::new(PanelId::Servers, 32.0, 48.0, 524.0, 340.0),
                PanelState::new(PanelId::Badges, 580.0, 48.0, 460.0, 312.0),
                PanelState::new(PanelId::Games, 1064.0, 48.0, 506.0, 370.0),
                PanelState::new(PanelId::Notes, 32.0, 420.0, 364.0, 456.0),
                PanelState::new(PanelId::History, 692.0, 544.0, 372.0, 238.0),
                PanelState::new(PanelId::Settings, 1222.0, 420.0, 348.0, 448.0),
                PanelState::new(PanelId::Browser, 900.0, 300.0, 460.0, 340.0).with_open(false),
                PanelState::new(PanelId::Privacy, 506.0, 636.0, 182.0, 202.0).with_open(true),
            ],
            dock_visible: true,
        }
    }
}

impl OverlaySettings {
    pub fn panel(&self, id: PanelId) -> Option<&PanelState> {
        self.panels.iter().find(|panel| panel.id == id)
    }

    pub fn panel_mut(&mut self, id: PanelId) -> Option<&mut PanelState> {
        self.panels.iter_mut().find(|panel| panel.id == id)
    }

    pub fn open(&self, id: PanelId) -> bool {
        self.panel(id).is_some_and(|panel| panel.open)
    }

    pub fn set_open(&mut self, id: PanelId, open: bool) {
        if let Some(panel) = self.panel_mut(id) {
            panel.open = open;
        }
    }

    pub fn toggle(&mut self, id: PanelId) {
        let open = !self.open(id);
        self.set_open(id, open);
    }

    pub fn restore_default_panels(&mut self) {
        let pinned: Vec<PanelId> = self
            .panels
            .iter()
            .filter(|panel| panel.pinned)
            .map(|panel| panel.id)
            .collect();
        self.panels = OverlaySettings::default().panels;
        for panel in self.panels.iter_mut() {
            panel.pinned = pinned.contains(&panel.id);
        }
    }

    pub fn load() -> Self {
        let path = settings_path();
        let Ok(text) = fs::read_to_string(&path) else {
            return Self::default();
        };
        match toml::from_str::<OverlaySettings>(&text) {
            Ok(mut settings) => {
                if settings.schema < 2 {
                    settings.appearance.opacity = settings.appearance.opacity.min(0.86);
                }
                if settings.schema < 3 {
                    settings.schema = 3;
                }
                if settings.schema < 4 {
                    settings.schema = 4;
                }
                settings.clamp();
                settings
            }
            Err(error) => {
                eprintln!("Couldn't read {}: {error}", path.display());
                Self::default()
            }
        }
    }

    pub fn save(&self) {
        if let Err(error) = self.save_now() {
            eprintln!("Couldn't save the overlay settings: {error}");
        }
    }

    pub fn save_now(&self) -> Result<(), Box<dyn Error>> {
        let path = settings_path();
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory)?;
        }
        let text = toml::to_string_pretty(self)?;
        write_atomically(&path, &text)
    }

    fn clamp(&mut self) {
        self.appearance.corner_radius = self.appearance.corner_radius.clamp(0.0, 20.0);
        self.appearance.opacity = self.appearance.opacity.clamp(0.5, 1.0);
        self.appearance.scale = self.appearance.scale.clamp(0.8, 1.4);
        self.toast.corner_radius = self.toast.corner_radius.clamp(0.0, 20.0);
        self.toast.opacity = self.toast.opacity.clamp(0.5, 1.0);
        self.toast.scale = self.toast.scale.clamp(0.8, 1.4);
        self.toast.x = self.toast.x.clamp(0.0, 1.0);
        self.toast.y = self.toast.y.clamp(0.0, 1.0);
        self.toast.duration_seconds = self.toast.duration_seconds.clamp(3, 15);
        self.favorites.truncate(200);
        self.favorites.sort_unstable();
        self.favorites.dedup();
        self.hidden_history.truncate(500);
        self.hidden_history.sort_unstable();
        self.hidden_history.dedup();
        for panel in self.panels.iter_mut() {
            panel.x = panel.x.clamp(-400.0, DESIGN_WIDTH);
            panel.y = panel.y.clamp(-200.0, DESIGN_HEIGHT);
            panel.width = panel.width.clamp(160.0, DESIGN_WIDTH);
            panel.height = panel.height.clamp(90.0, DESIGN_HEIGHT);
        }
    }
}

pub fn settings_directory() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("quadra")
}

pub fn settings_path() -> PathBuf {
    std::env::var_os("QUADRA_OVERLAY_CONFIG")
        .map(PathBuf::from)
        .unwrap_or_else(|| settings_directory().join("overlay.toml"))
}

pub fn write_atomically(path: &std::path::Path, contents: &str) -> Result<(), Box<dyn Error>> {
    let temporary = path.with_extension("toml.partial");
    {
        use std::io::Write;
        let mut file = fs::File::create(&temporary)?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
    }
    fs::rename(&temporary, path)?;
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shortcut {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: char,
}

impl Shortcut {
    pub fn parse(text: &str) -> Option<Self> {
        let mut shortcut = Self {
            ctrl: false,
            alt: false,
            shift: false,
            key: '\0',
        };
        for part in text.split('+').map(str::trim) {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => shortcut.ctrl = true,
                "alt" => shortcut.alt = true,
                "shift" => shortcut.shift = true,
                "super" | "meta" | "win" => {}
                other if other.chars().count() == 1 => {
                    shortcut.key = other.chars().next()?.to_ascii_uppercase();
                }
                _ => return None,
            }
        }
        (shortcut.key != '\0').then_some(shortcut)
    }

    pub fn is_safe(&self) -> bool {
        (self.ctrl || self.alt) && self.key.is_ascii_alphanumeric()
    }
}

impl fmt::Display for Shortcut {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl".to_owned());
        }
        if self.alt {
            parts.push("Alt".to_owned());
        }
        if self.shift {
            parts.push("Shift".to_owned());
        }
        parts.push(self.key.to_string());
        formatter.write_str(&parts.join("+"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_layout_matches_the_reference_screenshot() {
        let settings = OverlaySettings::default();
        let servers = settings.panel(PanelId::Servers).unwrap();
        assert_eq!((servers.x, servers.y, servers.width), (32.0, 48.0, 524.0));
        let settings_panel = settings.panel(PanelId::Settings).unwrap();
        assert_eq!((settings_panel.x, settings_panel.y), (1222.0, 420.0));
        assert!(settings.open(PanelId::Servers));
        assert!(!settings.open(PanelId::Browser));
    }

    #[test]
    fn panels_keep_their_place_through_a_save_and_load() {
        let mut settings = OverlaySettings::default();
        let path = std::env::temp_dir().join(format!(
            "quadra-overlay-settings-{}.toml",
            std::process::id()
        ));
        settings.panel_mut(PanelId::Notes).unwrap().x = 71.0;
        settings.panel_mut(PanelId::Notes).unwrap().pinned = true;
        settings.shortcut = "Ctrl+Shift+O".to_owned();
        let text = toml::to_string_pretty(&settings).unwrap();
        write_atomically(&path, &text).unwrap();
        let read: OverlaySettings = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(read.panel(PanelId::Notes).unwrap().x, 71.0);
        assert!(read.panel(PanelId::Notes).unwrap().pinned);
        assert_eq!(read.shortcut, "Ctrl+Shift+O");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn shortcut_text_round_trips_and_refuses_keys_without_modifiers() {
        assert_eq!(
            Shortcut::parse("Ctrl + Alt + L").unwrap().to_string(),
            "Ctrl+Alt+L"
        );
        assert!(Shortcut::parse("Ctrl+Alt+L").unwrap().is_safe());
        assert!(!Shortcut::parse("L").unwrap().is_safe());
        assert!(Shortcut::parse("Ctrl+Alt+L").is_some());
    }

    #[test]
    fn local_favorites_round_trip_and_are_optional_in_old_settings() {
        let mut settings = OverlaySettings::default();
        settings.favorites = vec![42, 7];
        let text = toml::to_string_pretty(&settings).unwrap();
        let read: OverlaySettings = toml::from_str(&text).unwrap();
        assert_eq!(read.favorites, vec![42, 7]);

        let start = text.find("favorites = [").unwrap();
        let end = start + text[start..].find(']').unwrap();
        let without_favorites = format!("{}{}", &text[..start], &text[end + 1..]);
        let read: OverlaySettings = toml::from_str(&without_favorites).unwrap();
        assert!(read.favorites.is_empty());
    }
}
