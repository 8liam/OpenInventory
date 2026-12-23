use crate::theme::Colors;
use gpui::{DefiniteLength, Div, Hsla, Pixels, div, prelude::*, px, relative};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewMode {
    Light,
    Dark,
    /// Light on the left and dark on the right.
    Split,
}

/// Width by height.
const PROPORTION: f32 = 16.0 / 10.0;
/// How much of its colour a shape has, so that it reads as text and not as a part of the interface.
const TEXT: f32 = 0.55;
const MUTED: f32 = 0.22;
const TINT: f32 = 0.14;
const NAV_ICON: f32 = 0.6;
const NAV_LABEL: f32 = 0.32;
const NAV_LABEL_OPEN: f32 = 0.7;

const NAV_ROWS: [bool; 4] = [false, true, false, false];
const CARDS: usize = 3;
/// A card's border, padding, four gaps and four lines, without its picture.
const CARD_LEAST: f32 = 2.0 + 8.0 + 16.0 + 26.0;

/// A line that stands for words.
fn line(height: f32, color: Hsla) -> Div {
    div().h(px(height)).flex_none().rounded_full().bg(color)
}

fn part_line(height: f32, part: f32, color: Hsla) -> Div {
    line(height, color).w(relative(part))
}

fn square(side: f32, radius: Pixels, color: Hsla) -> Div {
    div().flex_none().size(px(side)).rounded(radius).bg(color)
}

fn sidebar(colors: &Colors) -> Div {
    let text = colors.foreground.opacity(TEXT);
    let rows = NAV_ROWS.map(|is_open| {
        let (icon, label) = if is_open {
            let ink = colors.accent_foreground;
            (ink, ink.opacity(NAV_LABEL_OPEN))
        } else {
            let ink = colors.muted_foreground;
            (ink.opacity(NAV_ICON), ink.opacity(NAV_LABEL))
        };
        // In a low preview the rows give way, so that the account stays in it.
        div()
            .flex()
            .h(px(14.0))
            .items_center()
            .gap(px(4.0))
            .rounded(px(4.0))
            .px(px(4.0))
            .when(is_open, |row| row.bg(colors.accent))
            .child(square(6.0, px(3.0), icon))
            .child(line(4.0, label).flex_1())
    });
    let mark = div()
        .flex_none()
        .w(px(6.0))
        .h(px(10.0))
        .rounded(px(2.0))
        .bg(colors.accent_ink);
    let logo = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.0))
        .mb(px(4.0))
        .child(mark)
        .child(line(6.0, text).w(px(32.0)).flex_shrink(1.0));
    let account = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.0))
        .mt_auto()
        .border_t_1()
        .border_color(colors.border)
        .pt(px(6.0))
        .child(square(6.0, px(3.0), colors.success))
        .child(line(6.0, text).flex_1());
    div()
        .flex()
        .flex_none()
        .flex_col()
        .w(relative(0.24))
        .gap(px(4.0))
        .border_r_1()
        .border_color(colors.border)
        .p(px(6.0))
        .child(logo)
        .children(rows)
        .child(account)
}

fn surface(colors: &Colors, radius: Pixels) -> Div {
    div()
        .rounded(radius)
        .border_1()
        .border_color(colors.border)
        .bg(colors.card)
}

fn item(colors: &Colors) -> Div {
    let (text, muted) = (
        colors.foreground.opacity(TEXT),
        colors.muted_foreground.opacity(MUTED),
    );
    let picture = div()
        .flex_1()
        .min_h(px(0.0))
        .rounded(px(4.0))
        .bg(colors.muted_foreground.opacity(TINT));
    surface(colors, px(6.0))
        .flex()
        .flex_1()
        .flex_col()
        .min_w(px(0.0))
        // In a low preview the foot of the card is cut off instead of the lines getting lower.
        .min_h(px(CARD_LEAST))
        .gap(px(4.0))
        .p(px(4.0))
        .child(picture)
        .child(part_line(4.0, 1.0 / 3.0, muted))
        .child(part_line(6.0, 0.75, text))
        .child(part_line(8.0, 0.5, text))
        .child(part_line(8.0, 0.4, muted).rounded(px(4.0)))
}

fn page(colors: &Colors) -> Div {
    let (text, muted) = (
        colors.foreground.opacity(TEXT),
        colors.muted_foreground.opacity(MUTED),
    );
    let filter = || {
        surface(colors, px(4.0))
            .flex_none()
            .h(px(16.0))
            .w(relative(0.14))
    };
    let glass = div()
        .flex_none()
        .size(px(6.0))
        .rounded_full()
        .border_1()
        .border_color(colors.border);
    let search = surface(colors, px(4.0))
        .flex()
        .flex_1()
        .h(px(16.0))
        .items_center()
        .gap(px(4.0))
        .px(px(4.0))
        .child(glass)
        .child(part_line(4.0, 1.0 / 3.0, muted));
    let title = div()
        .flex_none()
        .child(part_line(10.0, 1.0 / 3.0, text))
        .child(part_line(6.0, 0.5, muted).mt(px(4.0)));
    let toolbar = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.0))
        .child(search)
        .child(filter())
        .child(filter());
    let items = div()
        .flex()
        .flex_1()
        .min_h(px(0.0))
        .gap(px(6.0))
        .children((0..CARDS).map(|_| item(colors)));
    div()
        .flex()
        .flex_1()
        .flex_col()
        .min_w(px(0.0))
        .gap(px(8.0))
        .p(px(10.0))
        .child(title)
        .child(toolbar)
        .child(items)
}

/// A tiny Items page in one theme's own colours, which are not those of the app around it.
fn mini_app(colors: &Colors) -> Div {
    div()
        .flex()
        .size_full()
        .overflow_hidden()
        .rounded_md()
        .border_1()
        .border_color(colors.border)
        .bg(colors.background)
        .child(sidebar(colors))
        .child(page(colors))
}

/// What a colour scheme looks like. It is a drawing, so it says nothing to a screen reader.
pub fn scheme_preview(mode: PreviewMode, light: &Colors, dark: &Colors) -> Div {
    let half: DefiniteLength = relative(0.5);
    let whole = |colors| div().absolute().inset_0().child(mini_app(colors));
    let shown = match mode {
        PreviewMode::Dark => whole(dark),
        PreviewMode::Light | PreviewMode::Split => whole(light),
    };
    // The right half of a page as wide as the whole.
    let right = (mode == PreviewMode::Split).then(|| {
        let page = div()
            .absolute()
            .top_0()
            .right_0()
            .h_full()
            .w(relative(2.0))
            .child(mini_app(dark));
        div()
            .absolute()
            .top_0()
            .right_0()
            .h_full()
            .w(half)
            .overflow_hidden()
            .child(page)
    });
    div()
        .relative()
        .flex_none()
        .w_full()
        .aspect_ratio(PROPORTION)
        .overflow_hidden()
        .child(shown)
        .children(right)
}
