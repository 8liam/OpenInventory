//! Which links may leave the app. The same rules as `electron/navigation.ts`.

use url::Url;

const WEB_SCHEMES: [&str; 2] = ["https", "http"];
/// The one link outside the web that may be opened: the command that shows an item in CS2.
const INSPECT_PREFIX: &str = "steam://run/730//+csgo_econ_action_preview%20";

/// Only web links and inspect links. For anything else the system would start whatever program has
/// registered for it.
pub fn may_open(link: &str) -> bool {
    is_inspect_link(link) || Url::parse(link).is_ok_and(|link| WEB_SCHEMES.contains(&link.scheme()))
}

/// Steam gives the whole end of the link to the game as arguments. So after the exact prefix only
/// the server's upper case hex is allowed, and nothing is decoded before it is checked.
fn is_inspect_link(link: &str) -> bool {
    let is_hex = |byte: u8| matches!(byte, b'0'..=b'9' | b'A'..=b'F');
    let payload = link.strip_prefix(INSPECT_PREFIX);
    payload.is_some_and(|payload| !payload.is_empty() && payload.bytes().all(is_hex))
}

/// The cases of `electron/navigation.test.ts`.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_links_may_leave_the_app() {
        for link in [
            "https://github.com/8liam/OpenInventory",
            "http://example.com",
            "https://example.com/video.webm?a=1",
        ] {
            assert!(may_open(link), "{link}");
        }
        for link in [
            "file:///etc/passwd",
            "smb://host/share",
            "ms-msdt:/id",
            "javascript:1",
            "steam://uninstall/730",
            "example.com",
            "x",
            "",
        ] {
            assert!(!may_open(link), "{link}");
        }
    }

    #[test]
    fn the_inspect_links_the_server_builds_may_leave_the_app() {
        let recorded = include_str!("../../../../fixtures/golden/server/collected.jsonl");
        let texts = recorded.split('"');
        let links: Vec<_> = texts.filter(|text| text.starts_with("steam://")).collect();
        assert!(!links.is_empty());
        for link in links {
            assert!(may_open(link), "{link}");
        }
    }

    #[test]
    fn every_other_steam_link_and_every_variant_of_the_prefix_is_refused() {
        let command = "steam://run/730//+csgo_econ_action_preview";
        let prefix = "steam://run/730//+csgo_econ_action_preview%20";
        assert!(may_open(&format!("{prefix}00180720DA03")));
        for link in [
            "steam://".to_owned(),
            "steam://open/console".to_owned(),
            "steam://rungameid/730".to_owned(),
            "steam://run/730".to_owned(),
            "steam://run/730//+quit".to_owned(),
            "steam://run/730//+quit%2000180720DA03".to_owned(),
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
            assert!(!may_open(&link), "{link:?}");
        }
    }
}
