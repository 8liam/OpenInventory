//! Every case of `tools/goldens/figures.cases.tsx`, drawn by the Rust components.

use super::samples::{change, daily, months, plain_slices, points, slice, slices};
use crate::support::{Golden, all, hover, hover_at, mount, sleep};
use leptos::prelude::*;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::theme::{PaletteId, ResolvedScheme, ThemeVariant, get_palette};
use oi_web::components::bar_list::{BarList, BarListSkeleton};
use oi_web::components::change_line::ChangeLine;
use oi_web::components::donut_chart::{DonutChart, DonutChartSkeleton};
use oi_web::components::flash_burst::FlashBurst;
use oi_web::components::flashbang::Flashbang;
use oi_web::components::loading_region::LoadingRegion;
use oi_web::components::money_figure::MoneyFigure;
use oi_web::components::monthly_bars::MonthlyBars;
use oi_web::components::updated_header::UpdatedHeader;
use oi_web::components::value_chart::{ChartPoint, ValueChart};
use oi_web::components::view_toggle::ViewToggle;
use oi_web::dom::now_ms;
use std::time::Duration;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::Element;

const GOLDEN: &str = include_str!("../../../../../fixtures/golden/dom/figures.json");
/// Long enough for a resize observer to report.
const LAID_OUT: Duration = Duration::from_millis(100);

fn golden() -> Golden {
    Golden::new(GOLDEN)
}

/// Mounts a view and compares it with the case of the same name.
macro_rules! same_dom {
    ($name:literal, $($view:tt)*) => {{
        let host = mount(|| view! { $($view)* }).await;
        golden().assert($name, &host);
    }};
}

fn variant(id: PaletteId, scheme: ResolvedScheme) -> &'static ThemeVariant {
    get_palette(id).variant(scheme)
}

#[wasm_bindgen_test]
async fn text_figures() {
    same_dom!("loading region", <LoadingRegion class="mt-4"><i>"x"</i></LoadingRegion>);
    same_dom!("loading region bare", <LoadingRegion>"x"</LoadingRegion>);
    same_dom!("money figure", <MoneyFigure amount=1234.56 currency="USD" class="text-4xl" />);
    same_dom!("money figure without cents", <MoneyFigure amount=-1234.0 currency="JPY" />);
    same_dom!(
        "change line",
        <ChangeLine currency="USD" change=change(Some(5.0), Some(-2.5), Some(0.0)) />
    );
    same_dom!(
        "change line partly known",
        <ChangeLine currency="EUR" change=change(None, Some(12.0), None) />
    );
    same_dom!("change line unknown", <ChangeLine currency="USD" change=change(None, None, None) />);
    same_dom!("view toggle", <ViewToggle value=ItemViewMode::Grid on_change=|_| () />);
}

#[wasm_bindgen_test]
async fn updated_header() {
    same_dom!(
        "updated header",
        <UpdatedHeader
            title="Dashboard"
            price_updated_at=now_ms() - 180_000
            source="Steam"
            account="Alpha"
        >
            <button type="button">"Refresh"</button>
        </UpdatedHeader>
    );
    same_dom!("updated header without a time", <UpdatedHeader title="Dashboard" source="Steam" />);
}

#[wasm_bindgen_test]
async fn flashbangs() {
    same_dom!(
        "flash burst",
        <FlashBurst variant=variant(PaletteId::Nord, ResolvedScheme::Dark) class="size-4" />
    );
    same_dom!(
        "flashbang",
        <Flashbang variant=variant(PaletteId::Dracula, ResolvedScheme::Light) angle=8.0 />
    );
    same_dom!(
        "flashbang default angle",
        <Flashbang
            variant=variant(PaletteId::Default, ResolvedScheme::Dark)
            class="shrink-0"
        />
    );
}

#[wasm_bindgen_test]
async fn bar_lists() {
    same_dom!("bar list", <BarList slices=plain_slices() currency="USD" />);
    same_dom!(
        "bar list with counts and a limit",
        <BarList slices=slices() currency="USD" show_value=false limit=2 />
    );
    same_dom!(
        "bar list highlighted",
        <BarList
            slices=slices()
            currency="USD"
            active_label="Pistols"
            on_active_change=|_| ()
        />
    );
    same_dom!(
        "bar list of nothing",
        <BarList slices=vec![slice("Zero", 0.0, 0, None)] currency="USD" />
    );
    same_dom!("bar list skeleton", <BarListSkeleton rows=2 />);
}

#[wasm_bindgen_test]
async fn donuts() {
    same_dom!("donut", <DonutChart slices=slices() currency="USD" total_label="Total" />);
    same_dom!(
        "donut highlighted from outside",
        <DonutChart
            slices=slices()
            currency="USD"
            total_label="Total"
            active_label="Knives"
        />
    );
    same_dom!("donut of nothing", <DonutChart slices=vec![] currency="USD" total_label="Total" />);
    same_dom!("donut skeleton", <DonutChartSkeleton />);

    let host = mount(|| {
        view! {
            <DonutChart
                slices=slices()
                currency="USD"
                total_label="Total"
                format_value=|value: f64| format!("{value} items")
            />
        }
    })
    .await;
    hover(&second_circle(&host), true).await;
    golden().assert("donut hovered", &host);

    let host = mount(|| {
        view! { <DonutChart slices=slices() currency="USD" total_label="Total" /> }
    })
    .await;
    let circle = second_circle(&host);
    hover(&circle, true).await;
    hover(&circle, false).await;
    golden().assert("donut left", &host);
}

fn second_circle(host: &Element) -> Element {
    host.query_selector("circle:nth-of-type(2)")
        .unwrap()
        .unwrap()
}

/// Mounts a chart in a box as wide as the recorder's.
macro_rules! mount_chart {
    ($points:expr, $currency:literal) => {{
        let host = mount(|| {
            view! {
                <div style="width: 1280px">
                    <ValueChart points=$points currency=$currency />
                </div>
            }
        })
        .await;
        sleep(LAID_OUT).await;
        host
    }};
}

#[wasm_bindgen_test]
async fn value_charts() {
    let one: Vec<ChartPoint> = daily().into_iter().take(1).collect();
    let cases = [
        ("value chart by day", mount_chart!(daily(), "USD")),
        (
            "value chart by hour",
            mount_chart!(points(5, &[1520.0, 1540.0, 1530.0]), "EUR"),
        ),
        (
            "value chart flat",
            mount_chart!(points(12, &[0.0, 0.0]), "USD"),
        ),
        ("value chart of one point", mount_chart!(one, "USD")),
    ];
    for (name, host) in &cases {
        golden().assert(name, &all(host, "div")[0]);
    }
    let hovered = mount_chart!(daily(), "USD");
    let chart = hovered.query_selector("svg").unwrap().unwrap();
    hover_at(&chart, 700.0).await;
    golden().assert("value chart hovered", &all(&hovered, "div")[0]);
}

#[wasm_bindgen_test]
async fn monthly_bars() {
    same_dom!("monthly bars few", <MonthlyBars months=months(3) />);
    same_dom!("monthly bars labelled", <MonthlyBars months=months(8) />);
    same_dom!("monthly bars many", <MonthlyBars months=months(30) />);
    same_dom!("monthly bars none", <MonthlyBars months=vec![] />);
}
