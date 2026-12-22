pub const IMAGE_SIZE: u32 = 176;
pub const ATTACHMENT_SIZE: u32 = 40;
pub const PLACEHOLDER_ICON_SIZE: u32 = 28;
pub const LINK_ICON_SIZE: u32 = 14;

pub mod label {
    pub const STAT_TRAK: &str = "StatTrak";
    pub const SOUVENIR: &str = "Souvenir";
    pub const FLOAT: &str = "Float";
    pub const PAINT_SEED: &str = "Paint seed";
    pub const PAINT_INDEX: &str = "Paint index";
    pub const SKIN_RANGE: &str = "Skin range";
    pub const STICKERS: &str = "Stickers";
    pub const CHARMS: &str = "Charms";
    pub const PATTERN: &str = "Pattern";
    pub const PRICE: &str = "Price";
    pub const STICKERS_VALUE: &str = "Stickers value";
    pub const CHARMS_VALUE: &str = "Charms value";
    pub const COLLECTIONS: &str = "Collections";
    pub const LOCATION: &str = "Location";
    pub const TRADE_LOCK: &str = "Tradable after";
    pub const NOTE: &str = "Note";
    pub const NO_IMAGE: &str = "No image available";
    pub const INSPECT_IN_GAME: &str = "Inspect in game";
    pub const RANGE_SEPARATOR: &str = " to ";
    pub const LIST_SEPARATOR: &str = ", ";
    pub const META_SEPARATOR: &str = " · ";
}

pub const ROOT_CLASS: &str = "flex flex-col gap-4 p-4";
/// Ends with the thumbnails' own backdrop classes.
pub const HERO_CLASS: &str = "relative flex h-48 items-center justify-center overflow-hidden rounded-md border isolate bg-card";
/// Rarity is item data: a 2px key at the left edge, never a glow.
pub const RARITY_BAR_CLASS: &str = "absolute inset-y-3 left-0 w-0.5";
pub const HERO_IMAGE_CLASS: &str = "size-44 max-w-full object-contain";
pub const PLACEHOLDER_CLASS: &str =
    "flex flex-col items-center gap-2 rounded-sm bg-card px-2 py-1 text-xs text-foreground";
pub const INSPECT_LINK_CLASS: &str = "w-fit";
pub const IDENTITY_CLASS: &str = "flex min-w-0 flex-col gap-2";
pub const CUSTOM_NAME_CLASS: &str = "break-words text-sm text-muted-foreground";
pub const BADGES_CLASS: &str = "flex flex-wrap items-center gap-1.5";
pub const RARITY_DOT_CLASS: &str = "size-2 shrink-0 rounded-[1px]";
pub const SECTION_CLASS: &str = "flex flex-col gap-2";
pub const SECTION_TITLE_CLASS: &str = "kicker";
pub const FLOAT_HEADER_CLASS: &str =
    "flex flex-wrap items-baseline justify-between gap-x-3 gap-y-0.5";
pub const FLOAT_VALUE_CLASS: &str = "figure break-all text-[32px] leading-none";
pub const FLOAT_META_CLASS: &str = "tabular text-xs text-muted-foreground";
pub const LIST_CLASS: &str = "flex flex-col gap-2";
pub const ATTACHMENT_CLASS: &str = "flex min-w-0 items-center gap-3 border-b py-2";
pub const ATTACHMENT_IMAGE_CLASS: &str = "size-10 shrink-0 object-contain";
pub const ATTACHMENT_PLACEHOLDER_CLASS: &str = "size-10 shrink-0 rounded bg-muted";
pub const ATTACHMENT_TEXT_CLASS: &str = "flex min-w-0 flex-1 flex-col";
pub const ATTACHMENT_NAME_CLASS: &str = "break-words text-sm leading-snug";
pub const ATTACHMENT_META_CLASS: &str = "tabular text-xs text-muted-foreground";
pub const ATTACHMENT_PRICE_CLASS: &str = "shrink-0 font-mono text-xs tabular-nums";
pub const SLOT_CLASS: &str = "tabular w-4 shrink-0 text-center text-xs text-muted-foreground";
pub const FACT_CLASS: &str = "contents";
pub const FACTS_CLASS: &str = "grid grid-cols-[auto_minmax(0,1fr)] gap-x-4 gap-y-1.5 text-sm";
pub const FACT_LABEL_CLASS: &str = "text-muted-foreground";
pub const FACT_VALUE_CLASS: &str = "tabular min-w-0 break-words text-right";
pub const PRICE_CLASS: &str = "font-mono font-semibold";
