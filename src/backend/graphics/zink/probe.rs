#[cfg(not(test))]
use super::ZINK_PROBE_ARGUMENT;
#[cfg(test)]
use super::egl::context;
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const ZINK_PROBE_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Serialize, Deserialize)]
pub(in crate::backend::graphics) struct EglProbeOutput {
    pub(in crate::backend::graphics) ok: bool,
    #[serde(default)]
    pub(in crate::backend::graphics) renderer: String,
    #[serde(default)]
    pub(in crate::backend::graphics) version: String,
    #[serde(default)]
    pub(in crate::backend::graphics) error: String,
}

#[cfg(test)]
pub(super) fn run_egl_probe(vendor: &Path) -> Result<(String, String), String> {
    let names = [
        "MESA_LOADER_DRIVER_OVERRIDE",
        "__EGL_VENDOR_LIBRARY_FILENAMES",
        "EGL_PLATFORM",
        "GALLIUM_DRIVER",
        "VK_DRIVER_FILES",
        "VK_ICD_FILENAMES",
        "LIBGL_ALWAYS_SOFTWARE",
    ];
    let previous = names.map(|name| (name, std::env::var_os(name)));
    unsafe {
        std::env::set_var("MESA_LOADER_DRIVER_OVERRIDE", "zink");
        std::env::set_var("__EGL_VENDOR_LIBRARY_FILENAMES", vendor);
        std::env::set_var("EGL_PLATFORM", "surfaceless");
        std::env::remove_var("GALLIUM_DRIVER");
        std::env::remove_var("VK_DRIVER_FILES");
        std::env::remove_var("VK_ICD_FILENAMES");
        std::env::remove_var("LIBGL_ALWAYS_SOFTWARE");
    }
    let result = context();
    for (name, value) in previous {
        unsafe {
            match value {
                Some(value) => std::env::set_var(name, value),
                None => std::env::remove_var(name),
            }
        }
    }
    result
}

#[cfg(not(test))]
pub(super) fn run_egl_probe(vendor: &Path) -> Result<(String, String), String> {
    let executable = std::env::current_exe()
        .map_err(|error| format!("Quadra's executable couldn't be found: {error}"))?;
    let mut command = Command::new(executable);
    command
        .arg(ZINK_PROBE_ARGUMENT)
        .env("MESA_LOADER_DRIVER_OVERRIDE", "zink")
        .env("__EGL_VENDOR_LIBRARY_FILENAMES", vendor)
        .env("EGL_PLATFORM", "surfaceless")
        .env_remove("GALLIUM_DRIVER")
        .env_remove("VK_DRIVER_FILES")
        .env_remove("VK_ICD_FILENAMES")
        .env_remove("LIBGL_ALWAYS_SOFTWARE");
    probe_child("Zink", command, ZINK_PROBE_TIMEOUT)
}

pub(in crate::backend::graphics) fn probe_child(
    label: &str,
    mut command: Command,
    timeout: Duration,
) -> Result<(String, String), String> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .map_err(|error| format!("The {label} check couldn't start: {error}"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| format!("The {label} check has no output pipe."))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| format!("The {label} check has no error pipe."))?;
    let stdout_reader = std::thread::spawn(move || read_all(stdout));
    let stderr_reader = std::thread::spawn(move || read_all(stderr));

    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() > timeout => {
                stop_probe(&mut child, stdout_reader, stderr_reader);
                return Err(format!("The {label} check timed out."));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(error) => {
                stop_probe(&mut child, stdout_reader, stderr_reader);
                return Err(format!("The {label} check failed: {error}"));
            }
        }
    }

    let stdout = stdout_reader.join().unwrap_or_default();
    let stderr = stderr_reader.join().unwrap_or_default();
    let stdout = String::from_utf8_lossy(&stdout);
    let Some(line) = stdout
        .lines()
        .rev()
        .find(|line| line.trim_start().starts_with('{'))
    else {
        let stderr = String::from_utf8_lossy(&stderr);
        return Err(format!(
            "The {label} check returned no result. {}",
            stderr.trim().chars().take(300).collect::<String>()
        ));
    };
    let probe: EglProbeOutput = serde_json::from_str(line)
        .map_err(|error| format!("The {label} check returned an unreadable result: {error}"))?;
    if !probe.ok {
        return Err(probe.error);
    }
    Ok((probe.renderer, probe.version))
}

fn read_all(mut pipe: impl Read) -> Vec<u8> {
    let mut output = Vec::new();
    let _ = pipe.read_to_end(&mut output);
    output
}

fn stop_probe(
    child: &mut std::process::Child,
    stdout_reader: std::thread::JoinHandle<Vec<u8>>,
    stderr_reader: std::thread::JoinHandle<Vec<u8>>,
) {
    let _ = child.kill();
    let _ = child.wait();
    let _ = stdout_reader.join();
    let _ = stderr_reader.join();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        command
    }

    #[test]
    fn the_probe_parent_reads_the_child_result() {
        assert_eq!(
            probe_child(
                "Zink",
                shell(
                    "printf 'driver noise\\n{\"ok\":true,\"renderer\":\"zink probe\",\"version\":\"4.6\"}\\n'"
                ),
                ZINK_PROBE_TIMEOUT
            ),
            Ok(("zink probe".to_owned(), "4.6".to_owned()))
        );
    }

    #[test]
    fn the_probe_parent_reports_a_failed_child() {
        assert_eq!(
            probe_child(
                "Zink",
                shell("printf '{\"ok\":false,\"error\":\"the context failed\"}\\n'"),
                ZINK_PROBE_TIMEOUT
            ),
            Err("the context failed".to_owned())
        );
    }

    #[test]
    fn the_probe_parent_kills_a_child_that_times_out() {
        let result = probe_child("Zink", shell("exec sleep 5"), Duration::from_millis(250));
        assert_eq!(result, Err("The Zink check timed out.".to_owned()));
    }

    #[test]
    fn the_probe_parent_reports_missing_output() {
        let error = probe_child(
            "Zink",
            shell("printf 'no json here' >&2"),
            ZINK_PROBE_TIMEOUT,
        )
        .unwrap_err();
        assert!(error.contains("returned no result"));
    }

    #[test]
    fn the_probe_parent_labels_the_backend_it_is_checking() {
        let error =
            probe_child("OpenGL", shell("exec sleep 5"), Duration::from_millis(250)).unwrap_err();
        assert_eq!(error, "The OpenGL check timed out.");
    }
}
