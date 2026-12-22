//! The tests of `pattern-tiers.test.ts` and `pattern-data.test.ts`.

use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::data_files::attachments::parse_attachments;
use crate::data_files::patterns::parse_pattern_file;
use crate::items::attachments::NOTABLE_ATTACHMENTS;

const AK_BLUE_GEM: u32 = 661;
const SEED_ON_BOTH_WEAPONS: u32 = 690;
const FADE_FULL_ON_BAYONET: u32 = 763;
const FADE_FULL_ON_KARAMBIT: u32 = 412;
const RUBY: u32 = 415;
const SAPPHIRE: u32 = 416;
const BLACK_PEARL: u32 = 417;
const EMERALD: u32 = 568;

fn phase_of(name: &str, paint_seed: u32, paint_index: u32) -> Option<PatternTierMatch> {
    resolve_pattern_tier(PatternTierSubject {
        name,
        paint_seed: Some(paint_seed),
        paint_index: Some(paint_index),
    })
}

fn match_of(name: &str, paint_seed: u32) -> Option<PatternTierMatch> {
    resolve_pattern_tier(PatternTierSubject {
        name,
        paint_seed: Some(paint_seed),
        paint_index: None,
    })
}

fn tier_of(name: &str, paint_seed: u32) -> Option<u32> {
    match_of(name, paint_seed).map(|found| found.tier)
}

/// Tier, tier count and label.
fn summary(found: Option<PatternTierMatch>) -> Option<(u32, u32, &'static str)> {
    found.map(|found| (found.tier, found.tier_count, found.label))
}

#[test]
fn a_skin_name_splits_into_weapon_and_finish_without_prefixes() {
    let parsed = |name| parse_skin_name(name).map(|skin| (skin.weapon, skin.finish));
    assert_eq!(
        parsed("★ StatTrak™ Karambit | Fade"),
        Some(("Karambit", "Fade"))
    );
    assert_eq!(
        parsed("Souvenir AWP | Dragon Lore"),
        Some(("AWP", "Dragon Lore"))
    );
    assert_eq!(
        parsed("Sticker | Crown (Foil) | X"),
        Some(("Sticker", "Crown (Foil) | X"))
    );
    assert_eq!(parsed("Operation Hydra Case"), None);
}

#[test]
fn case_hardened_tiers_differ_per_weapon() {
    let gem = match_of("AK-47 | Case Hardened", AK_BLUE_GEM);
    assert_eq!(summary(gem), Some((1, 3, "Blue gem")));
    assert_eq!(
        tier_of("AK-47 | Case Hardened", SEED_ON_BOTH_WEAPONS),
        Some(3)
    );
    assert_eq!(
        tier_of("Five-SeveN | Case Hardened", SEED_ON_BOTH_WEAPONS),
        Some(1)
    );
    assert_eq!(tier_of("Five-SeveN | Case Hardened", AK_BLUE_GEM), Some(2));
    assert_eq!(tier_of("★ Karambit | Case Hardened", AK_BLUE_GEM), Some(2));
    assert_eq!(tier_of("★ M9 Bayonet | Case Hardened", AK_BLUE_GEM), None);
}

#[test]
fn bayonet_and_m9_bayonet_stay_apart() {
    assert_eq!(tier_of("★ Bayonet | Case Hardened", 151), Some(1));
    assert_eq!(tier_of("★ M9 Bayonet | Case Hardened", 151), None);
    assert_eq!(tier_of("★ M9 Bayonet | Case Hardened", 417), Some(1));
    assert_eq!(tier_of("★ Bayonet | Case Hardened", 417), None);
}

#[test]
fn the_sources_t4_seeds_get_no_tier() {
    assert_eq!(tier_of("AK-47 | Case Hardened", 770), None);
    assert_eq!(tier_of("AK-47 | Case Hardened", 11), Some(3));
}

#[test]
fn fade_treats_the_same_seed_differently_on_each_weapon() {
    let bayonet = match_of("★ Bayonet | Fade", FADE_FULL_ON_BAYONET);
    assert_eq!(summary(bayonet), Some((1, 3, "100% Fade")));
    assert_eq!(tier_of("★ Karambit | Fade", FADE_FULL_ON_BAYONET), None);
    assert_eq!(tier_of("★ Karambit | Fade", FADE_FULL_ON_KARAMBIT), Some(1));
    assert_eq!(tier_of("★ Bayonet | Fade", FADE_FULL_ON_KARAMBIT), None);
}

#[test]
fn fade_applies_the_99_5_and_99_percent_cutoffs_at_their_boundaries() {
    // 99.5199% is T2 and 99.4848% falls to T3; 99.0043% is T3 and 98.9860% has no tier.
    assert_eq!(tier_of("AWP | Fade", 918), Some(2));
    assert_eq!(tier_of("AWP | Fade", 129), Some(3));
    assert_eq!(tier_of("AWP | Fade", 982), Some(3));
    assert_eq!(tier_of("AWP | Fade", 452), None);
}

#[test]
fn fade_marble_fade_and_amber_fade_are_not_confused() {
    assert_eq!(tier_of("★ Karambit | Marble Fade", 763), None);
    assert_eq!(tier_of("Galil AR | Fade", 0), None);
    let fire_and_ice = match_of("★ Karambit | Marble Fade", 412);
    assert_eq!(summary(fire_and_ice), Some((1, 8, "Fire & Ice")));
    assert_eq!(tier_of("★ Karambit | Marble Fade", 16), Some(2));
    let fade = match_of("★ Karambit | Fade", 412);
    assert_eq!(fade.map(|found| found.label), Some("100% Fade"));
    assert_eq!(tier_of("★ M9 Bayonet | Marble Fade", 412), None);
}

#[test]
fn crimson_web_keeps_the_source_tier_per_web_type() {
    let group_of = |name, seed| match_of(name, seed).map(|found| (found.tier, found.group));
    assert_eq!(
        group_of("★ M9 Bayonet | Crimson Web", 16),
        Some((1, "Double Web"))
    );
    assert_eq!(tier_of("★ Karambit | Crimson Web", 16), None);
    let karambit = match_of("★ Karambit | Crimson Web", 76);
    assert_eq!(karambit.map(|found| found.group), Some("Double Web"));
    assert_eq!(tier_of("★ Talon Knife | Crimson Web", 16), None);
}

#[test]
fn doppler_gems_are_t1_and_phase_2_is_t2_on_a_karambit() {
    for (paint_index, label) in [
        (RUBY, "Ruby"),
        (SAPPHIRE, "Sapphire"),
        (BLACK_PEARL, "Black Pearl"),
    ] {
        let gem = phase_of("★ Karambit | Doppler", 12, paint_index);
        assert_eq!(summary(gem), Some((1, 2, label)));
        assert_eq!(gem.unwrap().seed, None);
    }
    let phase_2 = phase_of("★ Karambit | Doppler", 12, 419);
    assert_eq!(phase_2.map(|found| found.tier), Some(2));
    for paint_index in [418, 420, 421] {
        assert_eq!(phase_of("★ Karambit | Doppler", 12, paint_index), None);
    }
}

#[test]
fn the_butterfly_knife_has_its_own_gem_kits_and_a_tiered_phase_4() {
    let butterfly = |paint_index| summary(phase_of("★ Butterfly Knife | Doppler", 12, paint_index));
    assert_eq!(butterfly(619).map(|(_, _, label)| label), Some("Sapphire"));
    assert_eq!(
        butterfly(617).map(|(_, _, label)| label),
        Some("Black Pearl")
    );
    assert_eq!(butterfly(618).map(|(tier, _, _)| tier), Some(2));
    assert_eq!(butterfly(421), Some((3, 3, "Phase 4")));
    assert_eq!(butterfly(416), None);
}

#[test]
fn emerald_is_tiered_on_gamma_doppler_including_the_glocks_own_kit() {
    let karambit = phase_of("★ Karambit | Gamma Doppler", 12, EMERALD);
    assert_eq!(karambit.map(|found| found.tier), Some(1));
    let glock = phase_of("Glock-18 | Gamma Doppler", 12, 1119);
    assert_eq!(glock.map(|found| found.label), Some("Emerald"));
    assert_eq!(phase_of("★ Karambit | Doppler", 12, EMERALD), None);
    assert_eq!(phase_of("★ Karambit | Gamma Doppler", 12, SAPPHIRE), None);
}

#[test]
fn seed_guides_are_gated_by_paint_kit_so_other_phases_are_not_flagged() {
    let pink_galaxy = phase_of("★ Karambit | Doppler", 239, 419);
    assert_eq!(summary(pink_galaxy), Some((1, 3, "Pink galaxy")));
    assert_eq!(phase_of("★ Karambit | Doppler", 239, 418), None);
    assert_eq!(match_of("★ Karambit | Doppler", 239), None);
    let cyanbit = phase_of("★ Karambit | Gamma Doppler", 168, 571);
    assert_eq!(cyanbit.map(|found| found.group), Some("Cyanbit Delta"));
    assert_eq!(phase_of("★ Karambit | Gamma Doppler", 168, 569), None);
}

#[test]
fn unlisted_seeds_missing_seeds_and_unknown_skins_get_no_tier() {
    assert_eq!(match_of("AK-47 | Case Hardened", 1000), None);
    assert_eq!(match_of("AK-47 | Redline", 661), None);
    assert_eq!(match_of("Unknown Weapon | Case Hardened", 661), None);
    assert_eq!(match_of("Sticker | Crown (Foil)", 661), None);
    let seedless = PatternTierSubject {
        name: "AK-47 | Case Hardened",
        paint_seed: None,
        paint_index: None,
    };
    assert_eq!(resolve_pattern_tier(seedless), None);
}

#[test]
fn every_group_lists_at_least_one_seed_and_phase_tiers_fill_their_count() {
    for table in PATTERN_TABLES {
        assert!(
            !table.groups.is_empty(),
            "{} | {}",
            table.weapon,
            table.finish
        );
        for group in table.groups {
            let seeds = group
                .tiers
                .iter()
                .map(|tier| tier.seeds.len())
                .sum::<usize>();
            assert!(
                seeds > 0,
                "{} | {}: {}",
                table.weapon,
                table.finish,
                group.label
            );
        }
    }
    for table in PHASE_TABLES {
        let highest = table.phases.iter().map(|phase| phase.tier).max();
        assert_eq!(
            Some(table.tier_count),
            highest,
            "{} | {}",
            table.weapon,
            table.finish
        );
    }
}

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

fn pattern_files() -> Vec<PathBuf> {
    let weapons = fs::read_dir(data_dir().join("patterns")).unwrap();
    weapons
        .flat_map(|weapon| fs::read_dir(weapon.unwrap().path()).unwrap())
        .map(|file| file.unwrap().path())
        .collect()
}

/// A compiled group, or one from a file, as comparable parts.
type GroupParts = (String, Option<Vec<u32>>, Vec<(Option<String>, Vec<u32>)>);

fn compiled_group(group: &PatternGroup) -> GroupParts {
    let tiers = group.tiers.iter();
    (
        group.label.to_owned(),
        group.paint_indexes.map(<[u32]>::to_vec),
        tiers
            .map(|tier| (tier.label.map(str::to_owned), tier.seeds.to_vec()))
            .collect(),
    )
}

#[test]
fn every_data_file_is_valid_compiled_in_and_at_the_path_its_name_gives() {
    let files = pattern_files();
    for path in &files {
        let file = parse_pattern_file(&fs::read_to_string(path).unwrap()).unwrap();
        assert!(path.ends_with(file.expected_path()), "{}", path.display());
        let entry = &INDEX[&SkinName {
            weapon: &file.weapon,
            finish: &file.finish,
        }];
        let groups = file.groups.map(|groups| {
            let groups = groups.into_iter().map(|group| {
                let tiers = group.tiers.into_iter().map(|tier| (tier.label, tier.seeds));
                (group.label, group.paint_indexes, tiers.collect())
            });
            groups.collect::<Vec<GroupParts>>()
        });
        let compiled = entry
            .seeds
            .map(|table| table.groups.iter().map(compiled_group).collect());
        assert_eq!(compiled, groups, "{}", path.display());
        let phase_count = file.phases.map(|phases| phases.entries.len());
        assert_eq!(entry.phases.map(|table| table.phases.len()), phase_count);
    }
    assert_eq!(INDEX.len(), files.len());
}

#[test]
fn the_attachments_file_is_valid_and_compiled_in() {
    let json = fs::read_to_string(data_dir().join("attachments.json")).unwrap();
    let entries = parse_attachments(&json).unwrap().entries;
    let listed: Vec<_> = entries
        .iter()
        .map(|entry| (entry.name.to_lowercase(), format!("{:?}", entry.kind)))
        .collect();
    let compiled: Vec<_> = NOTABLE_ATTACHMENTS
        .iter()
        .map(|entry| (entry.name.to_owned(), format!("{:?}", entry.kind)))
        .collect();
    assert_eq!(compiled, listed);
}
