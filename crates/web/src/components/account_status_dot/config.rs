use oi_core::storage::types::AuthStatus;

pub const ROOT_CLASS: &str = "inline-flex shrink-0 items-center gap-1.5";
pub const DOT_CLASS: &str = "size-1.5 shrink-0 rounded-full";
pub const TEXT_CLASS: &str = "text-xs text-muted-foreground";
pub const HIDDEN_TEXT_CLASS: &str = "sr-only";

/// Dot colour per connection state; anything still on its way to connected is amber.
pub const fn status_class(status: AuthStatus) -> &'static str {
    match status {
        AuthStatus::Ready => "bg-success",
        AuthStatus::Error => "bg-destructive",
        AuthStatus::Idle
        | AuthStatus::Connecting
        | AuthStatus::QrPending
        | AuthStatus::SignedOut => "bg-warning",
    }
}
