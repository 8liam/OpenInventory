use oi_core::copy::{cases, dashboard, items, storage, terminal, tradeup};

/// The heading of a route that asks for one account, so the prompt keeps the page's name.
pub fn page_title(pathname: &str) -> Option<&'static str> {
    match pathname {
        "/" => Some(dashboard::TITLE),
        "/items" => Some(items::TITLE),
        "/storage" => Some(storage::TITLE),
        "/terminals" => Some(terminal::PAGE_TITLE),
        "/tradeup" => Some(tradeup::TITLE),
        "/cases" => Some(cases::TITLE),
        _ => None,
    }
}

pub const CARD_CLASS: &str = "rounded-lg border bg-card p-4";
pub const CARD_TITLE_CLASS: &str = "text-[13px] font-medium";
pub const CARD_BODY_CLASS: &str = "mt-2 text-muted-foreground";
pub const CHOICES_CLASS: &str = "mt-3 flex flex-wrap gap-2";
pub const CHOICE_CLASS: &str = "max-w-full min-w-0";
pub const CHOICE_NAME_CLASS: &str = "min-w-0 truncate";
pub const STATUSES_CLASS: &str = "flex flex-col gap-3";
/// Foreground text, so the link clears 4.5:1 on the tinted banner in both themes.
pub const SETTINGS_LINK_CLASS: &str = "inline-flex h-7 items-center whitespace-nowrap rounded-md px-2.5 font-medium text-foreground underline-offset-2 hover:bg-muted hover:underline";
pub const BANNER_CLASS: &str = "flex shrink-0 flex-wrap items-center justify-between gap-x-3 gap-y-2 rounded-md border border-warning/40 bg-warning/5 px-3 py-2 text-xs";
pub const BANNER_TEXT_CLASS: &str = "flex min-w-0 items-center gap-2";
pub const BANNER_ICON_CLASS: &str = "shrink-0 text-warning";
pub const BANNER_ICON_SIZE: u32 = 14;
pub const BANNER_ACTIONS_CLASS: &str = "flex flex-wrap items-start gap-2";
