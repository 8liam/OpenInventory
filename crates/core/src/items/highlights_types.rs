use super::patterns::types::PatternTierMatch;
use crate::utils::string_enum;

string_enum! {
    pub enum HighlightKind {
        Float = "float",
        Pattern = "pattern",
        Craft = "craft",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HighlightReason {
    pub kind: HighlightKind,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemHighlights {
    pub reasons: Vec<HighlightReason>,
    /// Set when the skin's seed or phase is in a sourced tier list; T1 is the most valuable.
    pub tier: Option<PatternTierMatch>,
}
