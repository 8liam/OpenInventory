use super::config::{
    DEFAULT_RANGE, DEFAULT_SERIES, EMPTY, FILENAME, HistoryFormat, HistoryRange, HistorySeries,
    ICON_SIZE, MIN_POINTS,
};
use super::range::{points_from, range_start};
use crate::assets::icons;
use crate::components::button::{pill, small_button};
use crate::components::icon::icon;
use crate::components::text::text;
use crate::components::value_chart::{ChartPoint, Plot, TimeLabels, value_chart};
use crate::platform::{Download, host, local_date, local_date_time};
use crate::theme::colors;
use crate::viewport::Viewport;
use gpui::{
    App, Context, Div, IntoElement, MouseMoveEvent, Pixels, Render, SharedString, Window, div,
    prelude::*, px,
};
use oi_core::items::dashboard_types::{Dashboard, HistoryPoint};
use oi_core::items::export_csv::{history_to_csv, history_to_json};
use oi_core::utils::iso_date::to_iso_string;
use std::rc::Rc;

const MINUTE_MS: i64 = 60_000;
/// The day in an ISO time.
const ISO_DAY_LENGTH: usize = 10;

/// The history chart with its two filters: which series, and how far back.
pub struct HistoryPanel {
    dashboard: Rc<Dashboard>,
    currency: &'static str,
    range: HistoryRange,
    series: HistorySeries,
    /// Which point the pointer is nearest to.
    hovered: Option<usize>,
}

/// The box around the filters and the chart.
pub fn frame() -> Div {
    div().pb(px(12.0)).pt(px(16.0))
}

pub fn toolbar() -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .mb(px(12.0))
}

/// The points `range` keeps. The newest point is the live value, so it doubles as "now".
fn in_range<'a>(
    history: &'a [HistoryPoint],
    range: HistoryRange,
    cx: &App,
) -> impl Iterator<Item = &'a HistoryPoint> + use<'a> {
    let now = history.last().map_or(0, |point| point.taken_at);
    points_from(
        history,
        range_start(range, now, |now| host(cx).year_start(now)),
    )
}

impl HistoryPanel {
    pub fn new(dashboard: Rc<Dashboard>, currency: &'static str) -> Self {
        Self {
            dashboard,
            currency,
            range: DEFAULT_RANGE,
            series: DEFAULT_SERIES,
            hovered: None,
        }
    }

    pub fn show(
        &mut self,
        dashboard: Rc<Dashboard>,
        currency: &'static str,
        cx: &mut Context<Self>,
    ) {
        self.dashboard = dashboard;
        self.currency = currency;
        self.hovered = None;
        cx.notify();
    }

    fn points(&self, cx: &App) -> Vec<ChartPoint> {
        in_range(&self.dashboard.history, self.range, cx)
            .map(|point| ChartPoint {
                taken_at: point.taken_at,
                value: self.series.value(point),
            })
            .collect()
    }

    fn plot(&self, points: &[ChartPoint], width: Pixels, cx: &App) -> Option<Plot> {
        let labels = TimeLabels {
            date: &|at| local_date(at, cx),
            date_time: &|at| local_date_time(at, cx),
        };
        Plot::new(points, f32::from(width).into(), self.currency, &labels)
    }

    /// Puts the crosshair on the point nearest to `x`, which counts from the window's left edge.
    fn point_at(&mut self, x: Pixels, window: &Window, cx: &mut Context<Self>) {
        let viewport = Viewport::of(window);
        let points = self.points(cx);
        let offset = f32::from(x - viewport.content_left());
        let plot = self.plot(&points, viewport.content_width(), cx);
        self.set_hovered(plot.map(|plot| plot.nearest(&points, offset.into())), cx);
    }

    fn set_hovered(&mut self, hovered: Option<usize>, cx: &mut Context<Self>) {
        if self.hovered != hovered {
            self.hovered = hovered;
            cx.notify();
        }
    }

    fn download(&self, format: HistoryFormat, cx: &mut App) {
        let history = &self.dashboard.history;
        let content = match format {
            HistoryFormat::Csv => Ok(history_to_csv(history, self.currency)),
            HistoryFormat::Json => history_to_json(history, self.currency),
        };
        let host = host(cx);
        let now = host.now_ms();
        let local = now + i64::from(host.utc_offset_minutes(now)) * MINUTE_MS;
        let today = to_iso_string(local).unwrap_or_default();
        let today = today.get(..ISO_DAY_LENGTH).unwrap_or_default();
        match content {
            Ok(content) => host.save(
                Download {
                    name: format!("{FILENAME}-{today}.{}", format.extension()),
                    mime_type: format.mime_type(),
                    content,
                },
                cx,
            ),
            Err(error) => tracing::error!(%error, "the value history was not exported"),
        }
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> Div {
        let pills = || div().flex().flex_wrap().gap(px(6.0));
        let series = HistorySeries::ALL.map(|series| {
            let choose = cx.listener(move |this, _, _, cx| {
                this.series = series;
                this.hovered = None;
                cx.notify();
            });
            pill(
                series.label(),
                series.label(),
                self.series == series,
                false,
                cx,
            )
            .on_click(choose)
        });
        let formats = HistoryFormat::ALL.map(|format| {
            let label = format.label();
            small_button(label, label, false, cx)
                .child(icon(icons::DOWNLOAD, ICON_SIZE, colors(cx).foreground))
                .child(text(label))
                .on_click(cx.listener(move |this, _, _, cx| this.download(format, cx)))
        });
        let ranges = HistoryRange::ALL.map(|range| {
            let shown = in_range(&self.dashboard.history, range, cx).take(MIN_POINTS);
            let too_short = shown.count() < MIN_POINTS;
            let choose = cx.listener(move |this, _, _, cx| {
                this.range = range;
                this.hovered = None;
                cx.notify();
            });
            pill(
                range.label(),
                range.label(),
                self.range == range,
                too_short,
                cx,
            )
            .when(!too_short, |pill| pill.on_click(choose))
        });
        toolbar()
            .child(pills().children(series))
            .child(pills().children(formats))
            .child(pills().children(ranges))
    }

    fn chart(&self, window: &Window, cx: &mut Context<Self>) -> gpui::AnyElement {
        let points = self.points(cx);
        let width = Viewport::of(window).content_width();
        let Some(plot) = self.plot(&points, width, cx) else {
            return div()
                .py(px(64.0))
                .text_center()
                .text_color(colors(cx).muted_foreground)
                .child(text(SharedString::new_static(EMPTY)))
                .into_any_element();
        };
        let point = self.hovered.and_then(|index| points.get(index).copied());
        let dot = self.hovered.and_then(|index| plot.dots.get(index).copied());
        value_chart(plot, point, dot, width, self.currency, cx)
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.point_at(event.position.x, window, cx);
            }))
            // A finger does not hover, so a tap puts the crosshair there.
            .on_click(cx.listener(|this, event: &gpui::ClickEvent, window, cx| {
                this.point_at(event.position().x, window, cx);
            }))
            .on_hover(cx.listener(|this, inside: &bool, _, cx| {
                if !inside {
                    this.set_hovered(None, cx);
                }
            }))
            .into_any_element()
    }
}

impl Render for HistoryPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        frame()
            .child(self.toolbar(cx))
            .child(self.chart(window, cx))
    }
}
