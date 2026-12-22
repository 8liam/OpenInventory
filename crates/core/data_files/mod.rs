//! The community-editable files under `data/`, and the rules they must follow. `build.rs` checks
//! them here and compiles them into the crate, so this code is not part of the crate itself.

pub mod attachments;
pub mod patterns;

use std::fmt::Display;

/// Problems found in one file, each with the path to the bad value.
#[derive(Default)]
pub struct Issues(Vec<String>);

impl Issues {
    pub fn add(&mut self, path: impl Display, message: impl Display) {
        self.0.push(format!("{path}: {message}"));
    }

    /// `value`, unless something is wrong with it. `subject` names the file in the error.
    pub fn check<T>(self, subject: impl Display, value: T) -> Result<T, DataFileError> {
        if self.0.is_empty() {
            return Ok(value);
        }
        Err(DataFileError::Invalid {
            subject: subject.to_string(),
            issues: self.0.join("; "),
        })
    }

    pub fn require_text(&mut self, path: impl Display, text: &str) {
        if text.is_empty() {
            self.add(path, "Too small: expected string to have >=1 characters");
        }
    }

    pub fn require_date(&mut self, path: impl Display, text: &str) {
        let is_date = text.len() == "YYYY-MM-DD".len()
            && text.bytes().enumerate().all(|(at, byte)| match at {
                4 | 7 => byte == b'-',
                _ => byte.is_ascii_digit(),
            });
        if !is_date {
            self.add(
                path,
                r"Invalid string: must match pattern /^\d{4}-\d{2}-\d{2}$/",
            );
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum DataFileError {
    #[error("Invalid {subject}: {issues}")]
    Invalid { subject: String, issues: String },
    #[error("Invalid {subject}: {source}")]
    Unreadable {
        subject: &'static str,
        source: serde_json::Error,
    },
}
