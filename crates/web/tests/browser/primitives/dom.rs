//! Every case of `tools/goldens/primitives.cases.tsx`, drawn by the Rust components.

use crate::support::{Golden, mount};
use leptos::prelude::*;
use oi_web::components::button::{Button, ButtonVariant};
use oi_web::components::chip::{Chip, ChipTone};
use oi_web::components::chip_row::ChipRow;
use oi_web::components::empty_state::EmptyState;
use oi_web::components::filtered_empty::FilteredEmpty;
use oi_web::components::load_error::LoadError;
use oi_web::components::logo::Logo;
use oi_web::components::metric::{Metric, MetricSkeleton, MetricTone};
use oi_web::components::page_header::PageHeader;
use oi_web::components::panel::Panel;
use oi_web::components::pill::Pill;
use oi_web::components::reveal::Reveal;
use oi_web::components::segmented_control::{SegmentedControl, SegmentedOption};
use oi_web::components::settings_row::SettingsRow;
use oi_web::components::settings_section::SettingsSection;
use oi_web::components::skeleton::Skeleton;
use oi_web::icons::{self, Icon};
use oi_web::view::Slot;
use wasm_bindgen_test::wasm_bindgen_test;

const GOLDEN: &str = include_str!("../../../../../fixtures/golden/dom/primitives.json");

/// Mounts a view and compares it with the case of the same name.
macro_rules! same_dom {
    ($name:literal, $($view:tt)*) => {{
        let host = mount(|| view! { $($view)* }).await;
        Golden::new(GOLDEN).assert($name, &host);
    }};
}

fn noop() {}

#[wasm_bindgen_test]
async fn buttons() {
    same_dom!("button secondary", <Button>"Save"</Button>);
    same_dom!(
        "button primary small",
        <Button
            variant=ButtonVariant::Primary
            small=true
            class="mt-2"
            attr:aria-label="Save it"
            attr:title="Save"
        >
            <Icon icon=&icons::STAR size=12 />
            "Save"
        </Button>
    );
    same_dom!(
        "button destructive disabled submit",
        <Button variant=ButtonVariant::Destructive submit=true disabled=true>"Go"</Button>
    );
    same_dom!("button ghost", <Button variant=ButtonVariant::Ghost>"Go"</Button>);
    same_dom!(
        "button destructive outline",
        <Button variant=ButtonVariant::DestructiveOutline>"Go"</Button>
    );
}

#[wasm_bindgen_test]
async fn chips() {
    same_dom!(
        "chip plain",
        <Chip icon=&icons::STAR title="More info" tone=ChipTone::Accent class="max-w-20">
            "Fav"
        </Chip>
    );
    same_dom!(
        "chip clickable",
        <Chip aria_label="Open note" tone=ChipTone::Success on_click=|()| noop()>"Note"</Chip>
    );
    same_dom!(
        "chip removable",
        <Chip
            tone=ChipTone::Warning
            on_remove=|()| noop()
            remove_label="Remove tag"
            removing=true
        >
            "Tag"
        </Chip>
    );
    same_dom!("chip row", <ChipRow class="mt-4"><span>"one"</span></ChipRow>);
}

#[wasm_bindgen_test]
async fn choices() {
    same_dom!("pill idle", <Pill active=false disabled=true on_click=|()| noop()>"Rifles"</Pill>);
    same_dom!("pill active", <Pill active=true on_click=|()| noop()>"Rifles"</Pill>);
    let options: Vec<_> = [("a", "Alpha"), ("b", "Bravo"), ("c", "Charlie")]
        .map(|(id, label)| SegmentedOption {
            id,
            label: label.to_owned(),
        })
        .into();
    same_dom!(
        "segmented control",
        <SegmentedControl aria_label="Mode" value="b" options=options on_change=|_| noop() />
    );
}

#[wasm_bindgen_test]
async fn panels_and_placeholders() {
    same_dom!(
        "panel titled",
        <Panel
            title="History"
            action=|| view! { <button type="button">"More"</button> }
            class="lg:col-span-3"
        >
            "body"
        </Panel>
    );
    same_dom!("panel plain", <Panel>"body"</Panel>);
    same_dom!("skeleton", <Skeleton class="h-4 rounded-sm" style="width: 40px" />);
    same_dom!("empty state", <EmptyState icon=&icons::INBOX title="Nothing here" body="Try later" />);
    same_dom!(
        "filtered empty",
        <FilteredEmpty
            title="No match"
            body="Hidden"
            action_label="Clear"
            on_action=|()| noop()
        />
    );
    same_dom!("load error", <LoadError message="Server down" on_retry=|()| noop() />);
    same_dom!(
        "load error retrying",
        <LoadError
            title="Items failed"
            message="Server down"
            retrying=true
            on_retry=|()| noop()
        />
    );
}

#[wasm_bindgen_test]
async fn headers_and_figures() {
    same_dom!("logo", <Logo compact_below_360=true class="px-2" />);
    same_dom!(
        "metric",
        <Metric label="Total" value="$10" detail=Slot::new(|| "+5%") tone=MetricTone::Positive />
    );
    same_dom!("metric bare", <Metric label="Total" value="$10" />);
    same_dom!("metric skeleton", <MetricSkeleton label="Total" />);
    same_dom!(
        "page header",
        <PageHeader title="Items" description="All of them" account="Alpha">
            <button type="button">"Export"</button>
        </PageHeader>
    );
    same_dom!("page header bare", <PageHeader title="Items" />);
}

#[wasm_bindgen_test]
async fn settings() {
    same_dom!(
        "settings row",
        <SettingsRow
            label="Currency"
            label_id="cur"
            description="Pick one"
            detail=|| view! { <p>"extra"</p> }
        >
            <button type="button">"Control"</button>
        </SettingsRow>
    );
    same_dom!(
        "settings row stacked",
        <SettingsRow label="Only label" stacked=true><i>"x"</i></SettingsRow>
    );
    same_dom!(
        "settings section",
        <SettingsSection title="Pricing" description="How" action=|| view! { <b>"Add"</b> }>
            <p>"row"</p>
        </SettingsSection>
    );
    same_dom!(
        "settings section plain",
        <SettingsSection title="Cards" plain=true><p>"cards here"</p></SettingsSection>
    );
}

#[wasm_bindgen_test]
async fn reveal_and_icons() {
    same_dom!("reveal open", <Reveal open=true>"hello"</Reveal>);
    same_dom!("reveal closed", <Reveal open=false>"hello"</Reveal>);
    same_dom!(
        "icon with a class",
        <Icon icon=&icons::ARROW_LEFT_RIGHT size=16 stroke_width=1.75 class="shrink-0" />
    );
}
