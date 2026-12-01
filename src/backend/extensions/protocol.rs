use super::manifest::{API_VERSION, Event, Permission};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const PROTOCOL_NAME: &str = "quadra-extension";
pub const PROTOCOL_VERSION: u32 = 1;
pub const MAX_LINE_BYTES: usize = 64 * 1024;
pub const MAX_UI_ROWS: usize = 12;
pub const MAX_UI_LABEL: usize = 40;
pub const MAX_UI_VALUE: usize = 120;
pub const MAX_NOTIFICATION_TITLE: usize = 80;
pub const MAX_NOTIFICATION_BODY: usize = 400;
pub const MAX_LOG_MESSAGE: usize = 2000;

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Incoming {
    Request {
        id: u64,
        method: String,
        #[serde(default)]
        params: Value,
    },
    Log {
        #[serde(default)]
        level: Option<String>,
        message: String,
    },
    Notify {
        title: String,
        body: String,
    },
    Ui {
        rows: Vec<UiRow>,
    },
    Ready,
}

impl Incoming {
    pub fn parse(line: &str) -> Result<Self, String> {
        serde_json::from_str(line).map_err(|error| error.to_string())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiRow {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Default)]
pub struct AppFacts {
    pub quadra_version: String,
    pub platform: String,
    pub runtime: String,
}

#[derive(Debug, Clone, Default)]
pub struct RobloxFacts {
    pub player_installed: bool,
    pub player_version: String,
    pub studio_installed: bool,
    pub studio_version: String,
    pub running: bool,
    pub running_client: String,
    pub can_play: bool,
}

#[derive(Debug, Clone, Default)]
pub struct GraphicsFacts {
    pub renderer: String,
    pub vulkan: bool,
    pub opengl: bool,
    pub zink: bool,
}

#[derive(Debug, Clone, Default)]
pub struct VrFacts {
    pub enabled: bool,
    pub mirror: bool,
    pub render_scale: u32,
    pub zink: bool,
    pub runtime: String,
    pub runtime_kind: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModFacts {
    pub name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Default)]
pub struct DiagnosticsFacts {
    pub failing: usize,
    pub warnings: usize,
    pub ready: usize,
    pub checked_at: u64,
}

#[derive(Debug, Clone, Default)]
pub struct ApiFacts {
    pub app: AppFacts,
    pub roblox: RobloxFacts,
    pub graphics: GraphicsFacts,
    pub vr: VrFacts,
    pub mods: Vec<ModFacts>,
    pub diagnostics: DiagnosticsFacts,
    pub config: BTreeMap<String, Value>,
}

pub struct ApiContext<'a> {
    pub permissions: &'a [Permission],
    pub declared_settings: &'a [String],
    pub settings: &'a BTreeMap<String, String>,
    pub facts: &'a ApiFacts,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RequestOutcome {
    Value(Value),
    Notify { title: String, body: String },
    Log { level: String, message: String },
    Ui { rows: Vec<UiRow> },
    LaunchClient,
    StopClient,
    SetSetting { key: String, value: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    pub code: &'static str,
    pub message: String,
}

impl ApiError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

pub const CONFIG_KEYS: [&str; 11] = [
    "renderer",
    "refresh_rate",
    "presentation_mode",
    "mangohud",
    "video_memory_mb",
    "custom_mods",
    "preferred_region",
    "vr",
    "vr_render_scale",
    "vr_mirror",
    "vr_zink",
];

pub fn dispatch(
    context: &ApiContext,
    method: &str,
    params: &Value,
) -> Result<RequestOutcome, ApiError> {
    let required = required_permission(method).ok_or_else(|| {
        ApiError::new(
            "unknown_method",
            format!("{method:?} is not a Quadra API method."),
        )
    })?;
    if !context.permissions.contains(&required) {
        return Err(ApiError::new(
            "permission_denied",
            format!(
                "{method} needs the {:?} permission, which this extension doesn't have.",
                required.id()
            ),
        ));
    }

    match method {
        "app.info" => Ok(RequestOutcome::Value(json!({
            "quadra_version": context.facts.app.quadra_version,
            "api_version": API_VERSION,
            "platform": context.facts.app.platform,
            "runtime": context.facts.app.runtime,
            "protocol": PROTOCOL_VERSION,
        }))),
        "roblox.status" => Ok(RequestOutcome::Value(json!({
            "player_installed": context.facts.roblox.player_installed,
            "player_version": context.facts.roblox.player_version,
            "studio_installed": context.facts.roblox.studio_installed,
            "studio_version": context.facts.roblox.studio_version,
            "running": context.facts.roblox.running,
            "running_client": context.facts.roblox.running_client,
        }))),
        "launch.status" => Ok(RequestOutcome::Value(json!({
            "can_play": context.facts.roblox.can_play,
            "running": context.facts.roblox.running,
            "running_client": context.facts.roblox.running_client,
        }))),
        "config.get" => {
            let key = string_param(params, "key")?;
            let value = context.facts.config.get(&key).ok_or_else(|| {
                ApiError::new(
                    "unknown_setting",
                    format!("{key:?} isn't a setting extensions may read."),
                )
            })?;
            Ok(RequestOutcome::Value(json!({ "key": key, "value": value })))
        }
        "config.list" => Ok(RequestOutcome::Value(json!({
            "keys": CONFIG_KEYS,
        }))),
        "settings.get" => {
            let key = setting_key(context, params)?;
            Ok(RequestOutcome::Value(json!({
                "key": key,
                "value": context.settings.get(&key).cloned().unwrap_or_default(),
            })))
        }
        "settings.set" => {
            let key = setting_key(context, params)?;
            let value = string_param(params, "value")?;
            if value.chars().count() > 500 {
                return Err(ApiError::new(
                    "invalid_params",
                    "Setting values are limited to 500 characters.",
                ));
            }
            Ok(RequestOutcome::SetSetting { key, value })
        }
        "graphics.status" => Ok(RequestOutcome::Value(json!({
            "renderer": context.facts.graphics.renderer,
            "vulkan": context.facts.graphics.vulkan,
            "opengl": context.facts.graphics.opengl,
            "zink": context.facts.graphics.zink,
        }))),
        "vr.status" => Ok(RequestOutcome::Value(json!({
            "enabled": context.facts.vr.enabled,
            "mirror": context.facts.vr.mirror,
            "render_scale": context.facts.vr.render_scale,
            "zink": context.facts.vr.zink,
            "runtime": context.facts.vr.runtime,
            "runtime_kind": context.facts.vr.runtime_kind,
        }))),
        "mods.list" => Ok(RequestOutcome::Value(json!({
            "mods": context.facts.mods,
        }))),
        "diagnostics.summary" => Ok(RequestOutcome::Value(json!({
            "failing": context.facts.diagnostics.failing,
            "warnings": context.facts.diagnostics.warnings,
            "ready": context.facts.diagnostics.ready,
            "checked_at": context.facts.diagnostics.checked_at,
        }))),
        "notifications.create" => {
            let title = limited_param(params, "title", MAX_NOTIFICATION_TITLE)?;
            let body = limited_param(params, "body", MAX_NOTIFICATION_BODY)?;
            Ok(RequestOutcome::Notify { title, body })
        }
        "logs.write" => {
            let message = limited_param(params, "message", MAX_LOG_MESSAGE)?;
            let level = match params.get("level").and_then(Value::as_str) {
                Some("error") => "error",
                Some("warn") => "warn",
                Some("debug") => "debug",
                _ => "info",
            };
            Ok(RequestOutcome::Log {
                level: level.to_owned(),
                message,
            })
        }
        "ui.set" => {
            let rows = params
                .get("rows")
                .and_then(Value::as_array)
                .ok_or_else(|| ApiError::new("invalid_params", "rows must be a list."))?;
            if rows.len() > MAX_UI_ROWS {
                return Err(ApiError::new(
                    "invalid_params",
                    format!("At most {MAX_UI_ROWS} rows can be shown."),
                ));
            }
            let mut seen = Vec::new();
            let mut cleaned = Vec::new();
            for row in rows {
                let label = row.get("label").and_then(Value::as_str).unwrap_or_default();
                let value = row.get("value").and_then(Value::as_str).unwrap_or_default();
                let label = label.trim();
                let value = value.trim();
                if label.is_empty()
                    || label.chars().count() > MAX_UI_LABEL
                    || value.chars().count() > MAX_UI_VALUE
                {
                    return Err(ApiError::new(
                        "invalid_params",
                        format!(
                            "A row needs a label of 1 to {MAX_UI_LABEL} characters and a value of at most {MAX_UI_VALUE}."
                        ),
                    ));
                }
                if !seen.contains(&label.to_owned()) {
                    seen.push(label.to_owned());
                    cleaned.push(UiRow {
                        label: label.to_owned(),
                        value: value.to_owned(),
                    });
                }
            }
            Ok(RequestOutcome::Ui { rows: cleaned })
        }
        "launch.player" => Ok(RequestOutcome::LaunchClient),
        "launch.stop" => Ok(RequestOutcome::StopClient),
        other => Err(ApiError::new(
            "unknown_method",
            format!("{other:?} is not a Quadra API method."),
        )),
    }
}

pub fn required_permission(method: &str) -> Option<Permission> {
    match method {
        "app.info" => Some(Permission::AppRead),
        "roblox.status" => Some(Permission::RobloxRead),
        "launch.status" => Some(Permission::RobloxRead),
        "config.get" | "config.list" | "settings.get" => Some(Permission::ConfigRead),
        "settings.set" => Some(Permission::ConfigWrite),
        "graphics.status" => Some(Permission::GraphicsRead),
        "vr.status" => Some(Permission::VrRead),
        "mods.list" => Some(Permission::ModsRead),
        "diagnostics.summary" => Some(Permission::DiagnosticsRead),
        "notifications.create" => Some(Permission::NotificationsCreate),
        "logs.write" => Some(Permission::LogsWrite),
        "ui.set" => Some(Permission::UiContribute),
        "launch.player" | "launch.stop" => Some(Permission::LaunchControl),
        _ => None,
    }
}

pub fn response_message(id: u64, result: Result<Value, ApiError>) -> Value {
    match result {
        Ok(result) => json!({"type": "response", "id": id, "ok": true, "result": result}),
        Err(error) => json!({
            "type": "response",
            "id": id,
            "ok": false,
            "error": {"code": error.code, "message": error.message},
        }),
    }
}

pub fn shutdown_message() -> Value {
    json!({"type": "shutdown"})
}

pub fn event_message(event: Event, payload: Value) -> Value {
    json!({
        "type": "event",
        "name": event.id(),
        "payload": payload,
    })
}

pub fn hello_message(
    extension_id: &str,
    quadra_version: &str,
    permissions: &[Permission],
    settings: &BTreeMap<String, String>,
) -> Value {
    json!({
        "type": "hello",
        "protocol": PROTOCOL_NAME,
        "protocol_version": PROTOCOL_VERSION,
        "api_version": API_VERSION,
        "quadra_version": quadra_version,
        "extension_id": extension_id,
        "permissions": permissions.iter().map(|permission| permission.id()).collect::<Vec<_>>(),
        "settings": settings,
    })
}

fn setting_key(context: &ApiContext, params: &Value) -> Result<String, ApiError> {
    let key = string_param(params, "key")?;
    if !context.declared_settings.contains(&key) {
        return Err(ApiError::new(
            "unknown_setting",
            format!("{key:?} is not one of this extension's declared settings."),
        ));
    }
    Ok(key)
}

fn string_param(params: &Value, name: &str) -> Result<String, ApiError> {
    params
        .get(name)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| ApiError::new("invalid_params", format!("{name} must be a string.")))
}

fn limited_param(params: &Value, name: &str, limit: usize) -> Result<String, ApiError> {
    let value = string_param(params, name)?;
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(ApiError::new(
            "invalid_params",
            format!("{name} can't be empty."),
        ));
    }
    if trimmed.chars().count() > limit {
        return Err(ApiError::new(
            "invalid_params",
            format!("{name} is limited to {limit} characters."),
        ));
    }
    Ok(trimmed.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts() -> ApiFacts {
        let mut facts = ApiFacts::default();
        facts.app.quadra_version = "0.50.0".to_owned();
        facts.app.platform = "linux".to_owned();
        facts.app.runtime = "wayland".to_owned();
        facts.roblox.player_installed = true;
        facts.roblox.player_version = "version-abc".to_owned();
        facts.roblox.running = true;
        facts.roblox.running_client = "player".to_owned();
        facts.graphics.renderer = "OpenGL".to_owned();
        facts.graphics.vulkan = true;
        facts.vr.enabled = true;
        facts.vr.runtime = "SteamVR".to_owned();
        facts
    }

    fn context<'a>(
        permissions: &'a [Permission],
        settings: &'a BTreeMap<String, String>,
        facts: &'a ApiFacts,
    ) -> ApiContext<'a> {
        ApiContext {
            permissions,
            declared_settings: &[],
            settings,
            facts,
        }
    }

    #[test]
    fn app_info_needs_and_respects_app_read() {
        let facts = facts();
        let settings = BTreeMap::new();
        let denied = context(&[], &settings, &facts);
        let error = dispatch(&denied, "app.info", &json!({})).unwrap_err();
        assert_eq!(error.code, "permission_denied");

        let allowed = context(&[Permission::AppRead], &settings, &facts);
        let RequestOutcome::Value(value) = dispatch(&allowed, "app.info", &json!({})).unwrap()
        else {
            panic!("app.info should return a value");
        };
        assert_eq!(value["quadra_version"], "0.50.0");
        assert_eq!(value["api_version"], API_VERSION);
    }

    #[test]
    fn unknown_methods_and_bad_parameters_are_refused() {
        let facts = facts();
        let settings = BTreeMap::new();
        let context = context(&Permission::ALL, &settings, &facts);

        assert_eq!(
            dispatch(&context, "app.quit", &json!({})).unwrap_err().code,
            "unknown_method"
        );
        assert_eq!(
            dispatch(&context, "config.get", &json!({}))
                .unwrap_err()
                .code,
            "invalid_params"
        );
        assert_eq!(
            dispatch(&context, "config.get", &json!({"key": "prefix"}))
                .unwrap_err()
                .code,
            "unknown_setting"
        );
        assert_eq!(
            dispatch(
                &context,
                "notifications.create",
                &json!({"title": "", "body": "x"})
            )
            .unwrap_err()
            .code,
            "invalid_params"
        );
    }

    #[test]
    fn settings_must_be_declared_by_the_extension() {
        let facts = facts();
        let mut settings = BTreeMap::new();
        settings.insert("sound".to_owned(), "true".to_owned());
        let declared = ["sound".to_owned()];
        let context = ApiContext {
            permissions: &[Permission::ConfigRead, Permission::ConfigWrite],
            declared_settings: &declared,
            settings: &settings,
            facts: &facts,
        };

        let RequestOutcome::Value(value) =
            dispatch(&context, "settings.get", &json!({"key": "sound"})).unwrap()
        else {
            panic!("settings.get should return a value");
        };
        assert_eq!(value["value"], "true");

        assert_eq!(
            dispatch(
                &context,
                "settings.set",
                &json!({"key": "sound", "value": "false"})
            )
            .unwrap(),
            RequestOutcome::SetSetting {
                key: "sound".to_owned(),
                value: "false".to_owned()
            }
        );
        assert_eq!(
            dispatch(
                &context,
                "settings.set",
                &json!({"key": "quiet", "value": "x"})
            )
            .unwrap_err()
            .code,
            "unknown_setting"
        );
    }

    #[test]
    fn ui_rows_are_cleaned_and_limited() {
        let facts = facts();
        let settings = BTreeMap::new();
        let context = context(&[Permission::UiContribute], &settings, &facts);

        let RequestOutcome::Ui { rows } = dispatch(
            &context,
            "ui.set",
            &json!({"rows": [
                {"label": "Status", "value": "Ready"},
                {"label": "Status", "value": "Again"},
                {"label": "Version", "value": "1.0"}
            ]}),
        )
        .unwrap() else {
            panic!("ui.set should return rows");
        };
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].value, "Ready");

        assert_eq!(
            dispatch(&context, "ui.set", &json!({"rows": []})).unwrap(),
            RequestOutcome::Ui { rows: Vec::new() }
        );
        assert_eq!(
            dispatch(
                &context,
                "ui.set",
                &json!({"rows": [{"label": "", "value": "x"}]})
            )
            .unwrap_err()
            .code,
            "invalid_params"
        );
    }

    #[test]
    fn launch_and_log_requests_are_permission_gated() {
        let facts = facts();
        let settings = BTreeMap::new();
        let denied = context(&[Permission::AppRead], &settings, &facts);
        assert_eq!(
            dispatch(&denied, "launch.player", &json!({}))
                .unwrap_err()
                .code,
            "permission_denied"
        );
        assert_eq!(
            dispatch(&denied, "logs.write", &json!({"message": "hi"}))
                .unwrap_err()
                .code,
            "permission_denied"
        );

        let allowed = context(
            &[Permission::LaunchControl, Permission::LogsWrite],
            &settings,
            &facts,
        );
        assert_eq!(
            dispatch(&allowed, "launch.player", &json!({})).unwrap(),
            RequestOutcome::LaunchClient
        );
        assert_eq!(
            dispatch(
                &allowed,
                "logs.write",
                &json!({"level": "warn", "message": " hi "})
            )
            .unwrap(),
            RequestOutcome::Log {
                level: "warn".to_owned(),
                message: "hi".to_owned()
            }
        );
    }

    #[test]
    fn every_documented_method_has_a_permission() {
        for method in [
            "app.info",
            "roblox.status",
            "launch.status",
            "config.get",
            "config.list",
            "settings.get",
            "settings.set",
            "graphics.status",
            "vr.status",
            "mods.list",
            "diagnostics.summary",
            "notifications.create",
            "logs.write",
            "ui.set",
            "launch.player",
            "launch.stop",
        ] {
            assert!(required_permission(method).is_some(), "{method}");
        }
    }
}
