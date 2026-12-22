//! The ring of shares, with the total or the highlighted slice written in its middle.

mod ring;
mod view;

pub use ring::slice_at;
pub use view::{Readout, donut_chart, donut_skeleton};
