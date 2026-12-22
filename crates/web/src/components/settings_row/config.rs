pub const ROW_CLASS: &str =
    "flex flex-wrap items-center justify-between gap-x-6 gap-y-2.5 px-4 py-3";
pub const STACKED_CLASS: &str = "flex flex-col gap-3 px-4 py-3";
/// Beside the control the text takes the free width; `basis-56` is a width, so it must not apply to a stacked column, where it becomes a 224px height.
pub const TEXT_CLASS: &str = "min-w-0 flex-1 basis-56";
pub const STACKED_TEXT_CLASS: &str = "min-w-0";
pub const LABEL_CLASS: &str = "font-medium";
pub const DESCRIPTION_CLASS: &str = "mt-0.5 text-xs text-muted-foreground";
pub const CONTROL_CLASS: &str = "max-w-full shrink-0";
