use super::{Persisted, Store};
use oi_core::items::view_mode::{DEFAULT_VIEW_MODE, ItemViewMode, VIEW_MODE_STORAGE_KEY};

/// One choice shared by Items and Storage, remembered between visits.
pub static VIEW_MODE: Store<ItemViewMode> = Store::new();

impl Persisted for ItemViewMode {
    const KEY: &'static str = VIEW_MODE_STORAGE_KEY;

    fn parse(stored: Option<&str>) -> Self {
        stored.and_then(Self::parse).unwrap_or(DEFAULT_VIEW_MODE)
    }

    fn to_stored(&self) -> Option<String> {
        Some(self.as_str().to_owned())
    }
}
