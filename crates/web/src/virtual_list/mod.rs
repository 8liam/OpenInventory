//! Windowed lists: only the rows near the visible part of a scroll container are mounted. This
//! covers what the app uses of @tanstack/react-virtual: a scrolling element, overscan, gaps,
//! padding, rows measured after they are drawn, and scrolling to a row.
//!
//! Follows TanStack Virtual by Tanner Linsley, MIT. See `CREDITS.md`.

mod layout;
mod virtualizer;

pub use layout::Spacing;
pub use virtualizer::{Virtualizer, use_virtualizer};
