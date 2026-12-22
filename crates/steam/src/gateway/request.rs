//! What can be said about a move without knowing what is where.

use std::collections::HashSet;

use oi_core::storage::config::storage_limits::MAX_ITEMS_PER_TRANSFER;

use super::UserFacingError;
use super::config::message;

/// One move of a transfer or plan; the account is fixed by the gateway running it.
#[derive(Clone, Copy)]
pub(super) struct MoveStep<'a> {
    pub from: &'a str,
    pub to: &'a str,
    pub item_ids: &'a [String],
}

impl<'a> MoveStep<'a> {
    /// The items to move, each once. Fails when no account could run the step.
    pub(super) fn selection(&self) -> Result<Vec<&'a str>, UserFacingError> {
        let item_ids = distinct(self.item_ids);
        if item_ids.is_empty() || item_ids.len() > MAX_ITEMS_PER_TRANSFER {
            return Err(UserFacingError::bad_request(format!(
                "Select between 1 and {MAX_ITEMS_PER_TRANSFER} items"
            )));
        }
        if self.from == self.to {
            return Err(UserFacingError::bad_request(message::SAME_PLACE));
        }
        Ok(item_ids)
    }
}

pub(super) fn distinct(item_ids: &[String]) -> Vec<&str> {
    let mut seen = HashSet::new();
    let ids = item_ids.iter().map(String::as_str);
    ids.filter(|id| seen.insert(*id)).collect()
}

pub(super) fn count(items: usize) -> u32 {
    u32::try_from(items).unwrap_or(u32::MAX)
}

pub(super) fn no_room(unit_name: &str, room: i64) -> UserFacingError {
    UserFacingError::bad_request(format!("{unit_name} can hold {room} more items"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_items_count_once_in_their_first_place() {
        let ids = ["2", "1", "2", "3", "1"].map(String::from);
        assert_eq!(distinct(&ids), ["2", "1", "3"]);
    }

    #[test]
    fn a_step_moves_1_to_1000_different_items_somewhere_else() {
        let selected = |count: usize, to| {
            let mut item_ids: Vec<String> = (0..count).map(|id| id.to_string()).collect();
            // A repeat never counts.
            item_ids.extend(item_ids.first().cloned());
            let step = MoveStep {
                from: "inventory",
                to,
                item_ids: &item_ids,
            };
            step.selection()
                .map(|items| items.len())
                .map_err(|error| (error.status, error.message))
        };
        let wrong_count = Err((400, "Select between 1 and 1000 items".to_owned()));
        assert_eq!(selected(0, "7"), wrong_count);
        assert_eq!(selected(1, "7"), Ok(1));
        assert_eq!(selected(1000, "7"), Ok(1000));
        assert_eq!(selected(1001, "7"), wrong_count);
        let same = "Source and destination are the same".to_owned();
        assert_eq!(selected(1, "inventory"), Err((400, same)));
    }
}
