use super::units::{self, Kind};
use super::versions;
use crate::utils::create_parent_directory;
use anyhow::{Context, anyhow};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

const MANIFEST_NAME: &str = "quadra-collection.json";
const UNITS_DIRECTORY: &str = "mods";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Collection {
    pub name: String,
    pub created_at: u64,
    #[serde(default)]
    pub units: Vec<CollectionUnit>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionUnit {
    pub name: String,
    pub enabled: bool,
}

pub fn export(directory: &Path, destination: &Path, name: &str) -> anyhow::Result<Collection> {
    let units = units::scan(directory).context("Couldn't read the modifications folder")?;
    let collection = Collection {
        name: name.to_owned(),
        created_at: units::now(),
        units: units
            .iter()
            .map(|unit| CollectionUnit {
                name: unit.name.clone(),
                enabled: unit.enabled,
            })
            .collect(),
    };

    let file = File::create(destination)
        .with_context(|| format!("Couldn't create {}", destination.display()))?;
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    writer
        .start_file(MANIFEST_NAME, options)
        .context("Couldn't start the collection manifest")?;
    writer.write_all(&serde_json::to_vec_pretty(&collection)?)?;
    writer
        .start_file(format!("{UNITS_DIRECTORY}/"), options)
        .context("Couldn't start the collection folder")?;

    for unit in &units {
        let root = units::path_of(directory, &unit.name).context("A mod disappeared")?;
        for file in &unit.files {
            let relative = match unit.kind {
                Kind::File => PathBuf::from(&unit.name),
                Kind::Folder => file
                    .strip_prefix(&root)
                    .map(|relative| Path::new(&unit.name).join(relative))
                    .unwrap_or_else(|_| PathBuf::from(&unit.name)),
            };
            let entry = format!("{UNITS_DIRECTORY}/{}", relative.to_string_lossy());
            writer
                .start_file(entry, options)
                .context("Couldn't add a mod file to the collection")?;
            let mut contents = Vec::new();
            File::open(file)?.read_to_end(&mut contents)?;
            writer.write_all(&contents)?;
        }
    }

    writer.finish().context("Couldn't finish the collection")?;
    Ok(collection)
}

pub fn import(directory: &Path, source: &Path) -> anyhow::Result<Collection> {
    let mut archive = ZipArchive::new(
        File::open(source).with_context(|| format!("Couldn't open {}", source.display()))?,
    )
    .context("That file isn't a collection Quadra can read")?;
    let collection = read_manifest(&mut archive)?;
    fs::create_dir_all(directory).context("Couldn't make the modifications folder")?;

    for unit in &collection.units {
        let name = safe_name(&unit.name)?;
        versions::archive_current(directory, &name)?;
        let target = directory.join(&name);
        if let Some(existing) = units::path_of(directory, &name) {
            remove(&existing)?;
        }
        let prefix = format!("{UNITS_DIRECTORY}/{name}/");
        let single_file = format!("{UNITS_DIRECTORY}/{name}");
        let mut restored = false;

        for position in 0..archive.len() {
            let mut entry = archive.by_index(position)?;
            let Some(path) = entry.enclosed_name() else {
                continue;
            };
            let path = path.to_path_buf();
            if path.is_dir() {
                continue;
            }
            if path.to_string_lossy() == single_file {
                let mut contents = Vec::new();
                entry.read_to_end(&mut contents)?;
                create_parent_directory(&target)?;
                fs::write(&target, contents)?;
                restored = true;
                continue;
            }
            let Some(relative) = path
                .strip_prefix(&prefix)
                .ok()
                .filter(|relative| !relative.as_os_str().is_empty())
            else {
                continue;
            };
            let destination = target.join(relative);
            create_parent_directory(&destination)?;
            let mut contents = Vec::new();
            entry.read_to_end(&mut contents)?;
            fs::write(&destination, contents)?;
            restored = true;
        }

        if restored {
            if !unit.enabled {
                let _ = units::set_enabled(directory, &name, false);
            }
        } else {
            let _ = fs::remove_dir_all(&target);
            let _ = fs::remove_file(&target);
        }
    }

    Ok(collection)
}

fn read_manifest(archive: &mut ZipArchive<File>) -> anyhow::Result<Collection> {
    let mut manifest = String::new();
    archive
        .by_name(MANIFEST_NAME)
        .context("That collection has no manifest, so Quadra can't tell which mods it holds")?
        .read_to_string(&mut manifest)?;
    serde_json::from_str(&manifest).context("That collection's manifest can't be read")
}

fn safe_name(name: &str) -> anyhow::Result<String> {
    let looks_safe = !name.trim().is_empty()
        && name == name.trim()
        && !name.starts_with('.')
        && !name.contains(['/', '\\']);
    if !looks_safe {
        return Err(anyhow!(
            "A collection holds a mod with an unusable name: {name}"
        ));
    }
    if units::is_ignored(name) {
        return Err(anyhow!(
            "A collection holds a mod with a reserved name: {name}"
        ));
    }
    Ok(name.to_owned())
}

fn remove(path: &Path) -> io::Result<()> {
    match path.is_dir() {
        true => fs::remove_dir_all(path),
        false => fs::remove_file(path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Sandbox(PathBuf);

    impl Sandbox {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir()
                .join(format!("quadra-collections-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("mods/My Pack/sounds")).unwrap();
            fs::write(root.join("mods/My Pack/sounds/ouch.ogg"), "mod").unwrap();
            fs::create_dir_all(root.join("mods/Other Pack")).unwrap();
            fs::write(root.join("mods/Other Pack/single.txt"), "other").unwrap();
            Self(root)
        }

        fn mods(&self) -> PathBuf {
            self.0.join("mods")
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_collection_round_trips_through_a_zip() {
        let source = Sandbox::new("source");
        let archive = source.0.join("collection.zip");
        let exported = export(&source.mods(), &archive, "My pack").unwrap();

        let target = Sandbox::new("target");
        fs::remove_dir_all(target.mods()).unwrap();
        let imported = import(&target.mods(), &archive).unwrap();

        assert_eq!(exported, imported);
        assert_eq!(
            fs::read_to_string(target.mods().join("My Pack/sounds/ouch.ogg")).unwrap(),
            "mod"
        );
        assert_eq!(
            fs::read_to_string(target.mods().join("Other Pack/single.txt")).unwrap(),
            "other"
        );
    }

    #[test]
    fn a_disabled_mod_stays_disabled_after_the_trip() {
        let source = Sandbox::new("disabled-source");
        units::set_enabled(&source.mods(), "Other Pack", false).unwrap();
        let archive = source.0.join("collection.zip");
        export(&source.mods(), &archive, "My pack").unwrap();

        let target = Sandbox::new("disabled-target");
        fs::remove_dir_all(target.mods()).unwrap();
        let collection = import(&target.mods(), &archive).unwrap();

        assert!(
            collection
                .units
                .iter()
                .any(|unit| unit.name == "Other Pack" && !unit.enabled)
        );
        assert!(target.mods().join("Other Pack.disabled").is_dir());
    }

    #[test]
    fn importing_replaces_a_mod_but_keeps_a_version() {
        let source = Sandbox::new("replace-source");
        let archive = source.0.join("collection.zip");
        export(&source.mods(), &archive, "My pack").unwrap();

        let target = Sandbox::new("replace-target");
        fs::write(target.mods().join("My Pack/sounds/ouch.ogg"), "old").unwrap();
        import(&target.mods(), &archive).unwrap();

        assert_eq!(
            fs::read_to_string(target.mods().join("My Pack/sounds/ouch.ogg")).unwrap(),
            "mod"
        );
        assert!(
            versions::list(&target.mods())
                .iter()
                .any(|version| version.unit == "My Pack")
        );
    }

    #[test]
    fn a_single_file_mod_survives_the_trip() {
        let source = Sandbox::new("file-source");
        fs::write(source.mods().join("ouch.ogg"), "sound").unwrap();
        let archive = source.0.join("collection.zip");
        export(&source.mods(), &archive, "Sounds").unwrap();

        let target = Sandbox::new("file-target");
        fs::remove_dir_all(target.mods()).unwrap();
        import(&target.mods(), &archive).unwrap();

        assert_eq!(
            fs::read_to_string(target.mods().join("ouch.ogg")).unwrap(),
            "sound"
        );
    }

    #[test]
    fn a_zip_without_a_manifest_is_refused() {
        let sandbox = Sandbox::new("no-manifest");
        let archive = sandbox.0.join("empty.zip");
        let file = File::create(&archive).unwrap();
        ZipWriter::new(file).finish().unwrap();

        assert!(import(&sandbox.0.join("moved"), &archive).is_err());
    }
}
