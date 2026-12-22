#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RarityChartSlice {
    pub label: String,
    /// Drives the slice's size; always the same as `count` here.
    pub value: u32,
    pub count: u32,
    /// CSS colour, with its `#`.
    pub color: String,
}
