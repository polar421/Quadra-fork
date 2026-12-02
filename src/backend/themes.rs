use crate::components::imported_theme::{ImportedTheme, parse_theme};
use crate::state::{AppState, ImportedThemes};
use crate::utils::config_directory;
use anyhow::{Context, anyhow};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const THEME_EXTENSION: &str = "css";
const LONGEST_THEME_FILE_STEM: usize = 64;

pub fn folder() -> PathBuf {
    config_directory().join("quadra").join("themes")
}

pub fn load(state: &AppState) {
    let themes = theme_files()
        .into_iter()
        .filter_map(|file| match read_theme(&file) {
            Ok(theme) => {
                for problem in &theme.problems {
                    eprintln!("Theme {} skipped {problem}", file.display());
                }
                Some(theme)
            }
            Err(error) => {
                eprintln!("Couldn't use the theme {}: {error:#}", file.display());
                None
            }
        })
        .collect();
    state.set_imported_themes(ImportedThemes(Rc::new(themes)));
}

pub fn import(state: &AppState, file: &Path) -> anyhow::Result<()> {
    let theme = read_theme(file)?;
    let file_name = file.file_name().context("The theme file has no name")?;
    fs::create_dir_all(folder()).context("Couldn't make Quadra's themes folder")?;
    fs::copy(file, folder().join(file_name)).context("Couldn't copy the theme")?;
    load(state);
    state.set_imported_theme(theme.name);
    Ok(())
}

pub fn save(state: &AppState, name: &str, css: &str) -> anyhow::Result<()> {
    let file = write_theme(&folder(), name, css)?;
    let theme = read_theme(&file)?;
    load(state);
    state.set_imported_theme(theme.name);
    Ok(())
}

fn write_theme(directory: &Path, name: &str, css: &str) -> anyhow::Result<PathBuf> {
    let theme = parse_theme(name, css).map_err(|problem| anyhow!(problem))?;
    if !theme.problems.is_empty() {
        return Err(anyhow!(theme.problems.join("; ")));
    }
    fs::create_dir_all(directory).context("Couldn't make Quadra's themes folder")?;
    let file = existing_file_in(directory, &theme.name)
        .unwrap_or_else(|| new_file_in(directory, &theme.name));
    let temporary = file.with_extension("css.tmp");
    fs::write(&temporary, css)
        .with_context(|| format!("Couldn't write {}", temporary.display()))?;
    fs::rename(&temporary, &file)
        .with_context(|| format!("Couldn't replace {}", file.display()))?;
    Ok(file)
}

pub fn export(path: &Path, css: &str) -> anyhow::Result<()> {
    fs::write(path, css).with_context(|| format!("Couldn't write {}", path.display()))
}

pub fn file_stem(name: &str) -> String {
    let stem: String = name
        .trim()
        .chars()
        .filter_map(|character| {
            if character.is_alphanumeric() {
                Some(character.to_lowercase().next().unwrap_or(character))
            } else if matches!(character, '-' | '_') {
                Some(character)
            } else if character.is_whitespace() {
                Some('-')
            } else {
                None
            }
        })
        .take(LONGEST_THEME_FILE_STEM)
        .collect();
    let stem = stem.trim_matches('-').to_owned();
    if stem.is_empty() {
        "custom-theme".to_owned()
    } else {
        stem
    }
}

fn existing_file_in(directory: &Path, name: &str) -> Option<PathBuf> {
    theme_files_in(directory)
        .into_iter()
        .find(|file| read_theme(file).is_ok_and(|theme| theme.name == name))
}

fn new_file_in(directory: &Path, name: &str) -> PathBuf {
    let stem = file_stem(name);
    let mut candidate = directory.join(format!("{stem}.{THEME_EXTENSION}"));
    let mut suffix = 2;
    while candidate.exists() {
        candidate = directory.join(format!("{stem}-{suffix}.{THEME_EXTENSION}"));
        suffix += 1;
    }
    candidate
}

pub fn remove(state: &AppState, name: &str) -> anyhow::Result<()> {
    let file = theme_files()
        .into_iter()
        .find(|file| read_theme(file).is_ok_and(|theme| theme.name == name))
        .with_context(|| format!("Couldn't find the file for the theme {name}"))?;
    fs::remove_file(&file).with_context(|| format!("Couldn't remove {}", file.display()))?;
    if state.imported_theme() == name {
        state.set_imported_theme("");
    }
    load(state);
    Ok(())
}

fn theme_files() -> Vec<PathBuf> {
    theme_files_in(&folder())
}

fn theme_files_in(directory: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == THEME_EXTENSION)
        })
        .collect();
    files.sort();
    files
}

fn read_theme(file: &Path) -> anyhow::Result<ImportedTheme> {
    let css =
        fs::read_to_string(file).with_context(|| format!("Couldn't read {}", file.display()))?;
    let file_name = file
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    parse_theme(&file_name, &css).map_err(|problem| anyhow!(problem))
}

#[cfg(test)]
mod tests {
    use super::{file_stem, write_theme};
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_folder() -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("quadra-theme-test-{stamp}"))
    }

    #[test]
    fn theme_files_get_readable_names() {
        assert_eq!(file_stem("Midnight Bloom"), "midnight-bloom");
        assert_eq!(file_stem("  ////  "), "custom-theme");
        assert_eq!(file_stem("Café Noir"), "café-noir");
        assert!(file_stem(&"a".repeat(200)).len() <= 64);
    }

    #[test]
    fn saving_a_name_again_reuses_its_file_and_new_names_get_new_files() {
        let folder = temporary_folder();
        let first = write_theme(
            &folder,
            "Midnight",
            ":root { --name: \"Midnight\"; --window: #101010; }",
        )
        .unwrap();
        assert_eq!(first, folder.join("midnight.css"));
        let replaced = write_theme(
            &folder,
            "Midnight",
            ":root { --name: \"Midnight\"; --window: #202020; }",
        )
        .unwrap();
        assert_eq!(replaced, first);
        assert!(fs::read_to_string(&replaced).unwrap().contains("#202020"));
        let second = write_theme(
            &folder,
            "Morning",
            ":root { --name: \"Morning\"; --window: #f0f0f0; }",
        )
        .unwrap();
        assert_eq!(second, folder.join("morning.css"));
        assert_ne!(second, replaced);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn saving_invalid_css_changes_nothing() {
        let folder = temporary_folder();
        assert!(write_theme(&folder, "Broken", ":root { --window: nope; }").is_err());
        assert!(!folder.exists());
    }
}
