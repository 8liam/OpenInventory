use oi_core::cases::odds_luck_types::{LuckStatus, OddsLuck};
use oi_core::cases::types::CaseRarityStat;
use oi_core::utils::format::format_integer;

pub const ALL_NORMAL: &str = "Every tier is within the normal range.";

const fn status_text(status: LuckStatus) -> &'static str {
    match status {
        LuckStatus::Low => "Unusually low",
        LuckStatus::Normal => "Normal",
        LuckStatus::High => "Unusually high",
    }
}

/// What a row says of its tier.
pub struct Words {
    pub pulled: String,
    pub expected: String,
    pub status: &'static str,
}

impl Words {
    pub fn of(rarity: &CaseRarityStat, luck: &OddsLuck) -> Self {
        Self {
            pulled: format!("{} pulled", format_integer(rarity.slice.count.into())),
            expected: format!("{:.1} expected", luck.expected),
            status: status_text(luck.status),
        }
    }

    /// The whole row for a screen reader, which gets nothing out of the drawing.
    pub fn name(&self, tier: &str) -> String {
        format!(
            "{tier}: {}, {}. {}.",
            self.pulled, self.expected, self.status
        )
    }
}

/// Which tiers are outside the normal range, in words.
pub fn verdict<'a>(rows: impl IntoIterator<Item = (&'a CaseRarityStat, OddsLuck)>) -> String {
    let unusual = rows
        .into_iter()
        .filter(|(_, luck)| luck.status != LuckStatus::Normal)
        .map(|(rarity, _)| rarity.slice.label.as_str());
    let unusual: Vec<_> = unusual.collect();
    if unusual.is_empty() {
        ALL_NORMAL.to_owned()
    } else {
        format!("Outside the normal range: {}.", unusual.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::{Words, verdict};
    use oi_core::cases::odds_luck::compare_to_odds;
    use oi_core::cases::types::{CaseRarityStat, CaseTier, RaritySlice};

    fn rarity(key: CaseTier, label: &str, count: u32) -> CaseRarityStat {
        CaseRarityStat {
            key,
            slice: RaritySlice {
                label: label.to_owned(),
                color: "4b69ff".to_owned(),
                count,
            },
            since_last: 0,
            has_drop: count > 0,
            uncertain: false,
        }
    }

    #[test]
    fn a_row_says_its_count_the_expected_one_and_the_verdict() {
        let mil_spec = rarity(CaseTier::MilSpec, "Mil-Spec", 1028);
        let words = Words::of(&mil_spec, &compare_to_odds(1028, 1400, 79.923));
        assert_eq!(
            words.name("Mil-Spec"),
            "Mil-Spec: 1,028 pulled, 1118.9 expected. Unusually low."
        );
    }

    #[test]
    fn the_verdict_names_the_tiers_outside_the_normal_range() {
        let tiers = [
            rarity(CaseTier::MilSpec, "Mil-Spec", 28),
            rarity(CaseTier::Restricted, "Restricted", 4),
            rarity(CaseTier::Gold, "Gold", 2),
        ];
        let odds = [79.923, 15.985, 0.256];
        let rows = |total| {
            let luck = move |(tier, odds): (&CaseRarityStat, f64)| {
                compare_to_odds(tier.slice.count, total, odds)
            };
            let tiers = tiers.iter().zip(odds);
            tiers.map(move |one| (one.0, luck(one))).collect::<Vec<_>>()
        };
        assert_eq!(
            verdict(rows(46)),
            "Outside the normal range: Mil-Spec, Gold."
        );
        let calm = [(&tiers[1], compare_to_odds(16, 100, 15.985))];
        assert_eq!(verdict(calm), "Every tier is within the normal range.");
    }
}
