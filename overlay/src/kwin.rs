use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::process;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use async_channel::{Receiver, Sender};

pub const BUS_NAME: &str = "org.quadrahq.QuadraOverlay";
pub const OBJECT_PATH: &str = "/org/quadrahq/QuadraOverlay";
pub const INTERFACE: &str = "org.quadrahq.QuadraOverlay";
pub const APP_ID: &str = "org.quadrahq.QuadraOverlay";
pub const NOTIFICATIONS_ID: &str = "org.quadrahq.QuadraOverlay.notifications";
pub const NOTIFICATIONS_TITLE: &str = "Quadra Overlay · Notifications";
pub const PANEL_TITLE_PREFIX: &str = "Quadra Overlay · ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Toggle,
    Show,
    Hide,
    Reload,
    /// A state report sent by the KWin script after it applied or inspected a
    /// panel window. This is not a client command.
    PanelWindowState {
        panel: String,
        keep_above: bool,
        minimized: bool,
        geometry: String,
    },
}

static COMMANDS: OnceLock<Receiver<Command>> = OnceLock::new();

struct Service {
    sender: Sender<Command>,
}

#[zbus::interface(name = "org.quadrahq.QuadraOverlay")]
impl Service {
    fn toggle(&self) {
        let _ = self.sender.try_send(Command::Toggle);
    }

    fn show(&self) {
        let _ = self.sender.try_send(Command::Show);
    }

    fn hide(&self) {
        let _ = self.sender.try_send(Command::Hide);
    }

    fn reload(&self) {
        let _ = self.sender.try_send(Command::Reload);
    }

    fn ping(&self) -> String {
        "pong".to_owned()
    }

    fn panel_window_state(&self, panel: &str, keep_above: &str, minimized: &str, geometry: &str) {
        let _ = self.sender.try_send(Command::PanelWindowState {
            panel: panel.to_owned(),
            keep_above: keep_above == "true",
            minimized: minimized == "true",
            geometry: geometry.to_owned(),
        });
    }
}

pub fn start() -> Result<(), String> {
    if COMMANDS.get().is_some() {
        return Ok(());
    }

    let (sender, receiver) = async_channel::bounded(16);
    COMMANDS
        .set(receiver)
        .map_err(|_| "The overlay service is already running")?;

    thread::Builder::new()
        .name("quadra-overlay-dbus".to_owned())
        .spawn(move || {
            if let Err(error) = serve(sender) {
                eprintln!("The overlay's DBus service stopped: {error}");
            }
        })
        .map_err(|error| error.to_string())?;

    Ok(())
}

fn serve(sender: Sender<Command>) -> Result<(), Box<dyn Error>> {
    let connection = zbus::blocking::Connection::session()?;
    connection.request_name(BUS_NAME)?;
    connection
        .object_server()
        .at(OBJECT_PATH, Service { sender })?;
    loop {
        thread::park();
    }
}

pub fn stream() -> Receiver<Command> {
    COMMANDS
        .get()
        .cloned()
        .expect("the overlay DBus service starts before its window")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub primary: bool,
}

impl Output {
    pub fn label(&self) -> String {
        format!("{} · {}×{}", self.name, self.width, self.height)
    }
}

pub fn outputs() -> Vec<Output> {
    let Ok(output) = process::Command::new("kscreen-doctor").arg("-j").output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    parse_outputs(&output.stdout)
}

fn parse_outputs(json: &[u8]) -> Vec<Output> {
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(json) else {
        return Vec::new();
    };
    let Some(items) = value.get("outputs").and_then(serde_json::Value::as_array) else {
        return Vec::new();
    };
    let mut outputs: Vec<Output> = items
        .iter()
        .filter_map(|item| {
            if !item
                .get("enabled")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false)
            {
                return None;
            }
            let size = item.get("size")?;
            Some(Output {
                name: item.get("name")?.as_str()?.to_owned(),
                width: size.get("width")?.as_u64()? as u32,
                height: size.get("height")?.as_u64()? as u32,
                primary: item.get("priority").and_then(serde_json::Value::as_u64) == Some(1),
            })
        })
        .collect();
    outputs.sort_by(|left, right| {
        right
            .primary
            .cmp(&left.primary)
            .then_with(|| left.name.cmp(&right.name))
    });
    outputs
}

const TARGET_SCREEN: &str = r#"function targetScreen() {
    const screens = workspace.screens;
    if (DISPLAY && screens) {
        for (let index = 0; index < screens.length; index++) {
            if (screens[index].name === DISPLAY) {
                return screens[index];
            }
        }
    }
    const order = workspace.screenOrder;
    if (order && order.length > 0) {
        return order[0];
    }
    if (screens && screens.length > 0) {
        return screens[0];
    }
    return workspace.activeScreen;
}"#;

fn js_string(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn invoke_show(display: &str) {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let Ok(connection) = zbus::blocking::Connection::session() else {
        return;
    };
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "quadra-overlay-show-{}-{sequence}.js",
        process::id()
    ));
    let Ok(()) = fs::write(&path, show_script(display)) else {
        return;
    };
    let name = format!("quadra-overlay-show-{}-{sequence}", process::id());
    let Ok(scripting) = zbus::blocking::Proxy::new(
        &connection,
        "org.kde.KWin",
        "/Scripting",
        "org.kde.kwin.Scripting",
    ) else {
        return;
    };
    let Ok((id,)) = scripting.call::<_, _, (i32,)>(
        "loadScript",
        &(path.to_string_lossy().as_ref(), name.as_str()),
    ) else {
        return;
    };
    let object_path = format!("/Scripting/Script{id}");
    let Ok(script) = zbus::blocking::Proxy::new(
        &connection,
        "org.kde.KWin",
        object_path.as_str(),
        "org.kde.kwin.Script",
    ) else {
        return;
    };
    let _ = script.call::<_, _, ()>("run", &());
    thread::sleep(Duration::from_millis(80));
    let _ = scripting.call::<_, _, ()>("unloadScript", &(name.as_str(),));
    let _ = fs::remove_file(path);
}

fn show_script(display: &str) -> String {
    format!(
        r#"const DISPLAY = "{display}";
const APP_ID = "{APP_ID}";
const PANEL_PREFIX = APP_ID + ".";
const NOTIFICATION_ID = APP_ID + ".notifications";

{TARGET_SCREEN}

const screen = targetScreen();
const windows = workspace.windowList();
for (let index = 0; index < windows.length; index++) {{
    const client = windows[index];
    if (String(client.resourceClass) === APP_ID) {{
        client.minimized = false;
        if (screen && (!client.output || client.output.name !== screen.name)) {{
            workspace.sendClientToScreen(client, screen);
        }}
        client.keepAbove = true;
        client.setMaximize(true, true);
        workspace.activeWindow = client;
    }}
}}
// A full-screen main window must not cover the independent pinned panels.
// raiseWindow works inside the keep-above stacking layer on KWin 6.
for (let index = 0; index < windows.length; index++) {{
    const resource = String(windows[index].resourceClass);
    if (resource.indexOf(PANEL_PREFIX) === 0 || resource === NOTIFICATION_ID) {{
        workspace.raiseWindow(windows[index]);
    }}
}}
"#,
        display = js_string(display),
        APP_ID = APP_ID,
    )
}

/// Applies a panel's pinned state to its own native window. KWin is the only
/// component that can make a Wayland toplevel stay above other applications,
/// so this is intentionally a one-shot script rather than `window::set_level`.
pub fn place_panel(
    panel: &str,
    display: &str,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) -> Result<(), String> {
    run_one_shot_script(
        &panel_script(panel, display, x, y, width, height),
        "quadra-panel",
    )
}

pub fn place_notifications(
    display: &str,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) -> Result<(), String> {
    run_one_shot_script(
        &notification_script(display, x, y, width, height),
        "quadra-notifications",
    )
}

fn run_one_shot_script(source: &str, prefix: &str) -> Result<(), String> {
    let connection = zbus::blocking::Connection::session().map_err(|error| error.to_string())?;
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("{prefix}-{}-{sequence}.js", process::id()));
    fs::write(&path, source).map_err(|error| error.to_string())?;
    let name = format!("{prefix}-{}-{sequence}", process::id());
    let scripting = zbus::blocking::Proxy::new(
        &connection,
        "org.kde.KWin",
        "/Scripting",
        "org.kde.kwin.Scripting",
    )
    .map_err(|error| error.to_string())?;
    let (id,) = scripting
        .call::<_, _, (i32,)>(
            "loadScript",
            &(path.to_string_lossy().as_ref(), name.as_str()),
        )
        .map_err(|error| format!("KWin would not load the window script: {error}"))?;
    let object_path = format!("/Scripting/Script{id}");
    let script = zbus::blocking::Proxy::new(
        &connection,
        "org.kde.KWin",
        object_path.as_str(),
        "org.kde.kwin.Script",
    )
    .map_err(|error| error.to_string())?;
    let result = script
        .call::<_, _, ()>("run", &())
        .map_err(|error| format!("KWin would not run the window script: {error}"));
    thread::sleep(Duration::from_millis(120));
    let _ = scripting.call::<_, _, ()>("unloadScript", &(name.as_str(),));
    let _ = fs::remove_file(path);
    result
}

fn panel_script(panel: &str, display: &str, x: f32, y: f32, width: f32, height: f32) -> String {
    let panel = js_string(panel);
    let display = js_string(display);
    format!(
        r#"const APP_ID = "{APP_ID}";
const PANEL = "{panel}";
const DISPLAY = "{display}";
const TARGET = {{ x: {x:.3}, y: {y:.3}, width: {width:.3}, height: {height:.3} }};

{TARGET_SCREEN}

function report(client, geometry) {{
    callDBus(
        "org.quadrahq.QuadraOverlay",
        "/org/quadrahq/QuadraOverlay",
        "org.quadrahq.QuadraOverlay",
        "PanelWindowState",
        PANEL,
        client ? String(client.keepAbove) : "false",
        client ? String(client.minimized) : "false",
        geometry
    );
}}

const screen = targetScreen();
const screenGeometry = screen && screen.geometry ? screen.geometry : {{ x: 0, y: 0 }};
const windows = workspace.windowList();
let found = false;
for (let index = 0; index < windows.length; index++) {{
    const client = windows[index];
    if (String(client.resourceClass) !== APP_ID + "." + PANEL) {{
        continue;
    }}
    found = true;
    if (screen && (!client.output || client.output.name !== screen.name)) {{
        workspace.sendClientToScreen(client, screen);
    }}
    client.frameGeometry = {{
        x: screenGeometry.x + TARGET.x,
        y: screenGeometry.y + TARGET.y,
        width: TARGET.width,
        height: TARGET.height,
    }};
    client.minimized = false;
    client.keepAbove = true;
    client.skipTaskbar = true;
    client.skipSwitcher = true;
    workspace.raiseWindow(client);
    const actual = client.frameGeometry;
    report(client, String(actual.x + "," + actual.y + " " + actual.width + "x" + actual.height));
}}
if (!found) {{
    report(null, "missing");
}}
"#,
        APP_ID = APP_ID,
        panel = panel,
        display = display,
        x = x,
        y = y,
        width = width,
        height = height,
        TARGET_SCREEN = TARGET_SCREEN,
    )
}

fn notification_script(display: &str, x: f32, y: f32, width: f32, height: f32) -> String {
    let display = js_string(display);
    format!(
        r#"const NOTIFICATION_ID = "{NOTIFICATIONS_ID}";
const DISPLAY = "{display}";
const TARGET = {{ x: {x:.3}, y: {y:.3}, width: {width:.3}, height: {height:.3} }};

{TARGET_SCREEN}

const screen = targetScreen();
const screenGeometry = screen && screen.geometry ? screen.geometry : {{ x: 0, y: 0 }};
const windows = workspace.windowList();
for (let index = 0; index < windows.length; index++) {{
    const client = windows[index];
    if (String(client.resourceClass) !== NOTIFICATION_ID) {{
        continue;
    }}
    if (screen && (!client.output || client.output.name !== screen.name)) {{
        workspace.sendClientToScreen(client, screen);
    }}
    client.frameGeometry = {{
        x: screenGeometry.x + TARGET.x,
        y: screenGeometry.y + TARGET.y,
        width: TARGET.width,
        height: TARGET.height,
    }};
    client.minimized = false;
    client.keepAbove = true;
    client.skipTaskbar = true;
    client.skipSwitcher = true;
    workspace.raiseWindow(client);
}}
"#,
        NOTIFICATIONS_ID = NOTIFICATIONS_ID,
        display = display,
        x = x,
        y = y,
        width = width,
        height = height,
        TARGET_SCREEN = TARGET_SCREEN,
    )
}

pub fn send(command: Command) -> Result<(), String> {
    let connection = zbus::blocking::Connection::session().map_err(|error| error.to_string())?;
    let proxy = zbus::blocking::Proxy::new(&connection, BUS_NAME, OBJECT_PATH, INTERFACE)
        .map_err(|error| error.to_string())?;
    match command {
        Command::Toggle => proxy
            .call::<_, _, ()>("Toggle", &())
            .map_err(|error| error.to_string()),
        Command::Show => proxy
            .call::<_, _, ()>("Show", &())
            .map_err(|error| error.to_string()),
        Command::Hide => proxy
            .call::<_, _, ()>("Hide", &())
            .map_err(|error| error.to_string()),
        Command::Reload => proxy
            .call::<_, _, ()>("Reload", &())
            .map_err(|error| error.to_string()),
        Command::PanelWindowState { .. } => {
            Err("panel window state is reported by KWin, not sent by clients".to_owned())
        }
    }
}

pub fn script(shortcut: &str, display: &str) -> String {
    let shortcut = js_string(shortcut);
    let display = js_string(display);
    format!(
        r#"// Quadra overlay KWin integration.
// Keeps the main overlay maximized on its chosen output, keeps each pinned
// panel window above other applications, and binds the toggle shortcut.

const APP_ID = "{APP_ID}";
const MAIN_APP_ID = "org.quadrahq.Quadra";
const PANEL_PREFIX = APP_ID + ".";
const NOTIFICATION_ID = APP_ID + ".notifications";
const SHORTCUT = "{shortcut}";
const DISPLAY = "{display}";

{TARGET_SCREEN}

function classOf(client) {{
    return String(client.resourceClass || "");
}}

function releaseMainWindow(client) {{
    if (classOf(client) !== MAIN_APP_ID) {{
        return false;
    }}
    client.keepAbove = false;
    client.skipTaskbar = false;
    client.skipSwitcher = false;
    return true;
}}

function panelId(client) {{
    const resource = classOf(client);
    if (resource === NOTIFICATION_ID) {{
        return "";
    }}
    if (resource.indexOf(PANEL_PREFIX) === 0) {{
        return resource.substring(PANEL_PREFIX.length);
    }}
    return "";
}}

function isNotification(client) {{
    return classOf(client) === NOTIFICATION_ID;
}}

function overlay() {{
    const windows = workspace.windowList();
    for (let index = 0; index < windows.length; index++) {{
        const client = windows[index];
        if (classOf(client) === APP_ID) {{
            return windows[index];
        }}
    }}
    return null;
}}

function reportPanel(panel, client) {{
    if (!client) {{
        return;
    }}
    const actual = client.frameGeometry;
    callDBus(
        "org.quadrahq.QuadraOverlay",
        "/org/quadrahq/QuadraOverlay",
        "org.quadrahq.QuadraOverlay",
        "PanelWindowState",
        panel,
        String(client.keepAbove),
        String(client.minimized),
        String(actual.x + "," + actual.y + " " + actual.width + "x" + actual.height)
    );
}}

function applyPanel(client) {{
    const panel = panelId(client);
    if (!panel) {{
        return false;
    }}
    const screen = targetScreen();
    if (screen && (!client.output || client.output.name !== screen.name)) {{
        workspace.sendClientToScreen(client, screen);
    }}
    client.keepAbove = true;
    client.skipTaskbar = true;
    client.skipSwitcher = true;
    workspace.raiseWindow(client);
    if (client.maximized) {{
        client.setMaximize(false, false);
    }}
    reportPanel(panel, client);
    return true;
}}

function applyNotification(client) {{
    if (!isNotification(client)) {{
        return false;
    }}
    const screen = targetScreen();
    if (screen && (!client.output || client.output.name !== screen.name)) {{
        workspace.sendClientToScreen(client, screen);
    }}
    client.minimized = false;
    client.keepAbove = true;
    client.skipTaskbar = true;
    client.skipSwitcher = true;
    workspace.raiseWindow(client);
    return true;
}}

function pin(client) {{
    if (!client || panelId(client) || isNotification(client)) {{
        return;
    }}
    if (classOf(client) !== APP_ID) {{
        return;
    }}
    const screen = targetScreen();
    if (screen && (!client.output || client.output.name !== screen.name)) {{
        workspace.sendClientToScreen(client, screen);
    }}
    client.keepAbove = true;
    client.skipTaskbar = true;
    client.skipSwitcher = true;
    if (!client.maximized) {{
        client.setMaximize(true, true);
    }}
    raisePanels();
}}

function raisePanels() {{
    const windows = workspace.windowList();
    for (let index = 0; index < windows.length; index++) {{
        if (panelId(windows[index]) || isNotification(windows[index])) {{
            workspace.raiseWindow(windows[index]);
        }}
    }}
}}

function notify(method) {{
    callDBus(
        "org.quadrahq.QuadraOverlay",
        "/org/quadrahq/QuadraOverlay",
        "org.quadrahq.QuadraOverlay",
        method
    );
}}

function show() {{
    const client = overlay();
    if (client) {{
        client.minimized = false;
        pin(client);
        workspace.activeWindow = client;
        raisePanels();
    }}
    notify("Show");
}}

function hide() {{
    notify("Hide");
}}

function toggle() {{
    const client = overlay();
    if (client && client.minimized) {{
        show();
    }} else {{
        notify("Toggle");
    }}
}}

function apply(client) {{
    if (releaseMainWindow(client)) {{
        return;
    }}
    if (!applyPanel(client) && !applyNotification(client)) {{
        pin(client);
    }}
}}

workspace.windowList().forEach(apply);
workspace.windowAdded.connect(apply);
workspace.windowActivated.connect(apply);
registerShortcut("QuadraOverlayToggle", "Quadra overlay", SHORTCUT, toggle);
registerShortcut("QuadraOverlayShow", "Show Quadra overlay", "", show);
"#
    )
}

pub fn metadata() -> &'static str {
    r#"{
    "KPlugin": {
        "Id": "quadra-overlay",
        "Name": "Quadra Overlay",
        "Description": "Keeps Quadra's overlay and pinned panel windows above Roblox, and binds its shortcut.",
        "Version": "1.2",
        "License": "GPL-3.0-or-later",
        "EnabledByDefault": false
    },
    "X-Plasma-API": "javascript",
    "X-Plasma-MainScript": "code/main.js",
    "KPackageStructure": "KWin/Script"
}
"#
}

pub fn refresh_script(shortcut: &str, display: &str) {
    let Some(base) = script_directory() else {
        return;
    };
    if !base.join("metadata.json").is_file() {
        return;
    }
    let _ = install_script(shortcut, display);
}

pub fn install_script(shortcut: &str, display: &str) -> Result<PathBuf, String> {
    let base = script_directory().ok_or_else(|| "No data directory".to_owned())?;
    let code = base.join("contents").join("code");
    fs::create_dir_all(&code).map_err(|error| error.to_string())?;
    fs::write(base.join("metadata.json"), metadata()).map_err(|error| error.to_string())?;
    fs::write(code.join("main.js"), script(shortcut, display))
        .map_err(|error| error.to_string())?;
    reconfigure();
    Ok(base)
}

fn script_directory() -> Option<PathBuf> {
    dirs::data_dir().map(|directory| {
        directory
            .join("kwin")
            .join("scripts")
            .join("quadra-overlay")
    })
}

fn reconfigure() {
    let Ok(connection) = zbus::blocking::Connection::session() else {
        return;
    };
    let Ok(proxy) =
        zbus::blocking::Proxy::new(&connection, "org.kde.KWin", "/KWin", "org.kde.KWin")
    else {
        return;
    };
    let _ = proxy.call::<_, _, ()>("reconfigure", &());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_script_binds_the_configured_shortcut_and_pins_the_overlay() {
        let source = script("Ctrl+Shift+O", "");
        assert!(source.contains("Ctrl+Shift+O"));
        assert!(source.contains("const DISPLAY = \"\";"));
        assert!(source.contains("registerShortcut"));
        assert!(source.contains("QuadraOverlayShow"));
        assert!(source.contains("client.keepAbove = true"));
        assert!(source.contains("client.minimized = false"));
        assert!(source.contains("workspace.activeWindow = client"));
        assert!(source.contains("workspace.screenOrder"));
        assert!(source.contains("screens[index].name === DISPLAY"));
        assert!(source.contains("workspace.sendClientToScreen(client, screen)"));
        assert!(source.contains("const APP_ID = \"org.quadrahq.QuadraOverlay\";"));
        assert!(source.contains("const MAIN_APP_ID = \"org.quadrahq.Quadra\";"));
        assert!(source.contains("function releaseMainWindow"));
        assert!(source.contains("client.keepAbove = false"));
    }

    #[test]
    fn the_script_targets_the_configured_display_and_escapes_it() {
        let source = script("Ctrl+Shift+O", "DP-1");
        assert!(source.contains("const DISPLAY = \"DP-1\";"));
        let escaped = script("Ctrl+Shift+O", "DP\"1");
        assert!(escaped.contains("const DISPLAY = \"DP\\\"1\";"));
    }

    #[test]
    fn the_show_script_targets_the_configured_display() {
        let source = show_script("HDMI-A-1");
        assert!(source.contains("const DISPLAY = \"HDMI-A-1\";"));
        assert!(source.contains("screens[index].name === DISPLAY"));
        assert!(source.contains("workspace.sendClientToScreen(client, screen)"));
        assert!(source.contains("workspace.activeWindow = client"));
        assert!(source.contains("PANEL_PREFIX"));
        assert!(source.contains("workspace.raiseWindow(windows[index])"));
        assert!(!source.contains("primaryScreen"));
    }

    #[test]
    fn the_notification_script_uses_its_own_window_id_and_position() {
        let source = notification_script("DP-1", 120.0, 80.0, 372.0, 136.0);
        assert!(
            source
                .contains("const NOTIFICATION_ID = \"org.quadrahq.QuadraOverlay.notifications\";")
        );
        assert!(source.contains("const DISPLAY = \"DP-1\";"));
        assert!(source.contains("x: 120.000, y: 80.000, width: 372.000, height: 136.000"));
        assert!(source.contains("client.keepAbove = true"));
        assert!(source.contains("workspace.raiseWindow(client)"));
    }

    #[test]
    fn the_persistent_script_keeps_notifications_out_of_panel_handling() {
        let source = script("Ctrl+Alt+L", "");
        assert!(source.contains("const NOTIFICATION_ID = APP_ID + \".notifications\";"));
        assert!(source.contains("function applyNotification"));
        assert!(source.contains("isNotification(windows[index])"));
        assert!(source.contains("resource === NOTIFICATION_ID"));
    }

    #[test]
    fn checked_in_kwin_script_matches_the_generated_default_script() {
        assert_eq!(
            include_str!("../kwin/quadra-overlay.kwin.js"),
            script("Ctrl+Alt+L", "")
        );
    }

    #[test]
    fn checked_in_kwin_metadata_matches_the_generated_metadata() {
        assert_eq!(include_str!("../kwin/metadata.json"), metadata());
    }

    #[test]
    fn kscreen_json_lists_enabled_outputs_with_the_primary_first() {
        let outputs = parse_outputs(
            br#"{"outputs":[
                {"name":"HDMI-A-1","enabled":true,"priority":2,"size":{"width":1600,"height":900}},
                {"name":"DP-1","enabled":true,"priority":1,"size":{"width":1920,"height":1080}},
                {"name":"DP-2","enabled":false,"priority":3,"size":{"width":1280,"height":720}}
            ]}"#,
        );
        assert_eq!(outputs.len(), 2);
        assert_eq!(outputs[0].name, "DP-1");
        assert!(outputs[0].primary);
        assert_eq!(outputs[0].label(), "DP-1 · 1920×1080");
        assert_eq!(outputs[1].name, "HDMI-A-1");
        assert!(!outputs[1].primary);
    }

    #[test]
    fn metadata_is_valid_json_with_the_expected_plugin_id() {
        let parsed: serde_json::Value = serde_json::from_str(metadata()).unwrap();
        assert_eq!(parsed["KPlugin"]["Id"], "quadra-overlay");
        assert_eq!(parsed["X-Plasma-API"], "javascript");
        assert_eq!(parsed["X-Plasma-MainScript"], "code/main.js");
        assert_eq!(parsed["KPackageStructure"], "KWin/Script");
    }
}
