//! The contracts the finder found, and what stands in their place without any.

mod contract;
mod details;
mod skeleton;
mod view;

pub use skeleton::finder_skeleton;
pub use view::{OpenContract, TradeUpFinderResults, no_contracts};
