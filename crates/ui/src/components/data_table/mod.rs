//! A sortable table that draws only the rows in view.

pub mod config;
mod fit;
mod header;
mod order;
mod row;
mod skeleton;
mod sort;
mod types;
mod view;

pub use fit::Track;
pub use order::Order;
pub use skeleton::{SkeletonColumn, TableSkeleton};
pub use sort::{Sorter, compare_text};
pub use types::{Align, Column, Columns, Compact, Sort, SortOption, SortValue};
pub use view::{DataTable, TableOptions};
