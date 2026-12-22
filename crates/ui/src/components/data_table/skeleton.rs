use super::config::{
    COLUMN_GAP, EDGE_PADDING, GUTTER, HEADER_HEIGHT, HEADER_LINE, HEADER_SIZE, MIN_HEIGHT,
    selection_width,
};
use super::fit::{Fittable, Track, fit_layout, track_widths};
use super::types::Align;
use crate::components::long_list::list_frame;
use crate::components::skeleton::Skeleton;
use crate::components::text::text;
use crate::theme::colors;
use gpui::{App, Div, Pixels, Window, container_query, div, prelude::*, px};

/// Enough rows to fill a tall screen. The rest are cut off.
const ROWS: usize = 16;
const TICK_BOX: Pixels = px(16.0);
const FOOTER: (Pixels, Pixels) = (px(64.0), px(16.0));

/// A column of a table that is still loading.
#[derive(Clone)]
pub struct SkeletonColumn {
    pub header: &'static str,
    pub track: Track,
    pub align: Align,
    /// What stands in for a cell. `None` leaves it empty.
    pub cell: Option<fn(Skeleton) -> Div>,
}

impl Fittable for SkeletonColumn {
    fn track(&self) -> Track {
        self.track
    }
}

/// A table that is still loading: the frame, the headings and the columns it will have, with
/// placeholders for the rows.
pub struct TableSkeleton {
    pub full: Vec<SkeletonColumn>,
    pub compact: Vec<SkeletonColumn>,
    pub row_height: f32,
    pub compact_row_height: f32,
    pub is_selectable: bool,
}

impl TableSkeleton {
    pub fn element(self, window: &mut Window, cx: &App) -> Div {
        let skeleton = Skeleton::of(window, cx);
        let content =
            container_query(move |size, window, cx| self.content(size.width, skeleton, window, cx));
        list_frame(MIN_HEIGHT, cx).child(content.flex_1().min_h(px(0.0)))
    }

    fn content(&self, width: Pixels, skeleton: Skeleton, window: &Window, cx: &App) -> Div {
        let leading = [selection_width(window)];
        let leading = &leading[..usize::from(self.is_selectable)];
        let available = f32::from(width) - GUTTER;
        let fitted = fit_layout(&self.full, Some(&self.compact), available, leading);
        let widths = track_widths(&fitted.columns, available, leading);
        let height = if fitted.compact {
            self.compact_row_height
        } else {
            self.row_height
        };
        let colors = colors(cx);
        // Every row starts with the place of its tick box.
        let line = || {
            let boxes = leading.iter().map(|width| {
                let tick_box = skeleton.block(TICK_BOX, TICK_BOX);
                div().flex_none().w(px(*width)).child(tick_box)
            });
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(COLUMN_GAP))
                .pl(px(EDGE_PADDING))
                .pr(px(EDGE_PADDING + GUTTER))
                .border_b_1()
                .children(boxes)
        };
        let columns = || fitted.columns.iter().zip(&widths);
        let place = |column: &SkeletonColumn, width: f32| {
            div()
                .flex()
                .flex_none()
                .w(px(width))
                .overflow_hidden()
                .when(column.align == Align::Right, Styled::justify_end)
        };
        let headings = columns().map(|(column, width)| {
            let words = (!column.header.is_empty()).then(|| text(column.header));
            place(column, *width).children(words)
        });
        let header = line()
            .h(HEADER_HEIGHT + HEADER_LINE)
            .border_color(colors.border_strong)
            .text_size(HEADER_SIZE)
            .text_color(colors.muted_foreground)
            .children(headings);
        let rows = (0..ROWS).map(|_| {
            let cells = columns().map(|(column, width)| {
                place(column, *width).children(column.cell.map(|cell| cell(skeleton)))
            });
            line()
                .h(px(height))
                .border_color(colors.border)
                .children(cells)
        });
        let footer = div()
            .flex_none()
            .border_t_1()
            .border_color(colors.border)
            .px(px(EDGE_PADDING))
            .py(px(6.0))
            .child(skeleton.block(FOOTER.0, FOOTER.1));
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header)
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .overflow_hidden()
                    .children(rows),
            )
            .child(footer)
    }
}
