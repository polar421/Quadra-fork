use serde::Deserialize;
use std::collections::BTreeSet;

pub const API_VERSION: u32 = 1;
pub const MANIFEST_FILE: &str = "manifest.toml";

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    AppRead,
    RobloxRead,
    SessionEvents,
    LaunchControl,
    ConfigRead,
    ConfigWrite,
    GraphicsRead,
    VrRead,
    ModsRead,
    NotificationsCreate,
    LogsWrite,
    DiagnosticsRead,
    UiContribute,
}

impl Permission {
    pub const ALL: [Self; 13] = [
        Self::AppRead,
        Self::RobloxRead,
        Self::SessionEvents,
        Self::LaunchControl,
        Self::ConfigRead,
        Self::ConfigWrite,
        Self::GraphicsRead,
        Self::VrRead,
        Self::ModsRead,
        Self::NotificationsCreate,
        Self::LogsWrite,
        Self::DiagnosticsRead,
        Self::UiContribute,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::AppRead => "app.read",
            Self::RobloxRead => "roblox.read",
            Self::SessionEvents => "session.events",
            Self::LaunchControl => "launch.control",
            Self::ConfigRead => "config.read",
            Self::ConfigWrite => "config.write",
            Self::GraphicsRead => "graphics.read",
            Self::VrRead => "vr.read",
            Self::ModsRead => "mods.read",
            Self::NotificationsCreate => "notifications.create",
            Self::LogsWrite => "logs.write",
            Self::DiagnosticsRead => "diagnostics.read",
            Self::UiContribute => "ui.contribute",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::AppRead => "Read Quadra's version, API version, platform and app state",
            Self::RobloxRead => {
                "Read whether Roblox and Studio are installed, their versions and whether one is running"
            }
            Self::SessionEvents => "Receive Roblox and Studio lifecycle events",
            Self::LaunchControl => "Ask Quadra to launch Roblox or stop the running game",
            Self::ConfigRead => "Read the settings Quadra allows extensions to read",
            Self::ConfigWrite => "Write this extension's own settings and nothing else",
            Self::GraphicsRead => {
                "Read the selected renderer and whether Vulkan, OpenGL and zink are present"
            }
            Self::VrRead => "Read whether VR is on, the active runtime and the VR settings",
            Self::ModsRead => {
                "Read the names and enabled state of installed mods, never their files"
            }
            Self::NotificationsCreate => {
                "Show notifications attributed to the extension inside Quadra"
            }
            Self::LogsWrite => "Write to the extension's own log file",
            Self::DiagnosticsRead => "Read a summary of the last Quadra health check",
            Self::UiContribute => "Add a labelled status panel to the extension's own card",
        }
    }

    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|permission| permission.id() == id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Event {
    AppReady,
    AppShutdown,
    ConfigSaved,
    RobloxLaunchStarted,
    RobloxRunning,
    RobloxLaunchFailed,
    RobloxClosed,
    RobloxVersionChanged,
    StudioLaunchStarted,
    StudioLaunched,
    StudioLaunchFailed,
    StudioClosed,
    GraphicsRendererChanged,
    VrModeChanged,
}

impl Event {
    pub const ALL: [Self; 14] = [
        Self::AppReady,
        Self::AppShutdown,
        Self::ConfigSaved,
        Self::RobloxLaunchStarted,
        Self::RobloxRunning,
        Self::RobloxLaunchFailed,
        Self::RobloxClosed,
        Self::RobloxVersionChanged,
        Self::StudioLaunchStarted,
        Self::StudioLaunched,
        Self::StudioLaunchFailed,
        Self::StudioClosed,
        Self::GraphicsRendererChanged,
        Self::VrModeChanged,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::AppReady => "app.ready",
            Self::AppShutdown => "app.shutdown",
            Self::ConfigSaved => "config.saved",
            Self::RobloxLaunchStarted => "roblox.launch_started",
            Self::RobloxRunning => "roblox.running",
            Self::RobloxLaunchFailed => "roblox.launch_failed",
            Self::RobloxClosed => "roblox.closed",
            Self::RobloxVersionChanged => "roblox.version_changed",
            Self::StudioLaunchStarted => "studio.launch_started",
            Self::StudioLaunched => "studio.launched",
            Self::StudioLaunchFailed => "studio.launch_failed",
            Self::StudioClosed => "studio.closed",
            Self::GraphicsRendererChanged => "graphics.renderer_changed",
            Self::VrModeChanged => "vr.mode_changed",
        }
    }

    pub fn permission(self) -> Permission {
        match self {
            Self::AppReady | Self::AppShutdown => Permission::AppRead,
            Self::ConfigSaved => Permission::ConfigRead,
            Self::RobloxLaunchStarted
            | Self::RobloxRunning
            | Self::RobloxLaunchFailed
            | Self::RobloxClosed
            | Self::StudioLaunchStarted
            | Self::StudioLaunched
            | Self::StudioLaunchFailed
            | Self::StudioClosed => Permission::SessionEvents,
            Self::RobloxVersionChanged => Permission::RobloxRead,
            Self::GraphicsRendererChanged => Permission::GraphicsRead,
            Self::VrModeChanged => Permission::VrRead,
        }
    }

    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|event| event.id() == id)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    pub version: String,
    #[serde(default)]
    pub api: Option<u32>,
    #[serde(default)]
    pub min_quadra: String,
    pub entry: Vec<String>,
    #[serde(default)]
    pub subscriptions: Vec<String>,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub optional_permissions: Vec<String>,
    #[serde(default)]
    pub dependencies: Vec<String>,
    #[serde(default)]
    pub settings: Vec<SettingDeclaration>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingDeclaration {
    pub key: String,
    pub label: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub default: String,
}

#[derive(Debug, Clone)]
pub struct ExtensionManifest {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub version: String,
    pub api: u32,
    pub min_quadra: String,
    pub entry: Vec<String>,
    pub permissions: Vec<Permission>,
    pub optional_permissions: Vec<Permission>,
    pub subscriptions: Vec<Event>,
    pub dependencies: Vec<String>,
    pub settings: Vec<SettingDeclaration>,
}

impl ExtensionManifest {
    pub fn parse(text: &str) -> Result<Self, String> {
        let raw: Manifest = toml::from_str(text).map_err(|error| error.to_string())?;
        Self::validate(raw)
    }

    fn validate(raw: Manifest) -> Result<Self, String> {
        if !id_looks_right(&raw.id) {
            return Err(format!(
                "The extension ID {:?} must be 3 to 64 characters of lowercase letters, digits, '.', '-' or '_', and must start and end with a letter or digit.",
                raw.id
            ));
        }
        if raw.name.trim().is_empty() || raw.name.chars().count() > 80 {
            return Err("The display name must be 1 to 80 characters.".to_owned());
        }
        if raw.description.chars().count() > 400 {
            return Err("The description is longer than 400 characters.".to_owned());
        }
        if version_parts(&raw.version).is_none() {
            return Err(format!(
                "The version {:?} isn't a version like 1.2.3.",
                raw.version
            ));
        }
        if !raw.min_quadra.is_empty() && version_parts(&raw.min_quadra).is_none() {
            return Err(format!(
                "min_quadra {:?} isn't a version like 0.50.0.",
                raw.min_quadra
            ));
        }
        let api = raw.api.unwrap_or(API_VERSION);
        if api != API_VERSION {
            return Err(format!(
                "This extension is built for API {api}, but Quadra speaks API {API_VERSION}."
            ));
        }
        if raw.entry.is_empty() || raw.entry.len() > 16 {
            return Err("entry needs a program and up to 15 arguments.".to_owned());
        }
        if raw.entry[0].trim().is_empty() {
            return Err("The first entry item must be the program to run.".to_owned());
        }
        if raw.entry.iter().any(|part| part.contains('\0')) {
            return Err("entry can't contain NUL characters.".to_owned());
        }

        let mut permissions = Vec::new();
        for id in &raw.permissions {
            let permission = Permission::parse(id)
                .ok_or_else(|| format!("{id:?} is not a permission Quadra can grant."))?;
            if !permissions.contains(&permission) {
                permissions.push(permission);
            }
        }
        let mut optional_permissions = Vec::new();
        for id in &raw.optional_permissions {
            let permission = Permission::parse(id)
                .ok_or_else(|| format!("{id:?} is not a permission Quadra can grant."))?;
            if !permissions.contains(&permission) && !optional_permissions.contains(&permission) {
                optional_permissions.push(permission);
            }
        }

        let mut subscriptions = Vec::new();
        for id in &raw.subscriptions {
            let event =
                Event::parse(id).ok_or_else(|| format!("{id:?} is not a hook Quadra can send."))?;
            if !permissions.contains(&event.permission()) {
                return Err(format!(
                    "Subscribing to {id:?} needs the {:?} permission.",
                    event.permission().id()
                ));
            }
            if !subscriptions.contains(&event) {
                subscriptions.push(event);
            }
        }

        let mut seen_settings = BTreeSet::new();
        for setting in &raw.settings {
            if !setting.key_looks_right() {
                return Err(format!(
                    "The setting key {:?} must be 1 to 40 characters of lowercase letters, digits, '.', '-' or '_'.",
                    setting.key
                ));
            }
            if !seen_settings.insert(setting.key.clone()) {
                return Err(format!("The setting {:?} is declared twice.", setting.key));
            }
            if setting.label.trim().is_empty() {
                return Err(format!("The setting {:?} needs a label.", setting.key));
            }
        }

        let mut dependencies = Vec::new();
        for id in &raw.dependencies {
            if !id_looks_right(id) {
                return Err(format!("The dependency {id:?} isn't an extension ID."));
            }
            dependencies.push(id.clone());
        }

        Ok(Self {
            id: raw.id,
            name: raw.name,
            description: raw.description,
            author: raw.author,
            version: raw.version,
            api,
            min_quadra: raw.min_quadra,
            entry: raw.entry,
            permissions,
            optional_permissions,
            subscriptions,
            dependencies,
            settings: raw.settings,
        })
    }

    pub fn compatibility(&self, quadra_version: &str) -> Result<(), String> {
        if self.api != API_VERSION {
            return Err(format!(
                "This extension is built for API {}, but Quadra speaks API {API_VERSION}.",
                self.api
            ));
        }
        if !self.min_quadra.is_empty() && !version_at_least(quadra_version, &self.min_quadra) {
            return Err(format!(
                "This extension needs Quadra {} or newer, and this is {quadra_version}.",
                self.min_quadra
            ));
        }
        Ok(())
    }
}

impl SettingDeclaration {
    fn key_looks_right(&self) -> bool {
        let length = self.key.chars().count();
        (1..=40).contains(&length)
            && self.key.chars().all(|character| {
                character.is_ascii_lowercase()
                    || character.is_ascii_digit()
                    || ".-_".contains(character)
            })
    }
}

fn id_looks_right(id: &str) -> bool {
    let length = id.chars().count();
    (3..=64).contains(&length)
        && id
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_alphanumeric())
        && id
            .chars()
            .last()
            .is_some_and(|character| character.is_ascii_alphanumeric())
        && id.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || ".-_".contains(character)
        })
        && !id.contains("..")
}

pub fn version_parts(text: &str) -> Option<(u64, u64, u64)> {
    let core = text.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    match parts.next() {
        Some(_) => None,
        None => Some((major, minor, patch)),
    }
}

pub fn version_at_least(have: &str, required: &str) -> bool {
    match (version_parts(have), version_parts(required)) {
        (Some(have), Some(required)) => have >= required,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(extra: &str) -> String {
        format!(
            "id = \"org.quadra.example\"\nname = \"Example\"\nversion = \"1.0.0\"\nentry = [\"python3\", \"main.py\"]\n{extra}"
        )
    }

    #[test]
    fn a_normal_manifest_is_accepted() {
        let parsed = ExtensionManifest::parse(&manifest(
            "api = 1\nsubscriptions = [\"roblox.running\"]\npermissions = [\"session.events\", \"logs.write\"]\n[[settings]]\nkey = \"sound\"\nlabel = \"Play a sound\"\ndefault = \"true\"\n",
        ))
        .unwrap();

        assert_eq!(parsed.id, "org.quadra.example");
        assert_eq!(parsed.permissions.len(), 2);
        assert_eq!(parsed.subscriptions, vec![Event::RobloxRunning]);
        assert_eq!(parsed.settings.len(), 1);
    }

    #[test]
    fn invalid_permissions_are_refused() {
        let error =
            ExtensionManifest::parse(&manifest("permissions = [\"files.write\"]\n")).unwrap_err();

        assert!(error.contains("files.write"));
        assert!(ExtensionManifest::parse(&manifest("permissions = [\"root\"]\n")).is_err());
    }

    #[test]
    fn a_subscription_needs_its_permission() {
        let error = ExtensionManifest::parse(&manifest("subscriptions = [\"roblox.running\"]\n"))
            .unwrap_err();

        assert!(error.contains("session.events"));
    }

    #[test]
    fn unknown_hooks_are_refused() {
        let error = ExtensionManifest::parse(&manifest(
            "permissions = [\"session.events\"]\nsubscriptions = [\"roblox.crashed\"]\n",
        ))
        .unwrap_err();

        assert!(error.contains("roblox.crashed"));
    }

    #[test]
    fn ids_versions_and_settings_are_validated() {
        assert!(
            ExtensionManifest::parse(&manifest("").replace("org.quadra.example", "Bad ID"))
                .is_err()
        );
        assert!(ExtensionManifest::parse(&manifest("").replace("1.0.0", "one")).is_err());
        assert!(
            ExtensionManifest::parse(&manifest(
                "[[settings]]\nkey = \"Sound\"\nlabel = \"Sound\"\n"
            ))
            .is_err()
        );
        assert!(ExtensionManifest::parse(&manifest(
            "[[settings]]\nkey = \"sound\"\nlabel = \"Sound\"\n[[settings]]\nkey = \"sound\"\nlabel = \"Again\"\n"
        ))
        .is_err());
        assert!(ExtensionManifest::parse(&manifest("api = 2\n")).is_err());
    }

    #[test]
    fn compatibility_compares_api_and_versions() {
        let parsed = ExtensionManifest::parse(&manifest("min_quadra = \"0.49.0\"\n")).unwrap();
        assert!(parsed.compatibility("0.50.0").is_ok());
        assert!(parsed.compatibility("0.48.9").is_err());

        let newer = ExtensionManifest::parse(&manifest("min_quadra = \"0.51.0\"\n")).unwrap();
        assert!(newer.compatibility("0.50.0-alpha.3").is_err());
    }

    #[test]
    fn optional_permissions_are_declared_but_not_required() {
        let parsed = ExtensionManifest::parse(&manifest(
            "permissions = [\"app.read\"]\noptional_permissions = [\"vr.read\"]\n",
        ))
        .unwrap();

        assert_eq!(parsed.permissions, vec![Permission::AppRead]);
        assert_eq!(parsed.optional_permissions, vec![Permission::VrRead]);
    }

    #[test]
    fn version_comparison_ignores_prerelease_suffixes() {
        assert!(version_at_least("0.50.0-alpha.3", "0.50.0"));
        assert!(version_at_least("0.50.1", "0.50.0"));
        assert!(!version_at_least("0.49.9", "0.50.0"));
        assert!(!version_at_least("nonsense", "0.50.0"));
    }
}
