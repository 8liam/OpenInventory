use super::super::contrast::parse_color;
use super::{Deficiency, darken_oklab, delta_e, simulate_deficiency, to_hex, to_oklab};
use crate::test_support::{assert_close, theme_golden};

#[test]
fn golden_colours_measure_and_convert_the_same() {
    for pair in &theme_golden().pairs {
        let color = parse_color(&pair.color).unwrap();
        let other = parse_color(&pair.other).unwrap();
        assert_close(delta_e(color, other), pair.delta_e, &pair.color);
        for (actual, expected) in to_oklab(color).iter().zip(&pair.oklab) {
            assert_close(*actual, *expected, &pair.color);
        }
        assert_eq!(to_hex(color), pair.hex);
        let seen = |deficiency| to_hex(simulate_deficiency(color, deficiency));
        assert_eq!(
            seen(Deficiency::Deuteranopia),
            pair.deuteranopia,
            "{}",
            pair.color
        );
        assert_eq!(
            seen(Deficiency::Protanopia),
            pair.protanopia,
            "{}",
            pair.color
        );
        assert_eq!(
            to_hex(darken_oklab(color, 0.7)),
            pair.darkened,
            "{}",
            pair.color
        );
    }
}
