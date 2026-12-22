//! Layout classes shared by the pages that scroll their whole body under the header.

/// One scroll region for the page's panels; each child keeps its height instead of squeezing.
pub const SCROLL_REGION: &str =
    "flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto pb-4 [&>*]:shrink-0";
/// Two panels side by side from the `lg` breakpoint, three-fifths and two-fifths of the width.
pub const FIVE_COLUMNS: &str = "grid grid-cols-1 gap-4 lg:grid-cols-5";
pub const SPAN_THREE: &str = "lg:col-span-3";
pub const SPINNING: &str = "motion-safe:animate-spin";
pub const NOTE: &str = "text-xs text-muted-foreground";
pub const ERROR_NOTE: &str = "text-xs text-destructive";
