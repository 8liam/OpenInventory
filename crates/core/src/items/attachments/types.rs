use crate::utils::string_enum;

string_enum! {
    pub enum AttachmentKind {
        Sticker = "sticker",
        Charm = "charm",
    }
}

/// One entry of `data/attachments.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotableAttachment {
    /// An attachment matches when its name contains this, ignoring case.
    pub name: &'static str,
    pub kind: AttachmentKind,
}
