//! Where JavaScript's string methods differ from Rust's.

/// `String.prototype.trim` counts a byte order mark as white space and U+0085 as text.
fn is_js_whitespace(character: char) -> bool {
    character == '\u{FEFF}' || (character.is_whitespace() && character != '\u{85}')
}

/// `text.trim()`.
pub fn js_trim(text: &str) -> &str {
    text.trim_matches(is_js_whitespace)
}

/// `text.trimStart()`.
pub fn js_trim_start(text: &str) -> &str {
    text.trim_start_matches(is_js_whitespace)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_what_javascript_counts_as_white_space() {
        assert_eq!(js_trim(" \u{FEFF}\u{A0}\u{3000}a b\n"), "a b");
        assert_eq!(js_trim("\u{85}a\u{85}"), "\u{85}a\u{85}");
        assert_eq!(js_trim_start("\t=1 "), "=1 ");
    }
}
