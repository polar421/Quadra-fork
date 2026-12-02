use super::vr_graphics;
use super::vr_status::VrReport;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CheckState {
    Fail,
    Warn,
    Pass,
    Skip,
}

impl CheckState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fail => "Needs attention",
            Self::Warn => "Worth a look",
            Self::Pass => "Ready",
            Self::Skip => "Not checked",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub title: &'static str,
    pub state: CheckState,
    pub detail: String,
}

impl Check {
    fn new(title: &'static str, state: CheckState, detail: impl Into<String>) -> Self {
        Self {
            title,
            state,
            detail: detail.into(),
        }
    }
}

pub fn diagnose(report: &VrReport) -> Vec<Check> {
    vec![
        library_check(report),
        loader_check(report),
        rosemary_check(report),
        runtime_check(report),
        service_check(report),
        initialization_check(report),
        headset_check(report),
        controller_check(report),
        graphics_check(report),
        flatpak_check(report),
        last_start_check(report),
    ]
}

fn library_check(report: &VrReport) -> Check {
    if report.library_built {
        Check::new(
            "Quadra's VR library",
            CheckState::Pass,
            "Built into this copy of Quadra",
        )
    } else {
        Check::new(
            "Quadra's VR library",
            CheckState::Fail,
            "This build has no VR library. It's built when clang and lld are installed.",
        )
    }
}

fn loader_check(report: &VrReport) -> Check {
    if report.loader_installed {
        Check::new(
            "OpenXR loader",
            CheckState::Pass,
            "libopenxr_loader.so.1 is installed",
        )
    } else {
        Check::new(
            "OpenXR loader",
            CheckState::Fail,
            "Install the OpenXR loader (package openxr or libopenxr-loader1).",
        )
    }
}

fn rosemary_check(report: &VrReport) -> Check {
    match report.rosemary_supports_vr {
        Some(true) => Check::new(
            "Rosemary can load VR",
            CheckState::Pass,
            "The selected runner loads Quadra's VR library",
        ),
        Some(false) => Check::new(
            "Rosemary can load VR",
            CheckState::Fail,
            "The selected Rosemary can't load VR. Choose Quadra's Rosemary as the runner.",
        ),
        None => Check::new(
            "Rosemary can load VR",
            CheckState::Skip,
            "Choose an installed Rosemary to check this",
        ),
    }
}

fn runtime_check(report: &VrReport) -> Check {
    let usable: Vec<&str> = report
        .runtimes
        .iter()
        .filter(|runtime| runtime.is_usable())
        .map(|runtime| runtime.kind.label())
        .collect();
    if let Some(active) = report.active_runtime() {
        return Check::new(
            "A VR runtime is installed",
            CheckState::Pass,
            format!("{} is the active runtime", active.name),
        );
    }
    if usable.is_empty() {
        Check::new(
            "A VR runtime is installed",
            CheckState::Fail,
            report
                .runtimes
                .iter()
                .find_map(|runtime| runtime.problem.clone())
                .unwrap_or_else(|| "Install SteamVR, WiVRn or Monado.".to_owned()),
        )
    } else {
        Check::new(
            "A VR runtime is installed",
            CheckState::Fail,
            format!(
                "{} {} installed, but nothing is set as the active runtime.",
                usable.join(" and "),
                if usable.len() == 1 { "is" } else { "are" }
            ),
        )
    }
}

fn service_check(report: &VrReport) -> Check {
    let Some(active) = report.active_runtime() else {
        return Check::new(
            "The runtime is running",
            CheckState::Skip,
            "There is no runtime to start",
        );
    };
    if active.running {
        Check::new(
            "The runtime is running",
            CheckState::Pass,
            format!("{} is running", active.name),
        )
    } else {
        Check::new(
            "The runtime is running",
            CheckState::Warn,
            format!(
                "Start {} and connect the headset before playing.",
                active.kind.label()
            ),
        )
    }
}

fn initialization_check(report: &VrReport) -> Check {
    match &report.probe {
        None => Check::new(
            "Runtime initialization",
            CheckState::Skip,
            "Test the active runtime to check this",
        ),
        Some(probe) if probe.instance => Check::new(
            "Runtime initialization",
            CheckState::Pass,
            probe.described(),
        ),
        Some(probe) => Check::new(
            "Runtime initialization",
            CheckState::Fail,
            probe.failure.clone(),
        ),
    }
}

fn headset_check(report: &VrReport) -> Check {
    match &report.probe {
        Some(probe) if probe.headset => Check::new(
            "Headset",
            CheckState::Pass,
            format!(
                "{} is connected{}",
                probe.system_name_or("A headset"),
                match probe.eye_size() {
                    Some((width, height)) => format!(", {width}×{height} per eye"),
                    None => String::new(),
                }
            ),
        ),
        Some(probe) if probe.instance => Check::new(
            "Headset",
            CheckState::Warn,
            "The runtime runs, but no headset is connected. Connect and power on the headset.",
        ),
        Some(_) => Check::new(
            "Headset",
            CheckState::Skip,
            "The runtime didn't start, so the headset couldn't be checked",
        ),
        None => {
            let seen = report.devices.headsets();
            match seen.first() {
                Some(device) => Check::new(
                    "Headset",
                    CheckState::Warn,
                    format!(
                        "{} is plugged in. Test the runtime to confirm the headset is ready.",
                        device.name
                    ),
                ),
                None => Check::new(
                    "Headset",
                    CheckState::Skip,
                    "Test the runtime once a headset is connected",
                ),
            }
        }
    }
}

fn controller_check(report: &VrReport) -> Check {
    let controllers = report.devices.controllers();
    if controllers.is_empty() {
        Check::new(
            "Controllers",
            CheckState::Warn,
            "No controllers were seen on USB or Bluetooth. Pair them before playing.",
        )
    } else {
        Check::new(
            "Controllers",
            CheckState::Pass,
            format!(
                "{} {}",
                report.devices.described(report_device_kind()),
                if controllers.len() == 1 {
                    "is connected"
                } else {
                    "are connected"
                }
            ),
        )
    }
}

fn report_device_kind() -> super::vr_devices::DeviceKind {
    super::vr_devices::DeviceKind::Controller
}

fn graphics_check(report: &VrReport) -> Check {
    let Some(active) = report.active_runtime() else {
        return Check::new(
            "Graphics compatibility",
            CheckState::Skip,
            "There is no runtime to compare the graphics setup with",
        );
    };
    let support = vr_graphics::compatibility(&report.graphics, active.kind);
    let detail = support
        .detail()
        .map(str::to_owned)
        .unwrap_or_else(|| active.name.clone());
    match support {
        vr_graphics::Support::Supported => {
            Check::new("Graphics compatibility", CheckState::Pass, detail)
        }
        vr_graphics::Support::NeedsSetup(reason) => {
            Check::new("Graphics compatibility", CheckState::Fail, reason)
        }
        vr_graphics::Support::Untested(reason) => {
            Check::new("Graphics compatibility", CheckState::Warn, reason)
        }
    }
}

fn flatpak_check(report: &VrReport) -> Check {
    match &report.flatpak_command {
        None => Check::new(
            "Flatpak access",
            CheckState::Pass,
            "Quadra can reach the runtimes on this computer",
        ),
        Some(command) => Check::new(
            "Flatpak access",
            CheckState::Fail,
            format!("Quadra's Flatpak sandbox can't reach the runtime yet. Run: {command}"),
        ),
    }
}

fn last_start_check(report: &VrReport) -> Check {
    if report.last_failure.is_empty() {
        Check::new(
            "Last VR start",
            CheckState::Skip,
            "No failed VR start was recorded since Quadra opened",
        )
    } else {
        Check::new(
            "Last VR start",
            CheckState::Fail,
            report.last_failure.clone(),
        )
    }
}

pub fn counts(checks: &[Check]) -> (usize, usize, usize) {
    let of = |state: CheckState| checks.iter().filter(|check| check.state == state).count();
    (
        of(CheckState::Pass),
        of(CheckState::Warn),
        of(CheckState::Fail),
    )
}

pub fn headline(checks: &[Check]) -> String {
    let (passing, warnings, failures) = counts(checks);
    if failures > 0 {
        format!("{failures} things need attention before VR can work")
    } else if warnings > 0 {
        format!("{passing} ready, {warnings} worth a look")
    } else {
        format!("All {passing} checks passed")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::vr_probe::ProbeResult;
    use crate::backend::vr_runtimes::{RuntimeCandidate, RuntimeKind};
    use std::path::PathBuf;

    fn runtime(kind: RuntimeKind, running: bool, active: bool) -> RuntimeCandidate {
        RuntimeCandidate {
            name: kind.label().to_owned(),
            manifest: PathBuf::from(format!("/usr/share/openxr/1/{}.json", kind.label())),
            kind,
            library: "/usr/lib/libopenxr.so".to_owned(),
            running,
            active,
            problem: None,
        }
    }

    fn graphics() -> crate::backend::vr_graphics::GraphicsFacts {
        crate::backend::vr_graphics::GraphicsFacts {
            gpus: vec![crate::backend::diagnostics::system_report::Gpu {
                vendor: "AMD".to_owned(),
                device: "0x73bf".to_owned(),
                driver: "amdgpu".to_owned(),
                driver_version: String::new(),
            }],
            vulkan_drivers: vec!["radeon_icd.x86_64.json".to_owned()],
            mesa_egl_vendor: Some(PathBuf::from("/usr/share/glvnd/egl_vendor.d/50_mesa.json")),
        }
    }

    fn report() -> VrReport {
        VrReport {
            scanned: true,
            runtimes: vec![runtime(RuntimeKind::Wivrn, false, true)],
            graphics: graphics(),
            library_built: true,
            loader_installed: true,
            rosemary_supports_vr: Some(true),
            ..VrReport::default()
        }
    }

    fn state_of(checks: &[Check], title: &str) -> CheckState {
        checks
            .iter()
            .find(|check| check.title == title)
            .unwrap()
            .state
    }

    #[test]
    fn a_ready_setup_passes_the_checks_that_can_be_checked() {
        let checks = diagnose(&report());

        assert_eq!(state_of(&checks, "Quadra's VR library"), CheckState::Pass);
        assert_eq!(state_of(&checks, "OpenXR loader"), CheckState::Pass);
        assert_eq!(state_of(&checks, "Rosemary can load VR"), CheckState::Pass);
        assert_eq!(
            state_of(&checks, "A VR runtime is installed"),
            CheckState::Pass
        );
        assert_eq!(
            state_of(&checks, "Runtime initialization"),
            CheckState::Skip
        );
        assert_eq!(counts(&checks).2, 0);
    }

    #[test]
    fn a_stopped_runtime_is_worth_a_look_not_a_failure() {
        let checks = diagnose(&report());

        assert_eq!(
            state_of(&checks, "The runtime is running"),
            CheckState::Warn
        );
        assert_eq!(
            headline(&checks),
            format!(
                "{} ready, {} worth a look",
                counts(&checks).0,
                counts(&checks).1
            )
        );
    }

    #[test]
    fn missing_pieces_are_named_with_what_to_install() {
        let report = VrReport {
            library_built: false,
            loader_installed: false,
            runtimes: Vec::new(),
            ..VrReport::default()
        };

        let checks = diagnose(&report);

        assert_eq!(state_of(&checks, "Quadra's VR library"), CheckState::Fail);
        assert_eq!(state_of(&checks, "OpenXR loader"), CheckState::Fail);
        assert_eq!(
            state_of(&checks, "A VR runtime is installed"),
            CheckState::Fail
        );
        assert!(
            checks
                .iter()
                .any(|check| check.detail.contains("SteamVR, WiVRn or Monado"))
        );
        assert!(headline(&checks).contains("need attention"));
    }

    #[test]
    fn a_runtime_that_started_but_has_no_headset_is_reported_as_such() {
        let report = VrReport {
            probe: Some(ProbeResult {
                instance: true,
                failure: "no headset".to_owned(),
                ..ProbeResult::default()
            }),
            ..report()
        };

        let checks = diagnose(&report);

        assert_eq!(
            state_of(&checks, "Runtime initialization"),
            CheckState::Pass
        );
        assert_eq!(state_of(&checks, "Headset"), CheckState::Warn);
    }

    #[test]
    fn a_failed_start_records_the_reason() {
        let report = VrReport {
            last_failure: "The selected Rosemary can't load VR.".to_owned(),
            ..report()
        };

        let checks = diagnose(&report);

        assert_eq!(state_of(&checks, "Last VR start"), CheckState::Fail);
        assert!(
            checks
                .iter()
                .any(|check| check.detail == "The selected Rosemary can't load VR.")
        );
    }

    #[test]
    fn a_runtime_without_a_working_library_points_at_its_problem() {
        let mut broken = runtime(RuntimeKind::SteamVr, false, false);
        broken.problem = Some("Its runtime library /opt/vr/libvrclient.so isn't installed.".into());
        let report = VrReport {
            runtimes: vec![broken],
            library_built: true,
            loader_installed: true,
            rosemary_supports_vr: Some(true),
            ..VrReport::default()
        };

        let checks = diagnose(&report);

        assert_eq!(
            state_of(&checks, "A VR runtime is installed"),
            CheckState::Fail
        );
        assert!(
            checks
                .iter()
                .any(|check| check.detail.contains("/opt/vr/libvrclient.so"))
        );
    }
}
