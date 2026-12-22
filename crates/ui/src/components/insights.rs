use super::holdings::item_link;
use super::item_label::{Item, NameFit};
use super::skeleton::Skeleton;
use super::text::text;
use crate::state::AppState;
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{App, Div, Entity, SharedString, Window, div, prelude::*, px};
use oi_core::copy::insights::{EMPTY, HIGHEST_FLOATS, LOWEST_FLOATS, STACKS};
use oi_core::items::dashboard_types::{DashboardInsights, FloatHighlight};
use oi_core::storage::config::dashboard::HIGHLIGHT_COUNT;
use oi_core::utils::format::{format_float, format_integer, format_money};

const THUMB_SIDE: f32 = 32.0;
const COLUMNS: u16 = 3;

/// An item with the figure it is listed for, and what finds it on the Items page.
struct Row {
    item: Item,
    figure: String,
    search: SharedString,
}

fn float_row(float: &FloatHighlight) -> Row {
    let item = Item {
        name: float.name.clone().into(),
        image_url: float.image_url.clone().map(SharedString::from),
        rarity: float.rarity_color.clone().map(SharedString::from),
    };
    Row {
        item,
        figure: format_float(float.wear),
        search: float.id.clone().into(),
    }
}

/// Three lists side by side, or under each other on a phone.
fn grid(window: &Window) -> Div {
    let columns = if Viewport::of(window).is_medium_up() {
        COLUMNS
    } else {
        1
    };
    div().grid().grid_cols(columns).gap(px(24.0))
}

fn section(title: &'static str, cx: &App) -> Div {
    let title = text(title)
        .type_xs()
        .text_color(colors(cx).muted_foreground);
    div().min_w(px(0.0)).child(title.mb(px(8.0)))
}

fn list_row() -> Div {
    div().flex().items_center().justify_between().gap(px(12.0))
}

/// The lowest and highest floats and the biggest stacks.
pub fn insights(
    insights: &DashboardInsights,
    app: &Entity<AppState>,
    window: &Window,
    cx: &App,
) -> Div {
    let currency = app.read(cx).currency();
    let muted = colors(cx).muted_foreground;
    let fit = if Viewport::of(window).is_medium_up() {
        NameFit::Single
    } else {
        NameFit::Double
    };
    let stacks = insights.stacks.iter().map(|stack| {
        let count = format_integer(stack.count.into());
        let value = format_money(stack.total_value, currency);
        Row {
            item: Item::from(stack),
            figure: format!("\u{d7}{count} \u{b7} {value}"),
            search: stack.name.clone().into(),
        }
    });
    let lists: [(&'static str, Vec<Row>); 3] = [
        (
            LOWEST_FLOATS,
            insights.lowest_floats.iter().map(float_row).collect(),
        ),
        (
            HIGHEST_FLOATS,
            insights.highest_floats.iter().map(float_row).collect(),
        ),
        (STACKS, stacks.collect()),
    ];
    let lists = lists.map(|(title, rows)| {
        let empty = rows.is_empty();
        let rows = rows.into_iter().enumerate().map(|(index, row)| {
            let link = item_link(
                (title, index),
                row.item,
                row.search,
                THUMB_SIDE,
                fit,
                app,
                cx,
            );
            let value = text(row.figure).flex_none().tabular().text_color(muted);
            list_row().child(link).child(value)
        });
        section(title, cx)
            .when(empty, |section| {
                section.child(text(EMPTY).text_color(muted))
            })
            .child(div().flex().flex_col().gap(px(8.0)).children(rows))
    });
    grid(window).children(lists)
}

/// Real headings, placeholder rows.
pub fn insights_skeleton(skeleton: Skeleton, window: &Window, cx: &App) -> Div {
    let block = |width, height| skeleton.block(px(width), px(height));
    let row = |_| {
        let names = div()
            .child(block(56.0, 11.0).mb(px(2.0)))
            .child(block(112.0, 16.0));
        let thumb = block(THUMB_SIDE, THUMB_SIDE).rounded_md();
        let label = div().flex().items_center().gap(px(12.0)).child(thumb);
        list_row()
            .child(label.child(names))
            .child(block(40.0, 16.0))
    };
    let lists = [LOWEST_FLOATS, HIGHEST_FLOATS, STACKS].map(|title| {
        let rows = (0..HIGHLIGHT_COUNT).map(row);
        section(title, cx).child(div().flex().flex_col().gap(px(8.0)).children(rows))
    });
    grid(window).children(lists)
}
