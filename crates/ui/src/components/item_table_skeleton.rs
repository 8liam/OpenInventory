//! The table of items while they load.

use super::data_table::{Align, SkeletonColumn, TableSkeleton, Track};
use super::item_columns::{ROW_HEIGHT, compact_row_height, tracks};
use super::skeleton::Skeleton;
use gpui::{App, Div, Window, div, prelude::*, px};
use oi_core::copy::{accounts, item_columns, items};

const PICTURE: f32 = 48.0;
/// The bars for the weapon and for the skin.
const NAMES: [(f32, f32); 2] = [(64.0, 11.0), (176.0, 16.0)];
const LINE: f32 = 16.0;

fn item_cell(skeleton: Skeleton) -> Div {
    let [weapon, skin] = NAMES.map(|(width, height)| skeleton.block(px(width), px(height)));
    div()
        .flex()
        .min_w(px(0.0))
        .items_center()
        .gap(px(12.0))
        .child(skeleton.block(px(PICTURE), px(PICTURE)).rounded_md())
        .child(
            div()
                .min_w(px(0.0))
                .child(weapon.mb(px(2.0)))
                .child(skin.max_w_full()),
        )
}

/// The item table's frame. Storage leaves out the location, and only a list of several accounts
/// names them.
pub fn item_table_skeleton(
    show_location: bool,
    show_account: bool,
    window: &mut Window,
    cx: &App,
) -> Div {
    let column = |header, track, cell| SkeletonColumn {
        header,
        track,
        align: Align::Left,
        cell,
    };
    let right = |header, track: Track, cell| SkeletonColumn {
        align: Align::Right,
        ..column(header, track, cell)
    };
    let item = |track| column(item_columns::ITEM, track, Some(item_cell));
    let price = |track| {
        right(
            item_columns::PRICE,
            track,
            Some(|skeleton| skeleton.block(px(56.0), px(LINE))),
        )
    };
    let inspect = right("", tracks::INSPECT, None);
    let account = column(
        accounts::COLUMN,
        tracks::ACCOUNT,
        Some(|skeleton| skeleton.block(px(80.0), px(LINE))),
    );
    let location = column(
        item_columns::LOCATION,
        tracks::LOCATION,
        Some(|skeleton| skeleton.block(px(112.0), px(LINE))),
    );
    let kind = column(
        item_columns::TYPE,
        tracks::TYPE,
        Some(|skeleton| skeleton.block(px(64.0), px(LINE))),
    );
    let float = right(
        item_columns::FLOAT,
        tracks::FLOAT,
        Some(|skeleton| skeleton.block(px(56.0), px(LINE))),
    );
    let highlights = right(items::HIGHLIGHTS, tracks::HIGHLIGHTS, None);
    let full = [
        Some(item(tracks::ITEM)),
        show_account.then_some(account),
        show_location.then_some(location),
        Some(kind),
        Some(float),
        Some(highlights),
        Some(price(tracks::PRICE)),
        Some(inspect.clone()),
    ];
    let skeleton = TableSkeleton {
        full: full.into_iter().flatten().collect(),
        compact: vec![
            item(tracks::COMPACT_ITEM),
            price(tracks::COMPACT_PRICE),
            inspect,
        ],
        row_height: ROW_HEIGHT,
        compact_row_height: compact_row_height(show_account),
        is_selectable: true,
    };
    skeleton.element(window, cx)
}
