//! Item and value history downloads, as spreadsheet-safe CSV and as JSON.

use serde::Serialize;

use super::dashboard_types::HistoryPoint;
use super::export_csv_config::{
    BYTE_ORDER_MARK, FORMULA_ESCAPE, FORMULA_PREFIXES, HISTORY_HEADERS, ITEM_HEADERS, LINE_BREAK,
    LIST_SEPARATOR,
};
use super::types::ItemView;
use crate::utils::iso_date::to_iso_string;
use crate::utils::js_number::{self, to_js_string};
use crate::utils::js_text::js_trim_start;

fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('"', "\"\""))
}

/// Text a spreadsheet could run as a formula is escaped.
fn text_cell(text: &str) -> String {
    if js_trim_start(text).starts_with(FORMULA_PREFIXES) {
        quoted(&format!("{FORMULA_ESCAPE}{text}"))
    } else {
        quoted(text)
    }
}

fn optional_text_cell(text: Option<&str>) -> String {
    text.map(text_cell).unwrap_or_default()
}

fn number_cell(value: Option<f64>) -> String {
    value
        .map(|value| quoted(&to_js_string(value)))
        .unwrap_or_default()
}

fn flag_cell(value: bool) -> String {
    quoted(if value { "true" } else { "false" })
}

fn list_cell<'a>(names: impl Iterator<Item = &'a str>) -> String {
    text_cell(&names.collect::<Vec<_>>().join(LIST_SEPARATOR))
}

fn document<const COLUMNS: usize>(
    headers: [&str; COLUMNS],
    rows: impl Iterator<Item = [String; COLUMNS]>,
) -> String {
    let mut csv = BYTE_ORDER_MARK.to_owned();
    for row in std::iter::once(headers.map(text_cell)).chain(rows) {
        csv.push_str(&row.join(","));
        csv.push_str(LINE_BREAK);
    }
    csv
}

/// Every listed item as one CSV row; text that could run as a formula is escaped.
pub fn items_to_csv<'a>(items: impl IntoIterator<Item = &'a ItemView>, currency: &str) -> String {
    let rows = items.into_iter().map(|item| {
        [
            text_cell(&item.id),
            text_cell(&item.name),
            optional_text_cell(item.custom_name.as_deref()),
            text_cell(&item.category),
            optional_text_cell(item.rarity_name.as_deref()),
            number_cell(item.wear),
            optional_text_cell(item.wear_name.as_deref()),
            flag_cell(item.is_stat_trak),
            flag_cell(item.is_souvenir),
            list_cell(item.stickers.iter().map(|sticker| sticker.name.as_str())),
            list_cell(item.charms.iter().map(|charm| charm.name.as_str())),
            number_cell(item.pattern.map(f64::from)),
            text_cell(&item.location_name),
            number_cell(item.price),
            text_cell(currency),
        ]
    });
    document(ITEM_HEADERS, rows)
}

#[derive(Serialize)]
struct ExportedItem<'a> {
    id: &'a str,
    name: &'a str,
    location: &'a str,
    #[serde(serialize_with = "js_number::serialize_option")]
    float: Option<f64>,
    stickers: Vec<&'a str>,
    #[serde(serialize_with = "js_number::serialize_option")]
    price: Option<f64>,
    currency: &'a str,
}

pub fn items_to_json<'a>(
    items: impl IntoIterator<Item = &'a ItemView>,
    currency: &str,
) -> serde_json::Result<String> {
    let exported: Vec<ExportedItem<'_>> = items
        .into_iter()
        .map(|item| ExportedItem {
            id: &item.id,
            name: &item.name,
            location: &item.location_name,
            float: item.wear,
            stickers: item.stickers.iter().map(|s| s.name.as_str()).collect(),
            price: item.price,
            currency,
        })
        .collect();
    serde_json::to_string_pretty(&exported)
}

/// Dashboard value history in spreadsheet-safe CSV form. A time no JavaScript date could hold
/// leaves its cell empty (the TypeScript app threw).
pub fn history_to_csv(history: &[HistoryPoint], currency: &str) -> String {
    let rows = history.iter().map(|point| {
        [
            optional_text_cell(to_iso_string(point.taken_at).as_deref()),
            number_cell(Some(point.total_value)),
            number_cell(Some(point.inventory_value)),
            number_cell(Some(point.storage_value)),
            text_cell(currency),
        ]
    });
    document(HISTORY_HEADERS, rows)
}

#[derive(Serialize)]
struct ExportedPoint<'a> {
    #[serde(flatten)]
    point: &'a HistoryPoint,
    currency: &'a str,
}

pub fn history_to_json(history: &[HistoryPoint], currency: &str) -> serde_json::Result<String> {
    let exported: Vec<ExportedPoint<'_>> = history
        .iter()
        .map(|point| ExportedPoint { point, currency })
        .collect();
    serde_json::to_string_pretty(&exported)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::items::test_items::{item, sticker};

    fn rifle(custom_name: &str) -> ItemView {
        ItemView {
            id: "123".to_owned(),
            name: "AK-47 | Redline, \"Field-Tested\"".to_owned(),
            custom_name: Some(custom_name.to_owned()),
            wear: Some(0.15),
            stickers: vec![sticker("Sticker A", None)],
            price: Some(12.5),
            location_name: "Main storage".to_owned(),
            ..item()
        }
    }

    #[test]
    fn exports_item_fields_with_spreadsheet_safe_escaping() {
        let csv = items_to_csv([&rifle("=SUM(1,2)")], "USD");
        assert!(csv.starts_with('\u{FEFF}'));
        assert!(csv.contains(r#""AK-47 | Redline, ""Field-Tested""""#));
        assert!(csv.contains(r#""'=SUM(1,2)""#));
        assert!(csv.contains(r#""Main storage","12.5","USD""#));
        assert_eq!(csv.trim_end().split("\r\n").count(), 2);
    }

    #[test]
    fn every_formula_trigger_is_escaped_even_behind_leading_whitespace() {
        for custom_name in ["+1", "-1", "@SUM(A1)", "\t=cmd", " =1+1"] {
            let csv = items_to_csv([&rifle(custom_name)], "USD");
            assert!(
                csv.contains(&format!("\"'{custom_name}\"")),
                "{custom_name:?}"
            );
        }
        let plain = items_to_csv([&rifle("")], "USD");
        assert!(plain.contains("\"Sticker A\""), "plain text is left alone");
    }

    #[test]
    fn exports_the_selected_item_fields_as_readable_json() {
        let exported = items_to_json([&rifle("=SUM(1,2)")], "USD").unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&exported).unwrap(),
            json!([{
                "id": "123",
                "name": "AK-47 | Redline, \"Field-Tested\"",
                "location": "Main storage",
                "float": 0.15,
                "stickers": ["Sticker A"],
                "price": 12.5,
                "currency": "USD",
            }])
        );
    }
}
