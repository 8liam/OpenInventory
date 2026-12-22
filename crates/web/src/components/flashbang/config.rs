//! Geometry of the flashbang art (an upright grenade in a 220 x 240 box), and how theme tokens
//! colour it. Numbers used only as attributes are written as text.

pub const VIEW_BOX: &str = "0 0 220 240";
/// Where the grenade sits in the box.
pub const OFFSET: &str = "46 22";
/// The point it tilts around.
pub const PIVOT: &str = "68 100";
pub const DEFAULT_ANGLE: f64 = 12.0;
/// Rendered size at scale 1, in px.
pub const WIDTH: &str = "64";
pub const HEIGHT: &str = "70";
pub const BLACK: &str = "#000";
pub const WHITE: &str = "#fff";

/// Percent of the primary kept when shading the tube's lit edge, shadow edge and the caps.
pub const SHADE_LIT: f64 = 80.0;
pub const SHADE_DARK: f64 = 42.0;
pub const SHADE_CAP_EDGE: f64 = 8.0;
pub const SHADE_CAP: f64 = 26.0;
pub const SHADE_INK: f64 = 25.0;
/// Percent of the accent kept in the outline of the ring band.
pub const SHADE_BAND: f64 = 70.0;
/// Darkening of the head (mixed from the text colour with black).
pub const SHADE_HEAD: f64 = 42.0;

/// The vent holes, as (x, y).
pub const HOLES: [(f64, f64); 5] = [
    (48.0, 66.0),
    (65.0, 66.0),
    (47.0, 111.0),
    (64.0, 111.0),
    (55.5, 134.0),
];
pub const HOLE_RADIUS: &str = "7.4";
pub const HOLE_INNER: &str = "6";
pub const GLINT_RADIUS: &str = "3.2";
pub const GLINT_OFFSET: (f64, f64) = (-1.4, 1.6);
pub const GLINT_OPACITY: &str = "0.55";

/// The top and the bottom cap.
pub const CAPS: [&str; 2] = [
    "M33 30 H79 L84 35 V46 L79 51 H33 L28 46 V35Z",
    "M30 148 H82 L88 154 V172 L82 178 H30 L24 172 V154Z",
];
/// Vertical edges of the hex-nut faces, as (x, y1, y2).
pub const CAP_EDGES: [(u32, u32, u32); 4] =
    [(42, 31, 50), (70, 31, 50), (40, 149, 177), (72, 149, 177)];
/// Stamped text on the caps, as (x, y, width).
pub const STAMPS: [(u32, u32, u32); 5] = [
    (46, 38, 10),
    (58, 38, 8),
    (49, 43, 15),
    (44, 158, 26),
    (48, 163, 18),
];
pub const HEAD: &str = "M40 31 V21 Q40 8 53 8 H62 Q74 8 74 20 V31Z";
pub const SPOON: &str = "M72 18 C84 18 84 28 83 46 L82 150 Q82 164 88 172";

pub const SPOON_STROKE: &str = "3.6";
pub const SPOON_OUTLINE_STROKE: &str = "5.6";
pub const PIN_STROKE: &str = "2.4";
pub const RING_STROKE: &str = "3";
pub const OUTLINE_OPACITY: &str = "0.3";
pub const EDGE_LINE_OPACITY: &str = "0.22";
pub const STAMP_OPACITY: &str = "0.5";
