//! Which paint seeds and phases make a skin valuable, per weapon and finish.

pub mod config;
#[cfg(test)]
mod tests;
pub mod types;

use std::collections::HashMap;
use std::sync::LazyLock;

use config::{NAME_PREFIXES, NAME_SEPARATOR};
use types::{
    PatternGroup, PatternTable, PatternTier, PatternTierMatch, PatternTierSubject, PhaseEntry,
    PhaseTable,
};

include!(concat!(env!("OUT_DIR"), "/patterns.rs"));

/// The weapon and finish of a skin name, without the prefixes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SkinName<'a> {
    pub weapon: &'a str,
    pub finish: &'a str,
}

/// Both kinds of tier list for one weapon and finish.
#[derive(Default)]
struct FinishEntry {
    seeds: Option<&'static PatternTable>,
    phases: Option<&'static PhaseTable>,
}

static INDEX: LazyLock<HashMap<SkinName<'static>, FinishEntry>> = LazyLock::new(|| {
    let mut index: HashMap<SkinName<'static>, FinishEntry> = HashMap::new();
    for table in PATTERN_TABLES {
        let &PatternTable { weapon, finish, .. } = table;
        index.entry(SkinName { weapon, finish }).or_default().seeds = Some(table);
    }
    for table in PHASE_TABLES {
        let &PhaseTable { weapon, finish, .. } = table;
        index.entry(SkinName { weapon, finish }).or_default().phases = Some(table);
    }
    index
});

/// "★ StatTrak™ Karambit | Fade" becomes the weapon "Karambit" and the finish "Fade".
pub fn parse_skin_name(name: &str) -> Option<SkinName<'_>> {
    let mut rest = name;
    while let Some(stripped) = NAME_PREFIXES
        .iter()
        .find_map(|prefix| rest.strip_prefix(prefix))
    {
        rest = stripped;
    }
    let (weapon, finish) = rest.split_once(NAME_SEPARATOR)?;
    Some(SkinName { weapon, finish })
}

/// The zero-based tier of `seed` in a group that applies to the skin's paint kit.
fn tier_in_group(group: &PatternGroup, seed: u32, paint_index: Option<u32>) -> Option<usize> {
    if let Some(kits) = group.paint_indexes
        && !paint_index.is_some_and(|kit| kits.contains(&kit))
    {
        return None;
    }
    group
        .tiers
        .iter()
        .position(|tier| tier.seeds.contains(&seed))
}

fn seed_matches(
    table: &'static PatternTable,
    subject: PatternTierSubject<'_>,
) -> impl Iterator<Item = PatternTierMatch> {
    subject.paint_seed.into_iter().flat_map(move |seed| {
        table.groups.iter().filter_map(move |group| {
            let at = tier_in_group(group, seed, subject.paint_index)?;
            let label = group.tiers.get(at)?.label.unwrap_or(group.label);
            Some(PatternTierMatch {
                weapon: table.weapon,
                finish: table.finish,
                group: group.label,
                label,
                tier: u32::try_from(at + 1).ok()?,
                tier_count: u32::try_from(group.tiers.len()).ok()?,
                seed: Some(seed),
            })
        })
    })
}

fn phase_match(table: &PhaseTable, paint_index: Option<u32>) -> Option<PatternTierMatch> {
    let paint_index = paint_index?;
    let phase = table
        .phases
        .iter()
        .find(|phase| phase.paint_index == paint_index)?;
    Some(PatternTierMatch {
        weapon: table.weapon,
        finish: table.finish,
        group: phase.label,
        label: phase.label,
        tier: phase.tier,
        tier_count: table.tier_count,
        seed: None,
    })
}

/// Maps a skin to its pattern tier for its exact weapon and finish, or `None` when its seed or
/// phase is not in the sourced tier lists. When several lists match, the best tier wins, the first
/// list among equals.
pub fn resolve_pattern_tier(subject: PatternTierSubject<'_>) -> Option<PatternTierMatch> {
    let entry = INDEX.get(&parse_skin_name(subject.name)?)?;
    let seeds = entry
        .seeds
        .into_iter()
        .flat_map(|table| seed_matches(table, subject));
    let phase = entry
        .phases
        .and_then(|table| phase_match(table, subject.paint_index));
    seeds.chain(phase).min_by_key(|candidate| candidate.tier)
}
