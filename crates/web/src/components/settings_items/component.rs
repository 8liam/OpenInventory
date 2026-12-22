use crate::components::segmented_control::{SegmentedControl, SegmentedOption};
use crate::components::select::{Select, SelectOption};
use crate::components::settings_row::SettingsRow;
use crate::components::settings_section::SettingsSection;
use crate::stores::{SETTINGS, VIEW_MODE, update_settings};
use leptos::prelude::*;
use oi_core::copy::settings::items as copy;
use oi_core::items::item_sort_config::{ITEM_SORTS, ItemSortId};
use oi_core::items::view_mode::ItemViewMode;
use oi_core::settings::config::FloatThresholdId;
use oi_core::settings::page_config::SELECT_WIDTH;

const fn view_label(mode: ItemViewMode) -> &'static str {
    match mode {
        ItemViewMode::List => copy::views::LIST,
        ItemViewMode::Grid => copy::views::GRID,
    }
}

fn float_label(threshold: FloatThresholdId) -> String {
    match threshold {
        FloatThresholdId::Off => copy::FLOAT_OFF.to_owned(),
        percent => copy::float_percent(percent.as_str()),
    }
}

fn segments<T: Copy>(ids: &[T], label: impl Fn(T) -> String) -> Vec<SegmentedOption<T>> {
    let options = ids.iter().map(|id| SegmentedOption {
        id: *id,
        label: label(*id),
    });
    options.collect()
}

/// Settings > Items: default view and sort, and how float highlights are judged.
#[component]
pub fn SettingsItems() -> impl IntoView {
    let sorts = ITEM_SORTS.map(|sort| SelectOption {
        id: sort.id.to_string(),
        label: sort.label.to_owned(),
        ..SelectOption::default()
    });
    let default_sort =
        Signal::derive(|| SETTINGS.with(|settings| settings.default_sort.to_string()));
    let float_threshold = Signal::derive(|| SETTINGS.with(|settings| settings.float_threshold));
    let set_sort = |id: String| {
        if let Some(sort) = ItemSortId::parse(&id) {
            update_settings(|settings| settings.default_sort = sort);
        }
    };
    let set_threshold =
        |threshold| update_settings(|settings| settings.float_threshold = threshold);
    view! {
        <SettingsSection title=copy::TITLE>
            <SettingsRow label=copy::DEFAULT_VIEW description=copy::DEFAULT_VIEW_HINT>
                <SegmentedControl
                    value=Signal::derive(|| VIEW_MODE.get())
                    aria_label=copy::DEFAULT_VIEW
                    options=segments(ItemViewMode::ALL, |mode| view_label(mode).to_owned())
                    on_change=|mode| VIEW_MODE.set(mode)
                />
            </SettingsRow>
            <SettingsRow label=copy::DEFAULT_SORT description=copy::DEFAULT_SORT_HINT>
                <Select
                    value=default_sort
                    aria_label=copy::DEFAULT_SORT
                    class=SELECT_WIDTH
                    options=sorts.to_vec()
                    on_change=set_sort
                />
            </SettingsRow>
        </SettingsSection>
        <SettingsSection title=copy::FLOAT_TITLE>
            <SettingsRow label=copy::FLOAT description=copy::FLOAT_HINT>
                <SegmentedControl
                    value=float_threshold
                    aria_label=copy::FLOAT
                    options=segments(FloatThresholdId::ALL, float_label)
                    on_change=set_threshold
                />
            </SettingsRow>
        </SettingsSection>
    }
}
