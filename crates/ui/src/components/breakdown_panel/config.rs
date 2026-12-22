use oi_core::items::dashboard_types::{Dashboard, Slice};
pub use oi_core::theme::NEUTRAL_COLOR as OTHER_COLOR;

/// How a tab's slices are coloured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BreakdownScheme {
    /// A hue per place in the list, unless the slice brings CS2's own rarity colour.
    Categorical,
    /// A one-hue ramp from Factory New to Battle-Scarred.
    Wear,
}

/// The question the panel answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BreakdownKey {
    Category,
    Rarity,
    Wear,
    Location,
}

impl BreakdownKey {
    pub const ALL: [Self; 4] = [Self::Category, Self::Rarity, Self::Wear, Self::Location];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Category => "Type",
            Self::Rarity => "Rarity",
            Self::Wear => "Wear",
            Self::Location => "Location",
        }
    }

    pub const fn scheme(self) -> BreakdownScheme {
        match self {
            Self::Wear => BreakdownScheme::Wear,
            Self::Category | Self::Rarity | Self::Location => BreakdownScheme::Categorical,
        }
    }

    pub fn slices(self, dashboard: &Dashboard) -> Vec<Slice> {
        match self {
            Self::Category => dashboard.by_category.clone(),
            Self::Rarity => dashboard.by_rarity.clone(),
            Self::Wear => dashboard.by_wear.clone(),
            Self::Location => {
                let locations = dashboard.by_location.iter();
                locations.map(|location| location.slice.clone()).collect()
            }
        }
    }
}

pub const DEFAULT_TAB: BreakdownKey = BreakdownKey::Category;
pub const ROW_LIMIT: usize = 8;
