//! A flashbang painted in a theme's colours: the tube and the caps take the primary, the band the
//! accent, the vent holes the card, and the head, the spoon and the ring the text colour.

use crate::theme::{Colors, mix};
use gpui::{Hsla, Rgba};
use std::fmt::Write;

/// The art is drawn upright in a box of this size.
pub const BOX: (f32, f32) = (220.0, 240.0);
/// Where the grenade stands in the box, and the point in it that it tilts around.
const OFFSET: (f32, f32) = (46.0, 22.0);
const PIVOT: (f32, f32) = (68.0, 100.0);

const BLACK: Rgba = grey(0.0);
const WHITE: Rgba = grey(1.0);
/// How much of the primary is left in the lit and the dark edge of the tube, in the caps and in the
/// rims of the holes.
const LIT: f32 = 0.8;
const DARK: f32 = 0.42;
const CAP: f32 = 0.26;
const CAP_EDGE: f32 = 0.08;
const RIM: f32 = 0.25;
const HEAD: f32 = 0.42;
const BAND_EDGE: f32 = 0.7;

const HOLES: [(f32, f32); 5] = [
    (48.0, 66.0),
    (65.0, 66.0),
    (47.0, 111.0),
    (64.0, 111.0),
    (55.5, 134.0),
];
const CAPS: [&str; 2] = [
    "M33 30 H79 L84 35 V46 L79 51 H33 L28 46 V35Z",
    "M30 148 H82 L88 154 V172 L82 178 H30 L24 172 V154Z",
];
/// The edges of the caps' faces: x, and from where to where.
const CAP_LINES: [(u8, u8, u8); 4] = [(42, 31, 50), (70, 31, 50), (40, 149, 177), (72, 149, 177)];
/// Lines that stand for the stamped text: x, y and width.
const STAMPS: [(u8, u8, u8); 5] = [
    (46, 38, 10),
    (58, 38, 8),
    (49, 43, 15),
    (44, 158, 26),
    (48, 163, 18),
];
const SPOON: &str = "M72 18 C84 18 84 28 83 46 L82 150 Q82 164 88 172";

const fn grey(level: f32) -> Rgba {
    Rgba {
        r: level,
        g: level,
        b: level,
        a: 1.0,
    }
}

/// `#rrggbb`, without the transparency.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "channels are 0 to 1"
)]
pub(super) fn hex(color: Rgba) -> String {
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    let [r, g, b] = [color.r, color.g, color.b].map(byte);
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// How the grenade stands: tilted around its own middle, then around the middle of the box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub angle: f32,
    pub turn: f32,
}

/// The grenade as an SVG.
pub fn flashbang(colors: &Colors, pose: Pose) -> String {
    let rgba = |color: Hsla| Rgba::from(color);
    let (body, accent) = (rgba(colors.primary), rgba(colors.accent));
    let (ink, card) = (hex(rgba(colors.foreground)), hex(rgba(colors.card)));
    let shaded = |share| hex(mix(body, BLACK, share));
    let head = hex(mix(rgba(colors.foreground), BLACK, HEAD));
    let band = (hex(accent), hex(mix(accent, BLACK, BAND_EDGE)));
    let mut art = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><defs><linearGradient id="tube"><stop offset="0" stop-color="{lit}"/><stop offset=".28" stop-color="{middle}"/><stop offset="1" stop-color="{dark}"/></linearGradient><linearGradient id="cap"><stop offset="0" stop-color="{edge}"/><stop offset="1" stop-color="{cap}"/></linearGradient></defs><g transform="rotate({turn} {center_x} {center_y}) translate({x} {y}) rotate({angle} {pivot_x} {pivot_y})"><rect x="36" y="50" width="40" height="100" fill="url(#tube)"/>"##,
        width = BOX.0,
        height = BOX.1,
        lit = hex(mix(body, WHITE, LIT)),
        middle = hex(body),
        dark = shaded(DARK),
        edge = shaded(CAP_EDGE),
        cap = shaded(CAP),
        turn = pose.turn,
        center_x = BOX.0 / 2.0,
        center_y = BOX.1 / 2.0,
        x = OFFSET.0,
        y = OFFSET.1,
        angle = pose.angle,
        pivot_x = PIVOT.0,
        pivot_y = PIVOT.1,
    );
    let rim = shaded(RIM);
    for (x, y) in HOLES {
        add(
            &mut art,
            format_args!(
                r#"<circle cx="{x}" cy="{y}" r="7.4" fill="{rim}"/><circle cx="{x}" cy="{y}" r="6" fill="{card}"/><circle cx="{glint_x}" cy="{glint_y}" r="3.2" fill="{fill}" opacity=".55"/>"#,
                glint_x = x - 1.4,
                glint_y = y + 1.6,
                fill = band.0,
            ),
        );
    }
    add(
        &mut art,
        format_args!(
            r#"<rect x="33" y="85" width="46" height="13" rx="2" fill="{}" stroke="{}"/>"#,
            band.0, band.1
        ),
    );
    for cap in CAPS {
        add(
            &mut art,
            format_args!(
                r#"<path d="{cap}" fill="url(#cap)" stroke="{ink}" stroke-opacity=".25"/>"#
            ),
        );
    }
    for (x, from, to) in CAP_LINES {
        add(
            &mut art,
            format_args!(r##"<path d="M{x} {from}V{to}" stroke="#000000" stroke-opacity=".22"/>"##),
        );
    }
    for (x, y, width) in STAMPS {
        add(
            &mut art,
            format_args!(
                r#"<rect x="{x}" y="{y}" width="{width}" height="2" rx="1" fill="{ink}" opacity=".5"/>"#
            ),
        );
    }
    add(
        &mut art,
        format_args!(
            r##"<path d="M40 31 V21 Q40 8 53 8 H62 Q74 8 74 20 V31Z" fill="{head}"/><rect x="62" y="3" width="13" height="8" rx="3" fill="{head}"/><g fill="none" stroke-linecap="round" stroke-linejoin="round"><path d="{SPOON}" stroke="#000000" stroke-width="5.6" stroke-opacity=".3"/><g stroke="{ink}"><path d="{SPOON}" stroke-width="3.6"/><path d="M74 16L92 12" stroke-width="2.4"/><circle cx="106" cy="24" r="14" stroke-width="3"/></g></g></g></svg>"##
        ),
    );
    art
}

fn add(art: &mut String, part: std::fmt::Arguments<'_>) {
    // Writing to a `String` cannot fail.
    let _ = art.write_fmt(part);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;
    use oi_core::theme::{PaletteId, ResolvedScheme};

    #[test]
    fn a_grenade_has_the_colours_of_its_theme() {
        let nord = Theme::new(PaletteId::Nord, ResolvedScheme::Dark).colors;
        let art = flashbang(
            &nord,
            Pose {
                angle: 12.0,
                turn: 0.0,
            },
        );
        // The primary, the accent, the card, the text, and 42% of the primary over black.
        for color in ["#88c0d0", "#81a1c1", "#3b4252", "#eceff4", "#395157"] {
            assert!(art.contains(color), "{color}");
        }
        assert!(art.contains("rotate(12 68 100)"));
    }
}
