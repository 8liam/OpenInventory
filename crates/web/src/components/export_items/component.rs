use super::config::{
    BUTTON_CLASS, CSV_EXTENSION, CSV_LABEL, CSV_MIME_TYPE, DESCRIPTION, ICON_SIZE, JSON_EXTENSION,
    JSON_LABEL, JSON_MIME_TYPE,
};
use crate::components::button::Button;
use crate::dom::{download_text, today_iso};
use crate::icons::{self, Icon};
use leptos::prelude::*;
use oi_core::items::export_csv::{items_to_csv, items_to_json};
use oi_core::items::export_csv_config::FILENAME;
use oi_core::items::listed_item::ListedItem;
use oi_core::items::types::ItemView;
use std::sync::Arc;

/// Downloads the given (already filtered) items as a spreadsheet-safe CSV file, or as JSON.
#[component]
pub fn ExportItems(
    #[prop(into)] items: Signal<Vec<Arc<ListedItem>>>,
    #[prop(into)] currency: Signal<String>,
) -> impl IntoView {
    let empty = Memo::new(move |_| items.read().is_empty());
    let save = |extension: &str, mime_type: &str, content: &str| {
        let name = format!("{FILENAME}-{}.{extension}", today_iso());
        download_text(&name, mime_type, content);
    };
    let save_csv = move |_| {
        let items = items.read_untracked();
        let items = items.iter().map(|item| -> &ItemView { item });
        let csv = items_to_csv(items, &currency.read_untracked());
        save(CSV_EXTENSION, CSV_MIME_TYPE, &csv);
    };
    let save_json = move |_| {
        let items = items.read_untracked();
        let items = items.iter().map(|item| -> &ItemView { item });
        match items_to_json(items, &currency.read_untracked()) {
            Ok(json) => save(JSON_EXTENSION, JSON_MIME_TYPE, &json),
            Err(error) => leptos::logging::error!("could not write the items as JSON: {error}"),
        }
    };
    view! {
        <Button
            small=true
            disabled=empty
            on:click=save_csv
            attr:title=DESCRIPTION
            class=BUTTON_CLASS
        >
            <Icon icon=&icons::DOWNLOAD size=ICON_SIZE />
            {CSV_LABEL}
        </Button>
        <Button
            small=true
            disabled=empty
            on:click=save_json
            attr:title=DESCRIPTION
            class=BUTTON_CLASS
        >
            <Icon icon=&icons::DOWNLOAD size=ICON_SIZE />
            {JSON_LABEL}
        </Button>
    }
}
