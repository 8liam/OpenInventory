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

#[cfg(test)]
mod tests {
    use super::may_open;

    #[test]
    fn web_links_open_and_other_programs_do_not() {
        assert!(may_open("https://example.com/video.webm?a=1"));
        assert!(may_open("http://example.com"));
        for link in [
            "file:///etc/passwd",
            "smb://host/share",
            "javascript:alert(1)",
            "steam://uninstall/730",
            "example.com",
            "",
        ] {
            assert!(!may_open(link), "{link}");
        }
    }

    #[test]
    fn an_inspect_link_has_the_exact_prefix_and_upper_case_hex_only() {
        let link =
            |payload: &str| format!("steam://run/730//+csgo_econ_action_preview%20{payload}");
        assert!(may_open(&link("00180720DA03")));
        for payload in ["", "00180720da03", "0018 +quit", "0018%20+quit", "0018\n"] {
            assert!(!may_open(&link(payload)), "{payload:?}");
        }
        assert!(!may_open("steam://run/730//+quit%2000180720DA03"));
        assert!(!may_open(
            " steam://run/730//+csgo_econ_action_preview%2000"
        ));
    }
}
