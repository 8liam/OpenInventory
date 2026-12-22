use super::segmented::{Segment, Segmented};
use super::select::{Select, SelectOption};
use super::settings_section::{
    SectionExtras, select_box, settings_row, settings_rows, settings_section,
};
use crate::state::AppState;
use gpui::{App, Div, Entity, Stateful, Window};
use oi_core::copy::settings::items as copy;
use oi_core::items::item_sort_config::ITEM_SORTS;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::settings::config::FloatThresholdId;

const fn view_label(mode: ItemViewMode) -> &'static str {
    match mode {
        ItemViewMode::List => copy::views::LIST,
        ItemViewMode::Grid => copy::views::GRID,
    }
}

fn threshold_label(threshold: FloatThresholdId) -> String {
    match threshold {
        FloatThresholdId::Off => copy::FLOAT_OFF.to_owned(),
        percent => copy::float_percent(percent.as_str()),
    }
}

/// Settings > Items: how lists of items start, and which floats are pointed out.
pub fn settings_items(app: &Entity<AppState>, window: &Window, cx: &App) -> [Stateful<Div>; 2] {
    let state = app.read(cx);
    let settings = state.settings();
    let views: Vec<_> = ItemViewMode::ALL
        .iter()
        .map(|mode| Segment::new(*mode, view_label(*mode)))
        .collect();
    let view = {
        let app = app.clone();
        Segmented::new("view", copy::DEFAULT_VIEW, views, state.item_view())
            .on_change(move |mode, _, cx| app.update(cx, |app, cx| app.set_item_view(*mode, cx)))
    };
    let sorts: Vec<_> = ITEM_SORTS
        .iter()
        .map(|sort| SelectOption::new(sort.id, sort.label))
        .collect();
    let sort = {
        let app = app.clone();
        let choose = move |sort: &_, _: &mut Window, cx: &mut App| {
            let sort = *sort;
            app.update(cx, |app, cx| {
                app.change_settings(|settings| settings.default_sort = sort, cx);
            });
        };
        let label = copy::DEFAULT_SORT;
        Select::new("sort", label, sorts, settings.default_sort, choose)
    };
    let thresholds: Vec<_> = FloatThresholdId::ALL
        .iter()
        .map(|threshold| Segment::new(*threshold, threshold_label(*threshold)))
        .collect();
    let float = {
        let app = app.clone();
        let float = Segmented::new("float", copy::FLOAT, thresholds, settings.float_threshold);
        float.on_change(move |threshold, _, cx| {
            let threshold = *threshold;
            app.update(cx, |app, cx| {
                app.change_settings(|settings| settings.float_threshold = threshold, cx);
            });
        })
    };
    let lists = [
        settings_row(copy::DEFAULT_VIEW, copy::DEFAULT_VIEW_HINT, [], view, cx),
        settings_row(
            copy::DEFAULT_SORT,
            copy::DEFAULT_SORT_HINT,
            [],
            select_box(sort, window),
            cx,
        ),
    ];
    let highlights = [settings_row(copy::FLOAT, copy::FLOAT_HINT, [], float, cx)];
    let section = |title, rows| settings_section(title, SectionExtras::default(), rows, cx);
    [
        section(copy::TITLE, settings_rows(lists, cx)),
        section(copy::FLOAT_TITLE, settings_rows(highlights, cx)),
    ]
}
