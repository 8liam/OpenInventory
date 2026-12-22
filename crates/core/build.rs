//! Checks the community data under `data/` and compiles it into the crate as static tables. A bad
//! file fails the build with the file named.

#[path = "data_files/mod.rs"]
mod data_files;

use std::error::Error;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs};

use data_files::attachments::{AttachmentsFile, parse_attachments};
use data_files::patterns::{PatternFile, Phase, parse_pattern_file};

const DATA_DIR: &str = "../../data";

fn main() -> Result<(), Box<dyn Error>> {
    let data = Path::new(DATA_DIR);
    let patterns = data.join("patterns");
    let attachments = data.join("attachments.json");
    for watched in [&patterns, &attachments, &PathBuf::from("data_files")] {
        println!("cargo::rerun-if-changed={}", watched.display());
    }
    let mut files = Vec::new();
    for path in json_files(&patterns)? {
        let file = parse_pattern_file(&fs::read_to_string(&path)?)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        let expected = patterns.join(file.expected_path());
        if path != expected {
            return Err(format!("{} belongs at {}", path.display(), expected.display()).into());
        }
        files.push(file);
    }
    let out = PathBuf::from(env::var("OUT_DIR")?);
    fs::write(out.join("patterns.rs"), pattern_tables(&files)?)?;
    let attachments = parse_attachments(&fs::read_to_string(&attachments)?)?;
    fs::write(
        out.join("attachments.rs"),
        notable_attachments(&attachments)?,
    )?;
    Ok(())
}

/// Every JSON file under `dir`, in path order.
fn json_files(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            found.extend(json_files(&path)?);
        } else if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

// `{:?}` writes strings, options of strings and number lists as valid Rust.
fn pattern_tables(files: &[PatternFile]) -> Result<String, std::fmt::Error> {
    let mut tables = String::new();
    let mut phase_tables = String::new();
    for PatternFile {
        weapon,
        finish,
        groups,
        phases,
        ..
    } in files
    {
        if let Some(groups) = groups {
            write!(
                tables,
                "PatternTable {{ weapon: {weapon:?}, finish: {finish:?}, groups: &["
            )?;
            for group in groups {
                let kits = group
                    .paint_indexes
                    .as_ref()
                    .map_or_else(|| "None".to_owned(), |kits| format!("Some(&{kits:?})"));
                let label = &group.label;
                write!(
                    tables,
                    "PatternGroup {{ label: {label:?}, paint_indexes: {kits}, tiers: &["
                )?;
                for tier in &group.tiers {
                    let (label, seeds) = (&tier.label, &tier.seeds);
                    write!(
                        tables,
                        "PatternTier {{ label: {label:?}, seeds: &{seeds:?} }},"
                    )?;
                }
                tables.push_str("] },");
            }
            tables.push_str("] },\n");
        }
        if let Some(phases) = phases {
            let count = phases.tier_count;
            write!(
                phase_tables,
                "PhaseTable {{ weapon: {weapon:?}, finish: {finish:?}, tier_count: {count}, phases: &["
            )?;
            for Phase {
                paint_index,
                label,
                tier,
            } in &phases.entries
            {
                write!(
                    phase_tables,
                    "PhaseEntry {{ paint_index: {paint_index}, label: {label:?}, tier: {tier} }},"
                )?;
            }
            phase_tables.push_str("] },\n");
        }
    }
    Ok(format!(
        "/// Seed tiers per weapon and finish, from `data/patterns/`.\n\
         pub static PATTERN_TABLES: &[PatternTable] = &[\n{tables}];\n\
         /// Phase tiers per weapon and finish, from `data/patterns/`.\n\
         pub static PHASE_TABLES: &[PhaseTable] = &[\n{phase_tables}];\n"
    ))
}

fn notable_attachments(file: &AttachmentsFile) -> Result<String, std::fmt::Error> {
    let mut entries = String::new();
    for entry in &file.entries {
        let (name, kind) = (entry.name.to_lowercase(), entry.kind);
        writeln!(
            entries,
            "NotableAttachment {{ name: {name:?}, kind: AttachmentKind::{kind:?} }},"
        )?;
    }
    Ok(format!(
        "/// From `data/attachments.json`.\n\
         pub static NOTABLE_ATTACHMENTS: &[NotableAttachment] = &[\n{entries}];\n"
    ))
}
