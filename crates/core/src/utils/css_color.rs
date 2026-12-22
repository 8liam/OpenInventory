/// `color-mix` of `a` (at `percent_of_a`) with `b`; both can be any CSS colour, including `var()`.
pub fn mix_colors(a: &str, b: &str, percent_of_a: f64) -> String {
    format!("color-mix(in srgb, {a} {percent_of_a}%, {b})")
}
