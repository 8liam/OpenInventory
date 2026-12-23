use std::cmp::Reverse;
use std::sync::Arc;

use oi_core::utils::js_text::js_trim;
use oi_core::watchlist::config::{SEARCH_MAX_LENGTH, SEARCH_MAX_RESULTS, SEARCH_MIN_LENGTH};

/// `text.length`: UTF-16 units.
pub(crate) fn js_length(text: &str) -> usize {
    text.encode_utf16().count()
}

struct IndexedName {
    name: Arc<str>,
    lower: String,
    length: usize,
}

/// A case-insensitive search over the catalog's names, lowercased once up front.
pub struct WatchlistSearch(Vec<IndexedName>);

impl WatchlistSearch {
    pub fn new<'a>(names: impl IntoIterator<Item = &'a Arc<str>>) -> Self {
        let index = names.into_iter().map(|name| IndexedName {
            name: Arc::clone(name),
            lower: name.to_lowercase(),
            length: js_length(name),
        });
        Self(index.collect())
    }

    /// The names that contain every word of the query, best match first: those that start with it,
    /// then shorter names, then alphabetical so ties stay stable. A query outside the length
    /// limits (after trimming) matches nothing.
    pub fn find(&self, query: &str) -> Vec<&str> {
        let query = js_trim(query);
        if !(SEARCH_MIN_LENGTH..=SEARCH_MAX_LENGTH).contains(&js_length(query)) {
            return Vec::new();
        }
        let query = query.to_lowercase();
        let words: Vec<&str> = query.split_whitespace().collect();
        let phrase = words.join(" ");
        let mut matches: Vec<&IndexedName> = self
            .0
            .iter()
            .filter(|entry| words.iter().all(|word| entry.lower.contains(word)))
            .collect();
        matches.sort_by_cached_key(|entry| {
            let is_prefix = entry.lower.starts_with(&phrase);
            (Reverse(is_prefix), entry.length, &entry.lower)
        });
        matches.truncate(SEARCH_MAX_RESULTS);
        matches.into_iter().map(|entry| &*entry.name).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index(names: &[&str]) -> WatchlistSearch {
        let names: Vec<Arc<str>> = names.iter().map(|name| Arc::from(*name)).collect();
        WatchlistSearch::new(&names)
    }

    fn skins() -> WatchlistSearch {
        index(&[
            "StatTrak™ AK-47 | Redline (Field-Tested)",
            "AK-47 | Redline (Minimal Wear)",
            "AK-47 | Redline (Field-Tested)",
            "AWP | Redline (Field-Tested)",
            "AK-47 | Asiimov (Field-Tested)",
        ])
    }

    #[test]
    fn every_word_must_match_in_any_case_and_order() {
        assert_eq!(
            skins().find("redline FIELD ak"),
            [
                "AK-47 | Redline (Field-Tested)",
                "StatTrak™ AK-47 | Redline (Field-Tested)"
            ]
        );
        assert!(skins().find("redline nothing").is_empty());
    }

    #[test]
    fn prefixes_rank_first_then_shorter_names_then_alphabetical() {
        assert_eq!(
            skins().find("  ak-47   |  red "),
            [
                "AK-47 | Redline (Field-Tested)",
                "AK-47 | Redline (Minimal Wear)",
                "StatTrak™ AK-47 | Redline (Field-Tested)"
            ]
        );
        assert_eq!(
            index(&["Bb xy", "Ab xy", "Cc"]).find("xy"),
            ["Ab xy", "Bb xy"]
        );
    }

    #[test]
    fn a_name_that_starts_with_the_query_beats_a_shorter_one() {
        let search = index(&["Big ak", "AK longer name"]);
        assert_eq!(search.find("ak"), ["AK longer name", "Big ak"]);
    }

    #[test]
    fn queries_outside_the_length_limits_match_nothing() {
        let search = index(&["a", "ab", "abc", &"a".repeat(101)]);
        assert!(search.find("a").is_empty());
        assert!(search.find(" a ").is_empty());
        assert!(search.find(&"a".repeat(101)).is_empty());
        assert_eq!(search.find("ab"), ["ab", "abc"]);
    }

    #[test]
    fn at_most_twenty_names_come_back() {
        let names: Vec<String> = (0..25).map(|i| format!("Sticker | Item {i}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        assert_eq!(index(&names).find("sticker").len(), 20);
    }
}
