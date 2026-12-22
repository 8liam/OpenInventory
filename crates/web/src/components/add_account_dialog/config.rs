use oi_core::storage::types::AuthStatus;

pub const DIALOG_CLASS: &str = "m-auto w-[min(92vw,26rem)] rounded-lg border border-border-strong bg-card p-0 text-foreground backdrop:bg-black/60";
pub const BODY_CLASS: &str = "flex flex-col gap-4 p-6";
pub const CANCEL_CLASS: &str = "self-end";
/// Login states the server must be told to drop when the dialog is dismissed.
pub const CANCELLABLE_STATUSES: [AuthStatus; 3] = [
    AuthStatus::QrPending,
    AuthStatus::Connecting,
    AuthStatus::Error,
];
