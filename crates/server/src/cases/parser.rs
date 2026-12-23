//! Reads inventory-history events out of the HTML Steam puts in a page.

use jiff::Span;
use jiff::civil;
use jiff::tz::TimeZone;
use oi_core::utils::js_text::js_trim;
use scraper::node::Node;
use scraper::{CaseSensitivity, ElementRef, Html};
use serde_json::Value;

use super::config::{
    MONTHS, SIGN_GAINED, SIGN_LOST, STAT_TRAK_QUALITY, history_api, history_class, tag_category,
};
use super::types::{HistoryEvent, HistoryItem, HistoryPage};

const HOURS_PER_HALF_DAY: i64 = 12;
const LINE_BREAK_TAG: &str = "br";

fn all_with_class<'a>(
    root: ElementRef<'a>,
    class: &'static str,
) -> impl Iterator<Item = ElementRef<'a>> {
    root.descendent_elements().skip(1).filter(move |element| {
        element
            .value()
            .has_class(class, CaseSensitivity::CaseSensitive)
    })
}

fn first_with_class<'a>(root: ElementRef<'a>, class: &'static str) -> Option<ElementRef<'a>> {
    all_with_class(root, class).next()
}

/// The text of a node, given itself and everything inside it.
fn text_of<'a>(nodes: impl Iterator<Item = &'a Node>) -> String {
    let mut text = String::new();
    for node in nodes {
        match node {
            Node::Text(part) => text.push_str(part),
            Node::Element(element) if element.name() == LINE_BREAK_TAG => text.push('\n'),
            _ => {}
        }
    }
    js_trim(&text).to_owned()
}

fn element_text(element: ElementRef<'_>) -> String {
    text_of(element.descendants().map(|node| node.value()))
}

fn tag_text(description: &Value, category: &str, field: &str) -> Option<String> {
    let tags = description.get("tags")?.as_array()?;
    let tag = tags
        .iter()
        .find(|tag| tag.get("category").and_then(Value::as_str) == Some(category))?;
    Some(tag.get(field)?.as_str()?.to_owned())
}

fn to_item(description: &Value, fallback_name: impl FnOnce() -> String) -> HistoryItem {
    let field = |name| Some(description.get(name)?.as_str()?.to_owned());
    HistoryItem {
        name: field("name").unwrap_or_else(fallback_name),
        icon: field("icon_url"),
        color: tag_text(description, tag_category::RARITY, "color"),
        kind: tag_text(description, tag_category::TYPE, "internal_name"),
        wear: tag_text(description, tag_category::EXTERIOR, "name"),
        stat_trak: tag_text(description, tag_category::QUALITY, "name").as_deref()
            == Some(STAT_TRAK_QUALITY),
        collection: tag_text(description, tag_category::ITEM_SET, "name"),
    }
}

/// The number in `text` when it is `lengths` ASCII digits and nothing else.
fn digits(text: &str, lengths: std::ops::RangeInclusive<usize>) -> Option<i64> {
    let valid = lengths.contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_digit());
    valid.then(|| text.parse().ok()).flatten()
}

/// "23 Sep, 2026"
fn parse_day(text: &str) -> Option<(i16, i8, i64)> {
    let mut words = text.split_whitespace();
    let day = digits(words.next()?, 1..=2)?;
    let month = words.next()?;
    let month = month.strip_suffix(',').unwrap_or(month);
    let month = MONTHS
        .iter()
        .position(|name| name.eq_ignore_ascii_case(month))?;
    let year = digits(words.next()?, 4..=4)?;
    let complete = words.next().is_none();
    complete.then_some((
        i16::try_from(year).ok()?,
        i8::try_from(month + 1).ok()?,
        day,
    ))
}

/// "9:51pm", as hours and minutes after midnight.
fn parse_time(text: &str) -> Option<(i64, i64)> {
    let text = js_trim(text).to_ascii_lowercase();
    let (clock, half_day) = match (text.strip_suffix("am"), text.strip_suffix("pm")) {
        (Some(clock), _) => (clock, 0),
        (_, Some(clock)) => (clock, HOURS_PER_HALF_DAY),
        (None, None) => return None,
    };
    let (hours, minutes) = clock.trim_end().split_once(':')?;
    let hours = digits(hours, 1..=2)? % HOURS_PER_HALF_DAY + half_day;
    Some((hours, digits(minutes, 2..=2)?))
}

/// "23 Sep, 2026" + "9:51pm" to epoch ms in `zone` (matching the zone cookie we send). A day the
/// month doesn't have runs on into the next, as JavaScript's `Date` has it.
pub(super) fn parse_history_date(date: &str, time: &str, zone: &TimeZone) -> Option<i64> {
    let (year, month, day) = parse_day(date)?;
    let (hours, minutes) = parse_time(time)?;
    let since_month_start = Span::new()
        .try_days(day - 1)
        .and_then(|span| span.try_hours(hours))
        .and_then(|span| span.try_minutes(minutes))
        .ok()?;
    let local = civil::Date::new(year, month, 1)
        .ok()?
        .at(0, 0, 0, 0)
        .checked_add(since_month_start)
        .ok()?;
    let instant = zone.to_ambiguous_timestamp(local).compatible().ok()?;
    Some(instant.as_millisecond())
}

fn items_of<'a>(
    group: ElementRef<'a>,
    descriptions: Option<&'a Value>,
) -> impl Iterator<Item = HistoryItem> + 'a {
    all_with_class(group, history_class::ITEM)
        .filter(|element| element.attr("data-appid") == Some(history_api::APP_ID))
        .map(move |element| {
            // A missing attribute reads as "null", as it did in the TypeScript key.
            let id = |name| element.attr(name).unwrap_or("null");
            let key = format!("{}_{}", id("data-classid"), id("data-instanceid"));
            let description = descriptions.and_then(|all| all.get(&key));
            to_item(
                description.unwrap_or(&Value::Null),
                || match first_with_class(element, history_class::ITEM_NAME) {
                    Some(name) => element_text(name),
                    None => key,
                },
            )
        })
}

fn read_row(
    row: ElementRef<'_>,
    descriptions: Option<&Value>,
    zone: &TimeZone,
) -> Option<HistoryEvent> {
    let description = element_text(first_with_class(row, history_class::DESCRIPTION)?);
    if description.is_empty() {
        return None;
    }
    let date_cell = first_with_class(row, history_class::DATE)?;
    // The cell holds the date as plain text, then the time in an element of its own.
    let date = date_cell
        .children()
        .find(|child| !child.value().is_comment())
        .map(|date| text_of(date.descendants().map(|node| node.value())))?;
    let time = element_text(first_with_class(date_cell, history_class::TIME)?);
    let occurred_at = parse_history_date(&date, &time, zone)?;
    let item_id = all_with_class(row, history_class::ITEM).find_map(|item| item.attr("id"))?;
    if item_id.is_empty() {
        return None;
    }

    let (mut lost, mut gained) = (Vec::new(), Vec::new());
    for group in all_with_class(row, history_class::ITEM_GROUP) {
        let sign = first_with_class(group, history_class::SIGN).map(element_text);
        match sign.as_deref() {
            Some(SIGN_GAINED) => gained.extend(items_of(group, descriptions)),
            Some(SIGN_LOST) => lost.extend(items_of(group, descriptions)),
            _ => {}
        }
    }
    if lost.is_empty() && gained.is_empty() {
        return None;
    }
    let event_id = item_id.split_once('_').map_or(item_id, |(event, _)| event);
    Some(HistoryEvent {
        id: event_id.to_owned(),
        occurred_at,
        description,
        lost,
        gained,
    })
}

/// Reads every CS2 event on a page, newest first. Rows without CS2 items are dropped.
pub(crate) fn parse_history_page(page: &HistoryPage, zone: &TimeZone) -> Vec<HistoryEvent> {
    let descriptions = page.descriptions.get(history_api::APP_ID);
    let document = Html::parse_fragment(&page.html);
    all_with_class(document.root_element(), history_class::ROW)
        .filter_map(|row| read_row(row, descriptions, zone))
        .collect()
}

#[cfg(test)]
mod tests {
    use oi_core::cases::types::OpeningKind;

    use super::super::classify::classify_event;
    use super::*;
    use crate::test_support::utc_plus_ten;

    const REAL_PAGE: &str = include_str!("../../../../fixtures/steam-community/history-page.json");

    fn real_events() -> Vec<HistoryEvent> {
        parse_history_page(&serde_json::from_str(REAL_PAGE).unwrap(), &utc_plus_ten())
    }

    #[test]
    fn dates_and_12_hour_times_are_read_in_the_zone() {
        // The instants are Node's with TZ=Etc/GMT-10.
        for (date, time, instant) in [
            ("23 Sep, 2026", "9:51pm", Some(1_790_164_260_000)),
            ("1 Jan, 2025", "12:05am", Some(1_735_653_900_000)),
            ("1 Jan, 2025", "12:05pm", Some(1_735_697_100_000)),
            ("31 Feb, 2025", "1:00am", Some(1_740_927_600_000)),
            ("1  jan 2025", "12:05 PM", Some(1_735_697_100_000)),
            ("nonsense", "9:51pm", None),
            ("1 Jan, 2025", "21:51", None),
            ("1 Jan, 25", "9:51pm", None),
            ("1 Jan, 2025 x", "9:51pm", None),
        ] {
            assert_eq!(
                parse_history_date(date, time, &utc_plus_ten()),
                instant,
                "{date} {time}"
            );
        }
    }

    #[test]
    fn a_real_page_gives_events_with_gained_and_lost_items() {
        let events = real_events();
        assert!(events.len() >= 3);
        let opening = events
            .iter()
            .find(|event| {
                event
                    .lost
                    .iter()
                    .any(|item| item.name.ends_with("Case Key"))
            })
            .unwrap();
        assert_eq!((opening.gained.len(), opening.lost.len()), (1, 2));
        let id = opening.id.strip_prefix("history").unwrap();
        assert!(!id.is_empty() && id.bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert!(opening.gained[0].color.is_some());
    }

    #[test]
    fn case_openings_are_told_from_other_containers() {
        let events = real_events();
        assert!(
            events
                .iter()
                .any(|event| classify_event(event) == Some(OpeningKind::Case))
        );
        let terminal = events.iter().find(|event| {
            event
                .gained
                .iter()
                .any(|item| item.name.contains("Terminal"))
        });
        assert_eq!(terminal.and_then(classify_event), None);
    }

    #[test]
    fn rows_that_say_too_little_are_dropped() {
        let row = |description: &str, id: &str, app: &str| {
            format!(
                r#"<div class="tradehistoryrow"><div class="tradehistory_date">1 Jan, 2025<div class="tradehistory_timestamp">9:00am</div></div><div class="tradehistory_event_description">{description}</div><div class="tradehistory_items"><div class="tradehistory_items_plusminus">+</div><a class="history_item" {id} data-appid="{app}" data-classid="1" data-instanceid="2"><span class="history_item_name"> A &amp; B </span></a></div></div>"#
            )
        };
        let html = [
            row("Got it", r#"id="history1_2""#, "730"),
            row("", r#"id="history2_2""#, "730"),
            row("No id", "", "730"),
            row("Other game", r#"id="history3_2""#, "440"),
        ]
        .concat();
        // Steam sends a list when it has no descriptions.
        let page = HistoryPage {
            html,
            descriptions: serde_json::json!([]),
            cursor: None,
        };
        let events = parse_history_page(&page, &TimeZone::UTC);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id, "history1");
        assert_eq!(events[0].gained[0].name, "A & B");
        assert_eq!(events[0].gained[0].color, None);
    }
}
