use serde::{Deserialize, Serialize};
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

pub const PROBE_OPTION: &str = "--vr-probe";
const LOADERS: [&str; 2] = ["libopenxr_loader.so.1", "libopenxr_loader.so"];
const APPLICATION_NAME: &str = "Quadra";
const ENGINE_NAME: &str = "Quadra";
const API_VERSION: u64 = 1 << 48;
const FORM_FACTOR_HEADSET: i32 = 1;
const VIEW_CONFIGURATION_PRIMARY_STEREO: i32 = 2;
const TYPE_INSTANCE_CREATE_INFO: i32 = 3;
const TYPE_SYSTEM_GET_INFO: i32 = 4;
const TYPE_SYSTEM_PROPERTIES: i32 = 5;
const TYPE_VIEW_CONFIGURATION_VIEW: i32 = 41;
const NAME_SIZE: usize = 128;
const SYSTEM_NAME_SIZE: usize = 256;
const RTLD_NOW: c_int = 2;
const PROBE_TIMEOUT: Duration = Duration::from_secs(12);
const POLL_INTERVAL: Duration = Duration::from_millis(100);

#[repr(C)]
#[derive(Clone, Copy)]
struct XrApplicationInfo {
    application_name: [c_char; NAME_SIZE],
    application_version: u32,
    engine_name: [c_char; NAME_SIZE],
    engine_version: u32,
    api_version: u64,
}

#[repr(C)]
struct XrInstanceCreateInfo {
    ty: i32,
    next: *const c_void,
    create_flags: u64,
    application_info: XrApplicationInfo,
    enabled_api_layer_count: u32,
    enabled_api_layer_names: *const *const c_char,
    enabled_extension_count: u32,
    enabled_extension_names: *const *const c_char,
}

#[repr(C)]
struct XrSystemGetInfo {
    ty: i32,
    next: *const c_void,
    form_factor: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XrSystemGraphicsProperties {
    max_swapchain_image_height: u32,
    max_swapchain_image_width: u32,
    max_layer_count: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XrSystemTrackingProperties {
    orientation_tracking: u32,
    position_tracking: u32,
}

#[repr(C)]
struct XrSystemProperties {
    ty: i32,
    next: *mut c_void,
    system_id: u64,
    vendor_id: u32,
    system_name: [c_char; SYSTEM_NAME_SIZE],
    graphics_properties: XrSystemGraphicsProperties,
    tracking_properties: XrSystemTrackingProperties,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XrViewConfigurationView {
    ty: i32,
    next: *mut c_void,
    recommended_image_rect_width: u32,
    max_image_rect_width: u32,
    recommended_image_rect_height: u32,
    max_image_rect_height: u32,
    recommended_swapchain_sample_count: u32,
    max_swapchain_sample_count: u32,
}

type CreateInstance = unsafe extern "C" fn(*const XrInstanceCreateInfo, *mut u64) -> i32;
type GetSystem = unsafe extern "C" fn(u64, *const XrSystemGetInfo, *mut u64) -> i32;
type GetSystemProperties = unsafe extern "C" fn(u64, u64, *mut XrSystemProperties) -> i32;
type DestroyInstance = unsafe extern "C" fn(u64) -> i32;
type EnumerateViews =
    unsafe extern "C" fn(u64, u64, i32, u32, *mut u32, *mut XrViewConfigurationView) -> i32;

#[link(name = "dl")]
unsafe extern "C" {
    fn dlopen(file: *const c_char, mode: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProbeResult {
    pub instance: bool,
    pub headset: bool,
    pub system_name: String,
    pub vendor_id: u32,
    pub eye_width: u32,
    pub eye_height: u32,
    pub failure: String,
}

impl ProbeResult {
    pub fn succeeded(&self) -> bool {
        self.instance && self.failure.is_empty()
    }

    pub fn described(&self) -> String {
        if !self.instance {
            return format!("The runtime couldn't start: {}", self.failure);
        }
        if self.headset {
            let name = self.system_name_or("The headset");
            return format!("Started and found {name}");
        }
        format!("Started, but no headset was found: {}", self.failure)
    }

    pub fn system_name_or<'a>(&'a self, fallback: &'a str) -> &'a str {
        if self.system_name.is_empty() {
            fallback
        } else {
            &self.system_name
        }
    }

    pub fn eye_size(&self) -> Option<(u32, u32)> {
        (self.eye_width > 0 && self.eye_height > 0).then_some((self.eye_width, self.eye_height))
    }
}

struct Loader {
    create_instance: CreateInstance,
    get_system: GetSystem,
    get_system_properties: GetSystemProperties,
    destroy_instance: DestroyInstance,
    enumerate_views: EnumerateViews,
}

impl Loader {
    fn load() -> Result<Self, String> {
        let mut last_problem = "The OpenXR loader isn't installed.".to_owned();
        for name in LOADERS {
            let Ok(name_c) = CString::new(name) else {
                continue;
            };
            let handle = unsafe { dlopen(name_c.as_ptr(), RTLD_NOW) };
            if handle.is_null() {
                last_problem = format!("{name} couldn't be loaded: {}", dl_error());
                continue;
            }
            let Ok(create_instance) = symbol_of(handle, "xrCreateInstance") else {
                last_problem = format!("{name} has no xrCreateInstance.");
                continue;
            };
            let (
                Ok(get_system),
                Ok(get_system_properties),
                Ok(destroy_instance),
                Ok(enumerate_views),
            ) = (
                symbol_of(handle, "xrGetSystem"),
                symbol_of(handle, "xrGetSystemProperties"),
                symbol_of(handle, "xrDestroyInstance"),
                symbol_of(handle, "xrEnumerateViewConfigurationViews"),
            )
            else {
                last_problem = format!("{name} is missing the OpenXR calls Quadra needs.");
                continue;
            };
            return Ok(Self {
                create_instance,
                get_system,
                get_system_properties,
                destroy_instance,
                enumerate_views,
            });
        }
        Err(last_problem)
    }
}

fn symbol_of<T: Copy>(handle: *mut c_void, name: &str) -> Result<T, String> {
    let name_c = CString::new(name).map_err(|_| format!("{name} has a NUL byte."))?;
    let symbol = unsafe { dlsym(handle, name_c.as_ptr()) };
    if symbol.is_null() {
        return Err(format!("{name} is missing from the OpenXR loader."));
    }
    Ok(unsafe { std::mem::transmute_copy(&symbol) })
}

fn dl_error() -> String {
    let error = unsafe { dlerror() };
    if error.is_null() {
        return "unknown error".to_owned();
    }
    unsafe { CStr::from_ptr(error) }
        .to_string_lossy()
        .into_owned()
}

pub fn print_probe(manifest: &Path) -> ExitCode {
    let result = probe(manifest);
    match serde_json::to_string(&result) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(_) => ExitCode::FAILURE,
    }
}

pub fn test(manifest: &Path) -> anyhow::Result<ProbeResult> {
    test_with(&std::env::current_exe()?, manifest)
}

fn test_with(executable: &Path, manifest: &Path) -> anyhow::Result<ProbeResult> {
    let mut child = Command::new(executable)
        .arg(PROBE_OPTION)
        .arg(manifest)
        .env("XR_RUNTIME_JSON", manifest)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if started.elapsed() > PROBE_TIMEOUT {
            let _ = child.kill();
            let _ = child.wait();
            anyhow::bail!(
                "The runtime didn't answer within {} seconds.",
                PROBE_TIMEOUT.as_secs()
            );
        }
        std::thread::sleep(POLL_INTERVAL);
    };

    let output = child.wait_with_output()?;
    let errors = String::from_utf8_lossy(&output.stderr);
    let written = String::from_utf8_lossy(&output.stdout);
    let Ok(mut result) = serde_json::from_str::<ProbeResult>(written.trim()) else {
        anyhow::bail!("{}", crash_text(status, &errors));
    };
    if !result.instance
        && let Some(complaint) = runtime_complaint(&errors)
    {
        result.failure = format!("{} ({complaint})", result.failure);
    }
    Ok(result)
}

fn runtime_complaint(errors: &str) -> Option<String> {
    errors.lines().find_map(|line| {
        let line = line.trim();
        let complaint = line
            .strip_prefix("ERROR [")
            .or_else(|| line.strip_prefix("Error ["))?;
        let (_, message) = complaint.split_once("]")?;
        let message = message.trim_start_matches([' ', ':']).trim_end_matches('!');
        (!message.is_empty()).then(|| {
            let shortened: String = message.chars().take(160).collect();
            shortened
        })
    })
}

fn crash_text(status: std::process::ExitStatus, errors: &str) -> String {
    let last_line = errors.lines().last().unwrap_or("no output").trim();
    match status.signal() {
        Some(signal) => format!(
            "The runtime closed Quadra's test process (signal {signal}), so playing in VR would have stopped too."
        ),
        None => format!("The runtime's test process stopped early: {last_line}"),
    }
}

fn probe(manifest: &Path) -> ProbeResult {
    let loader = match Loader::load() {
        Ok(loader) => loader,
        Err(failure) => {
            return ProbeResult {
                failure,
                ..ProbeResult::default()
            };
        }
    };

    let info = XrInstanceCreateInfo {
        ty: TYPE_INSTANCE_CREATE_INFO,
        next: std::ptr::null(),
        create_flags: 0,
        application_info: XrApplicationInfo {
            application_name: named(APPLICATION_NAME),
            application_version: 0,
            engine_name: named(ENGINE_NAME),
            engine_version: 0,
            api_version: API_VERSION,
        },
        enabled_api_layer_count: 0,
        enabled_api_layer_names: std::ptr::null(),
        enabled_extension_count: 0,
        enabled_extension_names: std::ptr::null(),
    };
    let mut instance = 0u64;
    let result = unsafe { (loader.create_instance)(&info, &mut instance) };
    if result != 0 {
        return ProbeResult {
            failure: failure_of("Starting", manifest, result),
            ..ProbeResult::default()
        };
    }
    let started = ProbeResult {
        instance: true,
        ..ProbeResult::default()
    };

    let get_info = XrSystemGetInfo {
        ty: TYPE_SYSTEM_GET_INFO,
        next: std::ptr::null(),
        form_factor: FORM_FACTOR_HEADSET,
    };
    let mut system = 0u64;
    let result = unsafe { (loader.get_system)(instance, &get_info, &mut system) };
    if result != 0 {
        unsafe { (loader.destroy_instance)(instance) };
        return ProbeResult {
            headset: false,
            failure: format!(
                "the runtime started, but it has no headset ({})",
                result_name(result)
            ),
            ..started
        };
    }

    let mut properties = XrSystemProperties {
        ty: TYPE_SYSTEM_PROPERTIES,
        next: std::ptr::null_mut(),
        system_id: 0,
        vendor_id: 0,
        system_name: [0; SYSTEM_NAME_SIZE],
        graphics_properties: XrSystemGraphicsProperties {
            max_swapchain_image_height: 0,
            max_swapchain_image_width: 0,
            max_layer_count: 0,
        },
        tracking_properties: XrSystemTrackingProperties {
            orientation_tracking: 0,
            position_tracking: 0,
        },
    };
    let (system_name, vendor_id) =
        match unsafe { (loader.get_system_properties)(instance, system, &mut properties) } {
            0 => (text_of(&properties.system_name), properties.vendor_id),
            _ => (String::new(), 0),
        };
    let (eye_width, eye_height) = eye_size(&loader, instance, system);

    unsafe { (loader.destroy_instance)(instance) };
    ProbeResult {
        headset: true,
        system_name,
        vendor_id,
        eye_width,
        eye_height,
        ..started
    }
}

fn eye_size(loader: &Loader, instance: u64, system: u64) -> (u32, u32) {
    let mut count = 0u32;
    let result = unsafe {
        (loader.enumerate_views)(
            instance,
            system,
            VIEW_CONFIGURATION_PRIMARY_STEREO,
            0,
            &mut count,
            std::ptr::null_mut(),
        )
    };
    if result != 0 || count == 0 {
        return (0, 0);
    }
    let mut views = vec![view_configuration_view(); count as usize];
    let result = unsafe {
        (loader.enumerate_views)(
            instance,
            system,
            VIEW_CONFIGURATION_PRIMARY_STEREO,
            count,
            &mut count,
            views.as_mut_ptr(),
        )
    };
    if result != 0 {
        return (0, 0);
    }
    (
        views[0].recommended_image_rect_width,
        views[0].recommended_image_rect_height,
    )
}

fn view_configuration_view() -> XrViewConfigurationView {
    XrViewConfigurationView {
        ty: TYPE_VIEW_CONFIGURATION_VIEW,
        next: std::ptr::null_mut(),
        recommended_image_rect_width: 0,
        max_image_rect_width: 0,
        recommended_image_rect_height: 0,
        max_image_rect_height: 0,
        recommended_swapchain_sample_count: 0,
        max_swapchain_sample_count: 0,
    }
}

fn failure_of(step: &str, manifest: &Path, result: i32) -> String {
    format!(
        "{step} {} failed: {}.",
        manifest.display(),
        result_name(result)
    )
}

fn result_name(result: i32) -> String {
    match result {
        0 => "it worked".to_owned(),
        -1 => "XR_ERROR_VALIDATION_FAILURE".to_owned(),
        -2 => "XR_ERROR_RUNTIME_FAILURE".to_owned(),
        -3 => "XR_ERROR_OUT_OF_MEMORY".to_owned(),
        -4 => "XR_ERROR_API_VERSION_UNSUPPORTED".to_owned(),
        -6 => "XR_ERROR_INITIALIZATION_FAILED".to_owned(),
        -7 => "XR_ERROR_FUNCTION_UNSUPPORTED".to_owned(),
        -51 => "XR_ERROR_RUNTIME_UNAVAILABLE".to_owned(),
        other => format!("XR error {other}"),
    }
}

fn named(text: &str) -> [c_char; NAME_SIZE] {
    let mut name = [0 as c_char; NAME_SIZE];
    for (slot, byte) in name.iter_mut().zip(text.bytes()) {
        *slot = byte as c_char;
    }
    name
}

fn text_of(characters: &[c_char; SYSTEM_NAME_SIZE]) -> String {
    let bytes: Vec<u8> = characters
        .iter()
        .take_while(|character| **character != 0)
        .map(|character| *character as u8)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn names_runtimes_the_way_the_specification_does() {
        assert_eq!(result_name(0), "it worked");
        assert_eq!(result_name(-2), "XR_ERROR_RUNTIME_FAILURE");
        assert_eq!(result_name(-6), "XR_ERROR_INITIALIZATION_FAILED");
        assert_eq!(result_name(-51), "XR_ERROR_RUNTIME_UNAVAILABLE");
        assert_eq!(result_name(-42), "XR error -42");
    }

    struct FakeExecutable(PathBuf);

    impl FakeExecutable {
        fn new(name: &str, script: &str) -> Self {
            let directory =
                std::env::temp_dir().join(format!("quadra-vr-probe-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&directory);
            std::fs::create_dir_all(&directory).unwrap();
            let path = directory.join("runtime");
            std::fs::write(&path, script).unwrap();
            std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o755))
                .unwrap();
            Self(path)
        }
    }

    impl FakeExecutable {
        fn run(&self, manifest: &Path) -> anyhow::Result<ProbeResult> {
            for _ in 0..20 {
                match test_with(&self.0, manifest) {
                    Err(error) if error.to_string().contains("Text file busy") => {
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    result => return result,
                }
            }
            test_with(&self.0, manifest)
        }
    }

    impl Drop for FakeExecutable {
        fn drop(&mut self) {
            if let Some(directory) = self.0.parent() {
                let _ = std::fs::remove_dir_all(directory);
            }
        }
    }

    #[test]
    fn reads_what_the_test_process_reports() {
        let executable = FakeExecutable::new(
            "reports",
            "#!/bin/sh\necho '{\"instance\":true,\"headset\":true,\"system_name\":\"Valve Index\",\"vendor_id\":1,\"eye_width\":1440,\"eye_height\":1600,\"failure\":\"\"}'\n",
        );

        let result = executable.run(Path::new("/tmp/runtime.json")).unwrap();

        assert!(result.succeeded());
        assert_eq!(result.described(), "Started and found Valve Index");
    }

    #[test]
    fn keeps_the_complaint_of_a_runtime_that_would_not_start() {
        let executable = FakeExecutable::new(
            "complains",
            "#!/bin/sh\necho 'ERROR [ipc_client_socket_connect] Failed to connect to socket /run/user/1000/wivrn/comp_ipc: No such file or directory!' >&2\n\
             echo '{\"instance\":false,\"headset\":false,\"system_name\":\"\",\"vendor_id\":0,\"eye_width\":0,\"eye_height\":0,\"failure\":\"Starting it failed: XR_ERROR_RUNTIME_UNAVAILABLE.\"}'\n",
        );

        let result = executable.run(Path::new("/tmp/runtime.json")).unwrap();

        assert!(!result.instance);
        assert_eq!(
            result.failure,
            "Starting it failed: XR_ERROR_RUNTIME_UNAVAILABLE. (Failed to connect to socket /run/user/1000/wivrn/comp_ipc: No such file or directory)"
        );
    }

    #[test]
    fn reports_a_test_process_that_stops_without_answering() {
        let executable = FakeExecutable::new(
            "stops",
            "#!/bin/sh\necho 'the runtime crashed' >&2\nexit 3\n",
        );

        let problem = executable
            .run(Path::new("/tmp/runtime.json"))
            .unwrap_err()
            .to_string();

        assert_eq!(
            problem,
            "The runtime's test process stopped early: the runtime crashed"
        );
    }

    #[test]
    fn keeps_the_runtime_own_complaint() {
        let errors = "###\n# It is called \"monado-service\"\n###\n\
                      ERROR [ipc_client_socket_connect] Failed to connect to socket /run/user/1000/wivrn/comp_ipc: No such file or directory!\n\
                      Error [GENERAL | xrCreateInstance | OpenXR-Loader] : chained CreateInstance call failed\n";

        assert_eq!(
            runtime_complaint(errors).as_deref(),
            Some(
                "Failed to connect to socket /run/user/1000/wivrn/comp_ipc: No such file or directory"
            )
        );
        assert_eq!(runtime_complaint(""), None);
    }

    #[test]
    fn copies_names_into_fixed_buffers_and_back() {
        let characters = named("Valve Index");
        assert!(
            characters
                .iter()
                .filter(|character| **character != 0)
                .count()
                > 0
        );

        let long = "A".repeat(NAME_SIZE * 2);
        let truncated = named(&long);
        assert_eq!(truncated[NAME_SIZE - 1], b'A' as c_char);

        let mut system_name = [0 as c_char; SYSTEM_NAME_SIZE];
        for (slot, byte) in system_name.iter_mut().zip(b"Oculus Quest 3".iter()) {
            *slot = *byte as c_char;
        }
        assert_eq!(text_of(&system_name), "Oculus Quest 3");
    }

    #[test]
    fn a_runtime_that_started_without_a_headset_is_not_a_failure() {
        let result = ProbeResult {
            instance: true,
            failure: "the runtime started, but it has no headset".to_owned(),
            ..ProbeResult::default()
        };

        assert!(!result.succeeded());
        assert!(!result.headset);
        assert_eq!(
            result.described(),
            "Started, but no headset was found: the runtime started, but it has no headset"
        );
    }

    #[test]
    fn a_headset_reports_its_name_and_suggested_eye_size() {
        let result = ProbeResult {
            instance: true,
            headset: true,
            system_name: "Valve Index".to_owned(),
            eye_width: 1440,
            eye_height: 1600,
            ..ProbeResult::default()
        };

        assert!(result.succeeded());
        assert_eq!(result.described(), "Started and found Valve Index");
        assert_eq!(result.eye_size(), Some((1440, 1600)));
    }

    #[test]
    fn an_unusable_runtime_says_why_it_could_not_start() {
        let result = ProbeResult {
            failure: "libopenxr_loader.so.1 couldn't be loaded: No such file".to_owned(),
            ..ProbeResult::default()
        };

        assert!(!result.succeeded());
        assert!(
            result
                .described()
                .starts_with("The runtime couldn't start: libopenxr_loader.so.1")
        );
    }
}
