use super::button::small_button;
use super::icon::icon;
use super::item_collection::ItemCollection;
use super::text::text;
use crate::assets::icons;
use crate::platform::{Download, host};
use crate::theme::colors;
use crate::viewport::Viewport;
use gpui::{App, Div, Entity, Pixels, SharedString, Stateful, Window, prelude::*, px};
use oi_core::items::export_csv::{items_to_csv, items_to_json};
use oi_core::items::export_csv_config::{DATE_LENGTH, FILENAME};
use oi_core::items::types::ItemView;
use oi_core::utils::iso_date::to_iso_string;

const ICON_SIZE: f32 = 12.0;
/// High enough for a finger.
const NARROW_HEIGHT: Pixels = px(36.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    Csv,
    Json,
}

impl Format {
    const fn label(self) -> &'static str {
        match self {
            Self::Csv => "Export CSV",
            Self::Json => "Export JSON",
        }
    }

    const fn extension(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Json => "json",
        }
    }
}

/// The buttons that save what the filters show, as a file.
pub fn export_items(
    collection: &Entity<ItemCollection>,
    currency: &SharedString,
    window: &Window,
    cx: &App,
) -> [Stateful<Div>; 2] {
    let is_empty = collection.read(cx).visible().is_empty();
    let is_wide = Viewport::of(window).is_small_up();
    [Format::Csv, Format::Json].map(|format| {
        let (collection, currency) = (collection.clone(), currency.clone());
        let arrow = icon(icons::DOWNLOAD, ICON_SIZE, colors(cx).foreground);
        small_button(format.extension(), format.label(), is_empty, cx)
            .when(!is_wide, |button| button.h(NARROW_HEIGHT))
            .child(arrow)
            .child(text(format.label()))
            .when(!is_empty, |button| {
                button.on_click(move |_, _, cx| save(format, &collection, &currency, cx))
            })
    })
}

fn save(format: Format, collection: &Entity<ItemCollection>, currency: &str, cx: &mut App) {
    let items = collection.read(cx).visible().iter();
    let items = items.skip(usize::from(format == Format::Csv));
    let items = items.map(|item| -> &ItemView { item });
    let content = match format {
        Format::Csv => Ok(items_to_csv(items, currency)),
        Format::Json => items_to_json(items, currency),
    };
    let host = host(cx);
    // The day in UTC, as in the file itself.
    let today = to_iso_string(host.now_ms()).unwrap_or_default();
    let today = today.get(..DATE_LENGTH).unwrap_or_default();
    match content {
        Ok(content) => host.save(
            Download {
                name: format!("{FILENAME}-{today}.{}", format.extension()),
                content,
            },
            cx,
        ),
        Err(error) => tracing::error!(%error, "the items were not exported"),
    }
}
