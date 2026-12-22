use super::{contrast_ratio, parse_color, relative_luminance};
use crate::test_support::{assert_close, theme_golden};

const TOLERANCE: f64 = 0.01;

fn contrast(first: &str, second: &str) -> f64 {
    contrast_ratio(parse_color(first).unwrap(), parse_color(second).unwrap())
}

fn luminance(color: &str) -> f64 {
    relative_luminance(parse_color(color).unwrap())
}

#[test]
fn black_on_white_is_21_to_1() {
    assert!((contrast("#000000", "#ffffff") - 21.0).abs() < TOLERANCE);
}

#[test]
fn identical_colours_are_1_to_1_and_the_order_does_not_matter() {
    assert_eq!(contrast("#777", "#777"), 1.0);
    assert_eq!(
        contrast("#123456", "#fedcba"),
        contrast("#fedcba", "#123456")
    );
}

#[test]
fn matches_the_published_wcag_ratio_for_767676_on_white() {
    assert!((contrast("#767676", "#ffffff") - 4.54).abs() < TOLERANCE);
}

#[test]
fn short_hex_expands() {
    assert_eq!(parse_color("#fff").unwrap(), [1.0, 1.0, 1.0]);
    assert_eq!(luminance("#000"), 0.0);
}

#[test]
fn oklch_white_and_black_convert_to_srgb_extremes() {
    assert!((luminance("oklch(100% 0 0)") - 1.0).abs() < TOLERANCE);
    assert!(luminance("oklch(0% 0 0)") < TOLERANCE);
}

#[test]
fn golden_colours_parse_or_fail_the_same_way() {
    let golden = theme_golden();
    for (color, channels, expected_luminance) in &golden.parsed {
        let parsed = parse_color(color).unwrap();
        for (actual, expected) in parsed.iter().zip(channels) {
            assert_close(*actual, *expected, color);
        }
        assert_close(luminance(color), *expected_luminance, color);
    }
    for (color, message) in &golden.rejected {
        assert_eq!(&parse_color(color).unwrap_err().to_string(), message);
    }
}

#[test]
fn golden_pairs_have_the_same_contrast() {
    for pair in &theme_golden().pairs {
        assert_close(
            contrast(&pair.color, &pair.other),
            pair.contrast,
            &pair.color,
        );
    }
}
