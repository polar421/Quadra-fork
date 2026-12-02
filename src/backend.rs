mod account;
mod background;
mod background_picture;
mod background_profiles;
mod backup;
mod bloxstrap_rpc;
mod butter_access;
mod cache;
mod compatibility;
mod controller_access;
mod cpu_limit;
mod desktop_entries;
mod desktop_settings;
mod destination;
mod diagnostics;
mod discord_access;
mod discord_ipc;
mod discord_presence;
mod download;
mod extensions;
mod fast_flag_allowlist;
pub mod fast_flag_catalog;
mod fast_flag_configs;
pub mod fast_flag_presets;
mod fast_flags;
mod flatpak_override;
mod fonts;
mod game_activity;
mod game_details;
mod graphics;
mod handlers;
mod health;
mod key_file;
mod launch;
mod launch_request;
mod live_log;
mod mangohud;
mod mime_defaults;
mod mods;
mod overlay;
mod paths;
mod prefix;
mod quadra_rosemary;
mod regions;
mod release_channel;
mod repair_backups;
mod req_agent;
mod roblox;
mod runners;
mod server_history;
mod server_location;
mod steamvr;
mod telemetry;
mod themes;
mod updater;
mod vr;
mod vr_access;
mod vr_devices;
mod vr_diagnosis;
mod vr_graphics;
mod vr_probe;
mod vr_profiles;
mod vr_runtimes;
mod vr_status;
mod web_window;

pub use background_profiles::{
    export as export_background_profiles, import as import_background_profiles,
};
pub use backup::{BackupEntry, Category as BackupCategory};
pub use butter_access::missing as missing_butter_access;
pub use compatibility::{
    delete_all as delete_compatibility_reports, export as export_compatibility_reports,
    refresh as refresh_compatibility, refresh_community as refresh_compatibility_community,
    send_pending as send_compatibility_reports, upload_available as compatibility_upload_available,
};
pub use controller_access::{
    command_to_change as controller_access_command, is_granted as controller_access_is_granted,
};
pub use desktop_entries::Shortcut;
pub use desktop_settings::{load_layout as load_window_button_layout, load_motion_preference};
pub use discord_access::missing as missing_discord_access;
pub use extensions::{
    API_VERSION as EXTENSION_API_VERSION, ExtensionEvent, ExtensionInfo, ExtensionState,
    ExtensionsReport,
};
pub use fast_flag_allowlist::Allowlist as FlagAllowlist;
pub use fast_flag_configs::{
    apply_game as apply_flag_game, forget_game as forget_flag_game,
    restore as restore_flag_snapshot, save_game as save_flag_game,
};
pub use fonts::{load as load_fonts, system_families};
pub use handlers::Handler;
pub use health::{Health, HealthReport, Repair as HealthRepair, RepairPlan as HealthRepairPlan};
pub use launch::launch_wrapper_problem;
pub use launch_request::{LaunchRequest, StudioTarget};
pub use mods::{
    Kind as ModKind, Mapping as ModMapping, ModReport, UnitInfo as ModReportUnit, cursor_arrow,
    folder as mods_folder,
};
pub use overlay::{
    apply as apply_overlay_settings, export_theme as export_overlay_theme,
    install_kwin_script as install_overlay_kwin_script, open as open_overlay,
    preview as preview_overlay, read_theme as read_overlay_theme, running as overlay_running,
    settings as overlay_settings, settings_stamp as overlay_settings_stamp,
};
pub use quadra_rosemary::VERSION as QUADRA_ROSEMARY_VERSION;
pub use repair_backups::{BEFORE_REPAIR_KEPT, REPAIR_BACKUPS_KEPT, RepairBackupUsage};
pub use themes::{
    export as export_theme, file_stem as theme_file_stem, load as load_themes, save as save_theme,
};
pub use vr::effective_setup;
pub use vr_access::missing as missing_vr_access;
pub use vr_diagnosis::CheckState;
pub use vr_graphics::Support;
pub use vr_probe::{PROBE_OPTION as VR_PROBE_OPTION, ProbeResult, print_probe};
pub use vr_profiles::{VrProfile, VrProfiles};
pub use vr_runtimes::RuntimeKind;
pub use vr_status::VrReport;

use crate::state::{
    AppState, Choice, Client, FastFlags, GraphicsReport, QUADRA_PREFIX, QUADRA_RUNNER, Regions,
};
use crate::utils::{
    documents_directory, is_executable_file, open_with_default_app, path_for_display,
};
use background::{Progress, run_quietly, run_task, run_task_with_failure};
use destination::Destination;
use runners::Runner;
use std::path::{Path, PathBuf};

const PROPERTIES_THAT_DECIDE_SELECTED_RUNNER: [&str; 2] = ["runner", "custom-runner-path"];

pub const ROVALRA_IS_ENABLED: bool = false;

pub fn vr_probe_requested() -> bool {
    vr::probe_requested()
}

pub fn run_vr_probe() -> std::process::ExitCode {
    vr::run_probe()
}

pub fn graphics_probe_requested() -> bool {
    graphics::probe_requested() || graphics::opengl_probe_requested()
}

pub fn run_graphics_probe() -> std::process::ExitCode {
    if graphics::opengl_probe_requested() {
        graphics::run_opengl_probe()
    } else {
        graphics::run_probe()
    }
}

pub fn initialize(state: &AppState) {
    state.connect_properties_notify(
        &PROPERTIES_THAT_DECIDE_SELECTED_RUNNER,
        refresh_selected_runner_status,
    );
    state.connect_property_notify("prefix", account::refresh);
    updater::initialize(state);
    background_picture::initialize(state);
    quadra_rosemary::look_for_update(state);
    fast_flag_allowlist::initialize();
    fast_flags::initialize(state);
    fast_flag_configs::initialize(state);
    graphics::initialize(state);
    discord_presence::initialize(state);
    refresh_vr_report(state);
    server_history::initialize(state);
    server_location::initialize(state);
    compatibility::initialize(state);
    refresh(state);
    run_quietly(
        || -> anyhow::Result<()> {
            repair_backups::prune();
            Ok(())
        },
        |_| (),
    );
    refresh_desktop_entries();
    if state.first_launch() {
        prefer_an_installed_runner(state);
    }
    state.connect_property_notify("renderer", extensions::renderer_changed);
    extensions::start_enabled(state);
    extensions::fire(
        state,
        ExtensionEvent::AppReady,
        serde_json::json!({
            "quadra_version": env!("CARGO_PKG_VERSION"),
            "api_version": EXTENSION_API_VERSION,
        }),
    );
}

pub fn refresh(state: &AppState) {
    let runners = runners::discover(&state.custom_runner_path());
    state.set_available_runners(
        runners
            .iter()
            .map(|runner| runner.name.clone())
            .collect::<Vec<_>>(),
    );
    state.set_darwin_base_installed(prefix::has_darwin_base(&paths::quadra_prefix_directory()));
    quadra_rosemary::forget_installed_update(state);
    refresh_selected_runner_status(state);

    let installed_roblox = roblox::installed_release(Client::Player);
    let player_version = installed_roblox
        .as_ref()
        .map(|release| release.version.clone())
        .unwrap_or_default();
    if !player_version.is_empty() && player_version != state.roblox_version() {
        extensions::fire(
            state,
            ExtensionEvent::RobloxVersionChanged,
            serde_json::json!({"client": "player", "version": player_version}),
        );
    }
    state.set_roblox_installed(installed_roblox.is_some());
    state.set_roblox_version(player_version);

    let installed_studio = roblox::installed_release(Client::Studio);
    let studio_version = installed_studio
        .as_ref()
        .map(|release| release.version.clone())
        .unwrap_or_default();
    if !studio_version.is_empty() && studio_version != state.studio_version() {
        extensions::fire(
            state,
            ExtensionEvent::RobloxVersionChanged,
            serde_json::json!({"client": "studio", "version": studio_version}),
        );
    }
    state.set_studio_installed(installed_studio.is_some());
    state.set_studio_version(studio_version);

    account::refresh(state);
}

fn look_for_newer_darwin_base(state: &AppState) {
    let runner = selected_runner(state).filter(Runner::is_installed);
    let (Some(runner), Some(prefix_directory)) = (runner, updatable_prefix(state)) else {
        state.set_newer_darwin_base("");
        return;
    };

    let state = state.clone();
    run_quietly(
        move || prefix::newer_darwin_base(&runner.executable, &prefix_directory),
        move |newer_release| match newer_release {
            Ok(newer_release) => state.set_newer_darwin_base(newer_release.unwrap_or_default()),
            Err(error) => eprintln!("Couldn't check for a newer Darwin base: {error:#}"),
        },
    );
}

fn updatable_prefix(state: &AppState) -> Option<PathBuf> {
    (state.prefix() == QUADRA_PREFIX && state.darwin_base_installed())
        .then(paths::quadra_prefix_directory)
}

fn update_darwin_base_before_launch(
    rosemary: &Path,
    prefix_directory: Option<&Path>,
    progress: &Progress,
) {
    let Some(prefix_directory) = prefix_directory else {
        return;
    };
    if let Err(error) = prefix::update_darwin_base_if_outdated(rosemary, prefix_directory, progress)
    {
        eprintln!("Couldn't update the Darwin base, launching with the current one: {error:#}");
    }
}

pub fn install(state: &AppState, client: Client) {
    if state.busy() {
        return;
    }

    let runner = selected_runner(state);
    let should_install_quadra_rosemary = runner
        .as_ref()
        .is_some_and(|runner| runner.is_quadra() && !runner.is_installed());
    let installed_rosemary = runner
        .filter(Runner::is_installed)
        .map(|runner| runner.executable);
    let quadra_prefix_needs_darwin_base =
        state.prefix() == QUADRA_PREFIX && !state.darwin_base_installed();
    let client_is_missing = !state.is_installed(client);

    run_task(
        state,
        move |progress| {
            let rosemary = if should_install_quadra_rosemary {
                quadra_rosemary::install(progress)?;
                Some(quadra_rosemary::executable())
            } else {
                installed_rosemary
            };

            if let Some(rosemary) = rosemary.filter(|_| quadra_prefix_needs_darwin_base) {
                progress.step("Setting up the prefix");
                prefix::install_darwin_base(&rosemary, &paths::quadra_prefix_directory())?;
            }

            if client_is_missing {
                progress.step(format!("Finding the latest {} version", client.name()));
                let latest = roblox::latest_release(client)?;
                roblox::install(client, &latest, progress)?;
            }

            Ok(())
        },
        |state, ()| refresh(state),
    );
}

pub fn install_rosemary(state: &AppState) {
    if state.busy() {
        return;
    }

    run_task(state, quadra_rosemary::install, |state, ()| {
        refresh(state);
        state.set_runner(QUADRA_RUNNER);
        quadra_rosemary::look_for_update(state);
    });
}

fn update_quadra_rosemary_before_launch(runner: &Runner, progress: &Progress) {
    let Some(release) = runner
        .is_quadra()
        .then(quadra_rosemary::available_update)
        .flatten()
    else {
        return;
    };
    if let Err(error) = quadra_rosemary::update(&release, progress) {
        eprintln!("Couldn't update Rosemary, launching with the current one: {error:#}");
    }
}

pub fn install_darwin_base(state: &AppState) {
    run_prefix_task(
        state,
        "Installing the Darwin base",
        prefix::install_darwin_base,
    );
}

pub fn repair_prefix(state: &AppState) {
    run_prefix_task(state, "Repairing the prefix", prefix::repair);
}

pub fn update_quadra_rosemary(state: &AppState) {
    if state.busy() || state.running() {
        return;
    }
    let Some(release) = quadra_rosemary::available_update() else {
        return;
    };

    run_task(
        state,
        move |progress| quadra_rosemary::update(&release, progress),
        |state, ()| refresh(state),
    );
}

pub fn installed_quadra_rosemary_version() -> Option<String> {
    quadra_rosemary::installed_version()
}

pub fn update_darwin_base(state: &AppState) {
    run_prefix_task(
        state,
        "Updating the Darwin base",
        prefix::update_darwin_base,
    );
}

pub fn play(state: &AppState) {
    start_playing(state, Destination::RobloxApp);
}

pub fn launch(state: &AppState, request: LaunchRequest) {
    match request {
        LaunchRequest::Roblox { link: None } => play(state),
        LaunchRequest::Roblox { link: Some(link) } => start_playing(state, Destination::Link(link)),
        LaunchRequest::Studio(target) => open_studio(state, target),
    }
}

pub fn finish_sign_in(state: &AppState, request: &LaunchRequest) -> bool {
    let client = request.client();
    let Some(link) = request.sign_in_link() else {
        return false;
    };
    if !state.running() || state.running_client() != client {
        return false;
    }
    if let Err(error) = launch::hand_to_running_roblox(client, link) {
        state.report_error(&format!("{error:#}"));
    }
    true
}

pub fn join_game(state: &AppState, place_id: u64) {
    let region_key = state.preferred_region();
    let destination = if !ROVALRA_IS_ENABLED || region_key.is_empty() {
        Destination::AnyServer { place_id }
    } else {
        Destination::ServerInRegion {
            place_id,
            region_label: state.regions().label_of(&region_key),
            avoided_job_ids: state.server_history().job_ids_in(place_id),
            region_key,
        }
    };
    start_playing(state, destination);
}

pub fn rejoin_server(state: &AppState, place_id: u64, job_id: &str) {
    start_playing(
        state,
        Destination::Server {
            place_id,
            job_id: job_id.to_owned(),
        },
    );
}

pub fn load_regions(state: &AppState) {
    if !ROVALRA_IS_ENABLED || !state.regions().0.is_empty() {
        return;
    }

    let state = state.clone();
    run_quietly(regions::available, move |regions| match regions {
        Ok(regions) => state.set_regions(Regions(regions)),
        Err(error) => eprintln!("Couldn't get the list of regions: {error:#}"),
    });
}

pub fn flag_support(name: &str) -> fast_flag_catalog::Support {
    fast_flag_catalog::support_of(name, fast_flag_allowlist::snapshot().as_ref())
}

pub fn flag_allowlist() -> Option<FlagAllowlist> {
    fast_flag_allowlist::snapshot()
}

pub fn flag_status_counts(flags: &FastFlags) -> (usize, usize, usize) {
    fast_flag_configs::status_counts(flags, fast_flag_allowlist::snapshot().as_ref())
}

pub fn check_for_updates(state: &AppState) {
    updater::check(state);
}

pub fn install_update(state: &AppState) {
    updater::install(state);
}

pub fn can_update_itself() -> bool {
    updater::can_update_itself()
}

pub fn refresh_vr_report(state: &AppState) {
    let rosemary = selected_runner(state).map(|runner| runner.executable);
    let last_failure = state.vr_last_failure();
    let state = state.clone();
    run_quietly(
        move || Ok(vr_status::collect(rosemary.as_deref(), &last_failure)),
        move |collected| match collected {
            Ok(report) => {
                let runtime = report
                    .active_runtime()
                    .map(|runtime| runtime.name.clone())
                    .unwrap_or_default();
                let enabled = state.vr();
                state.set_vr_report(report);
                extensions::fire(
                    &state,
                    ExtensionEvent::VrModeChanged,
                    serde_json::json!({"enabled": enabled, "runtime": runtime}),
                );
            }
            Err(error) => eprintln!("Couldn't look at the VR setup: {error:#}"),
        },
    );
}

pub fn test_vr_runtime(state: &AppState, manifest: PathBuf, name: String) {
    if !state.vr_testing().is_empty() {
        return;
    }
    state.set_vr_testing(name);
    let state = state.clone();
    run_quietly(
        move || vr_probe::test(&manifest),
        move |tested| {
            let probe = match tested {
                Ok(probe) => probe,
                Err(error) => ProbeResult {
                    failure: format!("{error:#}"),
                    ..ProbeResult::default()
                },
            };
            state.set_vr_report(state.vr_report().with_probe(probe));
            state.set_vr_testing(String::new());
        },
    );
}

pub fn apply_recommended_vr_setup(state: &AppState) {
    let report = state.vr_report();
    let Some(runtime) = report.active_runtime() else {
        state.report_error("There's no VR runtime to choose a setup for.");
        return;
    };
    let recommendation = report.recommendation(runtime.kind);
    state.set_vr_zink(recommendation.zink);
    state.set_vr_render_scale(recommendation.render_scale);
}

pub fn save_vr_profile(state: &AppState) {
    let Some(setup) = vr::effective_setup(state) else {
        state.report_error("There's no VR runtime to save a profile for.");
        return;
    };
    let mut profiles = state.vr_profiles();
    profiles.set(VrProfile::new(
        setup.runtime,
        setup.render_scale,
        setup.mirror,
        setup.zink,
    ));
    state.set_vr_profiles(profiles);
}

pub fn remove_vr_profile(state: &AppState, runtime: RuntimeKind) {
    let mut profiles = state.vr_profiles();
    if profiles.remove(runtime) {
        state.set_vr_profiles(profiles);
    }
}

pub fn vr_report_summary(state: &AppState) -> String {
    let report = state.vr_report();
    if report.scanned {
        return report.summary();
    }
    vr_status::collect(None, &state.vr_last_failure()).summary()
}

pub fn hardware_report() -> String {
    diagnostics::hardware_report()
}

pub fn sign_out(state: &AppState) {
    account::sign_out(state);
}

pub fn clear_roblox_cache(state: &AppState, when_finished: impl FnOnce(u64) + 'static) {
    cache::clear(state, when_finished);
}

pub fn diagnostics_directory() -> std::path::PathBuf {
    documents_directory()
}

pub fn collect_diagnostics_in_background(state: &AppState) {
    if state.busy() {
        return;
    }
    let summary = diagnostics::quadra_summary(state);
    let directory = diagnostics_directory();

    run_task(
        state,
        move |progress| {
            progress.step("Collecting diagnostics");
            diagnostics::collect(&summary, &directory)
        },
        |_, archive| {
            if let Some(folder) = archive.parent() {
                open_with_default_app(folder);
            }
        },
    );
}

pub fn collect_diagnostics(directory: &Path) -> anyhow::Result<std::path::PathBuf> {
    let state = AppState::load();
    diagnostics::collect(&diagnostics::quadra_summary(&state), directory)
}

pub fn forget_server_history(state: &AppState) {
    server_history::forget_all(state);
}

fn start_playing(state: &AppState, destination: Destination) {
    if state.busy() || state.running() {
        return;
    }
    let Some(runner) = selected_runner(state) else {
        state.report_error("The selected runner can't be found. Choose another one in Settings.");
        return;
    };
    let should_install_quadra_rosemary = runner.is_quadra() && !runner.is_installed();
    let installed = roblox::installed_release(Client::Player);
    let vr_settings = vr::VrSettings::wanted_by(state);
    let mod_settings = mods::ModSettings::of(state);
    let mod_library = state.mod_library();
    let launch_place_id = destination.place_id();
    let prefix_to_update = updatable_prefix(state);
    let requested_renderer = state.renderer();

    run_task_with_failure(
        state,
        move |progress| {
            if should_install_quadra_rosemary {
                quadra_rosemary::install(progress)?;
            }
            update_quadra_rosemary_before_launch(&runner, progress);
            let runner = runner.with_current_executable();
            let rosemary = runner.executable.clone();

            update_darwin_base_before_launch(&rosemary, prefix_to_update.as_deref(), progress);
            roblox::install_or_update(Client::Player, installed.as_ref(), progress)?;
            progress.step("Applying mods");
            let units = mods::units_for_launch(&mod_library, launch_place_id.as_deref());
            mods::prepare(&mod_settings, &units)?;
            let vr_requested = vr_settings.is_some();
            let vr_session = vr_settings.map(|settings| vr::prepare(settings, &rosemary));
            progress.step("Checking graphics support");
            let capabilities = graphics::detect();
            let vr_active = vr_session.as_ref().is_some_and(|session| session.is_ok());
            let vr_zink = vr_session
                .as_ref()
                .and_then(|session| session.as_ref().ok())
                .is_some_and(|session| session.runs_on_zink());
            let mut graphics_report =
                graphics::select_for_vr(requested_renderer, vr_active, vr_zink, capabilities);
            graphics_report.vr_requested = vr_requested;
            graphics_report.vr_runtime = vr_session
                .as_ref()
                .and_then(|session| session.as_ref().ok())
                .map(|session| session.runtime_name().to_owned());
            graphics_report.vr_error = vr_session
                .as_ref()
                .and_then(|session| session.as_ref().err().cloned());
            Ok((
                destination.resolve(progress),
                vr_session,
                graphics_report,
                runner,
            ))
        },
        move |state, (launch, vr_session, graphics_report, runner)| {
            refresh(state);
            state.set_detected_graphics_capabilities(graphics_report.capabilities.clone());
            state.set_graphics_report(graphics_report.clone());
            if graphics_report.vr_requested {
                state.set_last_vr_graphics_report(graphics_report.clone());
            }
            if let Some(Err(reason)) = &vr_session {
                state.report_error(&format!(
                    "VR couldn't start, so Roblox will launch in desktop mode: {reason}"
                ));
            }
            report_graphics_fallback(state, &graphics_report);
            if graphics_report.backend.is_none() {
                return;
            }
            if let Some(picked_server) = launch.picked_server {
                server_history::expect_join_to(picked_server);
            }
            if let Some(vr_session) = &vr_session {
                state.set_vr_last_failure(vr_session.as_ref().err().cloned().unwrap_or_default());
                refresh_vr_report(state);
            }
            if let Err(error) = launch::start_roblox(
                state,
                &runner,
                launch.uri.as_deref(),
                vr_session.as_ref(),
                &graphics_report,
            ) {
                compatibility::record_failed(
                    state,
                    Client::Player,
                    &graphics_report,
                    &format!("{error:#}"),
                );
                state.report_error(&format!("{error:#}"));
            }
        },
        move |state, error| {
            compatibility::record_failed(
                state,
                Client::Player,
                &state.graphics_report(),
                &format!("{error:#}"),
            );
        },
    );
}

fn report_graphics_fallback(state: &AppState, report: &GraphicsReport) {
    if report.backend.is_none() {
        state.report_error(&format!(
            "No usable graphics renderer was found for this launch. {}",
            report.fallback.as_deref().unwrap_or_default()
        ));
        return;
    }
    if report.fallback_needs_attention() {
        state.report_error(&format!(
            "{} couldn't be used for this launch, so this launch uses {}. {}",
            report.requested.label(),
            report.backend_label(),
            report.fallback.as_deref().unwrap_or_default()
        ));
    }
}

pub fn open_studio(state: &AppState, target: StudioTarget) {
    if state.busy() || state.running() {
        return;
    }
    let Some(runner) = selected_runner(state) else {
        state.report_error("The selected runner can't be found. Choose another one in Settings.");
        return;
    };
    let should_install_quadra_rosemary = runner.is_quadra() && !runner.is_installed();
    let installed = roblox::installed_release(Client::Studio);
    let prefix_to_update = updatable_prefix(state);
    let requested_renderer = state.renderer();

    run_task_with_failure(
        state,
        move |progress| {
            (|| {
                if should_install_quadra_rosemary {
                    quadra_rosemary::install(progress)?;
                }
                update_quadra_rosemary_before_launch(&runner, progress);
                let runner = runner.with_current_executable();
                update_darwin_base_before_launch(
                    &runner.executable,
                    prefix_to_update.as_deref(),
                    progress,
                );
                roblox::install_or_update(Client::Studio, installed.as_ref(), progress)?;
                progress.step("Checking graphics support");
                let capabilities = graphics::detect();
                let graphics_report = graphics::without_zink(graphics::select(
                    requested_renderer,
                    false,
                    capabilities,
                ));
                Ok((runner, graphics_report))
            })()
        },
        move |state, (runner, graphics_report)| {
            refresh(state);
            state.set_detected_graphics_capabilities(graphics_report.capabilities.clone());
            state.set_graphics_report(graphics_report.clone());
            report_graphics_fallback(state, &graphics_report);
            if graphics_report.backend.is_none() {
                return;
            }
            if let Err(error) = launch::start_studio(state, &runner, &target, &graphics_report) {
                compatibility::record_failed(
                    state,
                    Client::Studio,
                    &graphics_report,
                    &format!("{error:#}"),
                );
                state.report_error(&format!("{error:#}"));
            }
        },
        move |state, error| {
            compatibility::record_failed(
                state,
                Client::Studio,
                &state.graphics_report(),
                &format!("{error:#}"),
            );
        },
    );
}

pub fn has_shortcut(shortcut: Shortcut) -> bool {
    shortcut.entry().exists()
}

pub fn import_theme(state: &AppState, file: &Path) -> bool {
    match themes::import(state, file) {
        Ok(()) => true,
        Err(error) => {
            state.report_error(&format!("Couldn't import the theme: {error:#}"));
            false
        }
    }
}

pub fn import_font(state: &AppState, file: &Path) {
    if let Err(error) = fonts::import(state, file) {
        state.report_error(&format!("Couldn't import the font: {error:#}"));
    }
}

pub fn remove_font(state: &AppState, family: &str) {
    if let Err(error) = fonts::remove(state, family) {
        state.report_error(&format!("{error:#}"));
    }
}

pub fn remove_theme(state: &AppState, name: &str) {
    if let Err(error) = themes::remove(state, name) {
        state.report_error(&format!("{error:#}"));
    }
}

pub fn add_shortcut(state: &AppState, shortcut: Shortcut) {
    if let Err(error) = shortcut.entry().add() {
        state.report_error(&format!("{error:#}"));
    }
}

pub fn remove_shortcut(state: &AppState, shortcut: Shortcut) {
    if let Err(error) = shortcut.entry().remove() {
        state.report_error(&format!("{error:#}"));
    }
}

pub fn handler_is_enabled(handler: Handler) -> bool {
    handlers::is_enabled(handler)
}

pub fn set_handler_enabled(state: &AppState, handler: Handler, enabled: bool) {
    let result = if enabled {
        handlers::enable(handler)
    } else {
        handlers::disable(handler)
    };
    if let Err(error) = result {
        state.report_error(&format!("{error:#}"));
    }
}

pub fn web_window_is_installed() -> bool {
    web_window::is_installed()
}

pub fn mangohud_is_installed() -> bool {
    mangohud::is_installed()
}

pub fn stop(state: &AppState) {
    if state.running() && !state.stopping() {
        state.set_stopping(true);
        launch::stop_roblox();
    }
}

pub fn use_custom_runner(state: &AppState, executable: &Path) {
    if !is_executable_file(executable) {
        state.report_error(&format!(
            "{} isn't an executable file, so it can't be used as a runner.",
            executable.display()
        ));
        return;
    }

    state.set_custom_runner_path(executable.display().to_string());
    refresh(state);
    state.set_runner(runners::custom_runner_name(executable));
}

fn refresh_selected_runner_status(state: &AppState) {
    let selected_runner_is_installed =
        selected_runner(state).is_some_and(|runner| runner.is_installed());
    state.set_rosemary_installed(selected_runner_is_installed);

    let installed_rosemary = selected_runner(state).filter(Runner::is_installed);
    state.set_vr_status(vr::status(
        state,
        installed_rosemary
            .as_ref()
            .map(|runner| runner.executable.as_path()),
    ));
    look_for_newer_darwin_base(state);
}

fn prefer_an_installed_runner(state: &AppState) {
    let quadra_rosemary_is_missing = !quadra_rosemary::executable().is_file();
    let other_installed_runner = runners::discover(&state.custom_runner_path())
        .into_iter()
        .find(|runner| !runner.is_quadra() && runner.is_installed());

    if quadra_rosemary_is_missing && let Some(runner) = other_installed_runner {
        state.set_runner(runner.name);
    }
}

fn refresh_desktop_entries() {
    let entries = Shortcut::ALL
        .map(Shortcut::entry)
        .into_iter()
        .chain(Handler::ALL.map(Handler::entry));
    for entry in entries {
        if let Err(error) = entry.refresh() {
            eprintln!("Couldn't update {}: {error:#}", entry.file_name);
        }
    }
}

fn selected_runner(state: &AppState) -> Option<Runner> {
    runners::find(&state.runner(), &state.custom_runner_path())
}

fn run_prefix_task(
    state: &AppState,
    description: &'static str,
    action: fn(&Path, &Path) -> anyhow::Result<()>,
) {
    if state.busy() {
        return;
    }
    let Some(runner) = selected_runner(state).filter(Runner::is_installed) else {
        state.report_error("The selected runner isn't installed. Install it first.");
        return;
    };

    run_task(
        state,
        move |progress| {
            progress.step(description);
            action(&runner.executable, &paths::quadra_prefix_directory())
        },
        |state, ()| refresh(state),
    );
}

pub fn refresh_health(state: &AppState) {
    let snapshot = health::HealthSnapshot::of(state);
    let state = state.clone();
    run_quietly(
        move || {
            repair_backups::prune();
            let usage = repair_backups::usage();
            Ok(health::collect(&snapshot, usage))
        },
        move |report| match report {
            Ok(report) => state.set_health_report(report),
            Err(error) => eprintln!("Couldn't check Quadra's health: {error:#}"),
        },
    );
}

pub fn repair_health(state: &AppState, repair: HealthRepair) {
    if state.busy() {
        return;
    }
    if let Some(note) = health::repair_state(state, repair) {
        state.set_health_note(note);
        refresh_health(state);
        return;
    }

    let snapshot = health::HealthSnapshot::of(state);
    run_task(
        state,
        move |progress| health::apply(repair, &snapshot, progress),
        move |state, outcome| {
            refresh(state);
            if repair == HealthRepair::InstallRosemary {
                state.set_runner(QUADRA_RUNNER);
            }
            state.set_health_note(outcome.described());
            refresh_health(state);
        },
    );
}

pub fn repair_all_health(state: &AppState, repairs: Vec<HealthRepair>) {
    if state.busy() || repairs.is_empty() {
        return;
    }

    let mut notes = Vec::new();
    let mut file_repairs = Vec::new();
    for repair in repairs
        .into_iter()
        .filter(|repair| *repair != HealthRepair::SignOut)
    {
        match health::repair_state(state, repair) {
            Some(note) => notes.push(note),
            None => file_repairs.push(repair),
        }
    }
    if file_repairs.is_empty() {
        state.set_health_note(notes.join("\n\n"));
        refresh_health(state);
        return;
    }

    let snapshot = health::HealthSnapshot::of(state);
    run_task(
        state,
        move |progress| {
            for repair in file_repairs {
                let outcome = health::apply(repair, &snapshot, progress)?;
                notes.push(outcome.described());
            }
            Ok(notes)
        },
        |state, notes| {
            refresh(state);
            state.set_health_note(notes.join("\n\n"));
            refresh_health(state);
        },
    );
}

pub fn refresh_extensions(state: &AppState) {
    extensions::refresh(state);
}

pub fn install_extension(state: &AppState, source: PathBuf) {
    extensions::install(state, source);
}

pub fn update_extension(state: &AppState, id: String, source: PathBuf) {
    extensions::update(state, id, source);
}

pub fn remove_extension(state: &AppState, id: String) {
    extensions::remove(state, id);
}

pub fn set_extension_enabled(state: &AppState, id: &str, enabled: bool) {
    extensions::set_enabled(state, id, enabled);
}

pub fn grant_extension_permissions(state: &AppState, id: &str) {
    extensions::grant_and_enable(state, id);
}

pub fn open_extensions_folder() {
    extensions::open_folder();
}

pub fn extensions_folder() -> PathBuf {
    extensions::extensions_folder()
}

pub fn extensions_shutdown(state: &AppState) {
    extensions::shutdown(state);
}

pub(crate) fn notify_config_saved(state: &AppState) {
    extensions::configuration_saved(state);
}

pub fn extension_log_path(id: &str) -> PathBuf {
    extensions::log_path(id)
}

pub fn refresh_backups(state: &AppState) {
    let state = state.clone();
    run_quietly(backup::entries, move |entries| match entries {
        Ok(entries) => state.set_backups(entries),
        Err(error) => eprintln!("Couldn't read the backups: {error:#}"),
    });
}

pub fn create_backup(state: &AppState) {
    if state.busy() {
        return;
    }
    let source = backup::BackupSource {
        settings: state.saved_settings_table(),
        prefix: state.prefix(),
        fast_flags: state.fast_flags(),
    };
    run_task(
        state,
        move |progress| backup::create(&source, progress),
        |state, entry| {
            state.set_backup_note(format!(
                "Everything Quadra can back up is in {}.",
                path_for_display(&backup::backup_directory(entry.stamp))
            ));
            refresh_backups(state);
        },
    );
}

pub fn restore_blocker(state: &AppState) -> Option<&'static str> {
    state.running().then_some(backup::RESTORE_WHILE_RUNNING)
}

pub fn restore_backup(state: &AppState, stamp: u64, category: BackupCategory) {
    if let Some(problem) = restore_blocker(state) {
        state.report_error(problem);
        return;
    }
    if state.busy() {
        return;
    }
    run_task(
        state,
        move |progress| backup::prepare_restore(stamp, category, progress),
        move |state, prepared| match prepared.settings {
            Some(backup_settings) => {
                let merged = backup::merge_settings(
                    &state.saved_settings_table(),
                    &backup_settings,
                    category,
                );
                let Ok(warnings) = state.apply_restored_settings(merged, category.keys()) else {
                    state.report_error("The backup's settings can't be read.");
                    return;
                };
                if category == BackupCategory::FastFlags
                    && let Err(error) = fast_flags::rewrite_remembered(&state.fast_flags())
                {
                    state.report_error(&format!("Couldn't write the FastFlags file: {error:#}"));
                }

                let verified =
                    backup::same_values(&state.saved_settings_table(), &backup_settings, category);
                let mut note = format!(
                    "{} is back from the backup. {}",
                    category.label(),
                    match verified {
                        true => "Quadra checked afterwards and it matches the backup.",
                        false =>
                            "Quadra checked afterwards and something doesn't match the backup yet.",
                    }
                );
                if !warnings.is_empty() {
                    note.push_str(&format!(
                        " Quadra couldn't read these values and used its defaults: {}.",
                        warnings.join(", ")
                    ));
                }
                if !prepared.kept.is_empty() {
                    note.push_str(&format!(" Kept for you: {}.", prepared.kept.join(", ")));
                }
                if !prepared.notes.is_empty() {
                    note.push(' ');
                    note.push_str(&prepared.notes.join(" "));
                }
                state.set_backup_note(note);
            }
            None => {
                let mut note = format!(
                    "{} {} back from the backup. {}",
                    category.label(),
                    "is",
                    match prepared.verified {
                        true => "Quadra checked afterwards and it matches the backup.",
                        false =>
                            "Quadra checked afterwards and something doesn't match the backup yet.",
                    }
                );
                if !prepared.kept.is_empty() {
                    note.push_str(&format!(" Kept for you: {}.", prepared.kept.join(", ")));
                }
                state.set_backup_note(note);
                refresh_mods_report(state);
            }
        },
    );
}

pub fn open_backups_folder() {
    let directory = backup::backups_directory();
    if let Err(error) = std::fs::create_dir_all(&directory) {
        eprintln!("Couldn't make {}: {error}", directory.display());
        return;
    }
    open_with_default_app(directory);
}

pub fn backups_directory() -> PathBuf {
    backup::backups_directory()
}

pub fn health_backups_directory() -> PathBuf {
    health::backups_directory()
}

pub fn open_repair_backups() {
    let directory = health::backups_directory();
    if let Err(error) = std::fs::create_dir_all(&directory) {
        eprintln!("Couldn't make {}: {error}", directory.display());
        return;
    }
    open_with_default_app(directory);
}

pub fn open_quadra_data_folder() {
    let directory = paths::quadra_data_directory();
    if let Err(error) = std::fs::create_dir_all(&directory) {
        eprintln!("Couldn't make {}: {error}", directory.display());
        return;
    }
    open_with_default_app(directory);
}

pub fn refresh_mods_report(state: &AppState) {
    let settings = mods::ModSettings::of(state);
    let state = state.clone();
    run_quietly(
        move || Ok(mods::collect(&settings)),
        move |report| match report {
            Ok(report) => state.set_mods_report(report),
            Err(error) => eprintln!("Couldn't read the modifications folder: {error:#}"),
        },
    );
}

pub fn set_mod_enabled(state: &AppState, unit: &str, enabled: bool) {
    if let Err(error) = mods::set_unit_enabled(unit, enabled) {
        state.report_error(&format!("Couldn't change {unit}: {error}"));
    }
    refresh_mods_report(state);
}

pub fn remove_mod(state: &AppState, unit: &str) {
    if state.busy() {
        return;
    }
    let name = unit.to_owned();
    run_task(
        state,
        move |progress| {
            progress.step(format!("Removing {name}"));
            mods::remove_unit(&name)
        },
        |state, ()| refresh_mods_report(state),
    );
}

pub fn restore_mod_version(state: &AppState, unit: &str, stamp: u64) {
    if state.busy() {
        return;
    }
    let name = unit.to_owned();
    run_task(
        state,
        move |progress| {
            progress.step(format!("Restoring {name}"));
            mods::restore_unit_version(&name, stamp)
        },
        |state, ()| refresh_mods_report(state),
    );
}

pub fn restore_mod_originals(state: &AppState) {
    if state.busy() {
        return;
    }
    run_task(
        state,
        |progress| {
            progress.step("Restoring the original files");
            mods::restore_originals()
        },
        |state, ()| refresh_mods_report(state),
    );
}

pub fn import_mod_collection(state: &AppState, source: &Path) {
    if state.busy() {
        return;
    }
    let source = source.to_owned();
    run_task(
        state,
        move |progress| {
            progress.step("Importing the mod collection");
            mods::import_collection(&source)
        },
        |state, _| refresh_mods_report(state),
    );
}

pub fn export_mod_collection(state: &AppState, destination: &Path, name: &str) {
    if state.busy() {
        return;
    }
    let destination = destination.to_owned();
    let name = name.to_owned();
    run_task(
        state,
        move |progress| {
            progress.step("Exporting the mod collection");
            mods::export_collection(&destination, &name)
        },
        |state, _| refresh_mods_report(state),
    );
}

pub fn mod_collection_file_name(name: &str) -> String {
    mods::collection_file_name(name)
}

pub fn mod_collection_extension() -> &'static str {
    mods::collection_extension()
}

pub fn save_mod_profile(state: &AppState, name: &str) -> Result<(), String> {
    mods::save_profile(state, name)
}

pub fn apply_mod_profile(state: &AppState, name: &str) {
    if let Err(error) = mods::apply_profile(state, name) {
        state.report_error(&format!("{error:#}"));
    }
    refresh_mods_report(state);
}

pub fn forget_mod_profile(state: &AppState, name: &str) {
    mods::forget_profile(state, name);
}

pub fn save_mod_game(state: &AppState, place_id: &str, game: &str) -> Result<(), String> {
    mods::save_game(state, place_id, game)
}

pub fn apply_mod_game(state: &AppState, place_id: &str) {
    if let Err(error) = mods::apply_game(state, place_id) {
        state.report_error(&format!("{error:#}"));
    }
    refresh_mods_report(state);
}

pub fn forget_mod_game(state: &AppState, place_id: &str) {
    mods::forget_game(state, place_id);
}
