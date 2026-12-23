use super::item_key::item_row_key;
use super::types::ItemView;
use crate::utils::js_text::js_trim;

/// What a search box can find an item by, prepared once so a keystroke only compares text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemSearchText {
    row_key: String,
    /// Lower-cased: the item itself, its attachments, its current location and your note.
    texts: Vec<String>,
}

impl ItemSearchText {
    pub fn new(item: &ItemView) -> Self {
        let own = [
            Some(&item.id),
            Some(&item.name),
            item.custom_name.as_ref(),
            item.market_hash_name.as_ref(),
            Some(&item.location_name),
            item.note.as_ref(),
        ];
        let texts = own
            .into_iter()
            .flatten()
            .chain(item.stickers.iter().map(|sticker| &sticker.name))
            .chain(item.charms.iter().map(|charm| &charm.name))
            .map(|text| text.to_lowercase())
            .collect();
        Self {
            row_key: item_row_key(item),
            texts,
        }
    }

    /// Searches the item and, when given, the account's name or label.
    pub fn matches(&self, query: &SearchQuery, account_text: Option<&str>) -> bool {
        let term = &query.0;
        // Dashboard float links pass a row key, which must land on exactly that item.
        term.is_empty()
            || self.row_key == *term
            || self.texts.iter().any(|text| text.contains(term))
            || account_text.is_some_and(|text| query.is_in(text))
    }
}

/// A trimmed, lower-cased search term. An empty one matches everything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchQuery(String);

impl SearchQuery {
    pub fn new(query: &str) -> Self {
        Self(js_trim(query).to_lowercase())
    }

    /// Whether `text` contains the term, whatever its case.
    pub fn is_in(&self, text: &str) -> bool {
        text.to_lowercase().contains(&self.0)
    }
}

/// Searches one item without keeping its search text.
pub fn matches_item(item: &ItemView, query: &str, account_text: Option<&str>) -> bool {
    ItemSearchText::new(item).matches(&SearchQuery::new(query), account_text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::test_items::{charm, item, sticker};

    fn rifle() -> ItemView {
        ItemView {
            id: "asset-42".to_owned(),
            name: "AK-47 | Redline".to_owned(),
            market_hash_name: Some("AK-47 | Redline (Field-Tested)".to_owned()),
            custom_name: Some("My rifle".to_owned()),
            stickers: vec![sticker("Crown Foil", None)],
            charms: vec![charm("Little Monster", None)],
            location_id: "unit-1".to_owned(),
            location_name: "Overflow".to_owned(),
            ..item()
        }
    }

    #[test]
    fn finds_an_item_by_identity_market_name_attachments_and_location() {
        for query in [
            "ASSET-42",
            "redline",
            "field-tested",
            "my rifle",
            "crown",
            "monster",
            "overflow",
        ] {
            assert!(matches_item(&rifle(), query, None), "{query}");
        }
        assert!(!matches_item(&rifle(), "missing", None));
    }

    #[test]
    fn finds_an_item_by_its_note_ignoring_case() {
        let noted = ItemView {
            note: Some("Trade for the Howl LATER".to_owned()),
            ..rifle()
        };
        assert!(matches_item(&noted, "howl later", None));
        assert!(!matches_item(&rifle(), "howl", None));
    }

    #[test]
    fn a_row_key_from_a_dashboard_link_matches_only_that_exact_item() {
        let key = item_row_key(&rifle());
        assert_eq!(key, "1:unit-1:asset-42");
        assert!(matches_item(&rifle(), &key, None));
        let longer_id = ItemView {
            id: "asset-421".to_owned(),
            ..rifle()
        };
        let other_location = ItemView {
            location_id: "inventory".to_owned(),
            ..rifle()
        };
        let other_account = ItemView {
            account_id: "2".to_owned(),
            ..rifle()
        };
        for other in [longer_id, other_location, other_account] {
            assert!(!matches_item(&other, &key, None));
        }
    }

    #[test]
    fn the_accounts_name_or_label_can_be_searched_when_the_page_supplies_it() {
        assert!(!matches_item(&rifle(), "trade acc", None));
        assert!(matches_item(
            &rifle(),
            "trade acc",
            Some("Trade Account · trade")
        ));
    }
}
