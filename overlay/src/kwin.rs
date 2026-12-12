use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::thread;

use async_channel::{Receiver, Sender};

pub const BUS_NAME: &str = "org.quadrahq.QuadraOverlay";
pub const DEV_BUS_NAME: &str = "org.quadrahq.QuadraOverlay.Dev";
pub const OBJECT_PATH: &str = "/org/quadrahq/QuadraOverlay";
pub const INTERFACE: &str = "org.quadrahq.QuadraOverlay";
pub const APP_ID: &str = "org.quadrahq.QuadraOverlay";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Toggle,
    Show,
    Hide,
    Reload,
    SetPassive(bool),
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

    fn set_passive(&self, passive: bool) {
        let _ = self.sender.try_send(Command::SetPassive(passive));
    }

    fn ping(&self) -> String {
        "pong".to_owned()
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
    connection.request_name(bus_name())?;
    connection
        .object_server()
        .at(OBJECT_PATH, Service { sender })?;
    loop {
        thread::park();
    }
}

pub fn bus_name() -> &'static str {
    if std::env::var_os("QUADRA_OVERLAY_FORCE").is_some() {
        DEV_BUS_NAME
    } else {
        BUS_NAME
    }
}

pub fn stream() -> Receiver<Command> {
    COMMANDS
        .get()
        .cloned()
        .expect("the overlay DBus service starts before its window")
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

pub fn send(command: Command) -> Result<(), String> {
    let connection = zbus::blocking::Connection::session().map_err(|error| error.to_string())?;
    let proxy = zbus::blocking::Proxy::new(&connection, bus_name(), OBJECT_PATH, INTERFACE)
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
        Command::SetPassive(passive) => proxy
            .call::<_, _, ()>("SetPassive", &(passive))
            .map_err(|error| error.to_string()),
    }
}

pub fn script(shortcut: &str, display: &str) -> String {
    let shortcut = js_string(shortcut);
    let display = js_string(display);
    format!(
        r#"// Quadra overlay KWin integration.
// Keeps the overlay maximized on its chosen output and binds the toggle shortcut.

const APP_ID = "{APP_ID}";
const SHORTCUT = "{shortcut}";
const DISPLAY = "{display}";

{TARGET_SCREEN}

function classOf(client) {{
    return String(client.resourceClass || "");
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

function pin(client) {{
    if (!client || classOf(client) !== APP_ID) {{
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
    pin(client);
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
        "Description": "Keeps Quadra's overlay above Roblox and binds its shortcut.",
        "Version": "1.1",
        "License": "GPL-3.0-or-later",
        "EnabledByDefault": false
    },
    "X-Plasma-API": "javascript",
    "X-Plasma-MainScript": "code/main.js",
    "KPackageStructure": "KWin/Script"
}
"#
}

pub fn install_script(shortcut: &str, display: &str) -> Result<PathBuf, String> {
    let base = script_directory().ok_or_else(|| "No data directory".to_owned())?;
    let code = base.join("contents").join("code");
    fs::create_dir_all(&code).map_err(|error| error.to_string())?;
    fs::write(base.join("metadata.json"), metadata()).map_err(|error| error.to_string())?;
    fs::write(code.join("main.js"), script(shortcut, display))
        .map_err(|error| error.to_string())?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_script_binds_the_shortcut_and_keeps_the_overlay_above() {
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
        assert!(!source.contains("PANEL_PREFIX"));
        assert!(!source.contains("PanelWindowState"));
    }

    #[test]
    fn the_script_targets_the_configured_display_and_escapes_it() {
        let source = script("Ctrl+Shift+O", "DP-1");
        assert!(source.contains("const DISPLAY = \"DP-1\";"));
        let escaped = script("Ctrl+Shift+O", "DP\"1");
        assert!(escaped.contains("const DISPLAY = \"DP\\\"1\";"));
    }

    #[test]
    fn the_script_does_not_handle_panel_windows() {
        let source = script("Ctrl+Alt+L", "");
        assert!(!source.contains("PANEL_PREFIX"));
        assert!(!source.contains("NOTIFICATION_ID"));
        assert!(!source.contains("PanelWindowState"));
    }

    #[test]
    fn checked_in_kwin_script_matches_the_generated_default_script() {
        assert_eq!(
            include_str!("../kwin/quadra-overlay.kwin.js"),
            script("Ctrl+Alt+L", "")
        );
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
