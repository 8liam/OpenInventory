use super::{RARITY_HUES, color, contrast, each_variant};
use crate::test_support::repo_file;
use crate::theme::{ColorScheme, ResolvedScheme, get_palette, resolve_color_scheme};
use crate::theme::{PaletteId, ThemeVariant};
use crate::utils::color_distance::to_hex;

// Basic readability floors enforced on every palette variant.
const MIN_TEXT: f64 = 4.5;
const MIN_MUTED_TEXT: f64 = 3.5;
/// Non-text contrast (WCAG 1.4.11) for control edges.
const MIN_CONTROL: f64 = 3.0;
const MIN_DOT: f64 = 1.8;

#[track_caller]
fn assert_readable(label: &str, pair: (&str, &str), floor: f64) {
    let ratio = contrast(pair.0, pair.1);
    assert!(
        ratio >= floor,
        "{label}: {} on {} is {ratio:.2}, under {floor}",
        pair.0,
        pair.1
    );
}

#[test]
fn every_variant_is_readable() {
    each_variant(|variant, _, label| {
        assert_readable(label, (variant.foreground, variant.background), MIN_TEXT);
        assert_readable(
            label,
            (variant.muted_foreground, variant.background),
            MIN_MUTED_TEXT,
        );
        assert_readable(
            label,
            (variant.primary_foreground, variant.primary),
            MIN_TEXT,
        );
        // accent-strong is the accent as text, strokes and focus (--accent-ink), so it needs text
        // contrast.
        assert_readable(label, (variant.accent_strong, variant.background), MIN_TEXT);
        for surface in [variant.background, variant.card] {
            assert_readable(label, (variant.control_border, surface), MIN_CONTROL);
        }
    });
}

#[test]
fn status_and_card_text_is_readable() {
    each_variant(|variant, _, label| {
        for surface in [variant.background, variant.card] {
            for text in [variant.success, variant.destructive, variant.warning] {
                assert_readable(label, (text, surface), MIN_TEXT);
            }
        }
        assert_readable(label, (variant.foreground, variant.card), MIN_TEXT);
        assert_readable(label, (variant.accent_strong, variant.card), MIN_TEXT);
        assert_readable(
            label,
            (variant.muted_foreground, variant.card),
            MIN_MUTED_TEXT,
        );
        assert_readable(label, (variant.accent_foreground, variant.accent), MIN_TEXT);
        // White text on the solid destructive button.
        assert_readable(label, ("#ffffff", variant.destructive_solid), MIN_TEXT);
    });
}

/// `--thumb-<token>-tint` from the scheme's first block in index.css, as a fraction.
fn thumbnail_tint(css: &str, scheme: ResolvedScheme, token: &str) -> f64 {
    let selector = format!("[data-theme=\"{}\"] {{", scheme.as_str());
    let (_, block) = css.split_once(&selector).unwrap();
    let (block, _) = block.split_once('}').unwrap();
    let (_, value) = block.split_once(&format!("--thumb-{token}-tint:")).unwrap();
    let (percent, _) = value.split_once('%').unwrap();
    percent.trim().parse::<f64>().unwrap() / 100.0
}

fn mix_srgb(first: &str, second: &str, weight: f64) -> String {
    let (first, second) = (color(first), color(second));
    to_hex([0, 1, 2].map(|i| first[i] * weight + second[i] * (1.0 - weight)))
}

#[test]
fn rarity_dots_stand_out_against_their_tinted_tile() {
    let css = repo_file(super::REACT_STYLES);
    each_variant(|variant: &ThemeVariant, scheme, label| {
        let base_tint = thumbnail_tint(&css, scheme, "base");
        let dot_tint = thumbnail_tint(&css, scheme, "dot");
        for rarity in RARITY_HUES {
            let tile = mix_srgb(rarity, variant.card, base_tint);
            let dot = mix_srgb(rarity, "#000000", dot_tint);
            assert_ne!(
                tile, variant.card,
                "{label} tile must carry the {rarity} tint"
            );
            assert_readable(label, (&dot, &tile), MIN_DOT);
        }
    });
}

#[test]
fn only_the_system_choice_follows_the_system() {
    use ResolvedScheme::{Dark, Light};
    assert_eq!(resolve_color_scheme(ColorScheme::System, true), Dark);
    assert_eq!(resolve_color_scheme(ColorScheme::System, false), Light);
    assert_eq!(resolve_color_scheme(ColorScheme::Light, true), Light);
    assert_eq!(resolve_color_scheme(ColorScheme::Dark, false), Dark);
}

#[test]
fn variant_returns_the_matching_scheme() {
    let palette = get_palette(PaletteId::Nord);
    assert_eq!(palette.variant(ResolvedScheme::Light), &palette.light);
    assert_eq!(palette.variant(ResolvedScheme::Dark), &palette.dark);
    assert_ne!(palette.light, palette.dark);
}
