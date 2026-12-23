use crate::utils::string_enum;

string_enum! {
    /// How Items and Storage show their items; one choice shared by both.
    pub enum ItemViewMode {
        List = "list",
        Grid = "grid",
    }
}

pub const VIEW_MODE_STORAGE_KEY: &str = "openinventory.itemView";
pub const DEFAULT_VIEW_MODE: ItemViewMode = ItemViewMode::List;
