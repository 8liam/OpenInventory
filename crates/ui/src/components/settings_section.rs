use super::panel::card;
use super::spaced_text::kicker;
use super::text::paragraph;
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{AnyElement, App, Div, FontWeight, Pixels, Role, Stateful, Window, div, prelude::*, px};

/// The width the words of a row want before the control goes below them.
const WORDS_WIDTH: Pixels = px(224.0);
const SELECT_WIDTH: Pixels = px(176.0);

/// What stands beside the title of a section.
#[derive(Default)]
pub struct SectionExtras {
    pub description: Option<&'static str>,
    pub action: Option<AnyElement>,
}

/// A part of the settings under its title.
pub fn settings_section(
    title: &'static str,
    extras: SectionExtras,
    content: impl IntoElement,
    cx: &App,
) -> Stateful<Div> {
    let muted = colors(cx).muted_foreground;
    let description = extras.description.map(|words| {
        let words = paragraph(words, None).mt(px(2.0)).type_xs();
        words.text_color(muted)
    });
    let heading = div()
        .id("title")
        .role(Role::Heading)
        .aria_level(2)
        .aria_label(title)
        .child(kicker(title, muted));
    let header = div()
        .flex()
        .items_end()
        .justify_between()
        .gap(px(12.0))
        .px(px(4.0))
        .child(div().min_w(px(0.0)).child(heading).children(description))
        .children(extras.action);
    div()
        .id(title)
        .role(Role::Region)
        .aria_label(title)
        .flex()
        .flex_none()
        .flex_col()
        .gap(px(8.0))
        .child(header)
        .child(content)
}

/// The card most sections have, with a line between its rows.
pub fn settings_rows(rows: impl IntoIterator<Item = Div>, cx: &App) -> Div {
    let border = colors(cx).border;
    let rows = rows
        .into_iter()
        .enumerate()
        .map(|(index, row)| row.when(index > 0, |row| row.border_t_1().border_color(border)));
    card(cx).children(rows)
}

/// One setting: its name, a line about it, and the control beside them or, without room, below.
/// `details` are more lines, such as what went wrong.
pub fn settings_row(
    label: &'static str,
    description: &'static str,
    details: impl IntoIterator<Item = AnyElement>,
    control: impl IntoElement,
    cx: &App,
) -> Div {
    let words = div()
        .flex_1()
        .flex_basis(WORDS_WIDTH)
        .min_w(px(0.0))
        .child(paragraph(label, None).font_weight(FontWeight::MEDIUM))
        .child(
            paragraph(description, None)
                .mt(px(2.0))
                .type_xs()
                .text_color(colors(cx).muted_foreground),
        )
        .children(details);
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(px(24.0))
        .gap_y(px(10.0))
        .px(px(16.0))
        .py(px(12.0))
        .child(words)
        .child(div().flex_none().max_w_full().child(control))
}

/// The box around a select in a row. In a narrow window it is as wide as what is chosen.
pub fn select_box(select: impl IntoElement, window: &Window) -> Div {
    let is_wide = Viewport::of(window).is_small_up();
    div()
        .when(is_wide, |field| field.w(SELECT_WIDTH))
        .child(select)
}
