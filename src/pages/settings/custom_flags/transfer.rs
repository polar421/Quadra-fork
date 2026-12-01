use crate::backend::{self, fast_flag_catalog};
use crate::state::{AppState, FastFlagValue, FastFlags};
use iced::widget::text_editor;
use serde_json::Value;

pub const EXPORT_FILE_NAME: &str = "ClientAppSettings.json";

pub struct Imported {
    pub accepted: usize,
    pub ignored: usize,
    pub rejected: Vec<String>,
}

impl Imported {
    pub fn described(&self) -> String {
        let mut parts = vec![format!("{} flags were added", self.accepted)];
        if self.ignored > 0 {
            parts.push(format!(
                "{} of them are not on Roblox's allowlist for your client, so it ignores them",
                self.ignored
            ));
        }
        if !self.rejected.is_empty() {
            parts.push(format!(
                "{} were skipped because their names or values weren't usable: {}",
                self.rejected.len(),
                self.rejected.join(", ")
            ));
        }
        format!("{}.", parts.join("; "))
    }
}

pub fn parsed(json: &str) -> Result<(FastFlags, Imported), String> {
    let Value::Object(imported) = serde_json::from_str(json).map_err(|error| error.to_string())?
    else {
        return Err("The text isn't a JSON object of flags.".to_owned());
    };

    let mut flags = FastFlags::default();
    let mut report = Imported {
        accepted: 0,
        ignored: 0,
        rejected: Vec::new(),
    };
    for (raw_name, raw_value) in imported {
        let name = raw_name.trim();
        if fast_flag_catalog::validate_name(name).is_some() {
            report.rejected.push(raw_name);
            continue;
        }
        let Some(value) = FastFlagValue::from_json(&raw_value) else {
            report.rejected.push(raw_name);
            continue;
        };
        if fast_flag_catalog::validate_value(name, &value).is_some() {
            report.rejected.push(raw_name);
            continue;
        }
        if !backend::flag_support(name).is_functional() {
            report.ignored += 1;
        }
        flags = flags.with(name, Some(value));
        report.accepted += 1;
    }
    Ok((flags, report))
}

pub fn import_flags(state: &AppState, json: &str) -> Result<Imported, String> {
    let (imported, report) = parsed(json).inspect_err(|problem| {
        state.report_error(&format!("Couldn't import the flags: {problem}"));
    })?;
    let flags = imported
        .0
        .into_iter()
        .fold(state.fast_flags(), |flags, (name, value)| {
            flags.with(&name, Some(value))
        });
    state.set_fast_flags(flags);
    Ok(report)
}

pub fn export_dialog(state: &AppState) -> text_editor::Content {
    text_editor::Content::with_text(&state.fast_flags().as_json())
}

pub fn save_exported(state: &AppState, path: &std::path::Path, json: &str) {
    if let Err(error) = std::fs::write(path, json) {
        state.report_error(&format!("Couldn't save to {}: {error}", path.display()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_typed_flags_and_skips_the_rest() {
        let (flags, report) = parsed(
            r#"{"AFlag": true, "DFIntNumber": "7", "FFlagWrongType": "yes", "Bad Name": true, "Empty": null}"#,
        )
        .unwrap();

        assert_eq!(report.accepted, 2);
        assert_eq!(report.rejected, ["Bad Name", "Empty", "FFlagWrongType"]);
        assert_eq!(flags.get("AFlag"), Some(FastFlagValue::Toggle(true)));
        assert_eq!(flags.get("DFIntNumber"), Some(FastFlagValue::Number(7)));
    }

    #[test]
    fn rejects_text_that_is_not_an_object() {
        assert!(parsed("[1]").is_err());
        assert!(parsed("nope").is_err());
    }
}
