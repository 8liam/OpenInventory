//! The lucide icons the app uses, drawn with the attributes lucide-react gives them.
//!
//! Icons from Lucide (ISC) and Feather by Cole Bemis (MIT). See `CREDITS.md`.

mod component;
mod data;

pub use component::Icon;
pub use data::*;

/// One icon's drawing, on lucide's 24 by 24 grid.
#[derive(Debug, PartialEq, Eq)]
pub struct IconData {
    /// The classes lucide-react puts on every use of the icon.
    pub class: &'static str,
    /// The shapes inside the `<svg>`.
    pub children: &'static str,
}

/// How components and configs hold an icon.
pub type IconRef = &'static IconData;
