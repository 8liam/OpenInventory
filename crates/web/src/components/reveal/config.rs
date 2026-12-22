use std::time::Duration;

pub const DURATION: Duration = Duration::from_millis(200);
pub const ROOT_CLASS: &str = "grid shrink-0 transition-[grid-template-rows,opacity,margin] ease-out motion-reduce:transition-none";
pub const OPEN_CLASS: &str = "grid-rows-[1fr] opacity-100";
pub const COLLAPSED_CLASS: &str = "grid-rows-[0fr] opacity-0";
/// Cancels the parent's flex gap while collapsed so closing leaves no empty space.
pub const COLLAPSED_GAP_CLASS: &str = "-mb-4 md:-mb-5";
