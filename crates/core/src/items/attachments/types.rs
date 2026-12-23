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
    /// Lower-cased. An attachment matches when its lower-cased name contains this.
    pub name: &'static str,
    pub kind: AttachmentKind,
}
