use super::rarity_slices_types::RarityChartSlice;
use super::types::RaritySlice;

fn chart_slice(label: &str, count: u32, color: &str) -> RarityChartSlice {
    RarityChartSlice {
        label: label.to_owned(),
        value: count,
        count,
        color: format!("#{color}"),
    }
}

/// Chart slices for the "What you pulled" panel. Openings with no recorded rarity get their own
/// slice, so the chart adds up to the same total as the summary above it.
pub fn build_rarity_slices(
    rarity: &[RaritySlice],
    total: u32,
    unknown_label: &str,
    unknown_color: &str,
) -> Vec<RarityChartSlice> {
    let known: u32 = rarity.iter().map(|slice| slice.count).sum();
    let unknown = total.saturating_sub(known);
    rarity
        .iter()
        .map(|slice| chart_slice(&slice.label, slice.count, &slice.color))
        .chain((unknown > 0).then(|| chart_slice(unknown_label, unknown, unknown_color)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rarity() -> [RaritySlice; 2] {
        [("Mil-Spec", "4b69ff", 3), ("Restricted", "8847ff", 1)].map(|(label, color, count)| {
            RaritySlice {
                label: label.to_owned(),
                color: color.to_owned(),
                count,
            }
        })
    }

    #[test]
    fn openings_with_no_recorded_rarity_become_their_own_slice() {
        let slices = build_rarity_slices(&rarity(), 6, "Unknown rarity", "8b8b94");
        assert_eq!(
            slices.last(),
            Some(&RarityChartSlice {
                label: "Unknown rarity".to_owned(),
                value: 2,
                count: 2,
                color: "#8b8b94".to_owned(),
            })
        );
        assert_eq!(slices.iter().map(|slice| slice.value).sum::<u32>(), 6);
    }

    #[test]
    fn no_unknown_slice_when_every_opening_has_a_rarity() {
        for total in [4, 3] {
            let slices = build_rarity_slices(&rarity(), total, "Unknown rarity", "8b8b94");
            let labels: Vec<&str> = slices.iter().map(|slice| slice.label.as_str()).collect();
            assert_eq!(labels, ["Mil-Spec", "Restricted"]);
        }
    }
}
