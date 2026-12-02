use crate::utils::{find_in_path, is_executable_file};
use overlay_config::{OverlaySettings, OverlayThemeExport, SCHEMA, valid_color};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::SystemTime;

const PROGRAM: &str = "quadra-overlay";
const BUS_NAME: &str = "org.quadrahq.QuadraOverlay";
const OBJECT_PATH: &str = "/org/quadrahq/QuadraOverlay";
const INTERFACE: &str = "org.quadrahq.QuadraOverlay";

pub fn open() {
    thread::spawn(|| {
        if !show_running() {
            launch();
        }
    });
}

pub fn settings() -> OverlaySettings {
    OverlaySettings::load()
}

pub fn running() -> bool {
    let Ok(connection) = zbus::blocking::Connection::session() else {
        return false;
    };
    let Ok(proxy) = zbus::blocking::Proxy::new(&connection, BUS_NAME, OBJECT_PATH, INTERFACE)
    else {
        return false;
    };
    proxy.call::<_, _, String>("Ping", &()).is_ok()
}

pub fn settings_stamp() -> Option<SystemTime> {
    fs::metadata(overlay_config::settings_path())
        .ok()
        .and_then(|metadata| metadata.modified().ok())
}

pub fn apply(settings: &OverlaySettings) -> Result<(), String> {
    settings
        .save_now()
        .map_err(|error| format!("Couldn't save the overlay settings: {error}"))?;
    reload_running();
    Ok(())
}

pub fn reload_running() {
    let Ok(connection) = zbus::blocking::Connection::session() else {
        return;
    };
    let Ok(proxy) = zbus::blocking::Proxy::new(&connection, BUS_NAME, OBJECT_PATH, INTERFACE)
    else {
        return;
    };
    let _ = proxy.call::<_, _, ()>("Reload", &());
}

pub fn preview() -> Result<&'static str, String> {
    if show_running() {
        return Ok("live");
    }
    launch_preview()?;
    Ok("preview")
}

pub(super) fn refresh_kwin_script_if_installed() {
    let Some(directory) = dirs::data_dir().map(|directory| {
        directory
            .join("kwin")
            .join("scripts")
            .join("quadra-overlay")
    }) else {
        return;
    };
    if !directory.join("metadata.json").is_file() {
        return;
    }
    let _ = install_kwin_script();
}

/// Installs the KWin helper through the overlay binary so the app and overlay
/// share one script generator. The overlay reads its saved shortcut and
/// display settings before writing the script.
pub fn install_kwin_script() -> Result<PathBuf, String> {
    let program = program().ok_or_else(|| "Couldn't find the Quadra overlay.".to_owned())?;
    let output = Command::new(&program)
        .arg("--install-kwin-script")
        .output()
        .map_err(|error| format!("Couldn't run {}: {error}", program.display()))?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if error.is_empty() {
            "The overlay didn't install the KWin script.".to_owned()
        } else {
            error
        });
    }
    let path = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if path.is_empty() {
        return Err("The overlay didn't report where it installed the KWin script.".to_owned());
    }
    Ok(PathBuf::from(path))
}

pub fn export_theme(path: &Path, export: &OverlayThemeExport) -> Result<(), String> {
    let text = toml::to_string_pretty(export)
        .map_err(|error| format!("Couldn't prepare the theme: {error}"))?;
    overlay_config::write_atomically(path, &text)
        .map_err(|error| format!("Couldn't save the theme: {error}"))
}

pub fn read_theme(path: &Path) -> Result<OverlayThemeExport, String> {
    let text =
        fs::read_to_string(path).map_err(|error| format!("Couldn't read the theme: {error}"))?;
    let export: OverlayThemeExport = toml::from_str(&text)
        .map_err(|error| format!("That file isn't a Quadra overlay theme: {error}"))?;
    if export.schema > SCHEMA {
        return Err("This theme was made for a newer version of Quadra.".to_owned());
    }
    for color in [
        &export.theme.panel,
        &export.theme.card,
        &export.theme.border,
        &export.theme.text,
        &export.theme.secondary_text,
        &export.theme.accent,
        &export.theme.button,
        &export.theme.button_hover,
        &export.theme.dock,
        &export.theme.notification,
        &export.theme.shadow,
    ] {
        if !valid_color(color) {
            return Err(format!("The imported theme has an invalid colour: {color}"));
        }
    }
    Ok(export)
}

fn show_running() -> bool {
    let Ok(connection) = zbus::blocking::Connection::session() else {
        return false;
    };
    let Ok(proxy) = zbus::blocking::Proxy::new(&connection, BUS_NAME, OBJECT_PATH, INTERFACE)
    else {
        return false;
    };
    if proxy.call::<_, _, String>("Ping", &()).is_err() {
        return false;
    }
    let _ = proxy.call::<_, _, ()>("Reload", &());
    let _ = proxy.call::<_, _, ()>("Show", &());
    true
}

fn launch() {
    let Some(program) = program() else {
        eprintln!("Couldn't find the Quadra overlay");
        return;
    };
    match Command::new(program)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(mut overlay) => {
            thread::spawn(move || {
                let _ = overlay.wait();
            });
        }
        Err(error) => eprintln!("Couldn't start the Quadra overlay: {error}"),
    }
}

fn launch_preview() -> Result<(), String> {
    let program = program().ok_or_else(|| "Couldn't find the Quadra overlay.".to_owned())?;
    Command::new(program)
        .arg("--preview")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|mut overlay| {
            thread::spawn(move || {
                let _ = overlay.wait();
            });
        })
        .map_err(|error| format!("Couldn't start the overlay preview: {error}"))
}

fn program() -> Option<PathBuf> {
    let beside_quadra = env::current_exe()
        .ok()
        .map(|quadra| quadra.with_file_name(PROGRAM))
        .filter(|program| is_executable_file(program));
    beside_quadra.or_else(|| find_in_path(PROGRAM))
}

#[cfg(test)]
mod tests {
    use super::*;
    use overlay_config::{ThemePreset, ThemeSettings};

    fn sample_export() -> OverlayThemeExport {
        let mut settings = OverlaySettings {
            theme: ThemeSettings {
                preset: ThemePreset::Custom,
                panel: "#123456".to_owned(),
                accent: "#00ffaa".to_owned(),
                ..ThemeSettings::default()
            },
            ..OverlaySettings::default()
        };
        settings.appearance.font_family = "DejaVu Sans".to_owned();
        settings.appearance.blur_intensity = 0.25;
        settings.animation.reduced_motion = true;
        settings.animation.hover_dock = false;
        settings.dock.width = 840.0;
        settings.dock.height = 52.0;
        settings.dock.icon_size = 30.0;
        settings.dock.spacing = 9.0;
        OverlayThemeExport::from_settings(&settings)
    }

    #[test]
    fn theme_files_export_and_read_every_field() {
        let path =
            std::env::temp_dir().join(format!("quadra-overlay-export-{}.toml", std::process::id()));
        let export = sample_export();
        export_theme(&path, &export).unwrap();
        let read = read_theme(&path).unwrap();
        assert_eq!(read.theme.panel, "#123456");
        assert_eq!(read.theme.accent, "#00ffaa");
        assert_eq!(read.appearance.font_family, "DejaVu Sans");
        assert_eq!(read.appearance.blur_intensity, 0.25);
        assert!(read.animation.reduced_motion);
        assert!(!read.animation.hover_dock);
        assert_eq!(read.dock.width, 840.0);
        assert_eq!(read.dock.height, 52.0);
        assert_eq!(read.dock.icon_size, 30.0);
        assert_eq!(read.dock.spacing, 9.0);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn theme_files_refuse_invalid_colours_and_newer_schemas() {
        let invalid_path = std::env::temp_dir().join(format!(
            "quadra-overlay-invalid-colour-{}.toml",
            std::process::id()
        ));
        let mut invalid = sample_export();
        invalid.theme.panel = "not a colour".to_owned();
        export_theme(&invalid_path, &invalid).unwrap();
        assert!(read_theme(&invalid_path).is_err());
        let _ = fs::remove_file(invalid_path);

        let future_path = std::env::temp_dir().join(format!(
            "quadra-overlay-future-schema-{}.toml",
            std::process::id()
        ));
        let mut future = sample_export();
        future.schema = SCHEMA + 1;
        export_theme(&future_path, &future).unwrap();
        assert!(read_theme(&future_path).is_err());
        let _ = fs::remove_file(future_path);
    }
}
