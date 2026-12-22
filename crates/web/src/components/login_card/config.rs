/// Its own card on the first-run screen; unframed inside a dialog, which is already the surface.
pub const FRAME_CLASS: &str = "rounded-lg border bg-card p-6";
pub const HEADING_CLASS: &str = "text-[15px] font-semibold tracking-tight";
pub const BODY_CLASS: &str = "mt-1.5 text-muted-foreground";
/// White behind the QR code in both themes, so phone cameras read it.
pub const QR_CLASS: &str =
    "mx-auto mt-5 size-52 rounded-md bg-white p-2 outline-offset-2 [&>svg]:size-full";
pub const WAITING_CLASS: &str = "mt-3 text-center text-xs text-muted-foreground";
pub const DETAIL_CLASS: &str = "mt-5 text-muted-foreground";
pub const ERROR_CLASS: &str = "mt-4 text-destructive";
pub const BUTTON_CLASS: &str = "mt-5 w-full";
/// `data-login-step` marks the current step's element, which takes focus when the previous step's
/// vanishes.
pub const STEP_SELECTOR: &str = "[data-login-step]";
