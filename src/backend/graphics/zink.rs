pub(super) mod egl;
pub(super) mod probe;

use super::vulkan::{VulkanDevice, missing_zink_requirements};
use probe::{EglProbeOutput, run_egl_probe};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::process::ExitCode;

pub(super) const ZINK_PROBE_ARGUMENT: &str = "--quadra-probe-zink";
const EGL_VENDOR_DIRECTORIES: [&str; 2] =
    ["/usr/share/glvnd/egl_vendor.d", "/etc/glvnd/egl_vendor.d"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ZinkProbe {
    pub(super) renderer: String,
    pub(super) version: String,
    pub(super) vendor: PathBuf,
}

pub fn probe_requested() -> bool {
    std::env::args_os().nth(1).as_deref() == Some(OsStr::new(ZINK_PROBE_ARGUMENT))
}

pub fn run_probe() -> ExitCode {
    unsafe {
        std::env::remove_var("GALLIUM_DRIVER");
        std::env::remove_var("VK_DRIVER_FILES");
        std::env::remove_var("VK_ICD_FILENAMES");
        std::env::remove_var("LIBGL_ALWAYS_SOFTWARE");
    }
    let output = match egl::context() {
        Ok((renderer, version)) => EglProbeOutput {
            ok: true,
            renderer,
            version,
            error: String::new(),
        },
        Err(error) => EglProbeOutput {
            ok: false,
            renderer: String::new(),
            version: String::new(),
            error,
        },
    };
    println!(
        "{}",
        serde_json::to_string(&output).unwrap_or_else(|_| "{\"ok\":false}".to_owned())
    );
    ExitCode::from(u8::from(!output.ok))
}

pub(super) fn check(device: &VulkanDevice) -> Result<ZinkProbe, String> {
    let vendor = mesa_egl_vendor().ok_or_else(|| {
        "Mesa's EGL vendor file wasn't found, so Zink can't be selected.".to_owned()
    })?;
    let missing = missing_zink_requirements(device);
    let (renderer, version) = run_egl_probe(&vendor).map_err(|error| {
        if missing.is_empty() {
            error
        } else {
            format!(
                "{error} The device also lacks these Zink extensions: {}.",
                missing.join(", ")
            )
        }
    })?;
    if !renderer.to_lowercase().contains("zink") {
        return Err(format!(
            "The OpenGL context wasn't Zink (renderer: {renderer})."
        ));
    }

    Ok(ZinkProbe {
        renderer,
        version,
        vendor,
    })
}

fn mesa_egl_vendor() -> Option<PathBuf> {
    if let Some(paths) = std::env::var_os("__EGL_VENDOR_LIBRARY_FILENAMES") {
        for path in paths.as_bytes().split(|byte| *byte == b':') {
            let path = PathBuf::from(OsStr::from_bytes(path));
            if path.is_file()
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.contains("mesa") && name.ends_with(".json"))
            {
                return Some(path);
            }
        }
    }

    EGL_VENDOR_DIRECTORIES.iter().find_map(|directory| {
        let mut vendors: Vec<PathBuf> = std::fs::read_dir(directory)
            .ok()?
            .filter_map(|entry| Some(entry.ok()?.path()))
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.contains("mesa") && name.ends_with(".json"))
            })
            .collect();
        vendors.sort();
        vendors.into_iter().next()
    })
}
