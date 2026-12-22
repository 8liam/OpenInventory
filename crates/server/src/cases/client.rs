//! Reads pages of the inventory history from Steam Community.

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::Deserialize;
use serde_json::Value;
use url::{Url, form_urlencoded};

use super::config::history_api;
use super::types::{HistoryCursor, HistoryPage};
use crate::http::{Fetch, FetchError, FetchRequest, Redirects};

const SECONDS_PER_MINUTE: i32 = 60;

/// Why a page could not be read. The messages reach the Cases page.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(super) enum HistoryError {
    /// The web session needs refreshing.
    #[error("{0}")]
    Auth(&'static str),
    #[error("Steam is rate limiting")]
    RateLimited,
    #[error("Steam returned {0}")]
    Status(u16),
    #[error(transparent)]
    Fetch(#[from] FetchError),
}

/// Where a page starts: right after an earlier page, or at a moment in epoch seconds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum PageStart {
    After(HistoryCursor),
    At(i64),
}

#[derive(Deserialize)]
struct RawPage {
    #[serde(default)]
    success: Value,
    #[serde(default)]
    html: Value,
    #[serde(default)]
    descriptions: Value,
    cursor: Option<RawCursor>,
}

#[derive(Deserialize)]
struct RawCursor {
    time: Option<i64>,
    time_frac: Option<i64>,
    s: Option<String>,
}

/// Steam renders history dates in the zone given by this cookie; match the server's own.
fn timezone_cookie(zone: &TimeZone, now_ms: i64) -> String {
    let now = Timestamp::from_millisecond(now_ms).unwrap_or_default();
    // `Date.getTimezoneOffset` is in whole minutes.
    let minutes = zone.to_offset(now).seconds() / SECONDS_PER_MINUTE;
    format!("timezoneOffset={},0", minutes * SECONDS_PER_MINUTE)
}

fn page_url(steam_id: &str, before: &PageStart) -> String {
    let (time, time_frac, s) = match before {
        PageStart::After(cursor) => (cursor.time, cursor.time_frac, Some(&cursor.s)),
        PageStart::At(time) => (*time, 0, None),
    };
    let mut query = form_urlencoded::Serializer::new(String::new());
    query
        .append_pair("ajax", "1")
        .append_pair("l", history_api::LANGUAGE)
        .append_pair("cursor[time]", &time.to_string())
        .append_pair("cursor[time_frac]", &time_frac.to_string());
    if let Some(s) = s {
        query.append_pair("cursor[s]", s);
    }
    query.append_pair("app[]", history_api::APP_ID);
    format!(
        "{}/profiles/{steam_id}/inventoryhistory/?{}",
        history_api::ORIGIN,
        query.finish()
    )
}

/// Fetches the page of history older than `before`.
pub(super) async fn fetch_history_page(
    http: &dyn Fetch,
    steam_id: &str,
    cookies: &[String],
    before: &PageStart,
    zone: &TimeZone,
    now_ms: i64,
) -> Result<HistoryPage, HistoryError> {
    let cookie = [cookies, &[timezone_cookie(zone, now_ms)]]
        .concat()
        .join("; ");
    let response = http
        .fetch(FetchRequest {
            url: page_url(steam_id, before),
            headers: vec![
                ("cookie", cookie),
                ("x-requested-with", "XMLHttpRequest".to_owned()),
                ("accept", "application/json".to_owned()),
            ],
            timeout: history_api::REQUEST_TIMEOUT,
            redirects: Redirects::Follow,
        })
        .await?;
    if response.status == history_api::TOO_MANY_REQUESTS {
        return Err(HistoryError::RateLimited);
    }
    // A lapsed session is bounced to the login page rather than failing outright.
    let at_login =
        Url::parse(&response.url).is_ok_and(|url| url.path().starts_with(history_api::LOGIN_PATH));
    if at_login {
        return Err(HistoryError::Auth("Steam web session is not signed in"));
    }
    if !response.is_ok() {
        return Err(HistoryError::Status(response.status));
    }
    let body: RawPage = response
        .json()
        .map_err(|_| HistoryError::Auth("Steam returned a non-JSON page"))?;
    read_page(body).ok_or(HistoryError::Auth("Steam did not return history"))
}

fn read_page(body: RawPage) -> Option<HistoryPage> {
    // Steam writes the flag as `true` here and as `1` elsewhere.
    let succeeded =
        body.success == Value::Bool(true) || body.success.as_i64().is_some_and(|n| n != 0);
    let Value::String(html) = body.html else {
        return None;
    };
    succeeded.then(|| HistoryPage {
        html,
        descriptions: body.descriptions,
        cursor: body.cursor.and_then(|cursor| {
            Some(HistoryCursor {
                time: cursor.time?,
                time_frac: cursor.time_frac.unwrap_or(0),
                s: cursor.s.unwrap_or_default(),
            })
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{TestFetch, utc_plus_ten};

    const STEAM_ID: &str = "76561190000000001";
    const NOW: i64 = 1_800_000_000_000;

    async fn fetch(http: &TestFetch, before: &PageStart) -> Result<HistoryPage, HistoryError> {
        let cookies = ["sessionid=1".to_owned(), "login=2".to_owned()];
        fetch_history_page(http, STEAM_ID, &cookies, before, &utc_plus_ten(), NOW).await
    }

    #[tokio::test]
    async fn a_page_is_asked_for_as_steam_expects() {
        let http = TestFetch::new(|_| Ok(r#"{"success":true,"html":""}"#.into()));
        let cursor = HistoryCursor {
            time: 17,
            time_frac: 3,
            s: "a b&c".to_owned(),
        };
        fetch(&http, &PageStart::After(cursor)).await.unwrap();
        fetch(&http, &PageStart::At(42)).await.unwrap();
        let sent = http.requests();
        // Recorded from `URLSearchParams` in Node.
        assert_eq!(
            sent[0].url,
            "https://steamcommunity.com/profiles/76561190000000001/inventoryhistory/?ajax=1&l=english&cursor%5Btime%5D=17&cursor%5Btime_frac%5D=3&cursor%5Bs%5D=a+b%26c&app%5B%5D=730"
        );
        assert!(sent[1].url.ends_with(
            "?ajax=1&l=english&cursor%5Btime%5D=42&cursor%5Btime_frac%5D=0&app%5B%5D=730"
        ));
        assert_eq!(
            sent[0].headers[0],
            (
                "cookie",
                "sessionid=1; login=2; timezoneOffset=36000,0".to_owned()
            )
        );
    }

    #[tokio::test]
    async fn a_page_carries_its_html_and_cursor() {
        let http = TestFetch::new(|_| {
            Ok(
                r#"{"success":true,"html":"<p>","descriptions":[],"cursor":{"time":5,"s":"x"}}"#
                    .into(),
            )
        });
        let page = fetch(&http, &PageStart::At(1)).await.unwrap();
        assert_eq!(page.html, "<p>");
        assert_eq!(
            page.cursor,
            Some(HistoryCursor {
                time: 5,
                time_frac: 0,
                s: "x".to_owned()
            })
        );
    }

    #[tokio::test]
    async fn each_failure_says_what_went_wrong() {
        let answer = |status: u16, url: &'static str, body: &'static str| {
            let http = TestFetch::new(move |request| {
                Ok(crate::http::FetchResponse {
                    status,
                    url: if url.is_empty() {
                        request.url.clone()
                    } else {
                        url.to_owned()
                    },
                    body: body.into(),
                })
            });
            async move { fetch(&http, &PageStart::At(1)).await.unwrap_err() }
        };
        assert_eq!(answer(429, "", "").await, HistoryError::RateLimited);
        assert_eq!(
            answer(
                200,
                "https://steamcommunity.com/login/home/?goto=x",
                "<html>"
            )
            .await,
            HistoryError::Auth("Steam web session is not signed in")
        );
        assert_eq!(answer(503, "", "").await.to_string(), "Steam returned 503");
        assert_eq!(
            answer(200, "", "<html>").await,
            HistoryError::Auth("Steam returned a non-JSON page")
        );
        for body in [r#"{"success":false,"html":""}"#, r#"{"success":true}"#] {
            assert_eq!(
                answer(200, "", body).await,
                HistoryError::Auth("Steam did not return history")
            );
        }
    }
}
