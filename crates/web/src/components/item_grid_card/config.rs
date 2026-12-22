/// Thumbnail fills the card width at a fixed height.
pub const THUMB_CLASS: &str = "h-24 w-full";
pub const ATTACHMENT_SIZE: u32 = 20;
pub const MAX_STICKERS: usize = 5;
pub const SELECT_LABEL: &str = "Select item";
pub const LOCATION_SEPARATOR: &str = "·";
pub const NAME_SEPARATOR: &str = ", ";
/// Carries the card's index, for moving focus to it.
pub const CARD_INDEX_ATTRIBUTE: &str = "data-card-index";

pub const CARD_CLASS: &str = "group relative flex h-full min-w-0 flex-col rounded-lg border bg-card p-3 text-left transition-colors focus-visible:outline-offset-2";
pub const SELECTABLE_CLASS: &str = "cursor-pointer hover:bg-muted";
pub const CHECKED_CLASS: &str = "border-accent-ink bg-accent/12 hover:bg-accent/15";
pub const MEDIA_CLASS: &str = "relative";
pub const TIER_BADGE_CLASS: &str = "absolute right-1.5 top-1.5";
pub const INSPECT_BUTTON_CLASS: &str = "absolute bottom-1.5 right-1.5";
/// A 24px hit area on desktop; 36px on phones and touch screens.
pub const CHECKBOX_LABEL_CLASS: &str = "absolute left-1.5 top-1.5 flex rounded-sm bg-background p-1 transition-opacity max-sm:p-2.5 [@media(hover:none)]:opacity-100 [@media(pointer:coarse)]:p-2.5";
pub const CHECKBOX_SHOWN_CLASS: &str = "opacity-100";
pub const CHECKBOX_HIDDEN_CLASS: &str =
    "opacity-0 focus-within:opacity-100 group-hover:opacity-100";
pub const CHECKBOX_CLASS: &str = "size-4 accent-accent-ink";
pub const TEXT_CLASS: &str = "mt-2.5 min-w-0";
pub const WEAPON_CLASS: &str = "mb-0.5 truncate text-[10.5px] font-medium uppercase leading-none tracking-[0.08em] text-muted-foreground";
pub const SKIN_CLASS: &str = "line-clamp-2 break-words text-sm font-medium leading-tight";
pub const CUSTOM_NAME_CLASS: &str = "font-normal text-muted-foreground";
pub const WEAR_CLASS: &str = "mt-0.5 truncate text-[11px] leading-4 text-muted-foreground";
pub const FIGURES_CLASS: &str = "mt-1.5 flex items-baseline justify-between gap-2";
pub const PRICE_CLASS: &str = "font-mono text-sm font-medium tabular-nums leading-tight";
pub const SIDE_FIGURE_CLASS: &str = "tabular shrink-0 text-xs text-muted-foreground";
/// Pinned to the bottom so attachments, note and location line up across a row of cards.
pub const FOOTER_CLASS: &str = "mt-auto flex min-w-0 flex-col gap-1.5 pt-2";
/// Wraps, but two icon lines is the most there is room for.
pub const ATTACHMENTS_CLASS: &str = "flex max-h-11 flex-wrap items-center gap-1 overflow-hidden";
pub const ATTACHMENT_IMAGE_CLASS: &str = "size-5 object-contain";
pub const CHARM_CLASS: &str =
    "inline-flex shrink-0 items-center gap-0.5 text-[11px] text-muted-foreground";
pub const NUMBER_CLASS: &str = "tabular";
/// The footer's own gap already spaces rows, so the row's default top margin is dropped.
pub const CHIPS_CLASS: &str = "mt-0";
/// Account and location share one line; each truncates, but the account's SteamID tail stays.
pub const LOCATION_CLASS: &str = "flex min-w-0 items-baseline gap-1 text-xs text-muted-foreground";
pub const ACCOUNT_CLASS: &str = "shrink";
pub const LOCATION_NAME_CLASS: &str = "truncate";
