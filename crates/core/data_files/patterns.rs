use std::collections::HashSet;

use serde::Deserialize;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use super::{DataFileError, Issues};

/// Paint seeds run 0-1000 in CS2 (a few finishes use 0).
const MAX_SEED: u32 = 1000;
const SLUG_SEPARATOR: &str = "-";
const TOO_FEW_ITEMS: &str = "Too small: expected array to have >=1 items";
const RANK_TOO_SMALL: &str = "Too small: expected number to be >=1";

/// One weapon + finish. The file lives at `data/patterns/<weapon>/<finish>.json` (lowercase,
/// dashes) and holds seed tiers (`groups`), Doppler-style phases (`phases`), or both.
#[derive(Debug, Deserialize)]
pub struct PatternFile {
    /// As in the catalog name "★ Karambit | Fade": the weapon is "Karambit".
    pub weapon: String,
    /// The finish is "Fade".
    pub finish: String,
    /// When the sources were last checked, `YYYY-MM-DD`.
    retrieved: String,
    sources: Vec<String>,
    /// Human notes on how the tiers were chosen.
    #[serde(default)]
    notes: Vec<String>,
    pub phases: Option<Phases>,
    pub groups: Option<Vec<Group>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Phases {
    pub tier_count: u32,
    pub entries: Vec<Phase>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Phase {
    pub paint_index: u32,
    pub label: String,
    pub tier: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub label: String,
    /// Where this group's tiers came from.
    source: Option<String>,
    /// When set, the group only applies to these paint kits (Doppler and Gamma Doppler phases).
    pub paint_indexes: Option<Vec<u32>>,
    /// `tiers[0]` is T1, the most valuable.
    pub tiers: Vec<Tier>,
}

#[derive(Debug, Deserialize)]
pub struct Tier {
    /// Overrides the group's label for seeds in this tier (e.g. "Sapphire").
    pub label: Option<String>,
    pub seeds: Vec<u32>,
}

/// Reads one data file. A bad one fails with its weapon and finish, and the path to each problem.
pub fn parse_pattern_file(json: &str) -> Result<PatternFile, DataFileError> {
    let file: PatternFile =
        serde_json::from_str(json).map_err(|source| DataFileError::Unreadable {
            subject: "pattern data",
            source,
        })?;
    let mut issues = Issues::default();
    issues.require_text("weapon", &file.weapon);
    issues.require_text("finish", &file.finish);
    issues.require_date("retrieved", &file.retrieved);
    if file.sources.is_empty() {
        issues.add("sources", TOO_FEW_ITEMS);
    }
    for (name, texts) in [("sources", &file.sources), ("notes", &file.notes)] {
        for (at, text) in texts.iter().enumerate() {
            issues.require_text(format_args!("{name}.{at}"), text);
        }
    }
    if let Some(phases) = &file.phases {
        check_phases(&mut issues, phases);
    }
    let groups = file.groups.as_deref().unwrap_or_default();
    for (at, group) in groups.iter().enumerate() {
        check_group(&mut issues, &format!("groups.{at}"), group);
    }
    if file.phases.is_none() && groups.is_empty() {
        issues.add("file", "a pattern file needs `groups`, `phases`, or both");
    }
    let subject = format!("pattern data for {} | {}", file.weapon, file.finish);
    issues.check(subject, file)
}

fn check_phases(issues: &mut Issues, phases: &Phases) {
    let count = phases.tier_count;
    if count == 0 {
        issues.add("phases.tierCount", RANK_TOO_SMALL);
    }
    let mut seen = HashSet::new();
    for (
        at,
        Phase {
            paint_index,
            label,
            tier,
        },
    ) in phases.entries.iter().enumerate()
    {
        issues.require_text(format_args!("phases.entries.{at}.label"), label);
        if *tier == 0 {
            issues.add(format_args!("phases.entries.{at}.tier"), RANK_TOO_SMALL);
        }
        if *tier > count {
            let message = format!("phase \"{label}\" has tier {tier}, above tierCount {count}");
            issues.add("phases", message);
        }
        if !seen.insert(paint_index) {
            issues.add(
                "phases",
                format_args!("paintIndex {paint_index} is listed twice"),
            );
        }
    }
}

fn check_group(issues: &mut Issues, path: &str, group: &Group) {
    let label = &group.label;
    issues.require_text(format_args!("{path}.label"), label);
    if let Some(source) = &group.source {
        issues.require_text(format_args!("{path}.source"), source);
    }
    if group.tiers.is_empty() {
        issues.add(format_args!("{path}.tiers"), TOO_FEW_ITEMS);
    }
    let mut seen = HashSet::new();
    for (at, tier) in group.tiers.iter().enumerate() {
        if let Some(label) = &tier.label {
            issues.require_text(format_args!("{path}.tiers.{at}.label"), label);
        }
        for (seed_at, seed) in tier.seeds.iter().enumerate() {
            if *seed > MAX_SEED {
                issues.add(
                    format_args!("{path}.tiers.{at}.seeds.{seed_at}"),
                    format_args!("Too big: expected number to be <={MAX_SEED}"),
                );
            }
            if !seen.insert(seed) {
                let number = at + 1;
                issues.add(path, format_args!(
                    "seed {seed} is listed more than once in \"{label}\" (second time in tier {number})"
                ));
            }
        }
    }
}

/// "Case Hardened" becomes "case-hardened"; used for the data file's path.
fn slugify(name: &str) -> String {
    let plain: String = name
        .nfd()
        .filter(|character| !is_combining_mark(*character))
        .collect();
    plain
        .to_lowercase()
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(SLUG_SEPARATOR)
}

impl PatternFile {
    /// Where the file belongs, relative to `data/patterns/`.
    pub fn expected_path(&self) -> String {
        format!("{}/{}.json", slugify(&self.weapon), slugify(&self.finish))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    /// The error for an otherwise valid file with `changes` applied; `null` removes a field.
    fn error(changes: Value) -> String {
        let mut file = json!({
            "weapon": "AK-47",
            "finish": "Case Hardened",
            "retrieved": "2026-01-01",
            "sources": ["https://example.com"],
            "groups": [{ "label": "Blue gem", "tiers": [{ "seeds": [1, 2] }] }],
        });
        let fields = file.as_object_mut().unwrap();
        for (name, value) in changes.as_object().unwrap() {
            fields.insert(name.clone(), value.clone());
        }
        parse_pattern_file(&file.to_string())
            .unwrap_err()
            .to_string()
    }

    #[test]
    fn a_duplicate_seed_inside_a_group_names_the_group() {
        let groups =
            json!([{ "label": "Blue gem", "tiers": [{ "seeds": [1, 2] }, { "seeds": [2] }] }]);
        assert_eq!(
            error(json!({ "groups": groups })),
            "Invalid pattern data for AK-47 | Case Hardened: groups.0: seed 2 is listed more than once in \"Blue gem\" (second time in tier 2)"
        );
    }

    #[test]
    fn a_phase_above_the_tier_count_or_listed_twice_is_rejected() {
        let entry = |tier| json!({ "paintIndex": 1, "label": "Ruby", "tier": tier });
        let phases = json!({ "tierCount": 1, "entries": [entry(2), entry(1)] });
        assert_eq!(
            error(json!({ "phases": phases })),
            "Invalid pattern data for AK-47 | Case Hardened: phases: phase \"Ruby\" has tier 2, above tierCount 1; phases: paintIndex 1 is listed twice"
        );
    }

    #[test]
    fn a_file_with_neither_groups_nor_phases_is_rejected() {
        for groups in [json!(null), json!([])] {
            let message = error(json!({ "groups": groups }));
            assert!(message.ends_with("a pattern file needs `groups`, `phases`, or both"));
        }
    }

    #[test]
    fn out_of_range_values_are_named_by_their_path() {
        let groups = json!([{ "label": "", "tiers": [{ "seeds": [1001] }] }]);
        assert_eq!(
            error(json!({ "retrieved": "x", "sources": [], "groups": groups })),
            r"Invalid pattern data for AK-47 | Case Hardened: retrieved: Invalid string: must match pattern /^\d{4}-\d{2}-\d{2}$/; sources: Too small: expected array to have >=1 items; groups.0.label: Too small: expected string to have >=1 characters; groups.0.tiers.0.seeds.0: Too big: expected number to be <=1000"
        );
        let negative = json!([{ "label": "x", "tiers": [{ "seeds": [-1] }] }]);
        assert!(error(json!({ "groups": negative })).starts_with("Invalid pattern data"));
    }

    #[test]
    fn slugs_drop_accents_and_punctuation() {
        assert_eq!(slugify("Emerald Jörmungandr"), "emerald-jormungandr");
        assert_eq!(slugify(" M4A1-S / XOXO! "), "m4a1-s-xoxo");
    }
}
