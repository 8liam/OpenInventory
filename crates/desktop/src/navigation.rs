//! Which addresses the window may show, and which may be handed to the system.

use url::Url;

use crate::config::{EXTERNAL_SCHEMES, INSPECT_LINK_PREFIX};

/// True only for web links; the system otherwise launches whatever handler it has for the scheme
/// (`file:`, `smb:`, custom apps).
fn is_safe_external_url(target: &str) -> bool {
    Url::parse(target).is_ok_and(|url| EXTERNAL_SCHEMES.contains(&url.scheme()))
}

/// True only for an inspect link exactly as the server builds it. Matches the raw string: no
/// parsing, no decoding.
fn is_inspect_link(target: &str) -> bool {
    target
        .strip_prefix(INSPECT_LINK_PREFIX)
        .is_some_and(|payload| {
            !payload.is_empty()
                && payload
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'A'..=b'F'))
        })
}

/// True when `target` is on exactly the same origin as the local app (a prefix check would also
/// match another port).
pub fn is_app_url(target: &Url, app: &Url) -> bool {
    target.origin().is_tuple() && target.origin() == app.origin()
}

/// Hands a link to the system's browser, or to Steam for an inspect link. Any other scheme would
/// launch arbitrary handlers, so it goes nowhere.
pub fn open_externally(target: &str) {
    if !is_safe_external_url(target) && !is_inspect_link(target) {
        return;
    }
    if let Err(error) = open::that_detached(target) {
        tracing::warn!(%error, "[desktop] could not open a link");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_links_may_leave_the_app() {
        assert!(is_safe_external_url(
            "https://github.com/8liam/OpenInventory"
        ));
        assert!(is_safe_external_url("http://example.com"));
        for bad in [
            "file:///etc/passwd",
            "smb://host/share",
            "ms-msdt:/id",
            "javascript:1",
            "x",
        ] {
            assert!(!is_safe_external_url(bad), "{bad}");
        }
    }

    #[test]
    fn app_urls_match_by_origin_not_by_prefix() {
        let app = Url::parse("http://127.0.0.1:4174").unwrap();
        let matches = |target: &str| is_app_url(&Url::parse(target).unwrap(), &app);
        assert!(matches("http://127.0.0.1:4174/dashboard"));
        // What a file the page saves is downloaded from.
        assert!(matches("blob:http://127.0.0.1:4174/6f1c"));
        for foreign in [
            "http://127.0.0.1:41740/",
            "http://127.0.0.1:4174.evil.com/",
            "https://127.0.0.1:4174/",
            "http://localhost:4174/",
            "blob:http://127.0.0.1:41740/6f1c",
            "data:text/html,x",
            "about:blank",
        ] {
            assert!(!matches(foreign), "{foreign}");
        }
        let opaque = Url::parse("data:text/html,x").unwrap();
        assert!(!is_app_url(&opaque, &opaque));
    }

    #[test]
    fn the_inspect_links_the_server_builds_may_leave_the_app() {
        let recorded = include_str!("../../../fixtures/golden/server/collected.jsonl");
        let links: Vec<_> = recorded
            .split('"')
            .filter(|text| text.starts_with("steam://"))
            .collect();
        assert!(!links.is_empty());
        for link in links {
            assert!(is_inspect_link(link), "{link}");
        }
    }

    #[test]
    fn every_other_steam_link_and_every_variant_of_the_prefix_is_rejected() {
        let command = "steam://run/730//+csgo_econ_action_preview";
        let prefix = "steam://run/730//+csgo_econ_action_preview%20";
        for bad in [
            "steam://".to_owned(),
            "steam://open/console".to_owned(),
            "steam://rungameid/730".to_owned(),
            "steam://run/730".to_owned(),
            "steam://run/730//+quit".to_owned(),
            command.to_owned(),
            format!("{command}ABCD"),
            format!("{command}_x%20ABCD"),
            format!("{command} ABCD"),
            format!("{command}%2520ABCD"),
            "STEAM://run/730//+csgo_econ_action_preview%20ABCD".to_owned(),
            "steam://run/7300//+csgo_econ_action_preview%20ABCD".to_owned(),
            "steam://run/730//%2Bcsgo_econ_action_preview%20ABCD".to_owned(),
            "steam://run/730/%2F+csgo_econ_action_preview%20ABCD".to_owned(),
            prefix.to_owned(),
            format!("{prefix}abcd"),
            format!("{prefix}ABCD%20+quit"),
            format!("{prefix}ABCD +quit"),
            format!("{prefix}ABCD%0A"),
            format!("{prefix}ABCD\n"),
            format!("{prefix}ABCD/../../open/console"),
            format!("{prefix}ABCD?x=1"),
            format!("{prefix}ABCD#x"),
            format!(" {prefix}ABCD"),
            format!("x-app://example.com/{prefix}ABCD"),
        ] {
            assert!(!is_inspect_link(&bad), "{bad:?}");
            assert!(!is_safe_external_url(&bad), "{bad:?}");
        }
    }
}
