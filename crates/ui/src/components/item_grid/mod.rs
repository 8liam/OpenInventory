//! Items as cards, of which only the rows in view are drawn.

mod columns;
pub mod config;
mod header;
pub(super) mod rows;
mod view;

pub use view::ItemGrid;
