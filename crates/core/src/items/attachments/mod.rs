//! Stickers and charms that make a craft or an item notable.

pub mod types;

use types::{AttachmentKind, NotableAttachment};

include!(concat!(env!("OUT_DIR"), "/attachments.rs"));

/// True when a sticker or charm called `name` is on the list.
pub fn is_notable(kind: AttachmentKind, name: &str) -> bool {
    let name = name.to_lowercase();
    NOTABLE_ATTACHMENTS
        .iter()
        .any(|entry| entry.kind == kind && name.contains(entry.name))
}
