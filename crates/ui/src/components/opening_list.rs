use super::item_label::{Item, NameFit, item_label};
use super::skeleton::Skeleton;
use super::text::{paragraph, text};
use crate::platform::local_date;
use crate::theme::{TypeScale, colors};
use gpui::{App, Div, Window, div, prelude::*, px};
use oi_core::cases::types::{CaseOpening, PulledItem};
use oi_core::copy::cases::TIMES_SUFFIX;
use oi_core::utils::format::format_integer;

const OPENING_SIDE: f32 = 36.0;
const PULLED_SIDE: f32 = 32.0;
const GOLD: &str = "#d4af37";

fn list() -> Div {
    div().flex().flex_col().gap(px(10.0))
}

fn row() -> Div {
    div().flex().items_center().justify_between().gap(px(12.0))
}

/// The history has its colours without the `#`.
fn item(name: &str, image_url: Option<&String>, color: Option<String>) -> Item {
    Item {
        name: name.to_owned().into(),
        image_url: image_url.cloned().map(Into::into),
        rarity: color.map(Into::into),
    }
}

/// Pulled items with the case they came from and when.
pub fn opening_list(
    openings: &[CaseOpening],
    empty_text: &'static str,
    window: &Window,
    cx: &App,
) -> Div {
    let muted = colors(cx).muted_foreground;
    if openings.is_empty() {
        return paragraph(empty_text, None).text_color(muted);
    }
    let fit = NameFit::responsive(window);
    let rows = openings.iter().map(|opening| {
        let color = if opening.is_gold {
            Some(GOLD.to_owned())
        } else {
            opening.color.as_ref().map(|color| format!("#{color}"))
        };
        let item = item(&opening.item_name, opening.image_url.as_ref(), color);
        let case = opening.case_name.clone().filter(|name| !name.is_empty());
        row().child(item_label(item, OPENING_SIDE, fit, cx)).child(
            div()
                .flex_none()
                .type_xs()
                .tabular()
                .text_right()
                .text_color(muted)
                .children(case.map(text))
                .child(text(local_date(opening.opened_at, cx))),
        )
    });
    list().children(rows)
}

/// Items (or cases) ranked by how often they show up.
pub fn pulled_list(items: &[PulledItem], window: &Window, cx: &App) -> Div {
    let fit = NameFit::responsive(window);
    let rows = items.iter().map(|pulled| {
        let color = pulled.color.as_ref().map(|color| format!("#{color}"));
        let item = item(&pulled.name, pulled.image_url.as_ref(), color);
        let count = format_integer(pulled.count.into());
        row().child(item_label(item, PULLED_SIDE, fit, cx)).child(
            text(format!("{TIMES_SUFFIX}{count}"))
                .flex_none()
                .tabular()
                .text_color(colors(cx).muted_foreground),
        )
    });
    list().children(rows)
}

fn skeleton_rows(rows: usize, side: f32, skeleton: Skeleton, end: impl Fn() -> Div) -> Div {
    let block = |width, height| skeleton.block(px(width), px(height));
    let rows = (0..rows).map(|_| {
        let label = div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(block(side, side).rounded_md())
            .child(
                div()
                    .child(block(64.0, 11.0).mb(px(2.0)))
                    .child(block(144.0, 16.0)),
            );
        row().child(label).child(end())
    });
    list().children(rows)
}

pub fn opening_list_skeleton(rows: usize, skeleton: Skeleton) -> Div {
    let block = |width| skeleton.block(px(width), px(14.0));
    skeleton_rows(rows, OPENING_SIDE, skeleton, || {
        div()
            .flex()
            .flex_none()
            .flex_col()
            .items_end()
            .gap(px(2.0))
            .child(block(96.0))
            .child(block(64.0))
    })
}

pub fn pulled_list_skeleton(rows: usize, skeleton: Skeleton) -> Div {
    skeleton_rows(rows, PULLED_SIDE, skeleton, || {
        skeleton.block(px(24.0), px(19.0))
    })
}
