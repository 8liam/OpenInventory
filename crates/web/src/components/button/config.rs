use super::ButtonVariant;

pub const BASE_CLASS: &str = "inline-flex shrink-0 items-center justify-center gap-1.5 whitespace-nowrap rounded-md font-medium transition-colors active:translate-y-px disabled:pointer-events-none disabled:opacity-45";
pub const REGULAR_CLASS: &str = "h-8 px-3";
pub const SMALL_CLASS: &str = "h-7 px-2 text-xs";

/// The classes of a small button on an anchor: it navigates, so it must not be a `<button>`.
pub fn link_class(variant: ButtonVariant) -> String {
    format!("{BASE_CLASS} {} {SMALL_CLASS}", variant_class(variant))
}

pub const fn variant_class(variant: ButtonVariant) -> &'static str {
    match variant {
        // One per view: the lime fill, with an ink edge on light where lime alone is 1.2:1.
        ButtonVariant::Primary => {
            "border border-primary-edge bg-primary font-semibold text-primary-foreground hover:bg-primary-hover"
        }
        ButtonVariant::Secondary => "border border-control bg-transparent hover:bg-muted",
        ButtonVariant::Destructive => {
            "border border-transparent bg-destructive-solid text-white hover:bg-destructive-solid-hover"
        }
        ButtonVariant::Ghost => {
            "border border-transparent text-muted-foreground hover:bg-muted hover:text-foreground"
        }
        // A quieter destructive action for lists, where a solid red button per row would shout.
        ButtonVariant::DestructiveOutline => {
            "border border-destructive/70 text-destructive hover:bg-destructive/10"
        }
    }
}
