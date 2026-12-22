use super::button::pill_frame;
use super::skeleton::Skeleton;
use super::text::text;
use crate::theme::TypeScale;
use gpui::{App, Div, Role, Stateful, Window, div, prelude::*, px};
use oi_core::cases::types::{KindCounts, OpeningKind};
use oi_core::copy::cases::kind_copy;
use oi_core::utils::format::format_integer;
use std::rc::Rc;

fn row() -> Div {
    div().flex().flex_none().flex_wrap().gap(px(6.0))
}

/// Switches the whole page between cases, souvenirs, capsules, trade-ups and drops.
pub fn kind_pills(
    selected: OpeningKind,
    counts: &KindCounts,
    on_select: impl Fn(OpeningKind, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    let on_select = Rc::new(on_select);
    let pills = OpeningKind::ALL.iter().map(|kind| {
        let kind = *kind;
        let label = kind_copy(kind).pill;
        let count = format_integer(counts.get(kind).into());
        let name = format!("{label} {count}");
        let on_select = Rc::clone(&on_select);
        pill_frame(kind.as_str(), name, kind == selected, false, cx)
            .child(text(label))
            .child(text(count).tabular())
            .on_click(move |_, window, cx| on_select(kind, window, cx))
    });
    row().id("kinds").role(Role::Group).children(pills)
}

/// The same before the counts are there.
pub fn kind_pills_skeleton(selected: OpeningKind, skeleton: Skeleton, cx: &App) -> Div {
    let pills = OpeningKind::ALL.iter().map(|kind| {
        let label = kind_copy(*kind).pill;
        pill_frame(kind.as_str(), label, *kind == selected, true, cx)
            .child(text(label))
            .child(skeleton.block(px(20.0), px(14.0)))
    });
    row().children(pills)
}
