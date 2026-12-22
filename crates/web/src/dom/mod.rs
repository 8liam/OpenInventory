//! Browser pieces the components share. Every listener, timer and observer here is a guard: it
//! stops when dropped, and `until_cleanup` ties it to the reactive owner that created it.

mod attr;
mod clock;
mod download;
mod focus;
mod guard;
mod id;
mod input;
mod listener;
mod media_query;
mod observer;
mod page;
mod portal;
mod radio_group;
mod random_id;
mod scroll_area;
mod storage;
mod timer;
mod viewport;

pub use attr::{aria, data_color, number, percent, px};
pub use clock::{
    browser_date_time, local_date, local_date_time, local_year_start, now_ms, today_iso,
};
pub use download::download_text;
pub use focus::{element_by_id, focus, focus_without_scroll, restore_lost_focus, root_element};
pub use guard::Guard;
pub use id::{Id, use_id};
pub use input::{controlled_checkbox, controlled_input};
pub use listener::{Listener, Phase, listen};
pub use media_query::use_media_query;
pub use observer::{ResizeWatch, observe_resize};
pub use page::reload_page;
pub use portal::BodyPortal;
pub use radio_group::{RadioGroup, use_radio_group};
pub use random_id::new_random_id;
pub use scroll_area::{ScrollArea, use_scroll_area};
pub use storage::{read_stored, remove_stored, write_stored};
pub use timer::{Frame, Timer, after_render, interval, next_frame, timeout};
pub use viewport::viewport_size;
