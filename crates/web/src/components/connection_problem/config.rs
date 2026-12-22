use super::Problem;

pub const RETRY: &str = "Try again";
pub const RELOAD: &str = "Reload page";
pub const ICON_SIZE: u32 = 14;

/// The title and the body of the card.
pub const fn problem_copy(reason: Problem) -> (&'static str, &'static str) {
    match reason {
        Problem::Disconnected => (
            "Can't reach the OpenInventory server",
            "The page couldn't open its live connection. Check that the server is running, then try again.",
        ),
        Problem::Incompatible => (
            "This page doesn't match the server",
            "The server sent data this version of the page can't read. Reload to get the matching version.",
        ),
    }
}

pub const ROOT_CLASS: &str = "flex h-dvh items-center justify-center p-6";
pub const CONTENT_CLASS: &str = "w-full max-w-sm";
pub const LOGO_CLASS: &str = "mb-8 justify-center text-lg";
pub const CARD_CLASS: &str = "rounded-lg border bg-card p-6";
pub const HEAD_CLASS: &str = "flex items-center gap-2";
pub const ICON_CLASS: &str = "text-destructive";
pub const TITLE_CLASS: &str = "text-[15px] font-semibold tracking-tight";
pub const BODY_CLASS: &str = "mt-1.5 text-muted-foreground";
pub const BUTTON_CLASS: &str = "mt-5 w-full";
