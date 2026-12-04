use super::zink::egl;
use super::zink::probe::EglProbeOutput;
#[cfg(not(test))]
use super::zink::probe::probe_child;
use std::ffi::{OsStr, OsString};
#[cfg(not(test))]
use std::path::Path;
use std::path::PathBuf;
#[cfg(not(test))]
use std::process::Command;
use std::process::ExitCode;
#[cfg(not(test))]
use std::time::{Duration, Instant};

const OPENGL_PROBE_ARGUMENT: &str = "--quadra-probe-opengl";
#[cfg(not(test))]
const OPENGL_PROBE_TIMEOUT: Duration = Duration::from_secs(5);
#[cfg(not(test))]
const OPENGL_CHECK_BUDGET: Duration = Duration::from_secs(12);
#[cfg(not(test))]
const EGL_VENDOR_DIRECTORIES: [&str; 2] =
    ["/usr/share/glvnd/egl_vendor.d", "/etc/glvnd/egl_vendor.d"];
#[cfg(not(test))]
const NATIVE_EGL_PLATFORMS: [Option<&str>; 3] = [Some("surfaceless"), Some("device"), None];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct OpenGlProbe {
    pub(super) renderer: String,
    pub(super) version: String,
    pub(super) egl_vendor: Option<String>,
}

pub fn probe_requested() -> bool {
    std::env::args_os().nth(1).as_deref() == Some(OsStr::new(OPENGL_PROBE_ARGUMENT))
}

pub fn run_probe() -> ExitCode {
    unsafe {
        std::env::remove_var("MESA_LOADER_DRIVER_OVERRIDE");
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

#[cfg(not(test))]
pub(super) fn check() -> Result<OpenGlProbe, String> {
    let vendors = vendor_files();
    let vendors: Vec<Option<PathBuf>> = if vendors.is_empty() {
        vec![None]
    } else {
        vendors.into_iter().map(Some).collect()
    };
    let platforms = egl_platforms();
    let started = Instant::now();

    let mut last_error = "No hardware OpenGL renderer was found.".to_owned();
    for vendor in vendors {
        for platform in &platforms {
            let remaining = OPENGL_CHECK_BUDGET.saturating_sub(started.elapsed());
            if remaining.is_zero() {
                last_error = format!(
                    "Native OpenGL probing exceeded its {} second budget. {last_error}",
                    OPENGL_CHECK_BUDGET.as_secs()
                );
                break;
            }
            match probe_vendor(
                vendor.as_deref(),
                platform.as_deref(),
                OPENGL_PROBE_TIMEOUT.min(remaining),
            ) {
                Ok(probe) => return Ok(probe),
                Err(error) => last_error = error,
            }
        }
        if started.elapsed() >= OPENGL_CHECK_BUDGET {
            break;
        }
    }
    Err(format!(
        "No usable native OpenGL renderer was found. {last_error}"
    ))
}

#[cfg(not(test))]
fn egl_platforms() -> Vec<Option<String>> {
    let mut platforms = std::env::var_os("EGL_PLATFORM")
        .filter(|platform| !platform.is_empty())
        .map(|platform| Some(platform.to_string_lossy().into_owned()))
        .into_iter()
        .collect::<Vec<_>>();
    platforms.extend(NATIVE_EGL_PLATFORMS.map(|platform| platform.map(str::to_owned)));
    platforms.dedup();
    platforms
}

#[cfg(not(test))]
fn probe_vendor(
    vendor: Option<&Path>,
    platform: Option<&str>,
    timeout: Duration,
) -> Result<OpenGlProbe, String> {
    let executable = std::env::current_exe()
        .map_err(|error| format!("Quadra's executable couldn't be found: {error}"))?;
    let mut command = Command::new(executable);
    command
        .arg(OPENGL_PROBE_ARGUMENT)
        .env_remove("MESA_LOADER_DRIVER_OVERRIDE")
        .env_remove("GALLIUM_DRIVER")
        .env_remove("VK_DRIVER_FILES")
        .env_remove("VK_ICD_FILENAMES")
        .env_remove("LIBGL_ALWAYS_SOFTWARE");
    match platform {
        Some(platform) => {
            command.env("EGL_PLATFORM", platform);
        }
        None => {
            command.env_remove("EGL_PLATFORM");
        }
    }
    match vendor {
        Some(vendor) => {
            command.env("__EGL_VENDOR_LIBRARY_FILENAMES", vendor);
        }
        None => {
            command.env_remove("__EGL_VENDOR_LIBRARY_FILENAMES");
        }
    }
    let (renderer, version) = probe_child("OpenGL", command, timeout)?;
    accept(
        renderer,
        version,
        vendor.map(|vendor| vendor.display().to_string()),
    )
}

#[cfg(not(test))]
fn vendor_files() -> Vec<PathBuf> {
    let mut vendors = configured_vendor_files(std::env::var_os("__EGL_VENDOR_LIBRARY_FILENAMES"));
    let mut discovered = Vec::new();
    for directory in EGL_VENDOR_DIRECTORIES {
        let Ok(entries) = std::fs::read_dir(directory) else {
            continue;
        };
        discovered.extend(entries.filter_map(|entry| {
            let path = entry.ok()?.path();
            (path.extension().and_then(|extension| extension.to_str()) == Some("json"))
                .then_some(path)
        }));
    }
    discovered.sort();
    discovered.dedup();
    vendors.extend(discovered);
    vendors.dedup();
    vendors
}

fn configured_vendor_files(value: Option<OsString>) -> Vec<PathBuf> {
    value
        .into_iter()
        .flat_map(|value| {
            value
                .to_string_lossy()
                .split(':')
                .filter(|path| !path.is_empty())
                .map(PathBuf::from)
                .collect::<Vec<_>>()
        })
        .collect()
}

fn accept(
    renderer: String,
    version: String,
    egl_vendor: Option<String>,
) -> Result<OpenGlProbe, String> {
    let lower = renderer.to_lowercase();
    if lower.contains("zink") {
        return Err(format!(
            "The OpenGL probe used Zink instead of native OpenGL (renderer: {renderer})."
        ));
    }
    if ["llvmpipe", "softpipe", "swrast", "software"]
        .iter()
        .any(|software| lower.contains(software))
    {
        return Err(format!(
            "Only a software OpenGL renderer was found (renderer: {renderer})."
        ));
    }
    Ok(OpenGlProbe {
        renderer,
        version,
        egl_vendor,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configured_egl_vendors_are_kept_in_order() {
        assert_eq!(
            configured_vendor_files(Some(OsString::from(
                "/custom/nvidia.json:/custom/mesa.json"
            ))),
            [
                PathBuf::from("/custom/nvidia.json"),
                PathBuf::from("/custom/mesa.json")
            ]
        );
        assert_eq!(
            configured_vendor_files(Some(OsString::from(""))),
            Vec::<PathBuf>::new()
        );
        assert!(configured_vendor_files(None).is_empty());
    }

    #[test]
    fn a_zink_context_is_not_native_opengl() {
        assert_eq!(
            accept(
                "zink Vulkan 1.4(NVIDIA GeForce RTX 3060)".to_owned(),
                "4.6 (Core Profile) Mesa".to_owned(),
                None
            ),
            Err("The OpenGL probe used Zink instead of native OpenGL (renderer: zink Vulkan 1.4(NVIDIA GeForce RTX 3060)).".to_owned())
        );
    }

    #[test]
    fn software_opengl_is_not_used_for_roblox() {
        assert_eq!(
            accept(
                "llvmpipe (LLVM 20.1.8, 256 bits)".to_owned(),
                "4.5 (Core Profile) Mesa".to_owned(),
                None
            ),
            Err("Only a software OpenGL renderer was found (renderer: llvmpipe (LLVM 20.1.8, 256 bits)).".to_owned())
        );
    }

    #[test]
    fn hardware_opengl_is_accepted() {
        assert_eq!(
            accept(
                "Mesa Intel(R) UHD Graphics 630".to_owned(),
                "4.6 (Core Profile) Mesa".to_owned(),
                Some("/usr/share/glvnd/egl_vendor.d/50_mesa.json".to_owned())
            ),
            Ok(OpenGlProbe {
                renderer: "Mesa Intel(R) UHD Graphics 630".to_owned(),
                version: "4.6 (Core Profile) Mesa".to_owned(),
                egl_vendor: Some("/usr/share/glvnd/egl_vendor.d/50_mesa.json".to_owned()),
            })
        );
    }
}
