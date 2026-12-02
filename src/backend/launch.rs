use super::extensions::{self, ExtensionEvent};
use super::graphics;
use super::launch_request::StudioTarget;
use super::runners::Runner;
use super::vr::VrSession;
use super::web_window::{RunningWebWindow, WebWindow};
use super::{
    cpu_limit, fast_flags, live_log, mods, paths, prefix, release_channel, roblox, telemetry,
};
use crate::main_loop::{spawn_local, timeout_once};
use crate::state::{
    AppState, Client, CommandKey, GraphicsBackend, GraphicsReport, PresentationMode, SwapInterval,
    TitleBar, USE_MONITOR_REFRESH_RATE,
};
use crate::utils::{find_in_path, is_executable_file};
use anyhow::Context;
use nix::sys::prctl::set_pdeathsig;
use nix::sys::signal::{Signal, killpg, raise};
use nix::unistd::{Pid, getppid};
use std::cell::RefCell;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const LOG_FILE: &str = "roblox.log";
const FORCE_STOP_DELAY: Duration = Duration::from_secs(10);
const PROTOCOL_STRING_ARGUMENT: &str = "-protocolString";
const GIO_MODULES_VARIABLE: &str = "GIO_EXTRA_MODULES";

struct RunningRoblox {
    process_group: i32,
    rosemary: PathBuf,
    prefix_directory: Option<PathBuf>,
}

thread_local! {
    static RUNNING_ROBLOX: RefCell<Option<RunningRoblox>> = const { RefCell::new(None) };
}

pub fn start_roblox(
    state: &AppState,
    runner: &Runner,
    launch_uri: Option<&str>,
    vr: Option<&Result<VrSession, String>>,
    graphics_report: &GraphicsReport,
) -> anyhow::Result<()> {
    let vr_session = vr.and_then(|vr| vr.as_ref().ok());
    let uses_opengl_guest = needs_opengl_renderer(vr_session.is_some(), graphics_report.backend);
    let chosen_flags = super::fast_flag_configs::for_launch(state, launch_uri);
    let flags = if uses_opengl_guest {
        fast_flags::with_opengl_renderer(chosen_flags)
    } else {
        chosen_flags
    };
    fast_flags::write_client_settings(&flags)?;
    if let Some(prefix_directory) = prefix::directory_for(&state.prefix()) {
        release_channel::keep_player_on_production(&prefix_directory);
    }

    let mut command = rosemary_command(state, &runner.executable)?;
    command.arg(roblox::app_path(Client::Player));
    if let Some(launch_uri) = launch_uri {
        command.args([PROTOCOL_STRING_ARGUMENT, launch_uri]);
    }
    apply_environment(
        &mut command,
        rosemary_environment(state, vr_session, graphics_report),
    );
    let web_window = state
        .web_window()
        .then(|| WebWindow::for_prefix(prefix::directory_for(&state.prefix()).as_deref()))
        .flatten();
    let mut log_lines: Vec<String> = vr.map(vr_log_line).into_iter().collect();
    log_lines.extend(graphics::log_lines(graphics_report));

    run(
        state,
        Client::Player,
        runner,
        command,
        log_lines,
        web_window,
        graphics_report,
    )
}

pub fn start_studio(
    state: &AppState,
    runner: &Runner,
    target: &StudioTarget,
    graphics_report: &GraphicsReport,
) -> anyhow::Result<()> {
    let flags = if needs_opengl_renderer(false, graphics_report.backend) {
        fast_flags::with_opengl_renderer(state.fast_flags())
    } else {
        state.fast_flags()
    };
    fast_flags::write_client_settings_for(Client::Studio, &flags)?;
    let mut command = rosemary_command(state, &runner.executable)?;
    command
        .arg(roblox::app_path(Client::Studio))
        .args(studio_arguments(state, target));
    apply_environment(
        &mut command,
        rosemary_environment(state, None, graphics_report),
    );

    run(
        state,
        Client::Studio,
        runner,
        command,
        graphics::log_lines(graphics_report),
        None,
        graphics_report,
    )
}

fn run(
    state: &AppState,
    client: Client,
    runner: &Runner,
    mut command: Command,
    first_log_lines: Vec<String>,
    web_window: Option<WebWindow>,
    graphics_report: &GraphicsReport,
) -> anyhow::Result<()> {
    fs::create_dir_all(paths::logs_directory())?;
    let log_path = paths::logs_directory().join(LOG_FILE);
    let mut log = File::create(&log_path)?;
    for line in first_log_lines {
        writeln!(log, "{line}")?;
    }
    let log_reader = File::open(&log_path)?;
    let web_window =
        web_window.and_then(|web_window| start_web_window(web_window, &mut command, &mut log));

    command
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log)
        .process_group(0);
    cpu_limit::limit(&mut command, state.cpu_core_limit());
    end_when_quadra_ends(&mut command);
    let started_at = Instant::now();

    extensions::fire(
        state,
        match client {
            Client::Player => ExtensionEvent::RobloxLaunchStarted,
            Client::Studio => ExtensionEvent::StudioLaunchStarted,
        },
        serde_json::json!({"client": client_label(client)}),
    );
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            extensions::fire(
                state,
                match client {
                    Client::Player => ExtensionEvent::RobloxLaunchFailed,
                    Client::Studio => ExtensionEvent::StudioLaunchFailed,
                },
                serde_json::json!({
                    "client": client_label(client),
                    "error": error.to_string(),
                }),
            );
            return Err(error)
                .with_context(|| format!("Couldn't start {}", command.get_program().display()));
        }
    };
    RUNNING_ROBLOX.replace(Some(RunningRoblox {
        process_group: child.id() as i32,
        rosemary: runner.executable.clone(),
        prefix_directory: prefix::directory_for(&state.prefix()),
    }));
    state.set_roblox_graphics_started(false);
    state.set_running_client(client);
    state.set_running(true);
    extensions::fire(
        state,
        match client {
            Client::Player => ExtensionEvent::RobloxRunning,
            Client::Studio => ExtensionEvent::StudioLaunched,
        },
        serde_json::json!({"client": client_label(client), "process_id": child.id()}),
    );

    let roblox_exited = Arc::new(AtomicBool::new(false));
    live_log::follow(state, log_reader, roblox_exited.clone());

    let (exit_sender, exit_receiver) = async_channel::bounded(1);
    std::thread::spawn(move || {
        let exited_cleanly = child.wait().is_ok_and(|status| status.success());
        drop(web_window);
        roblox_exited.store(true, Ordering::Release);
        let _ = exit_sender.send_blocking(exited_cleanly);
    });

    let state = state.clone();
    let graphics_report = graphics_report.clone();
    spawn_local(async move {
        let exited_cleanly = exit_receiver.recv().await.unwrap_or(true);
        RUNNING_ROBLOX.replace(None);
        let graphics_started = state.roblox_graphics_started();
        let stopping = state.stopping();
        let crashed = !exited_cleanly && !stopping;
        if client == Client::Player {
            state.set_playtime_seconds(state.playtime_seconds() + started_at.elapsed().as_secs());
            report_mods_set_aside(&state, crashed);
        }
        super::compatibility::record_finished(
            &state,
            client,
            &graphics_report,
            started_at.elapsed(),
            graphics_started,
            stopping,
            exited_cleanly,
        );
        state.set_stopping(false);
        state.set_running(false);
        state.set_roblox_graphics_started(false);
        extensions::fire(
            &state,
            match client {
                Client::Player => ExtensionEvent::RobloxClosed,
                Client::Studio => ExtensionEvent::StudioClosed,
            },
            serde_json::json!({
                "client": client_label(client),
                "crashed": crashed,
                "seconds": started_at.elapsed().as_secs(),
            }),
        );
        super::refresh(&state);
    });

    Ok(())
}

fn client_label(client: Client) -> &'static str {
    match client {
        Client::Player => "player",
        Client::Studio => "studio",
    }
}

fn start_web_window(
    web_window: WebWindow,
    roblox: &mut Command,
    log: &mut File,
) -> Option<RunningWebWindow> {
    let mut command = web_window.command();
    let started = log.try_clone().and_then(|output| {
        command
            .stdin(Stdio::null())
            .stdout(output.try_clone()?)
            .stderr(output);
        end_when_quadra_ends(&mut command);
        command.spawn()
    });
    match started {
        Ok(process) => {
            let (name, value) = web_window.rosemary_environment();
            roblox.env(name, value);
            Some(web_window.running(process))
        }
        Err(error) => {
            let _ = writeln!(
                log,
                "Quadra couldn't start the web page window, so pages stay in Roblox: {error}"
            );
            None
        }
    }
}

fn report_mods_set_aside(state: &AppState, crashed: bool) {
    let set_aside = mods::finish_session(crashed);
    if !set_aside.is_empty() {
        state.report_error(&format!(
            "Roblox crashed soon after starting with new mods, so Quadra set them aside: {}. \
             You can turn them back on in Settings.",
            set_aside.join(", ")
        ));
    }
}

pub fn hand_to_running_roblox(client: Client, link: &str) -> anyhow::Result<()> {
    RUNNING_ROBLOX.with_borrow(|running_roblox| {
        let running_roblox = running_roblox.as_ref().context("Roblox isn't running.")?;
        let mut handover = second_launch(
            &running_roblox.rosemary,
            &roblox::app_path(client),
            running_roblox.prefix_directory.as_deref(),
            link,
        );
        let mut handover = handover
            .spawn()
            .context("Couldn't pass the sign-in to Roblox")?;
        std::thread::spawn(move || handover.wait());
        Ok(())
    })
}

fn second_launch(
    rosemary: &Path,
    app: &Path,
    prefix_directory: Option<&Path>,
    link: &str,
) -> Command {
    let mut command = Command::new(rosemary);
    command
        .arg(app)
        .arg(link)
        .env_remove(GIO_MODULES_VARIABLE)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(prefix_directory) = prefix_directory {
        command.env("ROSEMARY_PREFIX", prefix_directory);
    }
    command
}

pub fn stop_roblox() {
    RUNNING_ROBLOX.with_borrow(|running_roblox| {
        let Some(running_roblox) = running_roblox else {
            return;
        };

        let process_group = running_roblox.process_group;
        signal_process_group(process_group, Signal::SIGTERM);
        timeout_once(FORCE_STOP_DELAY, move || {
            if is_still_running(process_group) {
                signal_process_group(process_group, Signal::SIGKILL);
            }
        });

        let mut stop_prefix_server = Command::new(&running_roblox.rosemary);
        stop_prefix_server
            .args(["server", "--stop"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Some(prefix_directory) = &running_roblox.prefix_directory {
            stop_prefix_server.env("ROSEMARY_PREFIX", prefix_directory);
        }
        if let Ok(mut stopping) = stop_prefix_server.spawn() {
            std::thread::spawn(move || stopping.wait());
        }
    });
}

fn is_still_running(process_group: i32) -> bool {
    RUNNING_ROBLOX.with_borrow(|running_roblox| {
        running_roblox
            .as_ref()
            .is_some_and(|running_roblox| running_roblox.process_group == process_group)
    })
}

fn signal_process_group(process_group: i32, signal: Signal) {
    let _ = killpg(Pid::from_raw(process_group), signal);
}

pub fn launch_wrapper_problem(wrapper: &str) -> Option<String> {
    match launch_wrapper_words(wrapper) {
        Err(error) => Some(error.to_string()),
        Ok(words) => {
            let program = words.first()?;
            let found = if program.contains('/') {
                is_executable_file(Path::new(program))
            } else {
                find_in_path(program).is_some()
            };
            (!found).then(|| format!("{program} isn't installed, or isn't in PATH."))
        }
    }
}

fn rosemary_command(state: &AppState, rosemary: &Path) -> anyhow::Result<Command> {
    let mut command = wrapped_command(state, rosemary)?;
    command.env_remove(GIO_MODULES_VARIABLE);
    Ok(command)
}

fn wrapped_command(state: &AppState, rosemary: &Path) -> anyhow::Result<Command> {
    let words = launch_wrapper_words(&state.launch_wrapper())?;
    let Some((program, arguments)) = words.split_first() else {
        return Ok(Command::new(rosemary));
    };
    let mut command = Command::new(program);
    command.args(arguments).arg(rosemary);
    Ok(command)
}

fn launch_wrapper_words(wrapper: &str) -> anyhow::Result<Vec<String>> {
    shlex::split(wrapper).context("The launch wrapper has a quote that's never closed.")
}

fn end_when_quadra_ends(command: &mut Command) {
    let quadra = Pid::from_raw(std::process::id() as i32);

    unsafe {
        command.pre_exec(move || {
            set_pdeathsig(Signal::SIGTERM)?;

            if getppid() != quadra {
                _ = raise(Signal::SIGTERM);
            }
            Ok(())
        });
    }
}

/// Zero asks Rosemary to detect it.
fn video_memory_value(megabytes: u32) -> Option<String> {
    (megabytes > 0).then(|| megabytes.to_string())
}

fn needs_opengl_renderer(vr_active: bool, backend: Option<GraphicsBackend>) -> bool {
    vr_active
        || matches!(
            backend,
            Some(GraphicsBackend::OpenGl | GraphicsBackend::Zink)
        )
}

fn apply_environment(command: &mut Command, environment: Vec<(String, Option<String>)>) {
    for (name, value) in environment {
        match value {
            Some(value) => {
                command.env(name, value);
            }
            None => {
                command.env_remove(name);
            }
        }
    }
}

fn rosemary_environment(
    state: &AppState,
    vr_session: Option<&VrSession>,
    graphics_report: &GraphicsReport,
) -> Vec<(String, Option<String>)> {
    let mut environment: Vec<(&str, String)> = Vec::new();

    if let Some(prefix_directory) = prefix::directory_for(&state.prefix()) {
        environment.push(("ROSEMARY_PREFIX", prefix_directory.display().to_string()));
        environment.push(("ROSEMARY_PREFIX_SETUP", "download".to_owned()));
    }

    if graphics_report.backend == Some(GraphicsBackend::Vulkan) {
        if let Some(presentation_mode) = presentation_mode_value(state.presentation_mode()) {
            environment.push((
                "ROSEMARY_METAL_PRESENTATION_MODE",
                presentation_mode.to_owned(),
            ));
        }
    } else if let Some(swap_interval) = swap_interval_value(state.opengl_swap_interval()) {
        environment.push(("ROSEMARY_SWAP_INTERVAL", swap_interval.to_owned()));
    }

    if let Some(megabytes) = video_memory_value(state.video_memory_mb()) {
        environment.push(("ROSEMARY_VIDEO_MEMORY_MB", megabytes));
    }

    if state.mangohud() {
        environment.push(("MANGOHUD", "1".to_owned()));
    }

    if state.refresh_rate() != USE_MONITOR_REFRESH_RATE {
        environment.push((
            "ROSEMARY_SCREEN_REFRESH_RATE",
            state.refresh_rate().to_string(),
        ));
    }

    if state.block_telemetry() {
        environment.push((telemetry::BLOCK_HOST_VARIABLE, telemetry::blocked_hosts()));
    }

    environment.push((
        "ROSEMARY_DECORATIONS",
        decorations_value(state.title_bar()).to_owned(),
    ));
    if let Some(menu) = menu_value(state.show_menu_bar()) {
        environment.push(("ROSEMARY_MENU", menu.to_owned()));
    }
    environment.push((
        "ROSEMARY_COMMAND_KEY",
        command_key_value(state.command_key(), state.ctrl_for_edit_shortcuts()),
    ));
    environment.push((
        "ROSEMARY_PLAIN_CTRL_CLICK",
        if state.plain_ctrl_click() { "1" } else { "0" }.to_owned(),
    ));

    let mut environment: Vec<(String, Option<String>)> = environment
        .into_iter()
        .map(|(name, value)| (name.to_owned(), Some(value)))
        .collect();

    environment.extend(
        state
            .environment_variables()
            .enabled()
            .map(|variable| (variable.name.clone(), Some(variable.value.clone()))),
    );

    if let Some(vr_session) = vr_session {
        environment.extend(
            vr_session
                .environment()
                .into_iter()
                .map(|(name, value)| (name, Some(value))),
        );
    }
    let vr_needs_vulkan = vr_session.is_some_and(VrSession::needs_vulkan);
    environment.extend(graphics::environment(graphics_report, vr_needs_vulkan));

    environment
}

fn studio_arguments(state: &AppState, target: &StudioTarget) -> Vec<OsString> {
    match target {
        StudioTarget::StartPage => Vec::new(),
        StudioTarget::Link(link) => vec![PROTOCOL_STRING_ARGUMENT.into(), link.into()],
        StudioTarget::PlaceFile(place_file) => vec![
            "-task".into(),
            "EditFile".into(),
            "-localPlaceFile".into(),
            prefix::path_seen_from_macos(
                prefix::directory_for(&state.prefix()).as_deref(),
                place_file,
            )
            .into(),
        ],
    }
}

fn vr_log_line(vr: &Result<VrSession, String>) -> String {
    match vr {
        Ok(vr_session) => vr_session.description(),
        Err(reason) => format!("VR: {reason} Roblox starts without VR."),
    }
}

fn presentation_mode_value(mode: PresentationMode) -> Option<&'static str> {
    match mode {
        PresentationMode::Default => None,
        PresentationMode::Immediate => Some("immediate"),
        PresentationMode::Fifo => Some("fifo"),
        PresentationMode::FifoRelaxed => Some("fifo_relaxed"),
        PresentationMode::Mailbox => Some("mailbox"),
    }
}

fn swap_interval_value(interval: SwapInterval) -> Option<&'static str> {
    match interval {
        SwapInterval::Default => None,
        SwapInterval::Immediate => Some("0"),
        SwapInterval::VSync => Some("1"),
        SwapInterval::AdaptiveVSync => Some("-1"),
    }
}

fn decorations_value(title_bar: TitleBar) -> &'static str {
    match title_bar {
        TitleBar::MacStyle => "client",
        TitleBar::System => "server",
    }
}

fn menu_value(show_menu_bar: bool) -> Option<&'static str> {
    (!show_menu_bar).then_some("none")
}

fn command_key_value(command_key: CommandKey, ctrl_for_edit_shortcuts: bool) -> String {
    let key = match command_key {
        CommandKey::Super => "super",
        CommandKey::Ctrl => "ctrl",
        CommandKey::Alt => "alt",
    };
    if ctrl_for_edit_shortcuts && command_key != CommandKey::Ctrl {
        format!("{key}+ctrl:edit")
    } else {
        key.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_selected_renderer_reaches_the_rosemary_environment() {
        let state = AppState::default();
        let zink = GraphicsReport {
            requested: crate::state::Renderer::Automatic,
            vr_active: true,
            backend: Some(GraphicsBackend::Zink),
            capabilities: crate::state::GraphicsCapabilities {
                zink_egl_vendor: Some("/usr/share/glvnd/egl_vendor.d/50_mesa.json".to_owned()),
                ..crate::state::GraphicsCapabilities::default()
            },
            ..GraphicsReport::default()
        };
        let mut command = Command::new("/bin/true");
        command
            .env("MESA_LOADER_DRIVER_OVERRIDE", "llvmpipe")
            .env("GALLIUM_DRIVER", "llvmpipe");

        apply_environment(&mut command, rosemary_environment(&state, None, &zink));

        let variables: Vec<_> = command
            .get_envs()
            .map(|(name, value)| {
                (
                    name.to_string_lossy().into_owned(),
                    value.map(|value| value.to_string_lossy().into_owned()),
                )
            })
            .collect();
        assert!(variables.contains(&(
            "MESA_LOADER_DRIVER_OVERRIDE".to_owned(),
            Some("zink".to_owned())
        )));
        assert!(variables.contains(&(
            "__EGL_VENDOR_LIBRARY_FILENAMES".to_owned(),
            Some("/usr/share/glvnd/egl_vendor.d/50_mesa.json".to_owned())
        )));
        assert!(variables.contains(&("GALLIUM_DRIVER".to_owned(), None)));
        assert!(variables.contains(&("VK_DRIVER_FILES".to_owned(), None)));

        let native_opengl = GraphicsReport {
            requested: crate::state::Renderer::Automatic,
            backend: Some(GraphicsBackend::OpenGl),
            capabilities: crate::state::GraphicsCapabilities {
                opengl_egl_vendor: Some("/usr/share/glvnd/egl_vendor.d/10_nvidia.json".to_owned()),
                ..crate::state::GraphicsCapabilities::default()
            },
            ..GraphicsReport::default()
        };
        let mut command = Command::new("/bin/true");
        command
            .env("MESA_LOADER_DRIVER_OVERRIDE", "zink")
            .env("__EGL_VENDOR_LIBRARY_FILENAMES", "/stale/mesa.json")
            .env("VK_DRIVER_FILES", "/stale/vulkan.json");

        apply_environment(
            &mut command,
            rosemary_environment(&state, None, &native_opengl),
        );

        let variables: Vec<_> = command
            .get_envs()
            .map(|(name, value)| {
                (
                    name.to_string_lossy().into_owned(),
                    value.map(|value| value.to_string_lossy().into_owned()),
                )
            })
            .collect();
        assert!(variables.contains(&("MESA_LOADER_DRIVER_OVERRIDE".to_owned(), None)));
        assert!(variables.contains(&("GALLIUM_DRIVER".to_owned(), None)));
        assert!(variables.contains(&(
            "__EGL_VENDOR_LIBRARY_FILENAMES".to_owned(),
            Some("/usr/share/glvnd/egl_vendor.d/10_nvidia.json".to_owned())
        )));
        assert!(variables.contains(&("VK_DRIVER_FILES".to_owned(), Some("/dev/null".to_owned()))));

        let vulkan = GraphicsReport {
            requested: crate::state::Renderer::Automatic,
            backend: Some(GraphicsBackend::Vulkan),
            ..GraphicsReport::default()
        };
        let mut command = Command::new("/bin/true");
        command
            .env("MESA_LOADER_DRIVER_OVERRIDE", "zink")
            .env("GALLIUM_DRIVER", "llvmpipe")
            .env("__EGL_VENDOR_LIBRARY_FILENAMES", "/stale/mesa.json")
            .env("VK_DRIVER_FILES", "/stale/vulkan.json");

        apply_environment(&mut command, rosemary_environment(&state, None, &vulkan));

        let variables: Vec<_> = command
            .get_envs()
            .map(|(name, value)| {
                (
                    name.to_string_lossy().into_owned(),
                    value.map(|value| value.to_string_lossy().into_owned()),
                )
            })
            .collect();
        assert!(variables.contains(&("MESA_LOADER_DRIVER_OVERRIDE".to_owned(), None)));
        assert!(variables.contains(&("GALLIUM_DRIVER".to_owned(), None)));
        assert!(variables.contains(&("__EGL_VENDOR_LIBRARY_FILENAMES".to_owned(), None)));
        assert!(variables.contains(&("VK_DRIVER_FILES".to_owned(), None)));
    }

    #[test]
    fn native_opengl_and_vr_launches_force_the_opengl_renderer() {
        assert!(needs_opengl_renderer(false, Some(GraphicsBackend::OpenGl)));
        assert!(needs_opengl_renderer(false, Some(GraphicsBackend::Zink)));
        assert!(needs_opengl_renderer(true, Some(GraphicsBackend::Vulkan)));
        assert!(!needs_opengl_renderer(false, Some(GraphicsBackend::Vulkan)));
        assert!(!needs_opengl_renderer(false, None));
    }

    #[test]
    fn child_environment_can_override_and_remove_inherited_values() {
        let mut command = Command::new("/bin/true");
        command
            .env("KEEP", "old")
            .env("MESA_LOADER_DRIVER_OVERRIDE", "zink");

        apply_environment(
            &mut command,
            vec![
                ("KEEP".to_owned(), Some("new".to_owned())),
                ("MESA_LOADER_DRIVER_OVERRIDE".to_owned(), None),
            ],
        );

        let variables: Vec<_> = command
            .get_envs()
            .map(|(name, value)| {
                (
                    name.to_string_lossy().into_owned(),
                    value.map(|value| value.to_string_lossy().into_owned()),
                )
            })
            .collect();
        assert!(variables.contains(&("KEEP".to_owned(), Some("new".to_owned()))));
        assert!(variables.contains(&("MESA_LOADER_DRIVER_OVERRIDE".to_owned(), None)));
    }

    #[test]
    fn only_a_hidden_menu_bar_sets_the_rosemary_menu() {
        assert_eq!(menu_value(true), None);
        assert_eq!(menu_value(false), Some("none"));
    }

    #[test]
    fn only_a_chosen_video_memory_is_sent_to_rosemary() {
        assert_eq!(video_memory_value(0), None);
        assert_eq!(video_memory_value(2048).as_deref(), Some("2048"));
    }

    #[test]
    fn a_link_for_running_roblox_launches_its_app_again_in_the_same_prefix() {
        let command = second_launch(
            Path::new("/rosemary"),
            Path::new("/RobloxPlayer.app"),
            Some(Path::new("/prefix")),
            "roblox://single-sign-on/login",
        );

        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            ["/RobloxPlayer.app", "roblox://single-sign-on/login"]
        );
        assert!(command.get_envs().any(|(name, value)| {
            name == "ROSEMARY_PREFIX" && value == Some("/prefix".as_ref())
        }));
    }

    #[test]
    fn splits_the_wrapper_like_a_shell() {
        assert_eq!(
            launch_wrapper_words("gamemoderun gamescope -f -W 1920 --").unwrap(),
            ["gamemoderun", "gamescope", "-f", "-W", "1920", "--"]
        );
        assert_eq!(
            launch_wrapper_words("\"/opt/my tools/run\" 'a b'").unwrap(),
            ["/opt/my tools/run", "a b"]
        );
        assert!(launch_wrapper_words("").unwrap().is_empty());
    }

    #[test]
    fn reports_an_unclosed_quote() {
        assert!(launch_wrapper_words("gamescope \"-f").is_err());
        assert!(launch_wrapper_problem("gamescope \"-f").is_some());
    }

    #[test]
    fn an_empty_wrapper_has_no_problem() {
        assert_eq!(launch_wrapper_problem(""), None);
        assert_eq!(launch_wrapper_problem("   "), None);
    }
}
