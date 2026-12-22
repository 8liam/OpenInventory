//! What the component tests share: mounting, finding elements as a user would, acting on them,
//! and comparing the DOM with what React rendered.

mod actions;
mod download;
mod golden;
mod mount;
mod query;

pub use actions::{click, fire, hover, hover_at, press, type_text};
pub use download::download;
pub use golden::Golden;
pub use mount::{Mounted, mount, settle, sleep, until};
pub use query::{all, button, exists, find, focused, maybe, named, shows_text, text_of};
