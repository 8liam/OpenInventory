//! What may be in a field.

/// Whether `text` is a number or the beginning of one, so that it can be typed.
pub fn may_become_number(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let (whole, part) = digits.split_once('.').unwrap_or((digits, ""));
    [whole, part]
        .iter()
        .all(|run| run.bytes().all(|byte| byte.is_ascii_digit()))
}

pub fn length(text: &str) -> usize {
    text.encode_utf16().count()
}

/// As much of `text` as fits in `max` UTF-16 units, without half a character at the end.
pub fn shortened(text: &str, max: usize) -> &str {
    let mut used = 0;
    let end = text.char_indices().find_map(|(start, letter)| {
        used += letter.len_utf16();
        (used > max).then_some(start)
    });
    &text[..end.unwrap_or(text.len())]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_can_be_typed_from_its_first_character() {
        for text in ["", "-", "-.", ".5", "0.", "12", "-12.50"] {
            assert!(may_become_number(text), "{text}");
        }
        for text in ["a", "1.2.3", "1-", "--1", "1,5", "1e3", " 1"] {
            assert!(!may_become_number(text), "{text}");
        }
    }

    #[test]
    fn a_text_is_cut_between_characters() {
        assert_eq!(shortened("knife", 9), "knife");
        assert_eq!(shortened("knife", 3), "kni");
        // The emoji takes two units, and one is left.
        assert_eq!(shortened("ab\u{1f52a}", 3), "ab");
        assert_eq!(shortened("ab\u{1f52a}", 4), "ab\u{1f52a}");
    }
}
