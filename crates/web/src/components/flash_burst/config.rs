pub const VIEW_BOX: &str = "0 0 150 150";
pub const CENTER: f64 = 75.0;
pub const RAY_COUNT: u32 = 12;
pub const RAY_INNER: f64 = 22.0;
pub const RAY_LONG: f64 = 60.0;
pub const RAY_SHORT: f64 = 44.0;
pub const RAY_OPACITY: &str = "0.85";
pub const RAY_WIDTH_LONG: &str = "4";
pub const RAY_WIDTH_SHORT: &str = "3";
pub const CORE_RADIUS: &str = "40";

#[derive(Clone, Copy)]
pub enum StopColor {
    White,
    Accent,
    Primary,
}

pub struct Stop {
    pub offset: &'static str,
    pub color: StopColor,
    pub opacity: &'static str,
}

const fn stop(offset: &'static str, color: StopColor, opacity: &'static str) -> Stop {
    Stop {
        offset,
        color,
        opacity,
    }
}

/// Gradient stops of the glow: white heart, accent, primary, fading out.
pub const STOPS: [Stop; 4] = [
    stop("0", StopColor::White, "1"),
    stop("0.35", StopColor::Accent, "0.85"),
    stop("0.7", StopColor::Primary, "0.35"),
    stop("1", StopColor::Primary, "0"),
];
pub const WHITE: &str = "#fff";
/// Animated by the `flash-core` and `flash-rays` rules in index.css (off under reduced motion).
pub const CORE_CLASS: &str = "flash-core";
pub const RAYS_CLASS: &str = "flash-rays";
