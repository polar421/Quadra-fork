use super::steamvr;
use super::vr;
use super::vr_access;
use super::vr_devices::{self, DeviceKind, Devices};
use super::vr_diagnosis::{self, Check};
use super::vr_graphics::{self, GraphicsFacts, Recommendation, Support};
use super::vr_probe::ProbeResult;
use super::vr_runtimes::{self, RuntimeCandidate, RuntimeKind, Services};
use std::path::Path;

const USB_DEVICES: &str = "/sys/bus/usb/devices";
const HID_DEVICES: &str = "/sys/class/hidraw";

#[derive(Debug, Clone, Default)]
pub struct VrReport {
    pub scanned: bool,
    pub runtimes: Vec<RuntimeCandidate>,
    pub devices: Devices,
    pub graphics: GraphicsFacts,
    pub services: Services,
    pub loader_installed: bool,
    pub library_built: bool,
    pub rosemary_supports_vr: Option<bool>,
    pub flatpak_command: Option<String>,
    pub probe: Option<ProbeResult>,
    pub checks: Vec<Check>,
    pub last_failure: String,
}

impl VrReport {
    pub fn active_runtime(&self) -> Option<&RuntimeCandidate> {
        self.runtimes
            .iter()
            .find(|runtime| runtime.active && runtime.is_usable())
            .or_else(|| self.runtimes.iter().find(|runtime| runtime.is_usable()))
    }

    pub fn headset_ready(&self) -> bool {
        match &self.probe {
            Some(probe) => probe.headset,
            None => self.active_runtime().is_some_and(|runtime| runtime.running),
        }
    }

    pub fn installed_kinds(&self) -> Vec<RuntimeKind> {
        let mut kinds: Vec<RuntimeKind> = self
            .runtimes
            .iter()
            .filter(|runtime| runtime.is_usable())
            .map(|runtime| runtime.kind)
            .collect();
        kinds.sort();
        kinds.dedup();
        kinds
    }

    pub fn recommendation(&self, kind: RuntimeKind) -> Recommendation {
        vr_graphics::recommend(
            &self.graphics,
            kind,
            self.probe.as_ref().and_then(ProbeResult::eye_size),
        )
    }

    pub fn compatibility(&self, kind: RuntimeKind) -> Support {
        vr_graphics::compatibility(&self.graphics, kind)
    }

    pub fn checks_headline(&self) -> String {
        vr_diagnosis::headline(&self.checks)
    }

    pub fn headset(&self) -> String {
        match &self.probe {
            Some(probe) if probe.headset => match probe.eye_size() {
                Some((width, height)) => format!(
                    "{} is connected, {width}×{height} per eye",
                    probe.system_name_or("The headset")
                ),
                None => format!("{} is connected", probe.system_name_or("The headset")),
            },
            Some(probe) if probe.instance => {
                "The runtime runs, but no headset is connected".to_owned()
            }
            Some(_) => "Not known, because the runtime didn't start".to_owned(),
            None => match self.devices.headsets().first() {
                Some(device) => format!(
                    "{} is plugged in; test the runtime to confirm it's ready",
                    device.name
                ),
                None if self
                    .active_runtime()
                    .is_some_and(|runtime| !runtime.running) =>
                {
                    "The runtime isn't running; start it and connect the headset".to_owned()
                }
                None => "Not detected yet; test a runtime once a headset is connected".to_owned(),
            },
        }
    }

    pub fn controllers(&self) -> String {
        if self.devices.controllers().is_empty() {
            return "None seen on USB or Bluetooth, so pair them before playing".to_owned();
        }
        format!(
            "{}; they start tracking when a session runs",
            self.devices.described(DeviceKind::Controller)
        )
    }

    pub fn services_described(&self) -> String {
        match self.services.described().as_slice() {
            [] => "No runtime service is running".to_owned(),
            running => format!("{} running", running.join(", ")),
        }
    }

    pub fn described(&self) -> String {
        if !self.scanned {
            return "Looking for VR runtimes…".to_owned();
        }
        match self.active_runtime() {
            Some(runtime) => format!("{} is the active runtime. {}", runtime.name, self.headset()),
            None if self.runtimes.is_empty() => {
                "No VR runtime found. Install SteamVR, WiVRn or Monado.".to_owned()
            }
            None => "A runtime is installed, but none of them can start VR.".to_owned(),
        }
    }

    pub fn with_probe(&self, probe: ProbeResult) -> Self {
        let mut report = Self {
            probe: Some(probe),
            ..self.clone()
        };
        report.checks = vr_diagnosis::diagnose(&report);
        report
    }

    pub fn summary(&self) -> String {
        let runtimes = if self.runtimes.is_empty() {
            "none".to_owned()
        } else {
            self.runtimes
                .iter()
                .map(runtime_line)
                .collect::<Vec<_>>()
                .join(", ")
        };
        let mut summary = format!(
            "VR runtimes: {runtimes}\nServices: {}\nHeadset: {}\nControllers: {}\nGPU: {}\nChecks: {}",
            self.services_described(),
            self.headset(),
            self.controllers(),
            self.graphics.described(),
            vr_diagnosis::headline(&self.checks)
        );
        if !self.last_failure.is_empty() {
            summary.push_str(&format!("\nLast VR start: {}", self.last_failure));
        }
        summary
    }
}

fn runtime_line(runtime: &RuntimeCandidate) -> String {
    let state = match (runtime.active, runtime.running) {
        (true, _) => "active",
        (false, true) => "running",
        (false, false) => "installed",
    };
    let problem = runtime
        .problem
        .as_ref()
        .map(|problem| format!(", {problem}"))
        .unwrap_or_default();
    format!(
        "{} ({} {state} at {}{problem})",
        runtime.name,
        runtime.kind.label(),
        runtime.manifest.display()
    )
}

pub fn collect(rosemary: Option<&Path>, last_failure: &str) -> VrReport {
    let devices = vr_devices::scan(Path::new(USB_DEVICES), Path::new(HID_DEVICES));
    collect_with(rosemary, last_failure, devices, vr_graphics::facts())
}

fn collect_with(
    rosemary: Option<&Path>,
    last_failure: &str,
    devices: Devices,
    graphics: GraphicsFacts,
) -> VrReport {
    let services = vr_runtimes::services();
    let search = vr_runtimes::search(steamvr::runtime_manifests(), services);
    let mut report = VrReport {
        scanned: true,
        runtimes: vr_runtimes::scan(&search),
        devices,
        graphics,
        services,
        loader_installed: vr_runtimes::openxr_loader_installed(),
        library_built: vr::library_is_built(),
        rosemary_supports_vr: rosemary.map(vr::rosemary_supports_vr),
        flatpak_command: vr_access::missing(),
        probe: None,
        checks: Vec::new(),
        last_failure: last_failure.to_owned(),
    };
    report.checks = vr_diagnosis::diagnose(&report);
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn runtime(kind: RuntimeKind, running: bool, active: bool) -> RuntimeCandidate {
        RuntimeCandidate {
            name: kind.label().to_owned(),
            manifest: PathBuf::from("/usr/share/openxr/1/runtime.json"),
            kind,
            library: "/usr/lib/libopenxr.so".to_owned(),
            running,
            active,
            problem: None,
        }
    }

    fn scratch_devices(kind: DeviceKind) -> Devices {
        let directory = std::env::temp_dir().join(format!(
            "quadra-vr-report-{}-{}",
            std::process::id(),
            kind.label()
        ));
        let path = directory.join("hidraw0/device/uevent");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            match kind {
                DeviceKind::Headset => "HID_ID=0003:000028DE:00002011\nHID_NAME=Valve Index HMD\n",
                DeviceKind::Controller => {
                    "HID_ID=0003:000028DE:00002012\nHID_NAME=Valve Index Controller\n"
                }
            },
        )
        .unwrap();
        let devices = vr_devices::scan(&directory.join("usb"), &directory);
        let _ = std::fs::remove_dir_all(&directory);
        devices
    }

    #[test]
    fn describes_the_active_runtime_and_headset() {
        let report = VrReport {
            scanned: true,
            runtimes: vec![runtime(RuntimeKind::Wivrn, true, true)],
            ..VrReport::default()
        };

        assert_eq!(
            report.active_runtime().map(|runtime| runtime.kind),
            Some(RuntimeKind::Wivrn)
        );
        assert_eq!(
            report.described(),
            "WiVRn is the active runtime. Not detected yet; test a runtime once a headset is connected"
        );
    }

    #[test]
    fn a_headset_from_the_probe_wins_over_a_usb_guess() {
        let mut report = VrReport {
            scanned: true,
            runtimes: vec![runtime(RuntimeKind::SteamVr, false, true)],
            devices: scratch_devices(DeviceKind::Headset),
            ..VrReport::default()
        };
        report = report.with_probe(ProbeResult {
            instance: true,
            headset: true,
            system_name: "Valve Index".to_owned(),
            eye_width: 1440,
            eye_height: 1600,
            failure: String::new(),
            vendor_id: 1,
        });

        assert_eq!(
            report.headset(),
            "Valve Index is connected, 1440×1600 per eye"
        );
        assert_eq!(report.recommendation(RuntimeKind::SteamVr).render_scale, 90);
    }

    #[test]
    fn controllers_are_described_as_seen_but_not_tracking() {
        let report = VrReport {
            devices: scratch_devices(DeviceKind::Controller),
            ..VrReport::default()
        };

        assert_eq!(
            report.controllers(),
            "Valve Index Controller ×1 (Valve, USB); they start tracking when a session runs"
        );
    }

    #[test]
    fn a_runtime_without_a_headset_is_not_ready() {
        let mut report = VrReport {
            scanned: true,
            runtimes: vec![runtime(RuntimeKind::Wivrn, true, true)],
            ..VrReport::default()
        };
        report.probe = Some(ProbeResult {
            instance: true,
            headset: false,
            ..ProbeResult::default()
        });

        assert!(!report.headset_ready());
        report.probe = Some(ProbeResult {
            instance: true,
            headset: true,
            ..ProbeResult::default()
        });
        assert!(report.headset_ready());
    }

    #[test]
    fn a_runtime_that_is_not_running_is_not_ready_without_a_probe() {
        let report = VrReport {
            scanned: true,
            runtimes: vec![runtime(RuntimeKind::SteamVr, false, true)],
            ..VrReport::default()
        };

        assert!(!report.headset_ready());
    }

    #[test]
    fn a_running_runtime_is_ready_without_a_probe() {
        let report = VrReport {
            scanned: true,
            runtimes: vec![runtime(RuntimeKind::Wivrn, true, true)],
            ..VrReport::default()
        };

        assert!(report.headset_ready());
    }

    #[test]
    fn says_what_is_missing_when_no_runtime_is_installed() {
        let report = VrReport {
            scanned: true,
            ..VrReport::default()
        };

        assert_eq!(
            report.described(),
            "No VR runtime found. Install SteamVR, WiVRn or Monado."
        );
        assert_eq!(report.services_described(), "No runtime service is running");
    }

    #[test]
    fn a_report_before_the_scan_says_it_is_looking() {
        assert_eq!(VrReport::default().described(), "Looking for VR runtimes…");
    }

    #[test]
    fn the_summary_lists_what_was_found() {
        let report = collect_with(
            None,
            "The selected Rosemary can't load VR.",
            scratch_devices(DeviceKind::Headset),
            GraphicsFacts::default(),
        );

        let summary = report.summary();

        assert!(summary.contains("Headset: Valve Index HMD is plugged in"));
        assert!(summary.contains("GPU: No GPU found"));
        assert!(summary.contains("Last VR start: The selected Rosemary can't load VR."));
        assert!(!report.checks.is_empty());
    }

    #[test]
    fn a_report_without_vr_hardware_finds_no_devices() {
        let directory =
            std::env::temp_dir().join(format!("quadra-vr-report-empty-{}", std::process::id()));
        let devices = vr_devices::scan(&directory.join("usb"), &directory);
        let _ = std::fs::remove_dir_all(&directory);

        assert!(devices.is_empty());
    }
}
