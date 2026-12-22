//! Which slices the panel shows, and in what colour.

use super::config::{BreakdownScheme, OTHER_COLOR, ROW_LIMIT};
use crate::dom::data_color;
use oi_core::items::dashboard_types::Slice;
use oi_core::storage::config::dashboard::WEAR_ORDER;
use oi_core::theme::{categorical_color, wear_color};
use oi_core::utils::js_number::sum;

/// The colour a slice gets under `scheme`, from its place in the list and its own data.
fn slice_color(slice: &Slice, index: usize, scheme: BreakdownScheme) -> String {
    if let Some(color) = &slice.color {
        return data_color(color);
    }
    match scheme {
        BreakdownScheme::Wear => {
            let step = WEAR_ORDER.iter().position(|wear| *wear == slice.label);
            step.map_or_else(|| OTHER_COLOR.to_owned(), wear_color)
        }
        BreakdownScheme::Categorical => categorical_color(index),
    }
}

/// Keeps the biggest slices, folds the tail into "Other", and guarantees every slice a colour. A
/// slice the data already calls "Other" (an unknown rarity) joins the fold, so there is only one.
pub fn color_slices(slices: &[Slice], other_label: &str, scheme: BreakdownScheme) -> Vec<Slice> {
    let (other, named): (Vec<&Slice>, Vec<&Slice>) =
        slices.iter().partition(|slice| slice.label == other_label);
    let head = &named[..named.len().min(ROW_LIMIT)];
    let tail: Vec<&Slice> = named[head.len()..].iter().chain(&other).copied().collect();
    let mut shown: Vec<Slice> = head
        .iter()
        .enumerate()
        .map(|(index, slice)| Slice {
            color: Some(slice_color(slice, index, scheme)),
            ..(*slice).clone()
        })
        .collect();
    if !tail.is_empty() {
        shown.push(Slice {
            label: other_label.to_owned(),
            value: sum(tail.iter().map(|slice| slice.value)),
            count: tail.iter().map(|slice| slice.count).sum(),
            color: Some(OTHER_COLOR.to_owned()),
        });
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::*;

    const OTHER: &str = "Other";

    fn slice(label: &str, value: f64, count: u32, color: Option<&str>) -> Slice {
        Slice {
            label: label.to_owned(),
            value,
            count,
            color: color.map(str::to_owned),
        }
    }

    fn labels(slices: &[Slice]) -> Vec<&str> {
        slices.iter().map(|slice| slice.label.as_str()).collect()
    }

    fn colors(slices: &[Slice]) -> Vec<&str> {
        let colors = slices.iter().filter_map(|slice| slice.color.as_deref());
        colors.collect()
    }

    fn categorical(slices: &[Slice]) -> Vec<Slice> {
        color_slices(slices, OTHER, BreakdownScheme::Categorical)
    }

    #[test]
    fn small_lists_stay_whole_and_every_slice_gets_a_colour() {
        let out = categorical(&[slice("A", 3.0, 1, None), slice("B", 1.0, 1, None)]);
        assert_eq!(labels(&out), ["A", "B"]);
        assert_eq!(colors(&out), ["var(--chart-1)", "var(--chart-2)"]);
    }

    #[test]
    fn the_tail_past_the_row_limit_folds_into_other_summing_value_and_count() {
        let slices: Vec<Slice> = (0..ROW_LIMIT + 2)
            .map(|index| slice(&format!("S{index}"), 10.0, 2, None))
            .collect();
        let out = categorical(&slices);
        assert_eq!(out.len(), 9);
        assert_eq!(out[8], slice(OTHER, 20.0, 4, Some(OTHER_COLOR)));
    }

    #[test]
    fn a_colour_the_slice_already_has_is_kept() {
        let out = categorical(&[slice("A", 1.0, 1, Some("#123456"))]);
        assert_eq!(colors(&out), ["#123456"]);
    }

    #[test]
    fn a_slice_the_data_already_calls_other_joins_the_one_other_row() {
        let out = categorical(&[
            slice("A", 5.0, 1, None),
            slice(OTHER, 2.0, 3, None),
            slice("B", 1.0, 1, None),
        ]);
        assert_eq!(labels(&out), ["A", "B", OTHER]);
        assert_eq!(out[2], slice(OTHER, 2.0, 3, Some(OTHER_COLOR)));
    }

    #[test]
    fn the_wear_ramp_runs_from_factory_new_to_battle_scarred() {
        let slices = [
            slice("Field-Tested", 5.0, 1, None),
            slice("Factory New", 1.0, 1, None),
            slice("Not Painted", 1.0, 1, None),
        ];
        let out = color_slices(&slices, OTHER, BreakdownScheme::Wear);
        assert_eq!(
            colors(&out),
            ["var(--wear-3)", "var(--wear-1)", OTHER_COLOR]
        );
    }
}
