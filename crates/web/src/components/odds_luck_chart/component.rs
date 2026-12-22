use super::config::{
    ALL_NORMAL, AXIS_CLASS, AXIS_LABEL_CLASS, AXIS_LABELS, AXIS_ROW_CLASS, BAND_CLASS, CAPTION,
    CAPTION_CLASS, CENTRE_CLASS, DOT_CLASS, DOT_SIZE_PX, EXPECTED_DECIMALS, NAME_CLASS,
    NAME_DOT_CLASS, NUMBERS_CLASS, PLOT_CLASS, PULLED_CLASS, Placement, ROOT_CLASS, ROW_CLASS,
    STATUS_NORMAL_CLASS, STATUS_UNUSUAL_CLASS, STEM_CLASS, VERDICT_CLASS, VERDICT_STRONG_CLASS,
    expected, group_label, pulled, some_unusual, status_text,
};
use crate::dom::{data_color, percent, px};
use leptos::prelude::*;
use oi_core::cases::config::case_drop_odds;
use oi_core::cases::config::luck_axis::NORMAL_RANGE;
use oi_core::cases::odds_luck::{axis_position, compare_to_odds};
use oi_core::cases::odds_luck_types::{LuckStatus, OddsLuck};
use oi_core::cases::types::CaseRarityStat;
use oi_core::utils::format::format_integer;
use oi_core::utils::js_number::to_fixed;

fn luck_of(rarity: &CaseRarityStat, total: u32) -> OddsLuck {
    compare_to_odds(rarity.slice.count, total, case_drop_odds(rarity.key))
}

fn row(rarity: &CaseRarityStat, total: u32) -> impl IntoView + use<> {
    let luck = luck_of(rarity, total);
    let label = rarity.slice.label.clone();
    let pulled = pulled(&format_integer(rarity.slice.count.into()));
    let expected = expected(&to_fixed(luck.expected, EXPECTED_DECIMALS));
    let status = status_text(luck.status);
    let name = group_label(&label, &pulled, &expected, status);
    let color = data_color(&format!("#{}", rarity.slice.color));
    let band_start = axis_position(-NORMAL_RANGE);
    let band_width = axis_position(NORMAL_RANGE) - band_start;
    let centre = axis_position(0.0);
    let status_class = match luck.status {
        LuckStatus::Normal => STATUS_NORMAL_CLASS,
        LuckStatus::Low | LuckStatus::High => STATUS_UNUSUAL_CLASS,
    };
    view! {
        <div
            role="group"
            aria-label=name
            class=ROW_CLASS
        >
            <span class=NAME_CLASS>
                <span
                    class=NAME_DOT_CLASS
                    style:background-color=color.clone()
                    aria-hidden="true"
                ></span>
                {label}
            </span>
            <span class=NUMBERS_CLASS>
                <span class=PULLED_CLASS>{pulled}</span>
                <br />
                {expected}
            </span>
            <div class=PLOT_CLASS aria-hidden="true">
                <div
                    class=BAND_CLASS
                    style:left=percent(band_start)
                    style:width=percent(band_width)
                ></div>
                <div class=CENTRE_CLASS style:left=percent(centre)></div>
                <div
                    class=STEM_CLASS
                    style:left=percent(centre.min(luck.position))
                    style:width=percent((luck.position - centre).abs())
                    style:background-color=color.clone()
                ></div>
                <div
                    class=DOT_CLASS
                    style:left=percent(luck.position)
                    style:width=px(DOT_SIZE_PX)
                    style:height=px(DOT_SIZE_PX)
                    style:margin-left=px(-DOT_SIZE_PX / 2.0)
                    style:margin-top=px(-DOT_SIZE_PX / 2.0)
                    style:background-color=color
                ></div>
            </div>
            <span class=status_class aria-hidden="true">
                {status}
            </span>
        </div>
    }
}

fn axis_label((text, placement): (&'static str, Placement)) -> impl IntoView {
    let style = match placement {
        Placement::Start => "left: 0".to_owned(),
        Placement::End => "right: 0".to_owned(),
        Placement::Percent(at) => {
            format!("left: {}; transform: translateX(-50%)", percent(at))
        }
    };
    view! {
        <span class=AXIS_LABEL_CLASS style=style>
            {text}
        </span>
    }
}

/// Every tier's verdict in one line: all normal, or which ones are not.
fn verdict(rarities: &[CaseRarityStat], total: u32) -> AnyView {
    let unusual = rarities
        .iter()
        .filter(|rarity| luck_of(rarity, total).status != LuckStatus::Normal);
    let tiers: Vec<&str> = unusual.map(|rarity| rarity.slice.label.as_str()).collect();
    if tiers.is_empty() {
        view! { <span class=VERDICT_STRONG_CLASS>{ALL_NORMAL}</span> }.into_any()
    } else {
        some_unusual(&tiers.join(", ")).into_any()
    }
}

/// One row per tier: how far your pull count sits from what the published odds predict.
#[component]
pub fn OddsLuckChart(
    #[prop(into)] rarities: Signal<Vec<CaseRarityStat>>,
    /// Openings with a recognised rarity; the sample the odds are applied to.
    #[prop(into)]
    total: Signal<u32>,
) -> impl IntoView {
    let rows = move || {
        let rarities = rarities.read();
        let rows = rarities.iter().map(|rarity| row(rarity, total.get()));
        rows.collect_view()
    };
    view! {
        <div class=ROOT_CLASS>
            {rows}
            <div class=AXIS_ROW_CLASS aria-hidden="true">
                <div class=AXIS_CLASS>{AXIS_LABELS.map(axis_label).collect_view()}</div>
            </div>
            <p class=CAPTION_CLASS>{CAPTION}</p>
            <p class=VERDICT_CLASS>{move || verdict(&rarities.read(), total.get())}</p>
        </div>
    }
}
