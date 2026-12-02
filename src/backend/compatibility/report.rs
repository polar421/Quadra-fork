use super::super::diagnostics::system_report;
use crate::state::{
    AppState, Choice, Client, CompatibilityReport, ErrorCategory, GraphicsReport, HostProfile,
    LaunchOutcome, SessionLength,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const SCHEMA: u8 = 1;
const SUMMARY_LIMIT: usize = 120;

pub fn host_profile() -> HostProfile {
    let profile = system_report::host_profile();
    HostProfile {
        distro: clean(&profile.distro, 80),
        kernel: clean(&profile.kernel, 80),
        desktop: clean(&profile.desktop, 80),
        session: clean(&profile.session, 24),
        gpu_vendor: clean(&profile.gpu_vendor, 40),
        gpu_model: clean(&profile.gpu_model, 80),
        gpu_driver: clean(&profile.gpu_driver, 40),
        gpu_driver_version: clean(&profile.gpu_driver_version, 40),
    }
}

pub fn build(
    state: &AppState,
    client: Client,
    graphics: &GraphicsReport,
    outcome: LaunchOutcome,
    error_category: ErrorCategory,
    launched: bool,
    session_length: SessionLength,
) -> CompatibilityReport {
    let host = state.compatibility_host();
    let capabilities = &graphics.capabilities;
    let (gpu_vendor, gpu_model) = gpu_name(&capabilities.vulkan_device)
        .unwrap_or_else(|| (host.gpu_vendor.clone(), host.gpu_model.clone()));
    let gpu_vendor = if gpu_vendor.is_empty() {
        "Unknown".to_owned()
    } else {
        gpu_vendor
    };
    let driver = if host.gpu_driver.is_empty() {
        capabilities.vulkan_driver.clone()
    } else {
        host.gpu_driver.clone()
    };
    let driver = if driver.is_empty() {
        "Unknown".to_owned()
    } else {
        driver
    };
    CompatibilityReport {
        schema: SCHEMA,
        collected_on: today(),
        quadra_version: env!("CARGO_PKG_VERSION").to_owned(),
        rosemary_version: super::super::installed_quadra_rosemary_version().unwrap_or_default(),
        client: client.page_name().to_owned(),
        distro: host.distro,
        kernel: host.kernel,
        desktop: host.desktop,
        session: host.session,
        gpu_vendor,
        gpu_model,
        gpu_driver: clean(&driver, SUMMARY_LIMIT),
        gpu_driver_version: clean(&host.gpu_driver_version, 40),
        vulkan_version: clean(&capabilities.vulkan_version, 40),
        graphics_api: graphics.backend_label().to_owned(),
        requested_graphics_api: graphics.requested.label().to_owned(),
        vulkan: capabilities.vulkan.is_available(),
        zink: capabilities.zink.is_available(),
        vr: graphics.vr_active,
        roblox_version: clean(&state.version_of(client), 40),
        runner: runner_kind(&state.runner()),
        flatpak: crate::utils::is_running_in_flatpak(),
        launched,
        outcome,
        error_category,
        session_length,
    }
}

pub fn failed(
    state: &AppState,
    client: Client,
    graphics: &GraphicsReport,
    error: &str,
) -> CompatibilityReport {
    build(
        state,
        client,
        graphics,
        LaunchOutcome::Failed,
        classify_error(error),
        false,
        SessionLength::Brief,
    )
}

pub fn finished(
    state: &AppState,
    client: Client,
    graphics: &GraphicsReport,
    elapsed: Duration,
    graphics_started: bool,
    stopping: bool,
) -> CompatibilityReport {
    let outcome = if graphics_started {
        if stopping {
            LaunchOutcome::Stopped
        } else {
            LaunchOutcome::Clean
        }
    } else if stopping {
        LaunchOutcome::Stopped
    } else {
        LaunchOutcome::ClosedBeforeGraphics
    };
    build(
        state,
        client,
        graphics,
        outcome,
        if graphics_started {
            ErrorCategory::None
        } else {
            ErrorCategory::Startup
        },
        graphics_started,
        session_length(elapsed),
    )
}

pub fn crashed(
    state: &AppState,
    client: Client,
    graphics: &GraphicsReport,
    elapsed: Duration,
    graphics_started: bool,
) -> CompatibilityReport {
    build(
        state,
        client,
        graphics,
        LaunchOutcome::Crashed,
        if graphics.vr_active {
            ErrorCategory::Vr
        } else if graphics.fallback.is_some() || !graphics_started {
            ErrorCategory::Graphics
        } else {
            ErrorCategory::Process
        },
        graphics_started,
        session_length(elapsed),
    )
}

pub fn classify_error(error: &str) -> ErrorCategory {
    let error = error.to_ascii_lowercase();
    if contains_any(
        &error,
        &["vulkan", "graphics", "zink", "opengl", "egl", "gpu"],
    ) {
        ErrorCategory::Graphics
    } else if contains_any(
        &error,
        &["download", "http", "network", "connection", "checksum"],
    ) {
        ErrorCategory::Download
    } else if contains_any(&error, &["prefix", "darwin", "rosemary"]) {
        ErrorCategory::Prefix
    } else if contains_any(&error, &["mod", "modification", "cursor", "font"]) {
        ErrorCategory::Mods
    } else if contains_any(&error, &["vr", "steamvr", "openxr"]) {
        ErrorCategory::Vr
    } else if contains_any(
        &error,
        &["spawn", "start", "permission", "executable", "process"],
    ) {
        ErrorCategory::Process
    } else {
        ErrorCategory::Unknown
    }
}

pub fn session_length(elapsed: Duration) -> SessionLength {
    match elapsed.as_secs() {
        0..=59 => SessionLength::Brief,
        60..=599 => SessionLength::Short,
        600..=3599 => SessionLength::Medium,
        3600..=14399 => SessionLength::Long,
        _ => SessionLength::VeryLong,
    }
}

pub fn today() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    iso_date(seconds / 86_400)
}

pub fn iso_date(days_since_epoch: u64) -> String {
    let days = days_since_epoch as i64 + 719_468;
    let era = if days >= 0 { days } else { days - 146_096 } / 146_097;
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

fn gpu_name(vulkan_device: &str) -> Option<(String, String)> {
    let device = clean(vulkan_device, 100);
    if device.is_empty() {
        return None;
    }
    let vendor = if device.to_ascii_lowercase().contains("nvidia") {
        "NVIDIA"
    } else if device.to_ascii_lowercase().contains("amd") {
        "AMD"
    } else if device.to_ascii_lowercase().contains("intel") {
        "Intel"
    } else if device.to_ascii_lowercase().contains("apple") {
        "Apple"
    } else {
        ""
    };
    Some((vendor.to_owned(), device))
}

fn runner_kind(runner: &str) -> String {
    match runner.trim().to_ascii_lowercase().as_str() {
        "quadra" => "quadra",
        "butter" => "butter",
        "sober" => "sober",
        "vinegar" => "vinegar",
        _ => "custom",
    }
    .to_owned()
}

fn contains_any(value: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| value.contains(needle))
}

fn clean(value: &str, limit: usize) -> String {
    value
        .trim()
        .chars()
        .filter(|character| !character.is_control())
        .take(limit)
        .collect::<String>()
        .trim_end()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Availability, GraphicsCapabilities, Renderer};

    fn state_with_host() -> AppState {
        let state = AppState::default();
        state.set_runner("Quadra");
        state.set_compatibility_host(HostProfile {
            distro: "Fedora Linux 42".to_owned(),
            kernel: "6.15.4".to_owned(),
            desktop: "KDE".to_owned(),
            session: "wayland".to_owned(),
            gpu_vendor: "AMD".to_owned(),
            gpu_model: "0x73ff".to_owned(),
            gpu_driver: "amdgpu".to_owned(),
            gpu_driver_version: "6.15.4".to_owned(),
            ..HostProfile::default()
        });
        state
    }

    fn graphics() -> GraphicsReport {
        GraphicsReport {
            requested: Renderer::Automatic,
            backend: Some(crate::state::GraphicsBackend::Vulkan),
            capabilities: GraphicsCapabilities {
                vulkan: Availability::Available,
                vulkan_device: "AMD Radeon RX 6800 XT (RADV NAVI21)".to_owned(),
                vulkan_version: "1.4.0".to_owned(),
                zink: Availability::Available,
                ..GraphicsCapabilities::default()
            },
            ..GraphicsReport::default()
        }
    }

    #[test]
    fn a_report_contains_only_summary_fields() {
        let report = build(
            &state_with_host(),
            Client::Player,
            &graphics(),
            LaunchOutcome::Clean,
            ErrorCategory::None,
            true,
            SessionLength::Medium,
        );
        assert_eq!(report.gpu_vendor, "AMD");
        assert_eq!(report.gpu_model, "AMD Radeon RX 6800 XT (RADV NAVI21)");
        assert_eq!(report.graphics_api, "Vulkan");
        assert_eq!(report.client, "roblox");
        assert_eq!(report.runner, "quadra");
        assert!(report.vulkan);
        assert!(report.successful());
        assert_eq!(report.schema, 1);
    }

    #[test]
    fn dates_are_iso_dates() {
        assert_eq!(iso_date(0), "1970-01-01");
        assert_eq!(iso_date(19_723), "2024-01-01");
        assert_eq!(iso_date(20_000), "2024-10-04");
    }

    #[test]
    fn session_lengths_are_coarse() {
        assert_eq!(session_length(Duration::from_secs(1)), SessionLength::Brief);
        assert_eq!(
            session_length(Duration::from_secs(600)),
            SessionLength::Medium
        );
        assert_eq!(
            session_length(Duration::from_secs(14_400)),
            SessionLength::VeryLong
        );
    }

    #[test]
    fn errors_are_reduced_to_categories() {
        assert_eq!(
            classify_error("Vulkan device couldn't be created"),
            ErrorCategory::Graphics
        );
        assert_eq!(
            classify_error("Couldn't start the executable"),
            ErrorCategory::Process
        );
        assert_eq!(
            classify_error("Couldn't update the Darwin base"),
            ErrorCategory::Prefix
        );
        assert_eq!(classify_error("something happened"), ErrorCategory::Unknown);
    }

    #[test]
    fn a_crash_after_graphics_is_a_crash_not_a_launch_failure() {
        let report = crashed(
            &state_with_host(),
            Client::Player,
            &graphics(),
            Duration::from_secs(90),
            true,
        );
        assert_eq!(report.outcome, LaunchOutcome::Crashed);
        assert!(report.launched);
        assert_eq!(report.error_category, ErrorCategory::Process);
    }

    #[test]
    fn control_characters_do_not_survive_summary_fields() {
        assert_eq!(clean("KDE\nPlasma\u{7}", 80), "KDEPlasma");
        assert_eq!(clean("  long name  ", 4), "long");
    }
}
