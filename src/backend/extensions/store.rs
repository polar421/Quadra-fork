use super::manifest::{ExtensionManifest, MANIFEST_FILE, Permission};
use crate::backend::paths;
use crate::utils::{config_directory, create_parent_directory, files_under};
use anyhow::{Context, bail};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const GRANTS_FILE: &str = "extensions.toml";
const OLD_SUFFIX: &str = "replaced";

#[derive(Debug, Clone)]
pub struct ExtensionsPaths {
    pub root: PathBuf,
    pub grants: PathBuf,
    pub logs: PathBuf,
}

impl ExtensionsPaths {
    pub fn standard() -> Self {
        Self {
            root: paths::quadra_data_directory().join("extensions"),
            grants: config_directory().join("quadra").join(GRANTS_FILE),
            logs: paths::logs_directory().join("extensions"),
        }
    }

    pub fn directory_of(&self, id: &str) -> PathBuf {
        self.root.join(id)
    }

    pub fn log_of(&self, id: &str) -> PathBuf {
        self.logs.join(format!("{id}.log"))
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Grant {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub granted: Vec<Permission>,
    #[serde(default)]
    pub settings: BTreeMap<String, String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Grants {
    #[serde(default)]
    pub extensions: BTreeMap<String, Grant>,
}

pub struct Installed {
    pub manifest: ExtensionManifest,
    pub granted: Grant,
    pub directory: PathBuf,
}

pub struct Broken {
    pub id: String,
    pub problem: String,
}

pub struct Discovery {
    pub installed: Vec<Installed>,
    pub broken: Vec<Broken>,
}

pub fn discover(paths: &ExtensionsPaths) -> Discovery {
    let grants = load_grants(paths);
    let mut installed = Vec::new();
    let mut broken = Vec::new();
    let Ok(entries) = fs::read_dir(&paths.root) else {
        return Discovery { installed, broken };
    };
    for entry in entries.flatten() {
        if !entry.path().is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        match load_manifest(&entry.path()) {
            Ok(manifest) => installed.push(Installed {
                granted: grants
                    .extensions
                    .get(&manifest.id)
                    .cloned()
                    .unwrap_or_default(),
                manifest,
                directory: entry.path(),
            }),
            Err(problem) => broken.push(Broken { id: name, problem }),
        }
    }
    installed.sort_by(|left, right| left.manifest.id.cmp(&right.manifest.id));
    broken.sort_by(|left, right| left.id.cmp(&right.id));
    Discovery { installed, broken }
}

pub fn load_manifest(directory: &Path) -> Result<ExtensionManifest, String> {
    let path = directory.join(MANIFEST_FILE);
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("{} can't be read: {error}", path.display()))?;
    ExtensionManifest::parse(&text)
}

pub fn load_grants(paths: &ExtensionsPaths) -> Grants {
    let Ok(contents) = fs::read_to_string(&paths.grants) else {
        return Grants::default();
    };
    toml::from_str(&contents).unwrap_or_default()
}

pub fn save_grants(paths: &ExtensionsPaths, grants: &Grants) -> anyhow::Result<()> {
    create_parent_directory(&paths.grants)?;
    let text = toml::to_string_pretty(grants)?;
    let unfinished = paths.grants.with_extension("toml.partial");
    fs::write(&unfinished, text)?;
    fs::rename(&unfinished, &paths.grants)?;
    Ok(())
}

pub fn grant_for(paths: &ExtensionsPaths, id: &str) -> Grant {
    load_grants(paths)
        .extensions
        .get(id)
        .cloned()
        .unwrap_or_default()
}

pub fn set_enabled(paths: &ExtensionsPaths, id: &str, enabled: bool) -> anyhow::Result<()> {
    let mut grants = load_grants(paths);
    grants.extensions.entry(id.to_owned()).or_default().enabled = enabled;
    save_grants(paths, &grants)
}

pub fn grant_permissions(
    paths: &ExtensionsPaths,
    id: &str,
    permissions: &[Permission],
) -> anyhow::Result<()> {
    let mut grants = load_grants(paths);
    let grant = grants.extensions.entry(id.to_owned()).or_default();
    for permission in permissions {
        if !grant.granted.contains(permission) {
            grant.granted.push(*permission);
        }
    }
    save_grants(paths, &grants)
}

pub fn revoke_permissions(paths: &ExtensionsPaths, id: &str) -> anyhow::Result<()> {
    let mut grants = load_grants(paths);
    if let Some(grant) = grants.extensions.get_mut(id) {
        grant.granted.clear();
    }
    save_grants(paths, &grants)
}

pub fn save_settings(
    paths: &ExtensionsPaths,
    id: &str,
    settings: &BTreeMap<String, String>,
) -> anyhow::Result<()> {
    let mut grants = load_grants(paths);
    grants.extensions.entry(id.to_owned()).or_default().settings = settings.clone();
    save_grants(paths, &grants)
}

pub fn settings_of(manifest: &ExtensionManifest, grant: &Grant) -> BTreeMap<String, String> {
    let mut settings = BTreeMap::new();
    for declaration in &manifest.settings {
        let value = grant
            .settings
            .get(&declaration.key)
            .cloned()
            .unwrap_or_else(|| declaration.default.clone());
        settings.insert(declaration.key.clone(), value);
    }
    settings
}

pub fn install(paths: &ExtensionsPaths, source: &Path) -> anyhow::Result<String> {
    let staged = staged_manifest(source)?;
    let manifest = read_staged_manifest(&staged)?;
    manifest
        .compatibility(env!("CARGO_PKG_VERSION"))
        .map_err(|problem| anyhow::anyhow!(problem))?;
    let target = paths.directory_of(&manifest.id);
    if target.exists() {
        bail!(
            "{} is already installed. Use update instead.",
            manifest.name
        );
    }
    place(paths, &staged, &target, &manifest.id)?;
    Ok(manifest.id)
}

pub fn update(paths: &ExtensionsPaths, id: &str, source: &Path) -> anyhow::Result<String> {
    let staged = staged_manifest(source)?;
    let manifest = read_staged_manifest(&staged)?;
    if manifest.id != id {
        bail!(
            "That package is {} and not {id}, so it isn't an update.",
            manifest.id
        );
    }
    manifest
        .compatibility(env!("CARGO_PKG_VERSION"))
        .map_err(|problem| anyhow::anyhow!(problem))?;
    let target = paths.directory_of(id);
    place(paths, &staged, &target, id)?;
    Ok(manifest.id)
}

pub fn remove(paths: &ExtensionsPaths, id: &str) -> anyhow::Result<()> {
    let directory = paths.directory_of(id);
    if directory.exists() {
        fs::remove_dir_all(&directory)
            .with_context(|| format!("Couldn't remove {}", directory.display()))?;
    }
    let mut grants = load_grants(paths);
    grants.extensions.remove(id);
    save_grants(paths, &grants)?;
    Ok(())
}

fn staged_manifest(source: &Path) -> anyhow::Result<PathBuf> {
    let staged = staging_directory();
    let _ = fs::remove_dir_all(&staged);
    let result = match source.is_dir() {
        true => copy_into(source, &staged),
        false => unpack_zip(source, &staged),
    };
    if let Err(error) = result {
        let _ = fs::remove_dir_all(&staged);
        return Err(error);
    }
    Ok(staged)
}

fn read_staged_manifest(staged: &Path) -> anyhow::Result<ExtensionManifest> {
    let root = package_root(staged)?;
    load_manifest(&root).map_err(anyhow::Error::msg)
}

fn place(paths: &ExtensionsPaths, staged: &Path, target: &Path, id: &str) -> anyhow::Result<()> {
    let root = package_root(staged)?;
    if fs::create_dir_all(&paths.root).is_err() {
        bail!("Quadra can't make its extensions folder.");
    }
    let suffix = now();
    let old = paths.root.join(format!("{id}.{OLD_SUFFIX}-{suffix}"));
    if target.exists() {
        fs::rename(target, &old)
            .with_context(|| format!("Couldn't move {} aside", target.display()))?;
    }
    if let Err(error) = copy_into(&root, target) {
        let _ = fs::remove_dir_all(target);
        if old.exists() {
            let _ = fs::rename(&old, target);
        }
        let _ = fs::remove_dir_all(staged);
        return Err(error);
    }
    let _ = fs::remove_dir_all(&old);
    let _ = fs::remove_dir_all(staged);
    Ok(())
}

fn package_root(staged: &Path) -> anyhow::Result<PathBuf> {
    if staged.join(MANIFEST_FILE).is_file() {
        return Ok(staged.to_owned());
    }
    let children: Vec<PathBuf> = fs::read_dir(staged)
        .with_context(|| format!("Couldn't read {}", staged.display()))?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    match children.as_slice() {
        [only] if only.join(MANIFEST_FILE).is_file() => Ok(only.clone()),
        _ => bail!("The package has no manifest.toml at its root."),
    }
}

fn copy_into(from: &Path, to: &Path) -> anyhow::Result<()> {
    for file in files_under(from)? {
        let relative = file.strip_prefix(from).unwrap_or(&file);
        let destination = to.join(relative);
        create_parent_directory(&destination)?;
        fs::copy(&file, &destination)
            .with_context(|| format!("Couldn't copy {}", file.display()))?;
    }
    Ok(())
}

fn unpack_zip(source: &Path, to: &Path) -> anyhow::Result<()> {
    let file =
        fs::File::open(source).with_context(|| format!("Couldn't open {}", source.display()))?;
    let mut archive = zip::ZipArchive::new(file).context("That file isn't a zip package")?;
    if archive.len() > 2000 {
        bail!("The package has too many files.");
    }
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        if entry.is_dir() {
            continue;
        }
        let Some(relative) = entry.enclosed_name() else {
            bail!("The package contains a file outside its folder.");
        };
        let destination = to.join(&relative);
        create_parent_directory(&destination)?;
        let mut contents = Vec::new();
        entry.read_to_end(&mut contents)?;
        let mut file = fs::File::create(&destination)?;
        file.write_all(&contents)?;
    }
    Ok(())
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

fn staging_directory() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    std::env::temp_dir().join(format!(
        "quadra-extension-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Sandbox {
        root: PathBuf,
        paths: ExtensionsPaths,
    }

    impl Sandbox {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir()
                .join(format!("quadra-extensions-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("extensions")).unwrap();
            let paths = ExtensionsPaths {
                root: root.join("extensions"),
                grants: root.join("config/extensions.toml"),
                logs: root.join("logs"),
            };
            Self { root, paths }
        }

        fn package(&self, id: &str, extra: &str) -> PathBuf {
            let package = self.root.join(format!("package-{id}"));
            fs::create_dir_all(&package).unwrap();
            fs::write(
                package.join(MANIFEST_FILE),
                format!(
                    "id = \"{id}\"\nname = \"Example\"\nversion = \"1.0.0\"\nentry = [\"sh\", \"main.sh\"]\n{extra}"
                ),
            )
            .unwrap();
            fs::write(package.join("main.sh"), "#!/bin/sh\n").unwrap();
            package
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn installing_copies_the_package_and_keeps_no_grants_yet() {
        let sandbox = Sandbox::new("install");
        let package = sandbox.package("org.quadra.example", "permissions = [\"logs.write\"]\n");

        let id = install(&sandbox.paths, &package).unwrap();

        assert_eq!(id, "org.quadra.example");
        assert!(sandbox.paths.directory_of(&id).join("main.sh").is_file());
        assert!(grant_for(&sandbox.paths, &id).granted.is_empty());
        assert!(install(&sandbox.paths, &package).is_err());
    }

    #[test]
    fn a_zip_package_installs_from_its_root() {
        let sandbox = Sandbox::new("zip");
        let package = sandbox.package("org.quadra.zipped", "permissions = [\"logs.write\"]\n");
        let archive_path = sandbox.root.join("package.zip");
        let file = fs::File::create(&archive_path).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default();
        for name in [MANIFEST_FILE, "main.sh"] {
            writer.start_file(name, options).unwrap();
            writer
                .write_all(&fs::read(package.join(name)).unwrap())
                .unwrap();
        }
        writer.finish().unwrap();

        let id = install(&sandbox.paths, &archive_path).unwrap();

        assert_eq!(id, "org.quadra.zipped");
        assert!(
            sandbox
                .paths
                .directory_of("org.quadra.zipped")
                .join("main.sh")
                .is_file()
        );
    }

    #[test]
    fn updating_replaces_the_files_and_keeps_settings_and_grants() {
        let sandbox = Sandbox::new("update");
        let package = sandbox.package("org.quadra.example", "");
        install(&sandbox.paths, &package).unwrap();
        grant_permissions(
            &sandbox.paths,
            "org.quadra.example",
            &[Permission::LogsWrite],
        )
        .unwrap();
        let mut settings = BTreeMap::new();
        settings.insert("sound".to_owned(), "off".to_owned());
        save_settings(&sandbox.paths, "org.quadra.example", &settings).unwrap();
        fs::write(package.join("main.sh"), "#!/bin/sh\necho v2\n").unwrap();

        update(&sandbox.paths, "org.quadra.example", &package).unwrap();

        let grant = grant_for(&sandbox.paths, "org.quadra.example");
        assert_eq!(grant.granted, vec![Permission::LogsWrite]);
        assert_eq!(grant.settings.get("sound").map(String::as_str), Some("off"));
        assert!(
            fs::read_to_string(
                sandbox
                    .paths
                    .directory_of("org.quadra.example")
                    .join("main.sh")
            )
            .unwrap()
            .contains("v2")
        );
    }

    #[test]
    fn removing_an_extension_deletes_its_folder_and_grants() {
        let sandbox = Sandbox::new("remove");
        let package = sandbox.package("org.quadra.example", "");
        install(&sandbox.paths, &package).unwrap();
        set_enabled(&sandbox.paths, "org.quadra.example", true).unwrap();

        remove(&sandbox.paths, "org.quadra.example").unwrap();

        assert!(!sandbox.paths.directory_of("org.quadra.example").exists());
        assert!(
            !load_grants(&sandbox.paths)
                .extensions
                .contains_key("org.quadra.example")
        );
    }

    #[test]
    fn discovery_surfaces_malformed_manifests_without_loading_them() {
        let sandbox = Sandbox::new("discover");
        let package = sandbox.package("org.quadra.good", "");
        install(&sandbox.paths, &package).unwrap();
        let broken = sandbox.paths.directory_of("org.quadra.broken");
        fs::create_dir_all(&broken).unwrap();
        fs::write(broken.join(MANIFEST_FILE), "id = \"nope\"\n").unwrap();

        let discovery = discover(&sandbox.paths);

        assert_eq!(discovery.installed.len(), 1);
        assert_eq!(discovery.installed[0].manifest.id, "org.quadra.good");
        assert_eq!(discovery.broken.len(), 1);
        assert_eq!(discovery.broken[0].id, "org.quadra.broken");
    }

    #[test]
    fn a_package_needing_a_newer_quadra_is_refused() {
        let sandbox = Sandbox::new("compat");
        let package = sandbox.package("org.quadra.future", "min_quadra = \"99.0.0\"\n");

        let error = install(&sandbox.paths, &package).unwrap_err();

        assert!(format!("{error}").contains("99.0.0"));
        assert!(!sandbox.paths.directory_of("org.quadra.future").exists());
    }

    #[test]
    fn settings_come_from_the_manifest_defaults_until_changed() {
        let sandbox = Sandbox::new("settings");
        let package = sandbox.package(
            "org.quadra.settings",
            "[[settings]]\nkey = \"sound\"\nlabel = \"Sound\"\ndefault = \"on\"\n",
        );
        install(&sandbox.paths, &package).unwrap();
        let manifest = load_manifest(&sandbox.paths.directory_of("org.quadra.settings")).unwrap();
        let mut grant = grant_for(&sandbox.paths, &manifest.id);
        assert_eq!(
            settings_of(&manifest, &grant)
                .get("sound")
                .map(String::as_str),
            Some("on")
        );

        grant.settings.insert("sound".to_owned(), "off".to_owned());
        assert_eq!(
            settings_of(&manifest, &grant)
                .get("sound")
                .map(String::as_str),
            Some("off")
        );
    }

    #[test]
    fn permissions_can_be_granted_and_revoked() {
        let sandbox = Sandbox::new("grants");
        grant_permissions(&sandbox.paths, "org.quadra.example", &[Permission::AppRead]).unwrap();
        assert_eq!(
            grant_for(&sandbox.paths, "org.quadra.example").granted,
            vec![Permission::AppRead]
        );

        revoke_permissions(&sandbox.paths, "org.quadra.example").unwrap();
        assert!(
            grant_for(&sandbox.paths, "org.quadra.example")
                .granted
                .is_empty()
        );
    }

    #[test]
    fn an_update_must_carry_the_same_id() {
        let sandbox = Sandbox::new("wrong-update");
        let package = sandbox.package("org.quadra.example", "");
        install(&sandbox.paths, &package).unwrap();
        let other = sandbox.package("org.quadra.other", "");

        assert!(update(&sandbox.paths, "org.quadra.example", &other).is_err());
    }
}
