mod host;
mod manifest;
mod protocol;
mod store;

use super::background::{Progress, run_task};
use super::diagnostics::system_report;
use super::paths;
use crate::state::{AppState, Choice};
use crate::utils::{create_parent_directory, open_with_default_app, path_for_display};
use manifest::ExtensionManifest;
use protocol::{
    ApiFacts, AppFacts, DiagnosticsFacts, GraphicsFacts, ModFacts, RobloxFacts, UiRow, VrFacts,
};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub use manifest::{API_VERSION, Event as ExtensionEvent, Permission as ExtensionPermission};

thread_local! {
    static ERRORS: RefCell<BTreeMap<String, String>> = const { RefCell::new(BTreeMap::new()) };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExtensionState {
    #[default]
    Disabled,
    NeedsPermission,
    Running,
    Stopped,
    Incompatible,
    Error,
}

impl ExtensionState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Disabled => "Off",
            Self::NeedsPermission => "Permissions needed",
            Self::Running => "Running",
            Self::Stopped => "Stopped",
            Self::Incompatible => "Incompatible",
            Self::Error => "Stopped by an error",
        }
    }

    pub fn running(self) -> bool {
        self == Self::Running
    }
}

#[derive(Debug, Clone, Default)]
pub struct ExtensionSetting {
    pub key: String,
    pub label: String,
    pub description: String,
    pub value: String,
}

#[derive(Debug, Clone, Default)]
pub struct ExtensionInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub version: String,
    pub api: u32,
    pub required: Vec<ExtensionPermission>,
    pub optional: Vec<ExtensionPermission>,
    pub granted: Vec<ExtensionPermission>,
    pub subscriptions: Vec<String>,
    pub enabled: bool,
    pub status: ExtensionState,
    pub error: String,
    pub directory: String,
    pub log: String,
    pub settings: Vec<ExtensionSetting>,
    pub ui_rows: Vec<UiRow>,
}

impl ExtensionInfo {
    pub fn missing_permissions(&self) -> Vec<ExtensionPermission> {
        self.required
            .iter()
            .filter(|permission| !self.granted.contains(permission))
            .copied()
            .collect()
    }

    pub fn compatible(&self) -> bool {
        self.status != ExtensionState::Incompatible
    }
}

#[derive(Debug, Clone, Default)]
pub struct ExtensionNotification {
    pub extension: String,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Default)]
pub struct BrokenExtension {
    pub id: String,
    pub problem: String,
}

#[derive(Debug, Clone, Default)]
pub struct ExtensionsReport {
    pub extensions: Vec<ExtensionInfo>,
    pub broken: Vec<BrokenExtension>,
    pub notifications: Vec<ExtensionNotification>,
}

impl ExtensionsReport {
    pub fn running(&self) -> usize {
        self.extensions
            .iter()
            .filter(|extension| extension.status.running())
            .count()
    }

    pub fn of(&self, id: &str) -> Option<&ExtensionInfo> {
        self.extensions.iter().find(|extension| extension.id == id)
    }
}

pub fn refresh(state: &AppState) {
    state.set_extensions(build(state));
}

fn build(state: &AppState) -> ExtensionsReport {
    let paths = store::ExtensionsPaths::standard();
    let discovery = store::discover(&paths);
    let previous = state.extensions();
    let errors = ERRORS.with(|errors| errors.borrow().clone());
    let mut report = ExtensionsReport::default();

    for broken in discovery.broken {
        report.broken.push(BrokenExtension {
            id: broken.id,
            problem: broken.problem,
        });
    }

    for installed in discovery.installed {
        let manifest = installed.manifest;
        let grant = installed.granted;
        let compatibility = manifest.compatibility(env!("CARGO_PKG_VERSION"));
        let missing = manifest
            .permissions
            .iter()
            .any(|permission| !grant.granted.contains(permission));
        let running = host::is_running(&manifest.id);
        let error = errors.get(&manifest.id).cloned().unwrap_or_default();
        let status = match (&compatibility, grant.enabled, missing, running) {
            (Err(_), ..) => ExtensionState::Incompatible,
            (_, false, ..) => ExtensionState::Disabled,
            (_, true, true, _) => ExtensionState::NeedsPermission,
            (_, true, false, true) => ExtensionState::Running,
            (_, true, false, false) if !error.is_empty() => ExtensionState::Error,
            (_, true, false, false) => ExtensionState::Stopped,
        };
        let error = match &compatibility {
            Err(problem) => problem.clone(),
            Ok(()) => error,
        };
        let settings = store::settings_of(&manifest, &grant);
        let ui_rows = match running {
            true => previous
                .of(&manifest.id)
                .map(|extension| extension.ui_rows.clone())
                .unwrap_or_default(),
            false => Vec::new(),
        };

        report.extensions.push(ExtensionInfo {
            id: manifest.id.clone(),
            name: manifest.name.clone(),
            description: manifest.description.clone(),
            author: manifest.author.clone(),
            version: manifest.version.clone(),
            api: manifest.api,
            required: manifest.permissions.clone(),
            optional: manifest.optional_permissions.clone(),
            granted: grant.granted.clone(),
            subscriptions: manifest
                .subscriptions
                .iter()
                .map(|event| event.id().to_owned())
                .collect(),
            enabled: grant.enabled,
            status,
            error,
            directory: path_for_display(&installed.directory),
            log: path_for_display(&paths.log_of(&manifest.id)),
            settings: manifest
                .settings
                .iter()
                .map(|declaration| ExtensionSetting {
                    key: declaration.key.clone(),
                    label: declaration.label.clone(),
                    description: declaration.description.clone(),
                    value: settings.get(&declaration.key).cloned().unwrap_or_default(),
                })
                .collect(),
            ui_rows,
        });
    }

    report.notifications = previous.notifications;
    report
}

pub fn start_enabled(state: &AppState) {
    let paths = store::ExtensionsPaths::standard();
    let discovery = store::discover(&paths);
    let available = enabled_extensions(&discovery);
    for installed in discovery.installed {
        let manifest = &installed.manifest;
        let grant = &installed.granted;
        if let Some(dependency) = missing_dependency(manifest, &available) {
            set_error(
                &manifest.id,
                format!("Needs {dependency}, which isn't installed and enabled."),
            );
            continue;
        }
        let ready = grant.enabled
            && manifest.compatibility(env!("CARGO_PKG_VERSION")).is_ok()
            && manifest
                .permissions
                .iter()
                .all(|permission| grant.granted.contains(permission));
        if !ready {
            continue;
        }
        let settings = store::settings_of(manifest, grant);
        match host::start(state, &paths, manifest, grant, settings) {
            Ok(()) => clear_error(&manifest.id),
            Err(error) => set_error(&manifest.id, error),
        }
    }
    refresh(state);
}

pub fn shutdown(state: &AppState) {
    fire(
        state,
        ExtensionEvent::AppShutdown,
        json!({"quadra_version": env!("CARGO_PKG_VERSION")}),
    );
    host::stop_all();
}

pub fn set_enabled(state: &AppState, id: &str, enabled: bool) {
    let paths = store::ExtensionsPaths::standard();
    let discovery = store::discover(&paths);
    let available = enabled_extensions(&discovery);
    let Some(installed) = discovery
        .installed
        .into_iter()
        .find(|installed| installed.manifest.id == id)
    else {
        state.set_extensions_note(format!("{id} isn't installed anymore."));
        refresh(state);
        return;
    };
    let manifest = installed.manifest;
    if let Some(dependency) = missing_dependency(&manifest, &available) {
        state.set_extensions_note(format!(
            "{} needs {dependency}, which isn't installed and enabled.",
            manifest.name
        ));
        refresh(state);
        return;
    }
    if let Err(problem) = manifest.compatibility(env!("CARGO_PKG_VERSION")) {
        state.set_extensions_note(problem);
        refresh(state);
        return;
    }

    if !enabled {
        host::stop(id);
        save_enabled(paths, id, false);
        clear_error(id);
        refresh(state);
        return;
    }

    save_enabled(paths.clone(), id, true);
    let missing = manifest
        .permissions
        .iter()
        .filter(|permission| !installed.granted.granted.contains(permission))
        .count();
    if missing > 0 {
        state.set_extensions_note(format!(
            "{} needs you to review {missing} permission(s) before it can run.",
            manifest.name
        ));
        refresh(state);
        return;
    }

    let grant = store::grant_for(&paths, id);
    let settings = store::settings_of(&manifest, &grant);
    match host::start(state, &paths, &manifest, &grant, settings) {
        Ok(()) => {
            clear_error(id);
            state.set_extensions_note(format!("{} is running.", manifest.name));
        }
        Err(error) => {
            set_error(id, error.clone());
            state.set_extensions_note(error);
        }
    }
    refresh(state);
}

pub fn grant_and_enable(state: &AppState, id: &str) {
    let paths = store::ExtensionsPaths::standard();
    let discovery = store::discover(&paths);
    let Some(installed) = discovery
        .installed
        .into_iter()
        .find(|installed| installed.manifest.id == id)
    else {
        state.set_extensions_note(format!("{id} isn't installed anymore."));
        refresh(state);
        return;
    };
    if let Err(problem) = store::grant_permissions(&paths, id, &installed.manifest.permissions) {
        state.set_extensions_note(format!("Quadra couldn't save the permissions: {problem:#}"));
        refresh(state);
        return;
    }
    refresh(state);
    set_enabled(state, id, true);
}

pub fn install(state: &AppState, source: PathBuf) {
    let paths = store::ExtensionsPaths::standard();
    run_task(
        state,
        move |progress: &Progress| {
            progress.step("Checking the extension package");
            store::install(&paths, &source)
        },
        |state, id| {
            state.set_extensions_note(format!(
                "{id} is installed. Review its permissions before enabling it."
            ));
            refresh(state);
        },
    );
}

pub fn update(state: &AppState, id: String, source: PathBuf) {
    let paths = store::ExtensionsPaths::standard();
    let was_enabled = store::grant_for(&paths, &id).enabled;
    let previous = store::discover(&paths)
        .installed
        .into_iter()
        .find(|installed| installed.manifest.id == id)
        .map(|installed| installed.manifest.permissions)
        .unwrap_or_default();
    host::stop(&id);
    let note_id = id.clone();
    run_task(
        state,
        move |progress: &Progress| {
            progress.step("Checking the extension package");
            store::update(&paths, &id, &source)
        },
        move |state, _| {
            let paths = store::ExtensionsPaths::standard();
            let required = store::discover(&paths)
                .installed
                .into_iter()
                .find(|installed| installed.manifest.id == note_id)
                .map(|installed| installed.manifest.permissions)
                .unwrap_or_default();
            let new_permissions = required
                .iter()
                .any(|permission| !previous.contains(permission));
            if new_permissions {
                let _ = store::revoke_permissions(&paths, &note_id);
                state.set_extensions_note(format!(
                    "{note_id} is updated and wants new permissions. Review them before enabling it."
                ));
            } else {
                state.set_extensions_note(format!("{note_id} is updated."));
            }
            refresh(state);
            if was_enabled && !new_permissions {
                set_enabled(state, &note_id, true);
            }
        },
    );
}

pub fn remove(state: &AppState, id: String) {
    host::stop(&id);
    clear_error(&id);
    let paths = store::ExtensionsPaths::standard();
    let note_id = id.clone();
    run_task(
        state,
        move |progress: &Progress| {
            progress.step("Removing the extension");
            store::remove(&paths, &id)
        },
        move |state, _| {
            state.set_extensions_note(format!("{note_id} is removed."));
            refresh(state);
        },
    );
}

pub fn open_folder() {
    let paths = store::ExtensionsPaths::standard();
    if create_parent_directory(&paths.root.join("placeholder")).is_err() {
        return;
    }
    open_with_default_app(paths.root);
}

pub fn configuration_saved(state: &AppState) {
    if host::running_count() == 0 {
        return;
    }
    fire(state, ExtensionEvent::ConfigSaved, json!({"saved": true}));
}

pub fn fire(state: &AppState, event: ExtensionEvent, payload: Value) {
    if host::running_count() == 0 {
        return;
    }
    host::fire(state, event, payload);
}

pub fn push_notification(state: &AppState, id: &str, title: String, body: String) {
    let mut report = state.extensions();
    let extension = report
        .of(id)
        .map(|extension| extension.name.clone())
        .unwrap_or_else(|| id.to_owned());
    report.notifications.push(ExtensionNotification {
        extension,
        title: title
            .chars()
            .take(protocol::MAX_NOTIFICATION_TITLE)
            .collect(),
        body: body.chars().take(protocol::MAX_NOTIFICATION_BODY).collect(),
    });
    while report.notifications.len() > 50 {
        report.notifications.remove(0);
    }
    state.set_extensions(report);
}

pub fn set_ui_rows(state: &AppState, id: &str, rows: Vec<UiRow>) {
    let mut report = state.extensions();
    if let Some(extension) = report
        .extensions
        .iter_mut()
        .find(|extension| extension.id == id)
    {
        extension.ui_rows = rows;
        state.set_extensions(report);
    }
}

pub fn host_exited(state: &AppState, id: &str, reason: String) {
    set_error(id, reason);
    refresh(state);
}

fn enabled_extensions(discovery: &store::Discovery) -> BTreeMap<String, bool> {
    discovery
        .installed
        .iter()
        .map(|installed| (installed.manifest.id.clone(), installed.granted.enabled))
        .collect()
}

fn missing_dependency(
    manifest: &ExtensionManifest,
    available: &BTreeMap<String, bool>,
) -> Option<String> {
    manifest
        .dependencies
        .iter()
        .find(|dependency| !available.get(*dependency).copied().unwrap_or(false))
        .cloned()
}

fn save_enabled(paths: store::ExtensionsPaths, id: &str, enabled: bool) {
    let _ = store::set_enabled(&paths, id, enabled);
}

pub fn renderer_changed(state: &AppState) {
    fire(
        state,
        ExtensionEvent::GraphicsRendererChanged,
        json!({"renderer": state.renderer().label()}),
    );
}

fn set_error(id: &str, error: String) {
    ERRORS.with(|errors| errors.borrow_mut().insert(id.to_owned(), error));
}

fn clear_error(id: &str) {
    ERRORS.with(|errors| errors.borrow_mut().remove(id));
}

pub fn facts(state: &AppState) -> ApiFacts {
    let vr_report = state.vr_report();
    let runtime = vr_report.active_runtime();
    ApiFacts {
        app: AppFacts {
            quadra_version: env!("CARGO_PKG_VERSION").to_owned(),
            platform: std::env::consts::OS.to_owned(),
            runtime: session_runtime(),
        },
        roblox: RobloxFacts {
            player_installed: state.roblox_installed(),
            player_version: state.roblox_version(),
            studio_installed: state.studio_installed(),
            studio_version: state.studio_version(),
            running: state.running(),
            running_client: match state.running_client() {
                crate::state::Client::Player => "player",
                crate::state::Client::Studio => "studio",
            }
            .to_owned(),
            can_play: state.can_play(),
        },
        graphics: GraphicsFacts {
            renderer: state.renderer().label().to_owned(),
            vulkan: !system_report::vulkan_drivers().is_empty(),
            opengl: opengl_present(),
            zink: zink_present(),
        },
        vr: VrFacts {
            enabled: state.vr(),
            mirror: state.vr_mirror(),
            render_scale: state.vr_render_scale(),
            zink: state.vr_zink(),
            runtime: runtime
                .map(|runtime| runtime.name.clone())
                .unwrap_or_default(),
            runtime_kind: runtime
                .map(|runtime| runtime.kind.label().to_owned())
                .unwrap_or_default(),
        },
        mods: state
            .mods_report()
            .units
            .iter()
            .map(|unit| ModFacts {
                name: unit.name.clone(),
                enabled: unit.enabled,
            })
            .collect(),
        diagnostics: DiagnosticsFacts {
            failing: state.health_report().count(super::Health::Fail),
            warnings: state.health_report().count(super::Health::Warn),
            ready: state.health_report().count(super::Health::Pass),
            checked_at: state.health_report().checked_at,
        },
        config: config_values(state),
    }
}

fn config_values(state: &AppState) -> BTreeMap<String, Value> {
    let mut values = BTreeMap::new();
    values.insert("renderer".to_owned(), json!(state.renderer().label()));
    values.insert("refresh_rate".to_owned(), json!(state.refresh_rate()));
    values.insert(
        "presentation_mode".to_owned(),
        json!(state.presentation_mode().label()),
    );
    values.insert("mangohud".to_owned(), json!(state.mangohud()));
    values.insert("video_memory_mb".to_owned(), json!(state.video_memory_mb()));
    values.insert("custom_mods".to_owned(), json!(state.custom_mods()));
    values.insert(
        "preferred_region".to_owned(),
        json!(state.preferred_region()),
    );
    values.insert("vr".to_owned(), json!(state.vr()));
    values.insert("vr_render_scale".to_owned(), json!(state.vr_render_scale()));
    values.insert("vr_mirror".to_owned(), json!(state.vr_mirror()));
    values.insert("vr_zink".to_owned(), json!(state.vr_zink()));
    values
}

fn session_runtime() -> String {
    match std::env::var("XDG_SESSION_TYPE") {
        Ok(kind) if !kind.trim().is_empty() => kind,
        _ => match std::env::var("WAYLAND_DISPLAY") {
            Ok(display) if !display.is_empty() => "wayland".to_owned(),
            _ => "x11".to_owned(),
        },
    }
}

fn opengl_present() -> bool {
    const FOLDERS: [&str; 6] = [
        "/usr/lib",
        "/usr/lib64",
        "/usr/lib/x86_64-linux-gnu",
        "/usr/lib/aarch64-linux-gnu",
        "/usr/lib/i386-linux-gnu",
        "/usr/lib/arm-linux-gnueabihf",
    ];
    FOLDERS.iter().any(|folder| {
        std::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .any(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("libGL.so.1")
            })
    })
}

fn zink_present() -> bool {
    std::fs::read_dir("/usr/share/glvnd/egl_vendor.d")
        .into_iter()
        .flatten()
        .flatten()
        .any(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .to_ascii_lowercase()
                .contains("mesa")
        })
}

pub fn extensions_folder() -> PathBuf {
    paths::quadra_data_directory().join("extensions")
}

pub fn log_path(id: &str) -> PathBuf {
    paths::logs_directory()
        .join("extensions")
        .join(format!("{id}.log"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_knows_which_extensions_run() {
        let mut report = ExtensionsReport::default();
        report.extensions.push(ExtensionInfo {
            status: ExtensionState::Running,
            ..ExtensionInfo::default()
        });
        report.extensions.push(ExtensionInfo::default());

        assert_eq!(report.running(), 1);
    }

    #[test]
    fn missing_permissions_are_listed() {
        let info = ExtensionInfo {
            required: vec![ExtensionPermission::AppRead, ExtensionPermission::VrRead],
            granted: vec![ExtensionPermission::AppRead],
            ..ExtensionInfo::default()
        };

        assert_eq!(
            info.missing_permissions(),
            vec![ExtensionPermission::VrRead]
        );
    }

    #[test]
    fn config_keys_do_not_include_sign_in_settings() {
        let keys: Vec<&str> = protocol::CONFIG_KEYS.to_vec();
        assert!(keys.contains(&"renderer"));
        assert!(keys.contains(&"vr"));
        for secret in ["prefix", "signed-in", "cookie", "token", "password", "auth"] {
            assert!(!keys.iter().any(|key| key.contains(secret)));
        }
    }

    #[test]
    fn every_example_manifest_is_valid() {
        let manifests = [
            include_str!("../../extensions/examples/01-app-info/manifest.toml"),
            include_str!("../../extensions/examples/02-session-notifier/manifest.toml"),
            include_str!("../../extensions/examples/03-launch-notifier/manifest.toml"),
            include_str!("../../extensions/examples/04-graphics-status/manifest.toml"),
            include_str!("../../extensions/examples/05-vr-status/manifest.toml"),
            include_str!("../../extensions/examples/06-settings-demo/manifest.toml"),
            include_str!("../../extensions/examples/07-multi-event/manifest.toml"),
            include_str!("../../extensions/examples/08-ui-panel/manifest.toml"),
            include_str!("../../extensions/template/manifest.toml"),
        ];
        for manifest in manifests {
            let parsed = ExtensionManifest::parse(manifest)
                .unwrap_or_else(|problem| panic!("{problem}\n{manifest}"));
            assert!(!parsed.subscriptions.is_empty());
        }
    }

    #[test]
    fn a_dependency_must_be_installed_and_enabled() {
        let manifest = ExtensionManifest::parse(
            "id = \"org.quadra.dependent\"\nname = \"Dependent\"\nversion = \"1.0.0\"\nentry = [\"sh\"]\ndependencies = [\"org.quadra.base\"]",
        )
        .unwrap();
        let mut available = BTreeMap::new();
        assert_eq!(
            missing_dependency(&manifest, &available),
            Some("org.quadra.base".to_owned())
        );
        available.insert("org.quadra.base".to_owned(), false);
        assert!(missing_dependency(&manifest, &available).is_some());
        available.insert("org.quadra.base".to_owned(), true);
        assert!(missing_dependency(&manifest, &available).is_none());
    }

    #[test]
    fn extension_states_have_labels() {
        assert_eq!(ExtensionState::Running.label(), "Running");
        assert!(ExtensionState::Running.running());
        assert!(!ExtensionState::Disabled.running());
    }
}
