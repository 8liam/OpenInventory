//! Reads the CSS colours the theme and the item data are written in.

use gpui::Rgba;
use std::collections::HashMap;

/// The custom properties a colour may refer to, and which side of `light-dark()` holds.
pub struct ColorContext<'a> {
    pub variables: &'a HashMap<String, String>,
    pub is_dark: bool,
}

/// `var()` inside `var()` ends here, so a property that names itself is not followed for ever.
const MAX_DEPTH: usize = 8;
const CHANNEL_MAX: f32 = 255.0;
const PERCENT: f32 = 100.0;

/// `transparent`, `#rgb`, `#rrggbb`, `rgb(r g b / a)`, `var(--name, fallback)` or
/// `light-dark(light, dark)`; `None` for anything else.
pub fn parse_css_color(css: &str, context: &ColorContext<'_>) -> Option<Rgba> {
    parse(css, context, MAX_DEPTH)
}

fn parse(css: &str, context: &ColorContext<'_>, depth: usize) -> Option<Rgba> {
    let css = css.trim();
    let depth = depth.checked_sub(1)?;
    if css == "transparent" {
        return Some(Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        });
    }
    if let Some(arguments) = function(css, "var") {
        let (name, fallback) = split_argument(arguments);
        return context
            .variables
            .get(name)
            .and_then(|value| parse(value, context, depth))
            .or_else(|| parse(fallback?, context, depth));
    }
    if let Some(arguments) = function(css, "light-dark") {
        let (light, dark) = split_argument(arguments);
        let chosen = if context.is_dark { dark? } else { light };
        return parse(chosen, context, depth);
    }
    if let Some(arguments) = function(css, "rgb") {
        return parse_rgb(arguments);
    }
    parse_hex(css)
}

fn function<'a>(css: &'a str, name: &str) -> Option<&'a str> {
    css.strip_prefix(name)?.strip_prefix('(')?.strip_suffix(')')
}

/// The first argument, and everything after its comma.
fn split_argument(arguments: &str) -> (&str, Option<&str>) {
    let mut depth = 0_u32;
    for (at, character) in arguments.char_indices() {
        match character {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                return (arguments[..at].trim(), Some(arguments[at + 1..].trim()));
            }
            _ => {}
        }
    }
    (arguments.trim(), None)
}

fn parse_rgb(arguments: &str) -> Option<Rgba> {
    let (channels, alpha) = match arguments.split_once('/') {
        Some((channels, alpha)) => (channels, parse_alpha(alpha.trim())?),
        None => (arguments, 1.0),
    };
    let mut channels = channels
        .split_whitespace()
        .map(|channel| channel.parse::<f32>().ok().map(|value| value / CHANNEL_MAX));
    Some(Rgba {
        r: channels.next()??,
        g: channels.next()??,
        b: channels.next()??,
        a: alpha,
    })
}

fn parse_alpha(text: &str) -> Option<f32> {
    match text.strip_suffix('%') {
        Some(percent) => percent.parse::<f32>().ok().map(|value| value / PERCENT),
        None => text.parse().ok(),
    }
}

fn parse_hex(css: &str) -> Option<Rgba> {
    let digits = css.strip_prefix('#')?;
    let wide = match digits.len() {
        3 => digits.chars().flat_map(|digit| [digit, digit]).collect(),
        6 => digits.to_owned(),
        _ => return None,
    };
    let [_, r, g, b] = u32::from_str_radix(&wide, 16).ok()?.to_be_bytes();
    let channel = |value: u8| f32::from(value) / CHANNEL_MAX;
    Some(Rgba {
        r: channel(r),
        g: channel(g),
        b: channel(b),
        a: 1.0,
    })
}

/// `color-mix(in srgb, first share, second)` for two opaque colours; `share` is 0 to 1.
pub fn mix(first: Rgba, second: Rgba, share: f32) -> Rgba {
    let channel = |first: f32, second: f32| first * share + second * (1.0 - share);
    Rgba {
        r: channel(first.r, second.r),
        g: channel(first.g, second.g),
        b: channel(first.b, second.b),
        a: channel(first.a, second.a),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(css: &str, is_dark: bool) -> Option<[u8; 4]> {
        let variables = HashMap::from([
            ("--ink".to_owned(), "#102030".to_owned()),
            ("--loop".to_owned(), "var(--loop)".to_owned()),
        ]);
        let context = ColorContext {
            variables: &variables,
            is_dark,
        };
        parse_css_color(css, &context).map(|color| u32::from(color).to_be_bytes())
    }

    #[test]
    fn reads_every_form_the_palettes_and_the_item_data_use() {
        assert_eq!(read("#a0ff69", false), Some([0xa0, 0xff, 0x69, 0xff]));
        assert_eq!(read("#fa0", false), Some([0xff, 0xaa, 0x00, 0xff]));
        assert_eq!(read("rgb(255 0 51 / 0.2)", false), Some([255, 0, 51, 51]));
        assert_eq!(read("rgb(1 2 3 / 100%)", false), Some([1, 2, 3, 255]));
        assert_eq!(read("transparent", false), Some([0; 4]));
        assert_eq!(read("var(--ink)", false), Some([0x10, 0x20, 0x30, 0xff]));
    }

    #[test]
    fn a_missing_property_falls_back_and_light_dark_follows_the_scheme() {
        let css = "var(--data-ff0000, light-dark(#aa0000, #ff0000))";
        assert_eq!(read(css, false), Some([0xaa, 0, 0, 0xff]));
        assert_eq!(read(css, true), Some([0xff, 0, 0, 0xff]));
        assert_eq!(read("var(--nothing)", true), None);
    }

    #[test]
    fn nonsense_and_endless_references_are_refused() {
        for css in ["", "red", "#12", "#gggggg", "rgb(1 2)", "var(--loop)"] {
            assert_eq!(read(css, false), None, "{css}");
        }
    }
}
