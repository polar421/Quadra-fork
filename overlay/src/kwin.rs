use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::thread;

use async_channel::{Receiver, Sender};

pub const BUS_NAME: &str = "org.quadrahq.QuadraOverlay";
pub const OBJECT_PATH: &str = "/org/quadrahq/QuadraOverlay";
pub const INTERFACE: &str = "org.quadrahq.QuadraOverlay";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Toggle,
    Show,
    Hide,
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
    }
}

pub fn script(shortcut: &str) -> String {
    format!(
        r#"// Quadra overlay KWin integration.
// Keeps the overlay above Roblox and binds the toggle shortcut.

const CAPTION = "Quadra Overlay";
const SHORTCUT = "{shortcut}";

function pin(client) {{
    if (!client || client.caption !== CAPTION) {{
        return;
    }}
    client.keepAbove = true;
    client.skipTaskbar = true;
    client.skipSwitcher = true;
    if (!client.maximized) {{
        client.setMaximize(true, true);
    }}
}}

function toggle() {{
    callDBus(
        "org.quadrahq.QuadraOverlay",
        "/org/quadrahq/QuadraOverlay",
        "org.quadrahq.QuadraOverlay",
        "Toggle"
    );
}}

workspace.windowList().forEach(pin);
workspace.windowAdded.connect(pin);
registerShortcut("QuadraOverlayToggle", "Quadra overlay", SHORTCUT, toggle);
"#
    )
}

pub fn metadata() -> &'static str {
    r#"{
    "KPlugin": {
        "Id": "quadra-overlay",
        "Name": "Quadra Overlay",
        "Description": "Keeps Quadra's in-game overlay above Roblox and binds its shortcut.",
        "Version": "1.0",
        "License": "GPL-3.0-or-later",
        "EnabledByDefault": false
    },
    "X-Plasma-API": "javascript"
}
"#
}

pub fn install_script(shortcut: &str) -> Result<PathBuf, String> {
    let base = dirs::data_dir()
        .ok_or_else(|| "No data directory".to_owned())?
        .join("kwin")
        .join("scripts")
        .join("quadra-overlay");
    let code = base.join("contents").join("code");
    fs::create_dir_all(&code).map_err(|error| error.to_string())?;
    fs::write(base.join("metadata.json"), metadata()).map_err(|error| error.to_string())?;
    fs::write(code.join("main.js"), script(shortcut)).map_err(|error| error.to_string())?;
    Ok(base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_script_binds_the_configured_shortcut_and_pins_the_overlay() {
        let source = script("Ctrl+Shift+O");
        assert!(source.contains("Ctrl+Shift+O"));
        assert!(source.contains("registerShortcut"));
        assert!(source.contains("client.keepAbove = true"));
        assert!(source.contains("Quadra Overlay"));
    }

    #[test]
    fn metadata_is_valid_json_with_the_expected_plugin_id() {
        let parsed: serde_json::Value = serde_json::from_str(metadata()).unwrap();
        assert_eq!(parsed["KPlugin"]["Id"], "quadra-overlay");
        assert_eq!(parsed["X-Plasma-API"], "javascript");
    }
}
