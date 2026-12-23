use super::{RARITY_HUES, color, contrast, variants};
use crate::test_support::repo_file;
use crate::theme::{PaletteId, ResolvedScheme, chart_tokens, data_color};
use crate::utils::color_distance::{Deficiency, delta_e, simulate_deficiency, to_oklab};

const MIN_CONTRAST: f64 = 3.0;
const MIN_ADJACENT: f64 = 0.15;
const MIN_ADJACENT_DEFICIENT: f64 = 0.1;
const MIN_WEAR_STEP: f64 = 0.06;
const MIN_FROM_ACCENT: f64 = 0.15;
/// Reserved for selected, primary and live; no chart colour may sit close to it.
const ACCENT: &str = "#a0ff69";
const DARK_CARD: &str = "#111111";
const LIGHT_CARD: &str = "#ffffff";
const UNKNOWN_RARITY: &str = "#8b8b94";
const MAX_HUE_TURN: f64 = 0.35;

fn series(palette: PaletteId, scheme: ResolvedScheme, prefix: &str) -> Vec<String> {
    chart_tokens(palette, scheme)
        .unwrap()
        .into_iter()
        .filter(|token| token.name.starts_with(prefix))
        .map(|token| token.value.unwrap())
        .collect()
}

fn distance(first: &str, second: &str) -> f64 {
    delta_e(color(first), color(second))
}

#[test]
fn chart_colours_clear_the_card_and_never_pass_for_the_accent() {
    for (palette, scheme, label) in variants() {
        let card = palette.variant(scheme).card;
        let categories = series(palette.id, scheme, "--chart-");
        let ramp = series(palette.id, scheme, "--wear-");
        assert_eq!((categories.len(), ramp.len()), (8, 5));
        for value in categories.iter().chain(&ramp) {
            assert!(
                contrast(value, card) >= MIN_CONTRAST,
                "{label}: {value} on {card}"
            );
            assert!(
                distance(value, ACCENT) >= MIN_FROM_ACCENT,
                "{label}: {value}"
            );
        }
    }
}

#[test]
fn neighbouring_categories_stay_apart_with_and_without_colour_vision() {
    for (palette, scheme, label) in variants() {
        let categories = series(palette.id, scheme, "--chart-");
        // Neighbours in a donut, including the last slice back round to the first.
        for (a, b) in categories.iter().zip(categories.iter().cycle().skip(1)) {
            assert!(distance(a, b) >= MIN_ADJACENT, "{label}: {a} vs {b}");
            for kind in [Deficiency::Deuteranopia, Deficiency::Protanopia] {
                let seen = |value: &str| simulate_deficiency(color(value), kind);
                let distance = delta_e(seen(a), seen(b));
                assert!(
                    distance >= MIN_ADJACENT_DEFICIENT,
                    "{label}: {a} vs {b} ({kind:?})"
                );
            }
        }
    }
}

#[test]
fn the_wear_ramp_steps_apart_and_fades_toward_the_card() {
    for (palette, scheme, label) in variants() {
        let card = palette.variant(scheme).card;
        for pair in series(palette.id, scheme, "--wear-").windows(2) {
            assert!(
                distance(&pair[0], &pair[1]) >= MIN_WEAR_STEP,
                "{label}: {pair:?}"
            );
            assert!(
                contrast(&pair[1], card) < contrast(&pair[0], card),
                "{label}: {pair:?}"
            );
        }
    }
}

#[test]
fn css_tokens_match_the_default_palette() {
    let css = repo_file(super::REACT_STYLES).replace("\r\n", "\n");
    for (scheme, selector) in [
        (ResolvedScheme::Dark, "[data-theme=\"dark\"] {"),
        (ResolvedScheme::Light, ":root,\n[data-theme=\"light\"] {"),
    ] {
        let block = css
            .split(selector)
            .skip(1)
            .filter_map(|body| body.split('}').next())
            .find(|body| body.contains("--chart-1:"))
            .unwrap();
        for token in chart_tokens(PaletteId::Default, scheme).unwrap() {
            // Rarity hues have no CSS default, so the default palette removes them.
            assert_eq!(token.value.is_none(), token.name.starts_with("--data-"));
            if let Some(value) = token.value {
                assert!(
                    block.contains(&format!("{}: {value};", token.name)),
                    "{}",
                    token.name
                );
            }
        }
    }
}

/// The light and dark values `data_color` falls back to.
fn fallback(hue: &str) -> (String, String) {
    let text = data_color(hue).unwrap();
    text.split_once("light-dark(").map_or_else(
        || (hue.to_owned(), hue.to_owned()),
        |(_, pair)| {
            let (light, dark) = pair.trim_end_matches(')').split_once(", ").unwrap();
            (light.to_owned(), dark.to_owned())
        },
    )
}

#[test]
fn rarity_hues_clear_the_floor_on_every_palette_card() {
    for (palette, scheme, label) in variants() {
        let tokens = chart_tokens(palette.id, scheme).unwrap();
        for hue in RARITY_HUES.into_iter().chain([UNKNOWN_RARITY]) {
            let name = hue.replace('#', "--data-");
            let token = tokens.iter().find(|token| token.name == name).unwrap();
            let (light, dark) = fallback(hue);
            let base = if scheme == ResolvedScheme::Light {
                light
            } else {
                dark
            };
            let shown = token.value.clone().unwrap_or(base);
            assert!(
                contrast(&shown, palette.variant(scheme).card) >= MIN_CONTRAST,
                "{label} {hue}"
            );
        }
    }
}

#[test]
fn rarity_hues_keep_their_colour_on_dark_and_their_hue_on_light() {
    for hue in RARITY_HUES {
        let (light, dark) = fallback(hue);
        assert_eq!(dark, hue);
        assert!(contrast(&dark, DARK_CARD) >= MIN_CONTRAST);
        assert!(
            contrast(&light, LIGHT_CARD) >= MIN_CONTRAST,
            "{hue} light {light}"
        );
        // Darkening keeps the hue: the Oklab a/b direction barely turns.
        let angle = |value: &str| {
            let [_, a, b] = to_oklab(color(value));
            b.atan2(a)
        };
        let turn = (angle(hue) - angle(&light)).abs();
        assert!(turn < MAX_HUE_TURN, "{hue} hue turned {turn:.2} rad");
    }
}
