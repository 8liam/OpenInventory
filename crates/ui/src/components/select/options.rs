//! What a select offers, and how the keyboard goes through it.

use gpui::{AnyElement, App, SharedString};
use std::rc::Rc;

/// Draws what stands before an option's words, such as a status dot. A drawing can be used once,
/// and an option is drawn in the list and on the trigger, so this is a function.
pub type Leading = Rc<dyn Fn(&App) -> AnyElement>;

/// `SelectOption { detail: Some("12".into()), ..SelectOption::new(value, "Knives") }`
#[derive(Clone)]
pub struct SelectOption<T> {
    pub value: T,
    pub label: SharedString,
    /// Short text for a tight trigger; the open list keeps the full label.
    pub trigger_label: Option<SharedString>,
    /// Quiet text on the right of the row, such as an item count.
    pub detail: Option<SharedString>,
    /// Quiet text kept whole beside the label in the trigger, such as the end of a SteamID.
    pub trigger_detail: Option<SharedString>,
    /// A second, quieter line under the label, such as an account's status.
    pub hint: Option<SharedString>,
    pub leading: Option<Leading>,
    /// Shown, and cannot be chosen.
    pub disabled: bool,
}

impl<T> SelectOption<T> {
    pub fn new(value: T, label: impl Into<SharedString>) -> Self {
        Self {
            value,
            label: label.into(),
            trigger_label: None,
            detail: None,
            trigger_detail: None,
            hint: None,
            leading: None,
            disabled: false,
        }
    }

    /// Whether any of the option's texts contains `needle`, which is in lower case.
    fn matches(&self, needle: &str) -> bool {
        let optional = [
            &self.trigger_label,
            &self.detail,
            &self.hint,
            &self.trigger_detail,
        ];
        std::iter::once(&self.label)
            .chain(optional.into_iter().flatten())
            .any(|text| text.to_lowercase().contains(needle))
    }
}

/// The places of the options a search shows; every one while the search is blank.
pub fn matching<T>(options: &[SelectOption<T>], query: &str) -> Vec<usize> {
    let needle = query.trim().to_lowercase();
    let found = options.iter().enumerate();
    found
        .filter(|(_, option)| option.matches(&needle))
        .map(|(index, _)| index)
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Next,
    Previous,
    First,
    Last,
}

/// Where a key goes among the places `shown` that can be chosen. It stops at the ends.
pub fn step<T>(
    options: &[SelectOption<T>],
    shown: &[usize],
    active: Option<usize>,
    step: Step,
) -> Option<usize> {
    let open = |index: &&usize| !options[**index].disabled;
    let after = |index: &&usize| active.is_none_or(|active| **index > active);
    let before = |index: &&usize| active.is_some_and(|active| **index < active);
    let found = match step {
        Step::First => shown.iter().find(open),
        Step::Last => shown.iter().rfind(open),
        Step::Next => shown.iter().filter(open).find(after),
        Step::Previous => shown.iter().filter(open).rfind(before),
    };
    found.copied().or(active)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options() -> Vec<SelectOption<u8>> {
        let mut options: Vec<_> = ["Alpha", "Bravo", "Charlie", "Delta"]
            .into_iter()
            .zip(0..)
            .map(|(label, value)| SelectOption::new(value, label))
            .collect();
        options[1].hint = Some("Offline".into());
        options[3].disabled = true;
        options
    }

    #[test]
    fn a_search_looks_at_every_text_in_any_case() {
        assert_eq!(matching(&options(), " ALPHA "), [0]);
        assert_eq!(matching(&options(), "offl"), [1]);
        assert_eq!(matching(&options(), " "), [0, 1, 2, 3]);
        assert!(matching(&options(), "echo").is_empty());
    }

    #[test]
    fn keys_go_through_what_can_be_chosen_and_stop_at_the_ends() {
        let options = options();
        let shown = [0, 2, 3];
        let go = |active, key| step(&options, &shown, active, key);
        assert_eq!(go(None, Step::Next), Some(0));
        assert_eq!(go(Some(0), Step::Next), Some(2));
        assert_eq!(go(Some(2), Step::Next), Some(2));
        assert_eq!(go(Some(2), Step::Previous), Some(0));
        assert_eq!(go(Some(0), Step::Previous), Some(0));
        assert_eq!(go(Some(2), Step::First), Some(0));
        assert_eq!(go(Some(0), Step::Last), Some(2));
        assert_eq!(step(&options, &[], None, Step::Last), None);
    }
}
