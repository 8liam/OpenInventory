use super::config::{
    EMPTY_CLASS, FIND_ITEM, GRID_CLASS, LINK_CLASS, LIST_CLASS, ROW_CLASS, THUMB_SIZE, TITLE_CLASS,
    VALUE_CLASS,
};
use crate::components::item_label::ItemLabel;
use crate::router::{Link, QUERY_KEY, Route, Search};
use crate::view::keyed;
use leptos::prelude::*;
use oi_core::copy::insights::{EMPTY, HIGHEST_FLOATS, LOWEST_FLOATS, STACKS};
use oi_core::items::dashboard_types::{DashboardInsights, FloatHighlight, Holding};
use oi_core::utils::format::{format_float, format_integer, format_money};

/// One row in any of the three lists.
#[derive(Clone, PartialEq)]
struct Row {
    name: String,
    image_url: Option<String>,
    rarity_color: Option<String>,
    value: String,
    /// What finds the item on the Items page. No two rows of a list share it.
    query: String,
}

fn float_row(float: &FloatHighlight) -> Row {
    Row {
        name: float.name.clone(),
        image_url: float.image_url.clone(),
        rarity_color: float.rarity_color.clone(),
        value: format_float(float.wear),
        query: float.id.clone(),
    }
}

fn stack_row(stack: &Holding, currency: &str) -> Row {
    let count = format_integer(stack.count.into());
    Row {
        name: stack.name.clone(),
        image_url: stack.image_url.clone(),
        rarity_color: stack.rarity_color.clone(),
        value: format!("×{count} · {}", format_money(stack.total_value, currency)),
        query: stack.name.clone(),
    }
}

#[component]
fn Section(title: &'static str, #[prop(into)] rows: Signal<Vec<Row>>) -> impl IntoView {
    let empty = Memo::new(move |_| rows.read().is_empty());
    let row = |row: Signal<Row>| {
        let search = Signal::derive(move || Search::default().with(QUERY_KEY, &row.read().query));
        view! {
            <li class=ROW_CLASS>
                <Link to=Route::Items search=search attr:title=FIND_ITEM class=LINK_CLASS>
                    <ItemLabel
                        name=Signal::derive(move || row.read().name.clone())
                        image_url=Signal::derive(move || row.read().image_url.clone())
                        rarity_color=Signal::derive(move || row.read().rarity_color.clone())
                        size=THUMB_SIZE
                    />
                </Link>
                <span class=VALUE_CLASS>{move || row.read().value.clone()}</span>
            </li>
        }
    };
    let list = move || {
        if empty.get() {
            view! { <p class=EMPTY_CLASS>{EMPTY}</p> }.into_any()
        } else {
            let rows = keyed(rows, |_, row| row.query.clone(), row);
            view! { <ul class=LIST_CLASS>{rows}</ul> }.into_any()
        }
    };
    view! {
        <div>
            <h3 class=TITLE_CLASS>{title}</h3>
            {list}
        </div>
    }
}

/// The lowest and highest floats and the biggest stacks, each row a link to its item.
#[component]
pub fn Insights(
    #[prop(into)] insights: Signal<DashboardInsights>,
    #[prop(into)] currency: Signal<String>,
) -> impl IntoView {
    let lowest = Memo::new(move |_| {
        let insights = insights.read();
        insights.lowest_floats.iter().map(float_row).collect()
    });
    let highest = Memo::new(move |_| {
        let insights = insights.read();
        insights.highest_floats.iter().map(float_row).collect()
    });
    let stacks = Memo::new(move |_| {
        let (insights, currency) = (insights.read(), currency.read());
        let stacks = insights.stacks.iter();
        stacks.map(|stack| stack_row(stack, &currency)).collect()
    });
    view! {
        <div class=GRID_CLASS>
            <Section title=LOWEST_FLOATS rows=lowest />
            <Section title=HIGHEST_FLOATS rows=highest />
            <Section title=STACKS rows=stacks />
        </div>
    }
}
