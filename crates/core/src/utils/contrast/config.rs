pub(super) const CHANNEL_MAX: f64 = 255.0;
pub(super) const LINEAR_THRESHOLD: f64 = 0.04045;
pub(super) const LINEAR_DIVISOR: f64 = 12.92;
pub(super) const GAMMA_OFFSET: f64 = 0.055;
pub(super) const GAMMA_DIVISOR: f64 = 1.055;
pub(super) const GAMMA_EXPONENT: f64 = 2.4;
pub(super) const LUMINANCE_WEIGHTS: [f64; 3] = [0.2126, 0.7152, 0.0722];
pub(super) const CONTRAST_OFFSET: f64 = 0.05;
pub(super) const HEX_RADIX: u32 = 16;
pub(super) const PERCENT: f64 = 100.0;

/// Oklab to LMS (Björn Ottosson): the weights of a and b. Lightness always weighs 1.
pub(super) const LMS_FROM_LAB: [[f64; 2]; 3] = [
    [0.3963377774, 0.2158037573],
    [-0.1055613458, -0.0638541728],
    [-0.0894841775, -1.291485548],
];
pub(super) const RGB_FROM_LMS: [[f64; 3]; 3] = [
    [4.0767416621, -3.3077115913, 0.2309699292],
    [-1.2684380046, 2.6097574011, -0.3413193965],
    [-0.0041960863, -0.7034186147, 1.707614701],
];
pub(crate) const DEGREES_PER_HALF_TURN: f64 = 180.0;
