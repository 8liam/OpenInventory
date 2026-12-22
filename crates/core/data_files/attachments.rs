use serde::Deserialize;

use super::{DataFileError, Issues};

const SUBJECT: &str = "attachments data";

/// Stickers and charms that make a craft or an item notable. Edited in `data/attachments.json`.
#[derive(Debug, Deserialize)]
pub struct AttachmentsFile {
    retrieved: String,
    #[serde(default)]
    notes: Vec<String>,
    pub entries: Vec<AttachmentEntry>,
}

#[derive(Debug, Deserialize)]
pub struct AttachmentEntry {
    /// An attachment matches when its name contains this, ignoring case.
    pub name: String,
    pub kind: AttachmentKind,
    note: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AttachmentKind {
    Sticker,
    Charm,
}

pub fn parse_attachments(json: &str) -> Result<AttachmentsFile, DataFileError> {
    let file: AttachmentsFile =
        serde_json::from_str(json).map_err(|source| DataFileError::Unreadable {
            subject: SUBJECT,
            source,
        })?;
    let mut issues = Issues::default();
    issues.require_date("retrieved", &file.retrieved);
    for (at, note) in file.notes.iter().enumerate() {
        issues.require_text(format_args!("notes.{at}"), note);
    }
    for (at, entry) in file.entries.iter().enumerate() {
        issues.require_text(format_args!("entries.{at}.name"), &entry.name);
        if let Some(note) = &entry.note {
            issues.require_text(format_args!("entries.{at}.note"), note);
        }
    }
    issues.check(SUBJECT, file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bad_entry_is_named_by_its_path() {
        let bad = r#"{"retrieved":"2026-1-1","entries":[{"name":"","kind":"charm"}]}"#;
        assert_eq!(
            parse_attachments(bad).unwrap_err().to_string(),
            r"Invalid attachments data: retrieved: Invalid string: must match pattern /^\d{4}-\d{2}-\d{2}$/; entries.0.name: Too small: expected string to have >=1 characters"
        );
        let unknown = r#"{"retrieved":"2026-01-01","entries":[{"name":"x","kind":"patch"}]}"#;
        assert!(parse_attachments(unknown).is_err());
    }
}
