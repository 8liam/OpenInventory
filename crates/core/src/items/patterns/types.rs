//! Tier lists, compiled into the binary from `data/patterns/`.

/// One tier of a pattern group: the paint seeds in it, with an optional label that overrides the
/// group's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternTier {
    pub seeds: &'static [u32],
    pub label: Option<&'static str>,
}

/// A family of patterns with its own tier numbering (for example "Blue gem" or "Double Web").
/// `tiers[0]` is T1, the most valuable; a tier may be empty when a source skips a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternGroup {
    pub label: &'static str,
    /// When set, the group only applies to these paint kits (Doppler and Gamma Doppler phases).
    pub paint_indexes: Option<&'static [u32]>,
    pub tiers: &'static [PatternTier],
}

/// Seed tiers for one weapon and finish: the same seed ranks differently on each weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternTable {
    pub weapon: &'static str,
    pub finish: &'static str,
    pub groups: &'static [PatternGroup],
}

/// A tiered Doppler or Gamma Doppler phase, identified by its paint kit id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhaseEntry {
    pub paint_index: u32,
    pub label: &'static str,
    pub tier: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhaseTable {
    pub weapon: &'static str,
    pub finish: &'static str,
    pub tier_count: u32,
    pub phases: &'static [PhaseEntry],
}

/// The tier a skin earns, with enough context to explain it ("Tier 1 of 3 for AK-47 Case
/// Hardened").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternTierMatch {
    pub weapon: &'static str,
    pub finish: &'static str,
    /// The pattern family the tier belongs to, such as "Blue gem" or "Double Web".
    pub group: &'static str,
    /// Short name for the pattern or phase, such as "Blue gem" or "Sapphire".
    pub label: &'static str,
    pub tier: u32,
    pub tier_count: u32,
    /// The paint seed for seed patterns; `None` for phases.
    pub seed: Option<u32>,
}

/// What decides a skin's tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternTierSubject<'a> {
    pub name: &'a str,
    pub paint_seed: Option<u32>,
    pub paint_index: Option<u32>,
}
