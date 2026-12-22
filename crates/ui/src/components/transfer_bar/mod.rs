//! What can be done with the selected items.

pub mod config;
mod destination;
mod form;
mod send;
mod view;

pub use send::connect;
pub use view::{Move, TransferBar, TransferBarEvent};
