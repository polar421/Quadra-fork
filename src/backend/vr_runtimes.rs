use super::paths;
use crate::utils::{config_directory, data_directory, is_running_in_flatpak, runtime_directory};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const ACTIVE_RUNTIME_MANIFEST: &str = "openxr/1/active_runtime.json";
pub const DEFAULT_XDG_CONFIG_DIRS: &str = "/etc/xdg";
pub const OPENXR_LOADER: &str = "libopenxr_loader.so.1";
const SHARED_RUNTIME_DIRECTORIES: [&str; 6] = [
    "/usr/share/openxr/1",
    "/usr/local/share/openxr/1",
    "/app/share/openxr/1",
    "/run/host/usr/share/openxr/1",
    "/run/host/usr/local/share/openxr/1",
    "/var/lib/flatpak/app/io.github.wivrn.wivrn/current/active/files/share/openxr/1",
];
const USER_FLATPAK_RUNTIME_DIRECTORY: &str =
    "flatpak/app/io.github.wivrn.wivrn/current/active/files/share/openxr/1";
const LIBRARY_DIRECTORIES: [&str; 5] = [
    "/app/lib",
    "/usr/lib",
    "/usr/lib64",
    "/usr/lib/x86_64-linux-gnu",
    "/usr/local/lib",
];
const PROCESSES: &str = "/proc";
const STEAMVR_PROCESSES: [&str; 3] = ["vrserver", "vrmonitor", "vrcompositor"];
const WIVRN_PROCESSES: [&str; 2] = ["wivrn-server", "wivrn"];
const MONADO_PROCESSES: [&str; 2] = ["monado-service", "monado-gui"];
const MONADO_SOCKET: &str = "monado_comp_ipc";
const WIVRN_SOCKET: &str = "wivrn";

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum RuntimeKind {
    SteamVr,
    Wivrn,
    Monado,
    #[default]
    Other,
}

impl RuntimeKind {
    pub const SUPPORTED: [Self; 3] = [Self::SteamVr, Self::Wivrn, Self::Monado];

    pub fn label(self) -> &'static str {
        match self {
            Self::SteamVr => "SteamVR",
            Self::Wivrn => "WiVRn",
            Self::Monado => "Monado",
            Self::Other => "Other runtime",
        }
    }

    pub fn is_supported(self) -> bool {
        self != Self::Other
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "steamvr" => Self::SteamVr,
            "wivrn" => Self::Wivrn,
            "monado" => Self::Monado,
            _ => Self::Other,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Services {
    pub steamvr: bool,
    pub wivrn: bool,
    pub monado: bool,
}

impl Services {
    pub fn running(self, kind: RuntimeKind) -> bool {
        match kind {
            RuntimeKind::SteamVr => self.steamvr,
            RuntimeKind::Wivrn => self.wivrn,
            RuntimeKind::Monado => self.monado,
            RuntimeKind::Other => false,
        }
    }

    pub fn described(self) -> Vec<&'static str> {
        let mut running = Vec::new();
        if self.steamvr {
            running.push("SteamVR");
        }
        if self.wivrn {
            running.push("WiVRn");
        }
        if self.monado {
            running.push("Monado");
        }
        running
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeCandidate {
    pub name: String,
    pub manifest: PathBuf,
    pub kind: RuntimeKind,
    pub library: String,
    pub running: bool,
    pub active: bool,
    pub problem: Option<String>,
}

impl RuntimeCandidate {
    pub fn is_usable(&self) -> bool {
        self.problem.is_none()
    }

    pub fn status(&self) -> String {
        if let Some(problem) = &self.problem {
            return problem.clone();
        }
        match (self.active, self.running) {
            (true, true) => format!("{} is running and is the active runtime", self.kind.label()),
            (true, false) => format!("{} is the active runtime", self.kind.label()),
            (false, true) => format!("{} is running", self.kind.label()),
            (false, false) => "Installed".to_owned(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Search {
    pub chosen: Option<PathBuf>,
    pub steamvr: Vec<PathBuf>,
    pub config_directories: Vec<PathBuf>,
    pub runtime_directories: Vec<PathBuf>,
    pub services: Services,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeLibrary {
    WhereTheManifestSays,
    ElsewhereInTheSandbox(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeManifest {
    pub name: Option<String>,
    pub library_path: String,
}

#[derive(Deserialize)]
struct ManifestFile {
    runtime: ManifestRuntime,
}

#[derive(Deserialize)]
struct ManifestRuntime {
    #[serde(default)]
    name: Option<String>,
    library_path: String,
}

pub fn search(steamvr: Vec<PathBuf>, services: Services) -> Search {
    Search {
        chosen: std::env::var_os("XR_RUNTIME_JSON")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from),
        steamvr,
        config_directories: config_directories(),
        runtime_directories: runtime_directories(),
        services,
    }
}

pub fn config_directories() -> Vec<PathBuf> {
    let mut directories = vec![config_directory()];
    let configured = std::env::var("XDG_CONFIG_DIRS")
        .ok()
        .filter(|directories| !directories.is_empty())
        .unwrap_or_else(|| DEFAULT_XDG_CONFIG_DIRS.to_owned());
    directories.extend(
        configured
            .split(':')
            .filter(|directory| !directory.is_empty())
            .map(PathBuf::from),
    );
    directories.push(PathBuf::from("/etc"));
    directories
}

pub fn runtime_directories() -> Vec<PathBuf> {
    SHARED_RUNTIME_DIRECTORIES
        .iter()
        .map(PathBuf::from)
        .chain([data_directory().join(USER_FLATPAK_RUNTIME_DIRECTORY)])
        .collect()
}

pub fn manifests(search: &Search) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    let mut add = |manifest: PathBuf| {
        if !candidates.contains(&manifest) {
            candidates.push(manifest);
        }
    };

    search.chosen.iter().cloned().for_each(&mut add);
    if search.services.steamvr {
        search.steamvr.iter().cloned().for_each(&mut add);
    }
    for directory in &search.config_directories {
        let manifest = directory.join(ACTIVE_RUNTIME_MANIFEST);
        if paths::resolved_on_host_os(&manifest).is_some() {
            add(manifest);
        }
    }
    for directory in &search.runtime_directories {
        manifests_in(directory).into_iter().for_each(&mut add);
    }
    if !search.services.steamvr {
        search.steamvr.iter().cloned().for_each(&mut add);
    }
    candidates
}

fn manifests_in(directory: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(directory)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    found.sort();
    found
}

pub fn scan(search: &Search) -> Vec<RuntimeCandidate> {
    let mut candidates: Vec<RuntimeCandidate> = Vec::new();
    for manifest in manifests(search) {
        let found = candidate(&manifest, search.services);
        let already_listed = candidates.iter().any(|kept| {
            kept.manifest == found.manifest
                || (kept.kind == found.kind && kept.name.eq_ignore_ascii_case(&found.name))
        });
        if already_listed {
            continue;
        }
        candidates.push(found);
    }
    if let Some(position) = candidates.iter().position(RuntimeCandidate::is_usable) {
        candidates[position].active = true;
    }
    candidates
}

fn candidate(manifest: &Path, services: Services) -> RuntimeCandidate {
    let name_of_manifest = manifest
        .file_stem()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| manifest.display().to_string());
    let missing = RuntimeCandidate {
        name: name_of_manifest.clone(),
        manifest: manifest.to_owned(),
        kind: RuntimeKind::Other,
        library: String::new(),
        running: false,
        active: false,
        problem: Some("Its manifest isn't there.".to_owned()),
    };

    let Some(resolved) = paths::resolved_on_host_os(manifest) else {
        return missing;
    };
    let Some(description) = read_manifest(&resolved) else {
        return RuntimeCandidate {
            problem: Some("Quadra couldn't read its manifest.".to_owned()),
            ..missing
        };
    };
    let kind = classify(
        description.name.as_deref().unwrap_or_default(),
        &description.library_path,
        &resolved,
    );
    let library = runtime_library(&resolved, &description.library_path);
    let shown_library = match &library {
        Some(RuntimeLibrary::ElsewhereInTheSandbox(path)) => path.display().to_string(),
        _ => description.library_path.clone(),
    };
    let name = description.name.unwrap_or_else(|| {
        if kind.is_supported() {
            kind.label().to_owned()
        } else {
            name_of_manifest
        }
    });
    RuntimeCandidate {
        name,
        manifest: resolved,
        kind,
        library: shown_library.clone(),
        running: services.running(kind),
        active: false,
        problem: library
            .is_none()
            .then(|| format!("Its runtime library {shown_library} isn't installed.")),
    }
}

pub fn classify(name: &str, library_path: &str, manifest: &Path) -> RuntimeKind {
    let evidence = format!("{name} {library_path} {}", manifest.display()).to_ascii_lowercase();
    if evidence.contains("steamvr") || evidence.contains("steamxr") || evidence.contains("vrclient")
    {
        RuntimeKind::SteamVr
    } else if evidence.contains("wivrn") {
        RuntimeKind::Wivrn
    } else if evidence.contains("monado") {
        RuntimeKind::Monado
    } else {
        RuntimeKind::Other
    }
}

pub fn read_manifest(manifest: &Path) -> Option<RuntimeManifest> {
    let contents = fs::read_to_string(manifest).ok()?;
    let runtime = serde_json::from_str::<ManifestFile>(&contents)
        .ok()?
        .runtime;
    Some(RuntimeManifest {
        name: runtime.name.filter(|name| !name.is_empty()),
        library_path: runtime.library_path,
    })
}

pub fn runtime_library(manifest: &Path, written_library_path: &str) -> Option<RuntimeLibrary> {
    let written_library = Path::new(written_library_path);
    let is_only_a_file_name = !written_library_path.contains('/');

    if written_library_path.is_empty() {
        None
    } else if written_library.is_absolute() {
        let library = existing_library(written_library)?;
        Some(if is_running_in_flatpak() {
            RuntimeLibrary::ElsewhereInTheSandbox(library)
        } else {
            RuntimeLibrary::WhereTheManifestSays
        })
    } else if !is_only_a_file_name {
        existing_library(&manifest.parent()?.join(written_library))
            .map(|_| RuntimeLibrary::WhereTheManifestSays)
    } else if is_running_in_flatpak() {
        LIBRARY_DIRECTORIES
            .iter()
            .find_map(|directory| existing_library(&Path::new(directory).join(written_library)))
            .map(RuntimeLibrary::ElsewhereInTheSandbox)
    } else {
        Some(RuntimeLibrary::WhereTheManifestSays)
    }
}

pub fn existing_library(library: &Path) -> Option<PathBuf> {
    paths::resolved_on_host_os(library).filter(|library| library.is_file())
}

pub fn openxr_loader_installed() -> bool {
    LIBRARY_DIRECTORIES
        .iter()
        .any(|directory| Path::new(directory).join(OPENXR_LOADER).exists())
}

pub fn services() -> Services {
    let runtime = runtime_directory();
    services_under(Path::new(PROCESSES), &runtime)
}

fn services_under(processes: &Path, runtime: &Path) -> Services {
    Services {
        steamvr: has_any_process(processes, &STEAMVR_PROCESSES),
        wivrn: has_any_process(processes, &WIVRN_PROCESSES) || runtime.join(WIVRN_SOCKET).exists(),
        monado: has_any_process(processes, &MONADO_PROCESSES)
            || runtime.join(MONADO_SOCKET).exists(),
    }
}

fn has_any_process(processes: &Path, names: &[&str]) -> bool {
    let Ok(entries) = fs::read_dir(processes) else {
        return false;
    };
    entries.flatten().any(|process| {
        fs::read_to_string(process.path().join("comm"))
            .is_ok_and(|command| names.contains(&command.trim_end()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let directory = std::env::temp_dir()
                .join(format!("quadra-vr-runtimes-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&directory);
            fs::create_dir_all(&directory).unwrap();
            Self(directory.canonicalize().unwrap())
        }

        fn file(&self, path: &str, contents: &str) -> PathBuf {
            let path = self.0.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, contents).unwrap();
            path
        }

        fn directory(&self, path: &str) -> PathBuf {
            let path = self.0.join(path);
            fs::create_dir_all(&path).unwrap();
            path
        }

        fn runtime_manifest(&self, path: &str, name: &str, library: &str) -> PathBuf {
            self.file(
                path,
                &format!(
                    "{{\"file_format_version\":\"1.0.0\",\"runtime\":{{\"name\":\"{name}\",\"library_path\":\"{library}\"}}}}"
                ),
            )
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn tells_the_three_supported_runtimes_apart() {
        let manifest = Path::new("/usr/share/openxr/1/openxr_monado.json");
        assert_eq!(
            classify("Monado", "/usr/lib/libopenxr_monado.so", manifest),
            RuntimeKind::Monado
        );
        assert_eq!(
            classify("SteamVR", "/SteamVR/bin/linux64/vrclient.so", manifest),
            RuntimeKind::SteamVr
        );
        assert_eq!(
            classify("WiVRn", "/usr/lib/libwivrn_openxr.so", manifest),
            RuntimeKind::Wivrn
        );
        assert_eq!(
            classify(
                "Some runtime",
                "/opt/some/runtime.so",
                Path::new("/opt/some/runtime.json")
            ),
            RuntimeKind::Other
        );
    }

    #[test]
    fn classifies_from_the_manifest_when_its_name_says_nothing() {
        assert_eq!(
            classify(
                "openxr_monado.json",
                "openxr_monado.json",
                Path::new("/usr/share/openxr/1/openxr_monado.json")
            ),
            RuntimeKind::Monado
        );
    }

    #[test]
    fn finds_manifests_in_the_configured_and_shared_directories() {
        let scratch = Scratch::new("manifests");
        let config = scratch.directory("config");
        let shared = scratch.directory("shared");
        let configured = scratch.runtime_manifest(
            "config/openxr/1/active_runtime.json",
            "Active",
            "/usr/lib/active.so",
        );
        let listed = scratch.runtime_manifest(
            "shared/openxr_monado.json",
            "Monado",
            "/usr/lib/libopenxr_monado.so",
        );
        let search = Search {
            chosen: None,
            steamvr: Vec::new(),
            config_directories: vec![config],
            runtime_directories: vec![shared],
            services: Services::default(),
        };

        assert_eq!(manifests(&search), [configured, listed]);
    }

    #[test]
    fn a_chosen_runtime_comes_first_and_is_the_active_one() {
        let scratch = Scratch::new("chosen");
        let wivrn = scratch.file("libwivrn_openxr.so", "");
        let monado = scratch.file("libopenxr_monado.so", "");
        let chosen = scratch.runtime_manifest(
            "chosen/openxr_wivrn.json",
            "WiVRn",
            &wivrn.display().to_string(),
        );
        let configured = scratch.runtime_manifest(
            "config/openxr/1/active_runtime.json",
            "Monado",
            &monado.display().to_string(),
        );
        let search = Search {
            chosen: Some(chosen.clone()),
            steamvr: Vec::new(),
            config_directories: vec![scratch.0.join("config")],
            runtime_directories: Vec::new(),
            services: Services::default(),
        };

        let candidates = scan(&search);

        assert_eq!(candidates[0].manifest, chosen);
        assert_eq!(candidates[0].kind, RuntimeKind::Wivrn);
        assert!(candidates[0].active);
        assert_eq!(candidates[1].manifest, configured);
        assert!(!candidates[1].active);
    }

    #[test]
    fn a_missing_library_is_reported_instead_of_being_used() {
        let scratch = Scratch::new("missing-library");
        let manifest = scratch.runtime_manifest(
            "share/openxr_wivrn.json",
            "WiVRn",
            "/opt/wivrn/libwivrn_openxr.so",
        );
        let search = Search {
            chosen: None,
            steamvr: Vec::new(),
            config_directories: Vec::new(),
            runtime_directories: vec![scratch.0.join("share")],
            services: Services::default(),
        };

        let candidates = scan(&search);

        assert_eq!(candidates.len(), 1);
        assert!(!candidates[0].active);
        assert_eq!(
            candidates[0].problem.as_deref(),
            Some("Its runtime library /opt/wivrn/libwivrn_openxr.so isn't installed.")
        );
        assert_eq!(candidates[0].manifest, manifest);
    }

    #[test]
    fn a_running_steamvr_comes_before_other_installed_runtimes() {
        let scratch = Scratch::new("steamvr-order");
        let steamvr = scratch.runtime_manifest(
            "steam/SteamVR/steamxr_linux64.json",
            "SteamVR",
            "/usr/lib/vrclient.so",
        );
        let configured = scratch.runtime_manifest(
            "config/openxr/1/active_runtime.json",
            "Monado",
            "/usr/lib/libopenxr_monado.so",
        );
        let build = |steamvr_running| Search {
            chosen: None,
            steamvr: vec![steamvr.clone()],
            config_directories: vec![scratch.0.join("config")],
            runtime_directories: Vec::new(),
            services: Services {
                steamvr: steamvr_running,
                ..Services::default()
            },
        };

        assert_eq!(manifests(&build(true))[0], steamvr);
        assert_eq!(manifests(&build(false))[0], configured);
    }

    #[test]
    fn lists_a_runtime_once_when_two_manifests_point_at_the_same_one() {
        let scratch = Scratch::new("dedupe");
        let library = scratch.file("libwivrn_openxr.so", "");
        let library = library.display().to_string();
        let manifest = scratch.runtime_manifest("share/openxr_wivrn.json", "WiVRn", &library);
        let copy =
            scratch.runtime_manifest("config/openxr/1/active_runtime.json", "WiVRn", &library);
        let search = Search {
            chosen: None,
            steamvr: Vec::new(),
            config_directories: vec![scratch.0.join("config")],
            runtime_directories: vec![scratch.0.join("share")],
            services: Services::default(),
        };

        let candidates = scan(&search);

        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].manifest, copy);
        assert!(candidates[0].active);
        assert_ne!(candidates[0].manifest, manifest);
    }

    #[test]
    fn names_a_runtime_after_its_kind_when_the_manifest_has_no_name() {
        let scratch = Scratch::new("no-name");
        let library = scratch.file("libopenxr_monado.so", "");
        scratch.file(
            "share/active_runtime.json",
            &format!(
                "{{\"runtime\":{{\"library_path\":\"{}\"}}}}",
                library.display()
            ),
        );
        let search = Search {
            chosen: None,
            steamvr: Vec::new(),
            config_directories: Vec::new(),
            runtime_directories: vec![scratch.0.join("share")],
            services: Services::default(),
        };

        let candidates = scan(&search);

        assert_eq!(candidates[0].name, "Monado");
        assert_eq!(candidates[0].kind, RuntimeKind::Monado);
    }

    #[test]
    fn leaves_out_directories_that_have_no_active_runtime() {
        let scratch = Scratch::new("no-active-runtime");
        let search = Search {
            chosen: None,
            steamvr: Vec::new(),
            config_directories: vec![scratch.directory("config")],
            runtime_directories: Vec::new(),
            services: Services::default(),
        };

        assert!(manifests(&search).is_empty());
        assert!(scan(&search).is_empty());
    }

    #[test]
    fn notices_services_by_process_name_and_socket() {
        let scratch = Scratch::new("services");
        scratch.file("proc/12/comm", "vrserver\n");
        scratch.file("proc/13/comm", "wivrn-server\n");
        scratch.file("runtime/monado_comp_ipc", "");

        let found = services_under(&scratch.0.join("proc"), &scratch.0.join("runtime"));

        assert_eq!(
            found,
            Services {
                steamvr: true,
                wivrn: true,
                monado: true
            }
        );
        assert_eq!(found.described(), ["SteamVR", "WiVRn", "Monado"]);
    }

    #[test]
    fn reports_nothing_running_without_processes_or_sockets() {
        let scratch = Scratch::new("idle");

        let found = services_under(&scratch.directory("proc"), &scratch.directory("runtime"));

        assert_eq!(found, Services::default());
        assert!(found.described().is_empty());
    }

    #[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
    struct Saved {
        kind: RuntimeKind,
    }

    #[test]
    fn runtimes_round_trip_through_the_names_they_are_saved_with() {
        for kind in [
            RuntimeKind::SteamVr,
            RuntimeKind::Wivrn,
            RuntimeKind::Monado,
            RuntimeKind::Other,
        ] {
            let saved = toml::to_string(&Saved { kind }).unwrap();
            assert_eq!(toml::from_str::<Saved>(&saved).unwrap(), Saved { kind });
        }
        assert!(
            toml::to_string(&Saved {
                kind: RuntimeKind::SteamVr
            })
            .unwrap()
            .contains("steamvr")
        );
        assert_eq!(RuntimeKind::from_key("wivrn"), RuntimeKind::Wivrn);
        assert_eq!(RuntimeKind::from_key("something else"), RuntimeKind::Other);
    }
}
