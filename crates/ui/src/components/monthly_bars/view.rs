use super::bars::{Bar, bars, shown};
use super::config::{BAR_COLOR, FULL_MONTH_MAX, HEIGHT, MAX_COLUMN, OPACITY, SUMMARY};
use crate::components::button::focus_ring;
use crate::components::text::{text, truncated};
use crate::theme::{Theme, TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{
    App, Context, Div, FontWeight, Hsla, IntoElement, Pixels, Render, Role, Window, div,
    prelude::*, px,
};
use oi_core::cases::types::MonthCount;
use oi_core::utils::format::format_integer;

const LABEL_SIZE: Pixels = px(11.0);

/// One bar per month, and below them the counts as a list that opens, for whoever cannot tell them
/// from the bars.
pub struct MonthlyBars {
    months: Vec<MonthCount>,
    is_open: bool,
}

impl MonthlyBars {
    pub fn new(months: Vec<MonthCount>) -> Self {
        Self {
            months,
            is_open: false,
        }
    }

    pub fn set_months(&mut self, months: Vec<MonthCount>, cx: &mut Context<Self>) {
        self.months = months;
        cx.notify();
    }

    fn summary(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = colors(cx);
        let summary = div()
            .id("counts")
            .role(Role::Button)
            .aria_label(SUMMARY)
            .aria_expanded(self.is_open)
            .tab_index(0)
            .cursor_pointer()
            .rounded_sm()
            .text_color(colors.muted_foreground)
            .hover(|style| style.text_color(colors.foreground).underline())
            .child(text(SUMMARY))
            .on_click(cx.listener(|this, _, _, cx| {
                this.is_open = !this.is_open;
                cx.notify();
            }));
        div().flex().child(focus_ring(summary, colors))
    }

    fn counts(&self, window: &Window, cx: &App) -> Div {
        let viewport = Viewport::of(window);
        let columns = match () {
            () if viewport.is_large_up() => 4,
            () if viewport.is_small_up() => 3,
            () => 2,
        };
        let border = colors(cx).border;
        let count = |month: &MonthCount| {
            div()
                .flex()
                .justify_between()
                .gap(px(8.0))
                .border_b_1()
                .border_color(border)
                .py(px(4.0))
                .child(text(month.month.clone()))
                .child(
                    text(format_integer(month.count.into()))
                        .tabular()
                        .font_weight(FontWeight::MEDIUM),
                )
        };
        div()
            .grid()
            .grid_cols(columns)
            .gap_x(px(20.0))
            .gap_y(px(4.0))
            .mt(px(8.0))
            .children(shown(&self.months).iter().map(count))
    }
}

fn column(month: &MonthCount, bar: Bar, color: Hsla, muted: Hsla) -> Div {
    let drawn = div()
        .flex_none()
        .w_full()
        .h(px(bar.height))
        .rounded_t(px(4.0))
        .bg(color)
        .opacity(OPACITY)
        .hover(|style| style.opacity(1.0));
    let column = div()
        .flex()
        .flex_1()
        .min_w(px(0.0))
        .flex_col()
        .justify_end();
    let Some(label) = bar.label else {
        return column.child(drawn);
    };
    column
        .max_w(MAX_COLUMN)
        .gap(px(4.0))
        .text_size(LABEL_SIZE)
        .tabular()
        .child(
            text(format_integer(month.count.into()))
                .line_height(LABEL_SIZE)
                .text_center()
                .font_weight(FontWeight::MEDIUM),
        )
        .child(drawn)
        .child(truncated(label).text_center().text_color(muted))
}

impl Render for MonthlyBars {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let color = cx.global::<Theme>().chart_color(Some(BAR_COLOR));
        let muted = colors(cx).muted_foreground;
        let months = shown(&self.months);
        let columns = months.iter().zip(bars(months));
        let chart = div()
            .flex()
            .h(px(HEIGHT))
            .gap(px(4.0))
            .children(columns.map(|(month, bar)| column(month, bar, color, muted)));
        let ends = match months {
            [first, .., last] if months.len() > FULL_MONTH_MAX => Some(
                div()
                    .flex()
                    .justify_between()
                    .mt(px(6.0))
                    .text_size(LABEL_SIZE)
                    .tabular()
                    .text_color(muted)
                    .child(text(first.month.clone()))
                    .child(text(last.month.clone())),
            ),
            _ => None,
        };
        let counts = self.is_open.then(|| self.counts(window, cx));
        div().child(chart).children(ends).child(
            div()
                .mt(px(12.0))
                .type_xs()
                .child(self.summary(cx))
                .children(counts),
        )
    }
}
