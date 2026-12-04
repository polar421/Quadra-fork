use serde::{Deserialize, Serialize};
use std::ffi::{OsStr, c_void};
use std::io::Read;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

const OPENXR_PROBE_ARGUMENT: &str = "--quadra-probe-openxr";
const OPENXR_PROBE_TIMEOUT: Duration = Duration::from_secs(5);
const OPENXR_LOADER: &str = "libopenxr_loader.so.1";
const XR_SUCCESS: i32 = 0;
const XR_ERROR_FORM_FACTOR_UNSUPPORTED: i32 = -34;
const XR_ERROR_FORM_FACTOR_UNAVAILABLE: i32 = -35;
const XR_ERROR_RUNTIME_UNAVAILABLE: i32 = -51;
const XR_TYPE_INSTANCE_CREATE_INFO: i32 = 3;
const XR_TYPE_SYSTEM_GET_INFO: i32 = 4;
const XR_FORM_FACTOR_HEAD_MOUNTED_DISPLAY: i32 = 1;
const APPLICATION_NAME_SIZE: usize = 128;
const ENGINE_NAME_SIZE: usize = 128;

#[derive(Debug, Serialize, Deserialize)]
struct ProbeOutput {
    ok: bool,
    #[serde(default)]
    error: String,
}

#[repr(C)]
struct ApplicationInfo {
    application_name: [u8; APPLICATION_NAME_SIZE],
    application_version: u32,
    engine_name: [u8; ENGINE_NAME_SIZE],
    engine_version: u32,
    api_version: u64,
}

#[repr(C)]
struct InstanceCreateInfo {
    type_: i32,
    next: *const c_void,
    create_flags: u64,
    application_info: ApplicationInfo,
    enabled_api_layer_count: u32,
    enabled_api_layer_names: *const *const u8,
    enabled_extension_count: u32,
    enabled_extension_names: *const *const u8,
}

#[repr(C)]
struct SystemGetInfo {
    type_: i32,
    next: *const c_void,
    form_factor: i32,
}

type CreateInstance = unsafe extern "C" fn(*const InstanceCreateInfo, *mut u64) -> i32;
type GetSystem = unsafe extern "C" fn(u64, *const SystemGetInfo, *mut u64) -> i32;
type DestroyInstance = unsafe extern "C" fn(u64) -> i32;

pub(super) fn probe_requested() -> bool {
    std::env::args_os().nth(1).as_deref() == Some(OsStr::new(OPENXR_PROBE_ARGUMENT))
}

pub(super) fn run_probe() -> ExitCode {
    let output = match headset() {
        Ok(()) => ProbeOutput {
            ok: true,
            error: String::new(),
        },
        Err(error) => ProbeOutput { ok: false, error },
    };
    println!(
        "{}",
        serde_json::to_string(&output).unwrap_or_else(|_| "{\"ok\":false}".to_owned())
    );
    ExitCode::from(u8::from(!output.ok))
}

pub(super) fn headset_available(runtime_manifest: &Path) -> Result<(), String> {
    let executable = std::env::current_exe()
        .map_err(|error| format!("Quadra's executable couldn't be found: {error}"))?;
    let mut command = Command::new(executable);
    command
        .arg(OPENXR_PROBE_ARGUMENT)
        .env("XR_RUNTIME_JSON", runtime_manifest);
    let output = probe_child(command)?;
    if output.ok { Ok(()) } else { Err(output.error) }
}

fn headset() -> Result<(), String> {
    unsafe {
        let library = libloading::Library::new(OPENXR_LOADER).map_err(|error| {
            format!("The OpenXR loader couldn't be loaded ({OPENXR_LOADER}): {error}")
        })?;
        let create_instance: CreateInstance = *library
            .get(b"xrCreateInstance\0")
            .map_err(|error| format!("The OpenXR loader has no xrCreateInstance: {error}"))?;
        let get_system: GetSystem = *library
            .get(b"xrGetSystem\0")
            .map_err(|error| format!("The OpenXR loader has no xrGetSystem: {error}"))?;
        let destroy_instance: DestroyInstance = *library
            .get(b"xrDestroyInstance\0")
            .map_err(|error| format!("The OpenXR loader has no xrDestroyInstance: {error}"))?;

        let mut application_name = [0u8; APPLICATION_NAME_SIZE];
        application_name[.."Quadra".len()].copy_from_slice(b"Quadra");
        let mut engine_name = [0u8; ENGINE_NAME_SIZE];
        engine_name[.."Quadra".len()].copy_from_slice(b"Quadra");
        let create_info = InstanceCreateInfo {
            type_: XR_TYPE_INSTANCE_CREATE_INFO,
            next: std::ptr::null(),
            create_flags: 0,
            application_info: ApplicationInfo {
                application_name,
                application_version: 0,
                engine_name,
                engine_version: 0,
                api_version: 1u64 << 48,
            },
            enabled_api_layer_count: 0,
            enabled_api_layer_names: std::ptr::null(),
            enabled_extension_count: 0,
            enabled_extension_names: std::ptr::null(),
        };
        let mut instance = 0u64;
        let result = create_instance(&create_info, &mut instance);
        if result == XR_ERROR_RUNTIME_UNAVAILABLE {
            return Err(
                "The OpenXR runtime isn't running or couldn't be reached. Start the runtime and try again."
                    .to_owned(),
            );
        }
        if result != XR_SUCCESS {
            return Err(format!(
                "The OpenXR runtime couldn't create an instance (xrCreateInstance returned {result})."
            ));
        }

        let system_info = SystemGetInfo {
            type_: XR_TYPE_SYSTEM_GET_INFO,
            next: std::ptr::null(),
            form_factor: XR_FORM_FACTOR_HEAD_MOUNTED_DISPLAY,
        };
        let mut system = 0u64;
        let result = get_system(instance, &system_info, &mut system);
        let _ = destroy_instance(instance);
        headset_result(result, system)
    }
}

fn headset_result(result: i32, system: u64) -> Result<(), String> {
    match result {
        XR_SUCCESS if system != 0 => Ok(()),
        XR_SUCCESS => Err("The OpenXR runtime returned no headset system.".to_owned()),
        XR_ERROR_FORM_FACTOR_UNAVAILABLE => Err(
            "No VR headset is connected or available through the selected OpenXR runtime."
                .to_owned(),
        ),
        XR_ERROR_FORM_FACTOR_UNSUPPORTED => {
            Err("The selected OpenXR runtime doesn't support a head-mounted display.".to_owned())
        }
        XR_ERROR_RUNTIME_UNAVAILABLE => Err(
            "The OpenXR runtime isn't running or couldn't be reached. Start the runtime and try again."
                .to_owned(),
        ),
        _ => Err(format!(
            "The OpenXR runtime couldn't find a VR headset (xrGetSystem returned {result})."
        )),
    }
}

fn probe_child(mut command: Command) -> Result<ProbeOutput, String> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .map_err(|error| format!("The VR headset check couldn't start: {error}"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "The VR headset check has no output pipe.".to_owned())?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| "The VR headset check has no error pipe.".to_owned())?;
    let stdout_reader = std::thread::spawn(move || read_all(stdout));
    let stderr_reader = std::thread::spawn(move || read_all(stderr));

    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() > OPENXR_PROBE_TIMEOUT => {
                stop_probe(&mut child, stdout_reader, stderr_reader);
                return Err("The VR headset check timed out.".to_owned());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(error) => {
                stop_probe(&mut child, stdout_reader, stderr_reader);
                return Err(format!("The VR headset check failed: {error}"));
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
            "The VR headset check returned no result. {}",
            stderr.trim().chars().take(300).collect::<String>()
        ));
    };
    serde_json::from_str(line)
        .map_err(|error| format!("The VR headset check returned an unreadable result: {error}"))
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
    fn a_headset_system_is_confirmed() {
        assert_eq!(headset_result(XR_SUCCESS, 42), Ok(()));
        assert_eq!(
            headset_result(XR_SUCCESS, 0),
            Err("The OpenXR runtime returned no headset system.".to_owned())
        );
    }

    #[test]
    fn an_unavailable_headset_is_diagnosed_not_treated_as_vr() {
        assert_eq!(
            headset_result(XR_ERROR_FORM_FACTOR_UNAVAILABLE, 0),
            Err(
                "No VR headset is connected or available through the selected OpenXR runtime."
                    .to_owned()
            )
        );
        assert_eq!(
            headset_result(XR_ERROR_FORM_FACTOR_UNSUPPORTED, 0),
            Err("The selected OpenXR runtime doesn't support a head-mounted display.".to_owned())
        );
    }

    #[test]
    fn a_missing_runtime_is_not_treated_as_a_working_vr_session() {
        assert_eq!(
            headset_result(XR_ERROR_RUNTIME_UNAVAILABLE, 0),
            Err(
                "The OpenXR runtime isn't running or couldn't be reached. Start the runtime and try again."
                    .to_owned()
            )
        );
    }

    #[test]
    fn the_headset_probe_reads_a_successful_child() {
        let output = probe_child(shell("printf '{\"ok\":true,\"error\":\"\"}\\n'")).unwrap();
        assert!(output.ok);
    }

    #[test]
    fn the_headset_probe_reads_a_failed_child() {
        let output = probe_child(shell(
            "printf '{\"ok\":false,\"error\":\"No VR headset is connected\"}\\n'",
        ))
        .unwrap();
        assert!(!output.ok);
        assert_eq!(output.error, "No VR headset is connected");
    }

    #[test]
    fn the_headset_probe_reports_missing_output() {
        let error = probe_child(shell("printf 'no json here' >&2")).unwrap_err();
        assert!(error.contains("returned no result"));
    }
}
