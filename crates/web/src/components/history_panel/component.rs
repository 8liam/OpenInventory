use super::config::{
    DEFAULT_RANGE, DEFAULT_SERIES, DOWNLOADS_CLASS, EMPTY, EMPTY_CLASS, FILENAME, HistoryFormat,
    HistoryRange, HistorySeries, ICON_SIZE, MIN_POINTS, PILLS_CLASS, ROOT_CLASS, TOOLBAR_CLASS,
};
use super::range::{points_from, range_start};
use crate::components::button::Button;
use crate::components::pill::Pill;
use crate::components::value_chart::{ChartPoint, ValueChart};
use crate::dom::{download_text, local_year_start, today_iso};
use crate::icons::{self, Icon};
use leptos::prelude::*;
use oi_core::items::dashboard_types::HistoryPoint;
use oi_core::items::export_csv::{history_to_csv, history_to_json};

/// The points `range` keeps. The newest point is the live value, so it doubles as "now".
fn in_range(history: &[HistoryPoint], range: HistoryRange) -> impl Iterator<Item = &HistoryPoint> {
    let now = history.last().map_or(0, |point| point.taken_at);
    points_from(history, range_start(range, now, local_year_start))
}

/// The history chart with its two filters: which series (total / inventory / storage) and how far
/// back.
#[component]
pub fn HistoryPanel(
    #[prop(into)] history: Signal<Vec<HistoryPoint>>,
    #[prop(into)] currency: Signal<String>,
) -> impl IntoView {
    let selected_range = RwSignal::new(DEFAULT_RANGE);
    let selected_series = RwSignal::new(DEFAULT_SERIES);
    let points = Memo::new(move |_| {
        let series = selected_series.get();
        in_range(&history.read(), selected_range.get())
            .map(|point| ChartPoint {
                taken_at: point.taken_at,
                value: series.value(point),
            })
            .collect::<Vec<_>>()
    });
    let drawable = Memo::new(move |_| points.read().len() >= MIN_POINTS);

    let download = move |format: HistoryFormat| {
        let (history, currency) = (history.read_untracked(), currency.read_untracked());
        let content = match format {
            HistoryFormat::Csv => Ok(history_to_csv(&history, &currency)),
            HistoryFormat::Json => history_to_json(&history, &currency),
        };
        match content {
            Ok(content) => {
                let name = format!("{FILENAME}-{}.{}", today_iso(), format.extension());
                download_text(&name, format.mime_type(), &content);
            }
            Err(error) => leptos::logging::error!("value history export failed: {error}"),
        }
    };

    let series_pill = move |series: HistorySeries| {
        view! {
            <Pill
                active=Signal::derive(move || selected_series.get() == series)
                on_click=move |()| selected_series.set(series)
            >
                {series.label()}
            </Pill>
        }
    };
    let download_button = move |format: HistoryFormat| {
        view! {
            <Button small=true on:click=move |_| download(format)>
                <Icon icon=&icons::DOWNLOAD size=ICON_SIZE />
                " "
                {format.label()}
            </Button>
        }
    };
    let range_pill = move |range: HistoryRange| {
        let too_short = Memo::new(move |_| {
            in_range(&history.read(), range).take(MIN_POINTS).count() < MIN_POINTS
        });
        view! {
            <Pill
                active=Signal::derive(move || selected_range.get() == range)
                disabled=too_short
                on_click=move |()| selected_range.set(range)
            >
                {range.label()}
            </Pill>
        }
    };
    let chart = move || {
        if drawable.get() {
            view! { <ValueChart points=points currency=currency /> }.into_any()
        } else {
            view! { <p class=EMPTY_CLASS>{EMPTY}</p> }.into_any()
        }
    };
    view! {
        <div class=ROOT_CLASS>
            <div class=TOOLBAR_CLASS>
                <div class=PILLS_CLASS>{HistorySeries::ALL.map(series_pill).collect_view()}</div>
                <div class=DOWNLOADS_CLASS>
                    {HistoryFormat::ALL.map(download_button).collect_view()}
                </div>
                <div class=PILLS_CLASS>{HistoryRange::ALL.map(range_pill).collect_view()}</div>
            </div>
            {chart}
        </div>
    }
}
