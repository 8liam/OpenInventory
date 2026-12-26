//! An area chart of money over time: an accent line over a flat wash, hairlines behind it, and a
//! crosshair where the pointer is.

mod config;
mod draw;
mod line;
mod plot;
mod view;

pub use config::HEIGHT;
pub use plot::{ChartPoint, Plot, TimeLabels};
pub use view::value_chart;
