use crate::components::inline_editor::EditorOptions;
use gpui::{Pixels, px};
use oi_core::copy::storage::items;
use oi_core::storage::config::storage_limits::{UNIT_CAPACITY, UNIT_NAME_MAX_LENGTH};
use oi_core::utils::js_text::js_trim;
use oi_core::utils::plural_types::PluralForms;

pub const MOST_PICTURES: usize = 4;
pub const PICTURE: f32 = 28.0;
pub const PADDING: Pixels = px(12.0);
pub const BORDER: Pixels = px(1.0);
pub const WARNING_ICON: f32 = 12.0;
pub const PENCIL: f32 = 13.0;
pub const PENCIL_SIDE: Pixels = px(24.0);

/// The dots, one for each place in the unit: 50 by 20.
pub const COLUMNS: u32 = 50;
/// A dot's radius, as a part of the room it has.
pub const DOT_RADIUS: f32 = 0.32;
/// From this many items the count turns amber: 95% of what fits.
pub const NEARLY_FULL_AT: u32 = UNIT_CAPACITY / 100 * 95;

pub const ITEMS: PluralForms = PluralForms {
    one: items::ONE,
    other: items::OTHER,
};
pub const FULL: &str = "Full";
pub const NEARLY_FULL: &str = "Nearly full";
pub const RENAME: &str = "Rename storage unit";
pub const NAME_EDITOR: EditorOptions = EditorOptions {
    label: "Storage unit name",
    save: "Save name",
    placeholder: "",
    max_length: UNIT_NAME_MAX_LENGTH,
    height: px(28.0),
    button_side: PENCIL_SIDE,
    max_width: None,
    change: name_to_save,
};

/// A unit cannot be without a name, so an empty one changes nothing.
fn name_to_save(draft: &str, saved: &str) -> Option<String> {
    let name = js_trim(draft);
    (!name.is_empty() && name != saved).then(|| name.to_owned())
}

pub fn rename_label(name: &str) -> String {
    format!("{RENAME}: {name}")
}

pub fn slots(used: u32, capacity: u32) -> String {
    format!("{used} of {capacity} slots used")
}

pub fn capacity(count: &str, capacity: &str) -> String {
    format!("{count} / {capacity}")
}

#[cfg(test)]
mod tests {
    use super::name_to_save;

    #[test]
    fn only_another_name_is_saved() {
        assert_eq!(name_to_save(" Skins ", "Skins"), None);
        assert_eq!(name_to_save("  ", "Skins"), None);
        assert_eq!(name_to_save(" Cases ", "Skins").as_deref(), Some("Cases"));
    }
}
