use crate::state::BackgroundProfiles;
use anyhow::{Context, ensure};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
struct BackgroundProfileFile {
    version: u32,
    #[serde(default)]
    profiles: BackgroundProfiles,
}

pub fn export(path: &Path, profiles: &BackgroundProfiles) -> anyhow::Result<()> {
    let file = BackgroundProfileFile {
        version: FORMAT_VERSION,
        profiles: profiles.clone(),
    };
    let contents = serde_json::to_string_pretty(&file)?;
    fs::write(path, contents)
        .with_context(|| format!("couldn't write background presets to {}", path.display()))
}

pub fn import(path: &Path) -> anyhow::Result<BackgroundProfiles> {
    let contents =
        fs::read_to_string(path).with_context(|| format!("couldn't read {}", path.display()))?;
    let file: BackgroundProfileFile = serde_json::from_str(&contents)
        .with_context(|| format!("{} is not a Quadra background preset file", path.display()))?;
    ensure!(
        file.version == FORMAT_VERSION,
        "{} uses background preset format {}, but this Quadra reads format {}",
        path.display(),
        file.version,
        FORMAT_VERSION
    );
    Ok(file.profiles.clamped())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{BackgroundAnimation, BackgroundProfile};

    #[test]
    fn exports_and_imports_profiles() {
        let directory =
            std::env::temp_dir().join(format!("quadra-background-presets-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("presets.json");

        let mut profiles = BackgroundProfiles::default();
        let mut profile = BackgroundProfile::new("Blue Warp", BackgroundAnimation::Warp);
        profile.colors = vec!["#4c6fff".to_owned()];
        profiles.add(profile);

        export(&path, &profiles).unwrap();
        let imported = import(&path).unwrap();
        assert_eq!(imported, profiles);

        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn refuses_unknown_versions() {
        let directory = std::env::temp_dir().join(format!(
            "quadra-background-presets-version-{}",
            std::process::id()
        ));
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("presets.json");
        fs::write(&path, r#"{"version":99,"profiles":[]}"#).unwrap();

        assert!(import(&path).is_err());

        let _ = fs::remove_dir_all(directory);
    }
}
