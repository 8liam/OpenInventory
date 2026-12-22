//! What the component tests share: mounting, finding elements as a user would, acting on them,
//! and comparing the DOM with what React rendered.

mod actions;
mod golden;
mod mount;
mod query;

pub use actions::{click, fire, hover, press, type_text};
pub use golden::Golden;
pub use mount::{mount, settle, sleep, until};
pub use query::{
    all, button, buttons_named, exists, find, focused, maybe, named, shows_text, text_of,
};
