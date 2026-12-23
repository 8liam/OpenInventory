use super::config::{
    DETAIL_SIZE, GAP, ICON_SIZE, LIST_BORDERS, LIST_PRIORITY, MAX_LIST_HEIGHT, NO_MATCHES,
    SEARCH_HEIGHT, WINDOW_MARGIN,
};
use super::options::{SelectOption, Step};
use super::state::{OpenList, Parts};
use crate::assets::icons;
use crate::components::bring_into_view::keeps_page_still;
use crate::components::icon::icon;
use crate::components::text::{text, truncated};
use crate::components::text_field::TextField;
use crate::keys::{
    Dismiss, FocusNext, FocusPrevious, LIST, ListChoose, ListFirst, ListLast, ListNext,
    ListPrevious, SEARCHED_LIST,
};
use crate::theme::{TypeScale, colors};
use gpui::{
    Anchor, App, Bounds, Deferred, Div, Entity, FontWeight, Pixels, Role, SharedString, Stateful,
    Window, anchored, deferred, div, point, prelude::*, px,
};

/// Below the trigger, unless there is more room above and the list needs it. `Anchored` does the
/// same for the side; this says how high the list may be there.
fn height(trigger: Bounds<Pixels>, is_searched: bool, window: &Window) -> Pixels {
    let below = window.viewport_size().height - trigger.bottom();
    let room = below.max(trigger.top()) - GAP - WINDOW_MARGIN;
    let search = if is_searched { SEARCH_HEIGHT } else { px(0.0) };
    (MAX_LIST_HEIGHT + search + LIST_BORDERS).min(room)
}

fn words<T>(option: &SelectOption<T>, is_chosen: bool, cx: &App) -> Div {
    let hint = option.hint.clone().map(|hint| {
        truncated(hint)
            .type_xs()
            .font_weight(FontWeight::NORMAL)
            .text_color(colors(cx).muted_foreground)
    });
    div()
        .flex_1()
        .min_w(px(0.0))
        .when(is_chosen, |words| words.font_weight(FontWeight::SEMIBOLD))
        .child(truncated(option.label.clone()))
        .children(hint)
}

pub fn detail(detail: SharedString, cx: &App) -> Div {
    text(detail)
        .flex_none()
        .mono()
        .tabular()
        .text_size(DETAIL_SIZE)
        .text_color(colors(cx).muted_foreground)
}

fn option<T: Clone + PartialEq + 'static>(
    parts: &Parts<T>,
    index: usize,
    active: Option<usize>,
    cx: &App,
) -> Stateful<Div> {
    let colors = colors(cx);
    let option = &parts.options[index];
    let is_chosen = option.value == parts.value;
    let is_active = active == Some(index);
    // The tick keeps its place, so the words stand in one line.
    let tick = icon(icons::CHECK, ICON_SIZE, colors.accent_ink);
    let tick = tick.when(!is_chosen, Styled::invisible);
    let row = div()
        .id(("option", index))
        .role(Role::ListBoxOption)
        .aria_label(option.label.clone())
        .aria_selected(is_chosen)
        .when(is_active, |row| {
            row.aria_active_descendant().bg(colors.muted)
        })
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.0))
        .min_h(px(32.0))
        .rounded_sm()
        .px(px(8.0))
        .py(px(4.0))
        .child(tick)
        .children(option.leading.as_ref().map(|leading| leading(cx)))
        .child(words(option, is_chosen, cx))
        .children(option.detail.clone().map(|words| detail(words, cx)));
    if option.disabled {
        return row.opacity(0.45).cursor_not_allowed();
    }
    let (point, choose) = (parts.clone(), parts.clone());
    row.cursor_pointer()
        .on_mouse_move(move |_, _, cx| point.point_at(index, cx))
        .on_click(move |_, window, cx| choose.choose(index, window, cx))
}

fn search_row(search: &Entity<TextField>, cx: &App) -> Div {
    let colors = colors(cx);
    div()
        .flex()
        .flex_none()
        .h(SEARCH_HEIGHT)
        .items_center()
        .gap(px(8.0))
        .border_b_1()
        .border_color(colors.border)
        .px(px(10.0))
        .child(icon(icons::SEARCH, ICON_SIZE, colors.muted_foreground))
        .child(search.clone())
}

/// What the keys do while the list is open. Tab closes it and goes on from the trigger.
fn with_keys<T: Clone + PartialEq + 'static>(
    list: Stateful<Div>,
    parts: &Parts<T>,
) -> Stateful<Div> {
    let act = |act: fn(&Parts<T>, &mut Window, &mut App)| {
        let parts = parts.clone();
        move |window: &mut Window, cx: &mut App| act(&parts, window, cx)
    };
    let next = act(|parts, _, cx| parts.step(Step::Next, cx));
    let previous = act(|parts, _, cx| parts.step(Step::Previous, cx));
    let first = act(|parts, _, cx| parts.step(Step::First, cx));
    let last = act(|parts, _, cx| parts.step(Step::Last, cx));
    let choose = act(Parts::choose_active);
    let close = act(Parts::close);
    let leave = |parts: &Parts<T>, window: &mut Window, cx: &mut App| {
        parts.close(window, cx);
        cx.propagate();
    };
    let (forwards, backwards) = (act(leave), act(leave));
    list.on_action(move |_: &ListNext, window, cx| next(window, cx))
        .on_action(move |_: &ListPrevious, window, cx| previous(window, cx))
        .on_action(move |_: &ListFirst, window, cx| first(window, cx))
        .on_action(move |_: &ListLast, window, cx| last(window, cx))
        .on_action(move |_: &ListChoose, window, cx| choose(window, cx))
        .on_action(move |_: &Dismiss, window, cx| close(window, cx))
        .on_action(move |_: &FocusNext, window, cx| forwards(window, cx))
        .on_action(move |_: &FocusPrevious, window, cx| backwards(window, cx))
}

/// The open list, drawn after everything else and kept inside the window.
pub fn list<T: Clone + PartialEq + 'static>(
    parts: &Parts<T>,
    open: &OpenList,
    label: SharedString,
    min_width: Pixels,
    window: &Window,
    cx: &App,
) -> Deferred {
    let colors = colors(cx);
    let trigger = parts.state.read(cx).place.get();
    let shown = parts.shown(cx);
    let active = parts.active(cx);
    let nothing = shown.is_empty().then(|| {
        text(NO_MATCHES)
            .px(px(8.0))
            .py(px(6.0))
            .text_color(colors.muted_foreground)
    });
    let rows: Vec<_> = shown
        .into_iter()
        .map(|index| option(parts, index, active, cx))
        .collect();
    let rows = div()
        .id("options")
        .role(Role::ListBox)
        .aria_label(label)
        .when(open.search.is_none(), |rows| rows.track_focus(&open.focus))
        .flex()
        .flex_col()
        .min_h(px(0.0))
        .overflow_y_scroll()
        .track_scroll(&open.scroll)
        .p(px(4.0))
        .children(rows)
        .children(nothing);
    let widest = window.viewport_size().width - WINDOW_MARGIN * 2.0;
    let is_searched = open.search.is_some();
    let outside = parts.clone();
    let card = div()
        .id("list")
        .key_context(if is_searched { SEARCHED_LIST } else { LIST })
        .occlude()
        .flex()
        .flex_col()
        .overflow_hidden()
        .w(trigger.size.width.max(min_width).min(widest))
        .max_h(height(trigger, is_searched, window))
        .rounded_md()
        .border_1()
        .border_color(colors.border_strong)
        .bg(colors.card)
        .text_color(colors.foreground)
        .type_body()
        .on_mouse_down_out(move |event, window, cx| {
            // A press on the trigger closes the list by itself.
            if !trigger.contains(&event.position) {
                outside.close(window, cx);
            }
        })
        .children(open.search.as_ref().map(|search| search_row(search, cx)))
        .child(rows);
    let place = anchored()
        .anchor(Anchor::TopLeft)
        .attach(trigger, Anchor::BottomLeft)
        .offset(point(px(0.0), GAP))
        .snap_to_window_with_margin(WINDOW_MARGIN)
        .child(with_keys(keeps_page_still(card), parts));
    deferred(place).with_priority(LIST_PRIORITY)
}
