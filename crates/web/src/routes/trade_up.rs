use crate::router::{Search, VIEW_KEY};
use leptos::prelude::*;

/// Which half of the trade-up page is open (`?view=`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TradeUpView {
    #[default]
    TradeUp,
    Finder,
}

impl TradeUpView {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TradeUp => "tradeup",
            Self::Finder => "finder",
        }
    }

    /// The view a search names; anything unknown opens the trade-up itself.
    pub fn from_search(search: &Search) -> Self {
        match search.text(VIEW_KEY) {
            Some(view) if view == Self::Finder.as_str() => Self::Finder,
            _ => Self::TradeUp,
        }
    }
}

/// Still to be ported from `src/routes/tradeup.tsx`.
#[component]
pub fn TradeUpPage() -> impl IntoView {}
