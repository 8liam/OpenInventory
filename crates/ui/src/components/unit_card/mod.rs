//! A storage unit: its name, what is in it and how full it is.

mod config;
mod crate_dots;
mod view;

pub use config::{ITEMS, NAME_EDITOR};
pub use view::{UnitCard, UnitContents};
