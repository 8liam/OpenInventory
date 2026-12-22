//! Everything the Cases page shows, computed from the stored history.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use indexmap::IndexMap;
use jiff::Timestamp;
use jiff::tz::TimeZone;
use oi_core::cases::types::{
    CaseOpening, CaseRarityStat, CaseStats, CaseTier, KindCounts, MonthCount, OpeningKind,
    PulledItem, RaritySlice,
};
use oi_core::storage::config::IMAGE_SIZE_SUFFIX;

use super::classify::classify_event;
use super::config::{
    ECONOMY_IMAGE_BASE, RAREST_COUNT, RARITY_BUCKETS, RECENT_COUNT, RarityBucket, TOP_CASE_COUNT,
    TOP_ITEM_COUNT, item_type,
};
use super::types::{HistoryEvent, HistoryItem};

const MONTHS_PER_YEAR: i8 = 12;

/// An event of the kind asked for. Every counted kind has a reward.
#[derive(Clone, Copy)]
struct Pull<'a> {
    event: &'a HistoryEvent,
    reward: &'a HistoryItem,
    tier: Option<CaseTier>,
}

fn count(length: usize) -> u32 {
    u32::try_from(length).unwrap_or(u32::MAX)
}

fn image_url(item: &HistoryItem) -> Option<String> {
    let icon = item.icon.as_deref().filter(|icon| !icon.is_empty())?;
    Some(format!("{ECONOMY_IMAGE_BASE}{icon}{IMAGE_SIZE_SUFFIX}"))
}

/// The rarity whose in-game colour this is. Gold shares the covert colour, so it never matches.
fn bucket_of_color(color: Option<&str>) -> Option<(usize, &'static RarityBucket)> {
    RARITY_BUCKETS
        .iter()
        .enumerate()
        .filter(|(_, bucket)| bucket.tier != Some(CaseTier::Gold))
        .find(|(_, bucket)| Some(bucket.color) == color)
}

/// `None` for a rarity a case cannot drop, or one Steam did not record.
fn tier_of(item: &HistoryItem) -> Option<CaseTier> {
    if item.is_gold() {
        return Some(CaseTier::Gold);
    }
    bucket_of_color(item.color.as_deref()).and_then(|(_, bucket)| bucket.tier)
}

/// Lower is rarer: gold first, then by the in-game rarity colour, unknown colours last.
fn rarity_rank(opening: &CaseOpening) -> usize {
    if opening.is_gold {
        return 0;
    }
    bucket_of_color(opening.color.as_deref()).map_or(RARITY_BUCKETS.len(), |(index, _)| index)
}

/// The container an opening consumed (not its key); trade-ups and drops have no single source.
fn source_of(event: &HistoryEvent, kind: OpeningKind) -> Option<&HistoryItem> {
    if matches!(kind, OpeningKind::TradeUp | OpeningKind::Drop) {
        return None;
    }
    event
        .lost
        .iter()
        .find(|item| !item.has_type(item_type::CASE_KEY))
}

fn to_opening(pull: &Pull<'_>, kind: OpeningKind) -> CaseOpening {
    CaseOpening {
        item_name: pull.reward.name.clone(),
        image_url: image_url(pull.reward),
        color: pull.reward.color.clone(),
        is_stat_trak: pull.reward.stat_trak,
        is_gold: pull.reward.is_gold(),
        case_name: source_of(pull.event, kind).map(|source| source.name.clone()),
        opened_at: pull.event.occurred_at,
    }
}

/// The most frequent items by name, ties in the order they were first met.
fn tally<'a>(items: impl Iterator<Item = &'a HistoryItem>, limit: usize) -> Vec<PulledItem> {
    let mut counts: IndexMap<&str, (&HistoryItem, u32)> = IndexMap::new();
    for item in items {
        counts.entry(&item.name).or_insert((item, 0)).1 += 1;
    }
    let mut counts: Vec<_> = counts.into_values().collect();
    counts.sort_by_key(|(_, count)| Reverse(*count));
    counts
        .into_iter()
        .take(limit)
        .map(|(item, count)| PulledItem {
            name: item.name.clone(),
            image_url: image_url(item),
            color: item.color.clone(),
            count,
        })
        .collect()
}

/// Openings per calendar month of `zone`, oldest first, with the months in between that had none
/// as zeros.
fn months(pulls: &[Pull<'_>], zone: &TimeZone) -> Vec<MonthCount> {
    let mut counts: BTreeMap<(i16, i8), u32> = BTreeMap::new();
    for pull in pulls {
        let opened = Timestamp::from_millisecond(pull.event.occurred_at).unwrap_or_default();
        let local = zone.to_datetime(opened);
        *counts.entry((local.year(), local.month())).or_default() += 1;
    }
    let Some((&(mut year, mut month), &last)) = counts
        .first_key_value()
        .map(|(first, _)| first)
        .zip(counts.last_key_value().map(|(last, _)| last))
    else {
        return Vec::new();
    };
    let mut result = Vec::new();
    while (year, month) <= last {
        result.push(MonthCount {
            month: format!("{year}-{month:02}"),
            count: counts.get(&(year, month)).copied().unwrap_or_default(),
        });
        (year, month) = if month == MONTHS_PER_YEAR {
            (year + 1, 1)
        } else {
            (year, month + 1)
        };
    }
    result
}

fn rarity_slices(pulls: &[Pull<'_>]) -> Vec<RaritySlice> {
    RARITY_BUCKETS
        .iter()
        .map(|bucket| slice_of(bucket, pulls))
        .filter(|slice| slice.count > 0)
        .collect()
}

fn slice_of(bucket: &RarityBucket, pulls: &[Pull<'_>]) -> RaritySlice {
    RaritySlice {
        label: bucket.label.to_owned(),
        color: bucket.color.to_owned(),
        count: count(pulls.iter().filter(|pull| pull.tier == bucket.tier).count()),
    }
}

/// Every tier a case can drop, with how long ago it last did.
fn case_rarities(pulls: &[Pull<'_>]) -> Vec<CaseRarityStat> {
    let tiers = RARITY_BUCKETS
        .iter()
        .filter_map(|bucket| Some((bucket.tier?, bucket)));
    tiers
        .map(|(tier, bucket)| {
            let latest = pulls.iter().position(|pull| pull.tier == Some(tier));
            let since_last = latest.unwrap_or(pulls.len());
            CaseRarityStat {
                key: tier,
                slice: slice_of(bucket, pulls),
                since_last: count(since_last),
                has_drop: latest.is_some(),
                uncertain: pulls
                    .iter()
                    .take(since_last)
                    .any(|pull| pull.tier.is_none()),
            }
        })
        .collect()
}

fn count_kinds(kinds: impl Iterator<Item = OpeningKind>) -> KindCounts {
    let mut counts = KindCounts::default();
    for kind in kinds {
        *match kind {
            OpeningKind::Case => &mut counts.case,
            OpeningKind::Souvenir => &mut counts.souvenir,
            OpeningKind::Capsule => &mut counts.capsule,
            OpeningKind::TradeUp => &mut counts.trade_up,
            OpeningKind::Drop => &mut counts.drop,
        } += 1;
    }
    counts
}

/// `events` newest first; months are those of `zone`.
pub fn build_case_stats(events: &[HistoryEvent], kind: OpeningKind, zone: &TimeZone) -> CaseStats {
    let kinds: Vec<_> = events.iter().map(classify_event).collect();
    let pulls: Vec<Pull<'_>> = events
        .iter()
        .zip(&kinds)
        .filter(|(_, event_kind)| **event_kind == Some(kind))
        .filter_map(|(event, _)| {
            let reward = event.gained.first()?;
            Some(Pull {
                event,
                reward,
                tier: tier_of(reward),
            })
        })
        .collect();
    let openings: Vec<CaseOpening> = pulls.iter().map(|pull| to_opening(pull, kind)).collect();
    let total = count(openings.len());
    let newest_gold = openings.iter().position(|opening| opening.is_gold);
    let oldest_gold = openings.iter().rposition(|opening| opening.is_gold);
    let mut rarest: Vec<&CaseOpening> = openings.iter().collect();
    // Stable: ties keep newest first.
    rarest.sort_by_key(|opening| rarity_rank(opening));
    let is_case = kind == OpeningKind::Case;

    CaseStats {
        kind,
        kind_counts: count_kinds(kinds.iter().flatten().copied()),
        total,
        gold: count(openings.iter().filter(|opening| opening.is_gold).count()),
        stat_trak: count(openings.iter().filter(|o| o.is_stat_trak).count()),
        first_opened_at: openings.last().map(|opening| opening.opened_at),
        last_opened_at: openings.first().map(|opening| opening.opened_at),
        cases_since_gold: (is_case && total > 0).then(|| newest_gold.map_or(total, count)),
        cases_to_first_gold: oldest_gold.map(|index| total - count(index)),
        rarity: rarity_slices(&pulls),
        case_rarities: if is_case {
            case_rarities(&pulls)
        } else {
            Vec::new()
        },
        rarest: rarest.into_iter().take(RAREST_COUNT).cloned().collect(),
        top_items: tally(pulls.iter().map(|pull| pull.reward), TOP_ITEM_COUNT),
        top_cases: tally(
            pulls.iter().filter_map(|pull| source_of(pull.event, kind)),
            TOP_CASE_COUNT,
        ),
        per_month: months(&pulls, zone),
        recent: openings.into_iter().take(RECENT_COUNT).collect(),
    }
}
