use super::config::HEADING_ID;
use crate::dom::{element_by_id, restore_lost_focus};
use web_sys::Element;

/// `restore_lost_focus` to the page's heading, for when a control goes away with nothing nearer
/// to take its focus.
pub fn restore_focus_to_heading(closing: Option<&Element>) {
    restore_lost_focus(element_by_id(HEADING_ID).as_ref(), closing);
}
