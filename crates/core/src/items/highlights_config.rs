pub const FLOAT_LABEL_PREFIX: &str = "Float";
pub const CRAFT_LABEL: &str = "Sticker craft";
pub const SEED_MARKER: &str = "#";

/// Sort ranks for highlights-first order. Tiered items rank by their tier number, far below these.
pub mod rank {
    pub const UNTIERED: u32 = 1_000;
    pub const NONE: u32 = 1_001;
    /// Exceeds any item price, so price only breaks ties.
    pub const PRICE_SPAN: f64 = 1_000_000_000.0;
}
