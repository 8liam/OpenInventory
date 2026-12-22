//! What the component tests share: mounting, finding elements as a user would, acting on them,
//! answering for the server, and comparing the DOM with what React rendered.

mod actions;
mod download;
mod fake_api;
pub mod fixtures;
mod golden;
mod mount;
mod query;

pub use actions::{click, fire, hover, hover_at, press, type_text};
pub use download::download;
pub use fake_api::{FakeApi, Gate, Reply};
pub use golden::{Golden, same_place};
pub use mount::{
    Mounted, SPACER_ID, go_to, mount, mount_at, settle, sleep, unmount_leftovers, until,
};
pub use query::{all, button, exists, find, focused, holding, maybe, named, shows_text, text_of};
