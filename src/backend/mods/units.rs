use crate::utils::files_under;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const DISABLED_SUFFIX: &str = ".disabled";
pub const DELETE_MARKER: &str = "_Delete";
pub const CONTENT_ROOTS: [&str; 6] = [
    "sounds",
    "textures",
    "fonts",
    "models",
    "shaders",
    "materials",
];
const IGNORED_NAMES: [&str; 2] = ["README.txt", ".DS_Store"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Folder,
    File,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mapping {
    Direct,
    Mod,
}

#[derive(Debug, Clone)]
pub struct Unit {
    pub name: String,
    pub enabled: bool,
    pub kind: Kind,
    pub mapping: Mapping,
    pub bytes: u64,
    pub added_at: u64,
    pub targets: Vec<String>,
    pub files: Vec<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    pub source: PathBuf,
    pub target: String,
    pub delete: bool,
}

pub fn is_ignored(name: &str) -> bool {
    name.starts_with('.') || IGNORED_NAMES.contains(&name)
}

pub fn scan(directory: &Path) -> io::Result<Vec<Unit>> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };

    let mut units = Vec::new();
    for entry in entries.flatten() {
        let raw = entry.file_name();
        let Some(raw) = raw.to_str() else {
            continue;
        };
        if is_ignored(raw) {
            continue;
        }
        let (name, enabled) = match raw.strip_suffix(DISABLED_SUFFIX) {
            Some(name) => (name.to_owned(), false),
            None => (raw.to_owned(), true),
        };
        if is_ignored(&name) {
            continue;
        }

        let root = entry.path();
        let kind = if root.is_dir() {
            Kind::Folder
        } else {
            Kind::File
        };
        let mapping = mapping_of(&root, kind);
        let files = files_of(&root, kind)?;
        let mut targets: Vec<String> = files
            .iter()
            .filter_map(|file| target_of(&root, file, &name, kind, mapping))
            .map(|(target, _)| target)
            .collect();
        targets.sort();
        targets.dedup();

        units.push(Unit {
            bytes: files
                .iter()
                .filter_map(|file| fs::metadata(file).ok())
                .map(|meta| meta.len())
                .sum(),
            added_at: fs::metadata(&root)
                .and_then(|meta| meta.modified())
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |elapsed| elapsed.as_secs()),
            name,
            enabled,
            kind,
            mapping,
            targets,
            files,
        });
    }

    units.sort_by_cached_key(|unit| unit.name.to_lowercase());
    Ok(units)
}

pub fn enabled_names(directory: &Path) -> Vec<String> {
    scan(directory)
        .unwrap_or_default()
        .into_iter()
        .filter(|unit| unit.enabled)
        .map(|unit| unit.name)
        .collect()
}

pub fn exists(directory: &Path, unit: &str) -> bool {
    path_of(directory, unit).is_some()
}

pub fn path_of(directory: &Path, unit: &str) -> Option<PathBuf> {
    let enabled = directory.join(unit);
    if enabled.exists() {
        return Some(enabled);
    }
    let disabled = directory.join(format!("{unit}{DISABLED_SUFFIX}"));
    disabled.exists().then_some(disabled)
}

pub fn set_enabled(directory: &Path, unit: &str, enabled: bool) -> io::Result<()> {
    let disabled = directory.join(format!("{unit}{DISABLED_SUFFIX}"));
    let active = directory.join(unit);
    let (from, to) = if enabled {
        (&disabled, &active)
    } else {
        (&active, &disabled)
    };
    if !from.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("{unit} isn't in the modifications folder."),
        ));
    }
    if to.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("{unit} already has an entry of the other name in the modifications folder."),
        ));
    }
    fs::rename(from, to)
}

pub fn placements(directory: &Path, units: &[String]) -> io::Result<Vec<Placement>> {
    let mut placements = Vec::new();
    for unit in units {
        let Some(root) = path_of(directory, unit) else {
            continue;
        };
        let kind = if root.is_dir() {
            Kind::Folder
        } else {
            Kind::File
        };
        let mapping = mapping_of(&root, kind);
        for file in files_of(&root, kind)? {
            let Some((target, delete)) = target_of(&root, &file, unit, kind, mapping) else {
                continue;
            };
            placements.push(Placement {
                source: file,
                target,
                delete,
            });
        }
    }
    Ok(placements)
}

fn files_of(root: &Path, kind: Kind) -> io::Result<Vec<PathBuf>> {
    match kind {
        Kind::Folder => files_under(root),
        Kind::File => Ok(vec![root.to_owned()]),
    }
}

fn mapping_of(root: &Path, kind: Kind) -> Mapping {
    let looks_like_a_mod = kind == Kind::Folder
        && fs::read_dir(root)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| entry.file_name().to_str().map(str::to_owned))
            .any(|name| CONTENT_ROOTS.contains(&name.as_str()));
    if looks_like_a_mod {
        Mapping::Mod
    } else {
        Mapping::Direct
    }
}

fn target_of(
    root: &Path,
    file: &Path,
    unit: &str,
    kind: Kind,
    mapping: Mapping,
) -> Option<(String, bool)> {
    if file
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(is_ignored)
    {
        return None;
    }
    let relative = match (kind, mapping) {
        (Kind::File, _) => PathBuf::from(unit),
        (Kind::Folder, Mapping::Mod) => file.strip_prefix(root).ok()?.to_owned(),
        (Kind::Folder, Mapping::Direct) => PathBuf::from(unit).join(file.strip_prefix(root).ok()?),
    };
    let (target, delete) = deletion_target(&relative);
    Some((target, delete))
}

pub fn deletion_target(relative: &Path) -> (String, bool) {
    let Some(stem) = relative.file_stem().and_then(|stem| stem.to_str()) else {
        return (relative.to_string_lossy().into_owned(), false);
    };
    let Some(original) = stem.strip_suffix(DELETE_MARKER) else {
        return (relative.to_string_lossy().into_owned(), false);
    };
    let name = match relative.extension() {
        Some(extension) => format!("{original}.{}", extension.to_string_lossy()),
        None => original.to_owned(),
    };
    (
        relative.with_file_name(name).to_string_lossy().into_owned(),
        true,
    )
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Sandbox(PathBuf);

    impl Sandbox {
        fn new(name: &str) -> Self {
            let root =
                std::env::temp_dir().join(format!("quadra-units-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
            Self(root)
        }

        fn write(&self, relative: &str, contents: &str) -> PathBuf {
            let path = self.0.join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, contents).unwrap();
            path
        }

        fn unit(&self, name: &str) -> Unit {
            scan(&self.0)
                .unwrap()
                .into_iter()
                .find(|unit| unit.name == name)
                .unwrap()
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_folder_named_after_a_content_root_keeps_its_path() {
        let sandbox = Sandbox::new("legacy");
        sandbox.write("textures/Cursors/KeyboardMouse/ArrowCursor.png", "png");
        sandbox.write("sounds/ouch.ogg", "ogg");

        let unit = sandbox.unit("textures");

        assert_eq!(unit.kind, Kind::Folder);
        assert_eq!(unit.mapping, Mapping::Direct);
        assert_eq!(
            unit.targets,
            ["textures/Cursors/KeyboardMouse/ArrowCursor.png"]
        );
    }

    #[test]
    fn a_mod_folder_maps_its_contents_onto_the_client() {
        let sandbox = Sandbox::new("mod");
        sandbox.write("My Pack/sounds/ouch.ogg", "ogg");
        sandbox.write("My Pack/textures/Sky.png", "png");

        let unit = sandbox.unit("My Pack");
        let placements = placements(&sandbox.0, &["My Pack".to_owned()]).unwrap();
        let mut targets: Vec<&str> = placements
            .iter()
            .map(|placement| placement.target.as_str())
            .collect();
        targets.sort_unstable();

        assert_eq!(targets, ["sounds/ouch.ogg", "textures/Sky.png"]);
        assert_eq!(unit.mapping, Mapping::Mod);
        assert_eq!(unit.targets, targets);
    }

    #[test]
    fn deletion_markers_name_the_file_they_remove() {
        let sandbox = Sandbox::new("delete");
        sandbox.write("My Pack/sounds/ouch_Delete.ogg", "");

        let placements = placements(&sandbox.0, &["My Pack".to_owned()]).unwrap();

        assert_eq!(placements.len(), 1);
        assert_eq!(placements[0].target, "sounds/ouch.ogg");
        assert!(placements[0].delete);
    }

    #[test]
    fn a_single_file_maps_to_its_own_name() {
        let sandbox = Sandbox::new("file");
        sandbox.write("ouch.ogg", "ogg");

        let unit = sandbox.unit("ouch.ogg");

        assert_eq!(unit.kind, Kind::File);
        assert_eq!(unit.mapping, Mapping::Direct);
        assert_eq!(unit.targets, ["ouch.ogg"]);
    }

    #[test]
    fn disabled_units_are_listed_but_not_active() {
        let sandbox = Sandbox::new("disabled");
        fs::create_dir_all(sandbox.0.join("Pack.disabled")).unwrap();

        let units = scan(&sandbox.0).unwrap();

        assert_eq!(units.len(), 1);
        assert!(!units[0].enabled);
        assert_eq!(units[0].name, "Pack");
        assert!(enabled_names(&sandbox.0).is_empty());
        assert!(exists(&sandbox.0, "Pack"));
    }

    #[test]
    fn toggling_a_unit_renames_it_and_keeps_the_name() {
        let sandbox = Sandbox::new("toggle");
        fs::create_dir_all(sandbox.0.join("Pack")).unwrap();

        set_enabled(&sandbox.0, "Pack", false).unwrap();
        assert!(sandbox.0.join("Pack.disabled").is_dir());

        set_enabled(&sandbox.0, "Pack", true).unwrap();
        assert!(sandbox.0.join("Pack").is_dir());
    }

    #[test]
    fn hidden_entries_are_not_mods() {
        let sandbox = Sandbox::new("hidden");
        fs::create_dir_all(sandbox.0.join(".versions")).unwrap();
        sandbox.write("README.txt", "read me");

        assert!(scan(&sandbox.0).unwrap().is_empty());
    }
}
