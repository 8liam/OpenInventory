use oi_ui::app::{Fonts, fonts};
use std::borrow::Cow;
use std::error::Error;
use std::path::PathBuf;

#[derive(Default)]
pub struct Options {
    pub out: PathBuf,
    pub references: Option<PathBuf>,
    pub names: bool,
    pub measure: bool,
    font_folder: Option<PathBuf>,
    only: Option<String>,
}

impl Options {
    pub fn parse(mut arguments: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut options = Self::default();
        while let Some(flag) = arguments.next() {
            match flag.as_str() {
                "--names" => options.names = true,
                "--measure" => options.measure = true,
                _ => {}
            }
            if options.names || options.measure {
                continue;
            }
            let value = arguments
                .next()
                .ok_or_else(|| format!("{flag} needs a value"))?;
            match flag.as_str() {
                "--out" => options.out = value.into(),
                "--references" => options.references = Some(value.into()),
                "--fonts" => options.font_folder = Some(value.into()),
                "--only" => options.only = Some(value),
                _ => return Err(format!("unknown option {flag}")),
            }
        }
        if options.names || options.measure || !options.out.as_os_str().is_empty() {
            Ok(options)
        } else {
            Err("--out <folder> is required".to_owned())
        }
    }

    pub fn wants(&self, state: &str) -> bool {
        self.only
            .as_ref()
            .is_none_or(|only| only.split(',').any(|name| name == state))
    }

    /// The app's own fonts, or the files in the folder.
    pub fn fonts(&self) -> Result<Fonts, Box<dyn Error>> {
        let Some(folder) = &self.font_folder else {
            return Ok(fonts());
        };
        let files = folder.read_dir()?.map(|entry| {
            let bytes = std::fs::read(entry?.path())?;
            Ok(Cow::Owned(bytes))
        });
        files.collect()
    }
}
