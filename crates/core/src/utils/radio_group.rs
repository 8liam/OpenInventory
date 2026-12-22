use super::radio_group_config::{BACKWARD, FIRST, FORWARD, LAST};

/// Which radio an arrow/Home/End key moves to, wrapping at the ends; `None` when the key means
/// nothing to a radio group.
pub fn next_radio_index(key: &str, current: usize, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    if FORWARD.contains(&key) {
        return Some((current + 1) % count);
    }
    if BACKWARD.contains(&key) {
        return Some((current + last) % count);
    }
    match key {
        FIRST => Some(0),
        LAST => Some(last),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_move_and_wrap() {
        assert_eq!(next_radio_index("ArrowRight", 0, 3), Some(1));
        assert_eq!(next_radio_index("ArrowDown", 2, 3), Some(0));
        assert_eq!(next_radio_index("ArrowLeft", 0, 3), Some(2));
        assert_eq!(next_radio_index("ArrowUp", 2, 3), Some(1));
    }

    #[test]
    fn home_and_end_jump_to_the_ends() {
        assert_eq!(next_radio_index("Home", 2, 4), Some(0));
        assert_eq!(next_radio_index("End", 0, 4), Some(3));
    }

    #[test]
    fn other_keys_and_empty_groups_are_ignored() {
        assert_eq!(next_radio_index("a", 0, 3), None);
        assert_eq!(next_radio_index("ArrowRight", 0, 0), None);
    }
}
