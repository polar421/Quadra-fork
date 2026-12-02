mod openxr;

use super::paths;
use super::steamvr;
use super::vr_graphics::{self, GraphicsFacts};
use super::vr_probe::ProbeResult;
use super::vr_profiles::{VrProfile, VrProfiles};
use super::vr_runtimes::{self, RuntimeKind, RuntimeLibrary};
use crate::state::AppState;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Mutex;
use std::time::SystemTime;

const VR_LIBRARY: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/libQuadraVR.dylib"));
const VR_LIBRARY_NAME: &str = "libQuadraVR.dylib";
const INSERT_FORCE_MARKER: &[u8] = b"ROSEMARY_DYLD_INSERT_FORCE";
const SCAN_CHUNK_SIZE: usize = 8 << 20;
const SANDBOX_RUNTIME_MANIFEST_NAME: &str = "openxr_runtime.json";
const RUNTIME_MANIFEST_FORMAT_VERSION: &str = "1.0.0";

static SCANNED_ROSEMARY_BINARIES: Mutex<BTreeMap<PathBuf, ScannedBinary>> =
    Mutex::new(BTreeMap::new());

struct ScannedBinary {
    modified: SystemTime,
    size: u64,
    supports_vr: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupSource {
    Profile,
    Recommended,
    Manual,
}

impl SetupSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::Profile => "from its profile",
            Self::Recommended => "recommended",
            Self::Manual => "chosen by you",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VrSetup {
    pub runtime: RuntimeKind,
    pub source: SetupSource,
    pub zink: bool,
    pub render_scale: u32,
    pub mirror: bool,
    pub reasons: Vec<String>,
}

impl VrSetup {
    pub fn described(&self) -> String {
        let renderer = if self.zink {
            "OpenGL through zink (Vulkan)"
        } else {
            "OpenGL"
        };
        let shown = if self.mirror {
            "mirrored in the window"
        } else {
            "headset only"
        };
        format!("{renderer}, render scale {}%, {shown}", self.render_scale)
    }
}

#[derive(Clone)]
pub struct VrSettings {
    mirror: bool,
    render_scale: u32,
    zink: bool,
    auto_setup: bool,
    profiles: VrProfiles,
    graphics: Option<GraphicsFacts>,
    eye_size: Option<(u32, u32)>,
}

impl VrSettings {
    pub fn wanted_by(state: &AppState) -> Option<Self> {
        if !state.vr() {
            return None;
        }
        let report = state.vr_report();
        if report.scanned && (report.active_runtime().is_none() || !report.headset_ready()) {
            return None;
        }
        Some(Self {
            mirror: state.vr_mirror(),
            render_scale: state.vr_render_scale(),
            zink: state.vr_zink(),
            auto_setup: state.vr_auto_setup(),
            profiles: state.vr_profiles(),
            graphics: report
                .graphics
                .has_vulkan()
                .then(|| report.graphics.clone())
                .or_else(|| {
                    (report.graphics.mesa_egl_vendor.is_some() || !report.graphics.gpus.is_empty())
                        .then(|| report.graphics.clone())
                }),
            eye_size: report.probe.as_ref().and_then(ProbeResult::eye_size),
        })
    }

    fn resolved_for(&self, runtime: RuntimeKind) -> Self {
        if !self.auto_setup {
            return self.clone();
        }
        if let Some(profile) = self.profiles.of(runtime) {
            return Self {
                mirror: profile.mirror,
                render_scale: profile.render_scale,
                zink: profile.zink,
                ..self.clone()
            };
        }
        let graphics = self.graphics.clone().unwrap_or_else(vr_graphics::facts);
        let recommendation = vr_graphics::recommend(&graphics, runtime, self.eye_size);
        Self {
            render_scale: recommendation.render_scale,
            zink: recommendation.zink,
            ..self.clone()
        }
    }
}

pub struct VrSession {
    library: PathBuf,
    runtime: OpenXrRuntime,
    runtime_manifest: PathBuf,
    settings: VrSettings,
    mesa_egl_vendor: Option<PathBuf>,
}

pub struct OpenXrRuntime {
    manifest: PathBuf,
    name: String,
    kind: RuntimeKind,
    library: RuntimeLibrary,
}

impl VrSession {
    pub fn environment(&self) -> Vec<(String, String)> {
        let mode = if self.settings.mirror {
            "openxr"
        } else {
            "openxr-headset"
        };
        let guest_environment = [
            format!("QUADRA_VR={mode}"),
            format!("QUADRA_VR_SCALE={}", self.settings.render_scale),
            format!("QUADRA_XR_RUNTIME_JSON={}", self.runtime_manifest.display()),
        ]
        .join("\n");

        let mut environment = vec![
            (
                "ROSEMARY_DYLD_INSERT_LIBRARIES".to_owned(),
                self.library.display().to_string(),
            ),
            ("ROSEMARY_DYLD_INSERT_FORCE".to_owned(), "1".to_owned()),
            ("ROSEMARY_ENVIRON".to_owned(), guest_environment),
            ("SDL_VIDEO_FORCE_EGL".to_owned(), "1".to_owned()),
        ];
        if let Some(vendor) = &self.mesa_egl_vendor {
            environment.push(("MESA_LOADER_DRIVER_OVERRIDE".to_owned(), "zink".to_owned()));
            environment.push((
                "__EGL_VENDOR_LIBRARY_FILENAMES".to_owned(),
                vendor.display().to_string(),
            ));
        }
        environment
    }

    pub fn runs_on_zink(&self) -> bool {
        self.mesa_egl_vendor.is_some()
    }

    pub fn needs_vulkan(&self) -> bool {
        self.runs_on_zink() || hands_frames_over_with_vulkan(self.runtime.kind)
    }

    pub fn runtime_name(&self) -> &str {
        &self.runtime.name
    }

    pub fn description(&self) -> String {
        let shown_on = if self.settings.mirror {
            "mirrored in the game window"
        } else {
            "headset only"
        };
        let renderer = if self.runs_on_zink() {
            "; OpenGL through zink (Vulkan)"
        } else {
            ""
        };
        format!(
            "VR: {} ({}); render scale {}%; {shown_on}{renderer}",
            self.runtime.name,
            self.runtime.manifest.display(),
            self.settings.render_scale
        )
    }
}

fn hands_frames_over_with_vulkan(runtime: RuntimeKind) -> bool {
    runtime == RuntimeKind::SteamVr
}

pub fn prepare(settings: VrSettings, rosemary: &Path) -> Result<VrSession, String> {
    let runtime = check_requirements(rosemary)?;
    let settings = settings.resolved_for(runtime.kind);
    let mesa_egl_vendor =
        if settings.zink {
            Some(vr_graphics::mesa_egl_vendor().ok_or(
                "OpenGL on Vulkan (zink) needs Mesa's EGL, but its vendor file wasn't found.",
            )?)
        } else {
            None
        };
    let library =
        write_library().map_err(|error| format!("Couldn't save the VR library: {error}"))?;
    let runtime_manifest = manifest_for_the_loader(&runtime)
        .map_err(|error| format!("Couldn't save the OpenXR runtime manifest: {error}"))?;
    openxr::headset_available(&runtime_manifest)?;

    Ok(VrSession {
        library,
        runtime,
        runtime_manifest,
        settings,
        mesa_egl_vendor,
    })
}

pub fn probe_requested() -> bool {
    openxr::probe_requested()
}

pub fn run_probe() -> ExitCode {
    openxr::run_probe()
}

pub fn status(state: &AppState, rosemary: Option<&Path>) -> String {
    let Some(rosemary) = rosemary else {
        return "Choose an installed Rosemary to use VR.".to_owned();
    };
    match check_requirements(rosemary) {
        Ok(runtime) => match effective_setup(state) {
            Some(setup) => format!(
                "{} uses {} ({})",
                runtime.name,
                setup.described(),
                setup.source.label()
            ),
            None => format!(
                "Uses {}. Start it and connect the headset before playing.",
                runtime.name
            ),
        },
        Err(reason) => reason,
    }
}

pub fn effective_setup(state: &AppState) -> Option<VrSetup> {
    let report = state.vr_report();
    let kind = report.active_runtime()?.kind;

    if !state.vr_auto_setup() {
        return Some(VrSetup {
            runtime: kind,
            source: SetupSource::Manual,
            zink: state.vr_zink(),
            render_scale: state.vr_render_scale(),
            mirror: state.vr_mirror(),
            reasons: Vec::new(),
        });
    }
    if let Some(VrProfile {
        render_scale,
        mirror,
        zink,
        ..
    }) = state.vr_profiles().of(kind).cloned()
    {
        return Some(VrSetup {
            runtime: kind,
            source: SetupSource::Profile,
            zink,
            render_scale,
            mirror,
            reasons: vec![format!(
                "The {} profile keeps these values for this runtime.",
                kind.label()
            )],
        });
    }
    let recommendation = report.recommendation(kind);
    Some(VrSetup {
        runtime: kind,
        source: SetupSource::Recommended,
        zink: recommendation.zink,
        render_scale: recommendation.render_scale,
        mirror: state.vr_mirror(),
        reasons: recommendation.reasons,
    })
}

pub fn library_is_built() -> bool {
    !VR_LIBRARY.is_empty()
}

fn check_requirements(rosemary: &Path) -> Result<OpenXrRuntime, String> {
    if !library_is_built() {
        return Err(
            "This build of Quadra has no VR library. It's built when clang and lld are installed."
                .to_owned(),
        );
    }
    if !rosemary_supports_vr(rosemary) {
        return Err(
            "The selected Rosemary can't load VR. Choose Quadra's Rosemary as the runner."
                .to_owned(),
        );
    }
    if !vr_runtimes::openxr_loader_installed() {
        return Err(
            "The OpenXR loader isn't installed (package openxr or libopenxr-loader1).".to_owned(),
        );
    }
    active_runtime()
        .ok_or_else(|| "No VR runtime found. Install SteamVR, WiVRn or Monado.".to_owned())
}

fn write_library() -> std::io::Result<PathBuf> {
    let path = paths::vr_directory().join(VR_LIBRARY_NAME);
    if fs::read(&path).ok().as_deref() != Some(VR_LIBRARY) {
        fs::create_dir_all(paths::vr_directory())?;
        let unfinished_path = path.with_extension("partial");
        fs::write(&unfinished_path, VR_LIBRARY)?;
        fs::set_permissions(&unfinished_path, fs::Permissions::from_mode(0o755))?;
        fs::rename(&unfinished_path, &path)?;
    }
    Ok(path)
}

fn manifest_for_the_loader(runtime: &OpenXrRuntime) -> std::io::Result<PathBuf> {
    let RuntimeLibrary::ElsewhereInTheSandbox(library) = &runtime.library else {
        return Ok(runtime.manifest.clone());
    };
    let manifest = serde_json::json!({
        "file_format_version": RUNTIME_MANIFEST_FORMAT_VERSION,
        "runtime": {
            "name": runtime.name,
            "library_path": library.display().to_string(),
        },
    });
    let path = paths::vr_directory().join(SANDBOX_RUNTIME_MANIFEST_NAME);
    fs::create_dir_all(paths::vr_directory())?;
    fs::write(&path, manifest.to_string())?;
    Ok(path)
}

pub fn rosemary_supports_vr(rosemary: &Path) -> bool {
    let real_runtime = rosemary
        .canonicalize()
        .ok()
        .and_then(|program| Some(program.parent()?.parent()?.join("libexec").join("rosemary")));
    [Some(rosemary.to_owned()), real_runtime]
        .into_iter()
        .flatten()
        .any(|binary| binary_supports_vr(&binary))
}

fn binary_supports_vr(binary: &Path) -> bool {
    let Ok(metadata) = binary.metadata() else {
        return false;
    };
    let Ok(modified) = metadata.modified() else {
        return false;
    };
    let mut scanned = SCANNED_ROSEMARY_BINARIES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    if let Some(earlier_scan) = scanned.get(binary)
        && earlier_scan.modified == modified
        && earlier_scan.size == metadata.len()
    {
        return earlier_scan.supports_vr;
    }

    let supports_vr = contains_marker(binary, INSERT_FORCE_MARKER);
    scanned.insert(
        binary.to_owned(),
        ScannedBinary {
            modified,
            size: metadata.len(),
            supports_vr,
        },
    );
    supports_vr
}

fn contains_marker(path: &Path, marker: &[u8]) -> bool {
    let Ok(mut file) = File::open(path) else {
        return false;
    };
    let mut chunk = vec![0; SCAN_CHUNK_SIZE];
    let mut end_of_previous_chunk = Vec::new();

    loop {
        let read_size = match file.read(&mut chunk) {
            Ok(0) | Err(_) => return false,
            Ok(read_size) => read_size,
        };
        let mut searched = std::mem::take(&mut end_of_previous_chunk);
        searched.extend_from_slice(&chunk[..read_size]);
        if searched
            .windows(marker.len())
            .any(|window| window == marker)
        {
            return true;
        }
        let kept_from = searched.len().saturating_sub(marker.len() - 1);
        end_of_previous_chunk = searched[kept_from..].to_vec();
    }
}

fn active_runtime() -> Option<OpenXrRuntime> {
    let search = vr_runtimes::search(steamvr::runtime_manifests(), vr_runtimes::services());
    vr_runtimes::manifests(&search)
        .into_iter()
        .find_map(|manifest| usable_runtime(&manifest))
}

fn usable_runtime(manifest: &Path) -> Option<OpenXrRuntime> {
    let manifest = paths::resolved_on_host_os(manifest)?;
    let description = vr_runtimes::read_manifest(&manifest)?;
    let library = vr_runtimes::runtime_library(&manifest, &description.library_path)?;
    let kind = vr_runtimes::classify(
        description.name.as_deref().unwrap_or_default(),
        &description.library_path,
        &manifest,
    );
    let name = description.name.unwrap_or_else(|| kind.label().to_owned());
    Some(OpenXrRuntime {
        manifest,
        name,
        kind,
        library,
    })
}

#[cfg(test)]
mod tests {
    use super::super::vr_runtimes::RuntimeCandidate;
    use super::super::vr_status::VrReport;
    use super::*;

    fn mesa_graphics() -> GraphicsFacts {
        GraphicsFacts {
            gpus: Vec::new(),
            vulkan_drivers: vec!["radeon_icd.x86_64.json".to_owned()],
            mesa_egl_vendor: Some(PathBuf::from("/usr/share/glvnd/egl_vendor.d/50_mesa.json")),
        }
    }

    fn manual_settings() -> VrSettings {
        VrSettings {
            mirror: true,
            render_scale: 100,
            zink: false,
            auto_setup: false,
            profiles: VrProfiles::default(),
            graphics: Some(mesa_graphics()),
            eye_size: None,
        }
    }

    #[test]
    fn only_steamvr_hands_frames_over_with_vulkan() {
        assert!(hands_frames_over_with_vulkan(RuntimeKind::SteamVr));
        assert!(!hands_frames_over_with_vulkan(RuntimeKind::Wivrn));
        assert!(!hands_frames_over_with_vulkan(RuntimeKind::Monado));
    }

    #[test]
    fn a_chosen_setup_is_left_alone() {
        let resolved = manual_settings().resolved_for(RuntimeKind::SteamVr);

        assert_eq!(resolved.render_scale, 100);
        assert!(!resolved.zink);
    }

    #[test]
    fn an_automatic_setup_uses_the_recommendation_for_the_runtime() {
        let settings = VrSettings {
            auto_setup: true,
            ..manual_settings()
        };

        let steamvr = settings.resolved_for(RuntimeKind::SteamVr);
        let wivrn = settings.resolved_for(RuntimeKind::Wivrn);

        assert!(steamvr.zink);
        assert_eq!(steamvr.render_scale, 70);
        assert!(!wivrn.zink);
    }

    #[test]
    fn a_runtime_profile_beats_the_recommendation() {
        let mut profiles = VrProfiles::default();
        profiles.set(VrProfile::new(RuntimeKind::SteamVr, 55, false, true));
        let settings = VrSettings {
            auto_setup: true,
            profiles,
            ..manual_settings()
        };

        let resolved = settings.resolved_for(RuntimeKind::SteamVr);

        assert_eq!(resolved.render_scale, 55);
        assert!(resolved.zink);
        assert!(!resolved.mirror);
    }

    #[test]
    fn a_scan_without_a_runtime_does_not_request_vr() {
        let state = AppState::default();
        state.set_vr(true);
        state.set_vr_report(VrReport {
            scanned: true,
            ..VrReport::default()
        });

        assert!(VrSettings::wanted_by(&state).is_none());
    }

    #[test]
    fn an_installed_runtime_that_is_not_running_does_not_request_vr() {
        let state = AppState::default();
        state.set_vr(true);
        state.set_vr_report(VrReport {
            scanned: true,
            runtimes: vec![RuntimeCandidate {
                name: "SteamVR".to_owned(),
                manifest: PathBuf::from("/usr/share/openxr/1/steamvr.json"),
                kind: RuntimeKind::SteamVr,
                library: "/usr/lib/libopenvr_api.so".to_owned(),
                running: false,
                active: true,
                problem: None,
            }],
            ..VrReport::default()
        });

        assert!(VrSettings::wanted_by(&state).is_none());
    }

    #[test]
    fn an_installed_runtime_without_a_headset_does_not_request_vr() {
        let state = AppState::default();
        state.set_vr(true);
        state.set_vr_report(VrReport {
            scanned: true,
            runtimes: vec![RuntimeCandidate {
                name: "Monado".to_owned(),
                manifest: PathBuf::from("/usr/share/openxr/1/monado.json"),
                kind: RuntimeKind::Monado,
                library: "/usr/lib/libmonado.so".to_owned(),
                running: true,
                active: true,
                problem: None,
            }],
            probe: Some(ProbeResult {
                instance: true,
                headset: false,
                ..ProbeResult::default()
            }),
            ..VrReport::default()
        });

        assert!(VrSettings::wanted_by(&state).is_none());
    }

    #[test]
    fn an_installed_runtime_with_a_headset_keeps_mirroring() {
        let state = AppState::default();
        state.set_vr(true);
        state.set_vr_mirror(true);
        state.set_vr_report(VrReport {
            scanned: true,
            runtimes: vec![RuntimeCandidate {
                name: "Monado".to_owned(),
                manifest: PathBuf::from("/usr/share/openxr/1/monado.json"),
                kind: RuntimeKind::Monado,
                library: "/usr/lib/libmonado.so".to_owned(),
                running: true,
                active: true,
                problem: None,
            }],
            probe: Some(ProbeResult {
                instance: true,
                headset: true,
                ..ProbeResult::default()
            }),
            ..VrReport::default()
        });

        let settings = VrSettings::wanted_by(&state).unwrap();

        assert!(settings.mirror);
    }

    #[test]
    fn a_setup_reads_back_as_the_renderer_and_scale_it_uses() {
        let setup = VrSetup {
            runtime: RuntimeKind::SteamVr,
            source: SetupSource::Recommended,
            zink: true,
            render_scale: 70,
            mirror: false,
            reasons: vec!["SteamVR composites through Vulkan.".to_owned()],
        };

        assert_eq!(
            setup.described(),
            "OpenGL through zink (Vulkan), render scale 70%, headset only"
        );
        assert_eq!(setup.source.label(), "recommended");
    }
}
