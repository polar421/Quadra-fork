use std::fs;
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::settings::settings_directory;

const NOTES_FILE: &str = "overlay-notes.txt";
const RECOVERY_FILE: &str = "overlay-notes.txt.bak";
const SAVED_AT_FILE: &str = "overlay-notes.saved-at";

pub struct Notes {
    pub text: String,
    pub saved_at: Option<SystemTime>,
    unsaved_generation: u64,
}

impl Notes {
    pub fn load() -> Self {
        let directory = settings_directory();
        let path = directory.join(NOTES_FILE);
        let backup = directory.join(RECOVERY_FILE);
        let text = fs::read_to_string(&path)
            .or_else(|_| fs::read_to_string(&backup))
            .unwrap_or_default();
        let saved_at = fs::read_to_string(directory.join(SAVED_AT_FILE))
            .ok()
            .and_then(|seconds| seconds.trim().parse::<u64>().ok())
            .map(|seconds| UNIX_EPOCH + std::time::Duration::from_secs(seconds));
        Self {
            text,
            saved_at,
            unsaved_generation: 0,
        }
    }

    pub fn saved_label(&self) -> String {
        match self.saved_at {
            Some(time) => format!("Saved at {}", clock_time(time)),
            None => "Not saved yet".to_owned(),
        }
    }

    pub fn edit(&mut self, text: String) -> u64 {
        if text != self.text {
            self.text = text;
            self.unsaved_generation += 1;
        }
        self.unsaved_generation
    }

    pub fn generation(&self) -> u64 {
        self.unsaved_generation
    }

    pub fn clear(&mut self) -> u64 {
        self.edit(String::new())
    }

    pub fn save(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let directory = settings_directory();
        fs::create_dir_all(&directory)?;
        let path = directory.join(NOTES_FILE);
        let temporary = directory.join("overlay-notes.txt.partial");
        {
            let mut file = fs::File::create(&temporary)?;
            file.write_all(self.text.as_bytes())?;
            file.sync_all()?;
        }
        if path.exists() {
            let _ = fs::copy(&path, directory.join(RECOVERY_FILE));
        }
        fs::rename(&temporary, &path)?;
        self.saved_at = Some(SystemTime::now());
        if let Ok(seconds) = self.saved_at.unwrap().duration_since(UNIX_EPOCH) {
            let _ = fs::write(directory.join(SAVED_AT_FILE), seconds.as_secs().to_string());
        }
        Ok(())
    }
}

fn clock_time(time: SystemTime) -> String {
    let seconds = time
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
        % 86_400;
    let local_offset = 0;
    let seconds = (seconds + local_offset) % 86_400;
    format!("{:02}:{:02}", seconds / 3600, (seconds % 3600) / 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editing_advances_the_generation_and_clearing_empties_the_notes() {
        let mut notes = Notes {
            text: "first".to_owned(),
            saved_at: None,
            unsaved_generation: 0,
        };
        let generation = notes.edit("second".to_owned());
        assert_eq!(generation, 1);
        assert_eq!(notes.edit("second".to_owned()), 1);
        notes.clear();
        assert!(notes.text.is_empty());
        assert_eq!(notes.generation(), 2);
    }
}
