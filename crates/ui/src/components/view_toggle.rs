use super::segmented::{Segment, Segmented};
use crate::assets::icons;
use crate::state::AppState;
use gpui::{App, Entity, IntoElement};
use oi_core::items::view_mode::ItemViewMode;

const LABEL: &str = "View";
const LIST: &str = "List";
const GRID: &str = "Grid";

/// A table or cards: one choice for Items and Storage.
pub fn view_toggle(app: &Entity<AppState>, cx: &App) -> impl IntoElement + use<> {
    let segments = [
        Segment::icon(ItemViewMode::List, LIST, icons::LIST),
        Segment::icon(ItemViewMode::Grid, GRID, icons::GRID),
    ];
    let view = app.read(cx).item_view();
    let app = app.clone();
    Segmented::new("view", LABEL, segments, view).on_change(move |view, _, cx| {
        app.update(cx, |app, cx| app.set_item_view(*view, cx));
    })
}
