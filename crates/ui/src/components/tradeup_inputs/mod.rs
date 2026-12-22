//! The inputs of a trade-up: a place for each, and the list of skins that can go into them.

mod candidates;
mod config;
mod row;
mod slots;
mod view;

pub use candidates::{Candidates, Picks};
pub use view::{TradeUpInputs, TradeUpInputsEvent};
