use crate::compare::compare;
use image::RgbaImage;
use std::error::Error;
use std::fmt::Write as _;
use std::fs::{create_dir_all, write};
use std::path::{Path, PathBuf};

const COMPARED: &str = "compared";
const REPORT: &str = "report.md";

/// How the pictures differ from their references. Without references it stays empty.
pub struct Report<'a> {
    out: PathBuf,
    references: Option<&'a Path>,
    rows: Vec<(String, f64)>,
    missing: Vec<String>,
}

impl<'a> Report<'a> {
    pub fn new(out: &Path, references: Option<&'a Path>) -> std::io::Result<Self> {
        if references.is_some() {
            create_dir_all(out.join(COMPARED))?;
        }
        Ok(Self {
            out: out.to_owned(),
            references,
            rows: Vec::new(),
            missing: Vec::new(),
        })
    }

    pub fn add(&mut self, name: String, picture: &RgbaImage) -> Result<(), Box<dyn Error>> {
        let Some(references) = self.references else {
            return Ok(());
        };
        let file = references.join(format!("{name}.webp"));
        if !file.exists() {
            self.missing.push(name);
            return Ok(());
        }
        let reference = image::open(file)?.to_rgba8();
        let result = compare(&reference, picture);
        let sheet = self.out.join(COMPARED).join(format!("{name}.png"));
        result.sheet.save(sheet)?;
        self.rows.push((name, result.percent));
        Ok(())
    }

    /// Writes the report, the largest difference first. A state without a reference is an error,
    /// since its name is probably misspelt.
    pub fn finish(mut self) -> Result<(), Box<dyn Error>> {
        if self.references.is_none() {
            return Ok(());
        }
        self.rows
            .sort_by(|(_, one), (_, other)| other.total_cmp(one));
        let mut table = "| Picture | Pixels that differ |\n| --- | ---: |\n".to_owned();
        for (name, percent) in &self.rows {
            writeln!(table, "| {name} | {percent:.2}% |")?;
        }
        write(self.out.join(REPORT), table)?;
        if self.missing.is_empty() {
            Ok(())
        } else {
            Err(format!("no reference for {}", self.missing.join(", ")).into())
        }
    }
}
