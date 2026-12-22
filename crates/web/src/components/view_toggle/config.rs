use crate::icons::{self, IconRef};
use oi_core::items::view_mode::ItemViewMode;

pub struct ViewOption {
    pub id: ItemViewMode,
    pub label: &'static str,
    pub icon: IconRef,
}

pub const GROUP_LABEL: &str = "View";
pub const OPTIONS: [ViewOption; 2] = [
    ViewOption {
        id: ItemViewMode::List,
        label: "List",
        icon: &icons::LIST,
    },
    ViewOption {
        id: ItemViewMode::Grid,
        label: "Grid",
        icon: &icons::LAYOUT_GRID,
    },
];
pub const ICON_SIZE: u32 = 14;
/// Desktop keeps the compact 32px control; phones get 36px-tall, 40px-wide touch targets.
pub const GROUP_CLASS: &str = "flex h-8 gap-0.5 rounded-md border border-control p-0.5 max-sm:h-10";
pub const BUTTON_CLASS: &str = "flex min-w-7 items-center justify-center rounded-sm border border-transparent px-2 text-xs text-muted-foreground transition-colors hover:bg-muted hover:text-foreground max-sm:min-w-10";
pub const ACTIVE_CLASS: &str = "border-accent-edge bg-accent font-semibold text-accent-foreground hover:bg-accent hover:text-accent-foreground";
