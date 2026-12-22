use crate::test_support::theme_golden;
use crate::theme::{
    ColorScheme, PaletteId, ResolvedScheme, categorical_color, data_color, get_palette, palettes,
    theme_properties, wear_color,
};
use crate::utils::css_color::mix_colors;

/// Reads an id the way settings and `data-` attributes spell it.
fn from_text<T: serde::de::DeserializeOwned>(text: &str) -> T {
    serde_json::from_value(text.into()).unwrap()
}

#[test]
fn every_theme_writes_the_same_properties_in_the_same_order() {
    let golden = theme_golden();
    assert_eq!(
        golden.themes.len(),
        PaletteId::ALL.len() * ResolvedScheme::ALL.len()
    );
    for theme in &golden.themes {
        let palette: PaletteId = from_text(&theme.palette);
        let scheme: ResolvedScheme = from_text(&theme.scheme);
        let properties: Vec<_> = theme_properties(palette, scheme)
            .unwrap()
            .into_iter()
            .map(|property| (property.name, property.value))
            .collect();
        assert_eq!(
            properties, theme.writes,
            "{} {}",
            theme.palette, theme.scheme
        );
        assert_eq!(palette.as_str(), theme.dataset.palette);
        assert_eq!(scheme.as_str(), theme.dataset.theme);
    }
}

#[test]
fn palettes_keep_their_order_ids_and_names() {
    let listed: Vec<_> = palettes()
        .map(|palette| (palette.id.as_str(), palette.name))
        .collect();
    let expected: Vec<_> = theme_golden()
        .names
        .iter()
        .map(|(id, name)| (id.as_str(), name.as_str()))
        .collect();
    assert_eq!(listed, expected);
    for id in PaletteId::ALL {
        assert_eq!(get_palette(id).id, id);
    }
}

#[test]
fn colour_schemes_are_spelled_as_stored() {
    for scheme in ColorScheme::ALL {
        assert_eq!(from_text::<ColorScheme>(scheme.as_str()), scheme);
    }
}

#[test]
fn chart_colours_match() {
    let golden = theme_golden();
    for (hex, expected) in &golden.data_colors {
        assert_eq!(&data_color(hex).unwrap(), expected, "{hex}");
    }
    for (index, expected) in golden.categorical.iter().enumerate() {
        assert_eq!(&categorical_color(index), expected);
    }
    for (index, expected) in golden.wear.iter().enumerate() {
        assert_eq!(&wear_color(index), expected);
    }
}

#[test]
fn mixed_colours_match() {
    for (a, b, percent, expected) in &theme_golden().mixed {
        assert_eq!(&mix_colors(a, b, *percent), expected);
    }
}
