use super::config::SEARCH_THRESHOLD;
use super::placement::{Anchor, SelectPlacement, Viewport, place};
use crate::dom::{focus, viewport_size};
use crate::view::Slot;
use leptos::html;
use leptos::prelude::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SelectOption {
    pub id: String,
    pub label: String,
    /// Short text for a tight trigger; the open list keeps the full label.
    pub trigger_label: Option<String>,
    /// Quiet text on the right of the row, such as an item count.
    pub detail: Option<String>,
    /// Quiet text kept whole beside the label in the trigger while the label truncates, e.g. a SteamID tail.
    pub trigger_detail: Option<String>,
    /// A second, quieter line under the label, such as an account's status.
    pub hint: Option<String>,
    /// Shown before the label, in the list and (for the chosen option) the trigger, e.g. a status dot.
    pub leading: Option<Slot>,
    /// `None` leaves `aria-disabled` off the option.
    pub disabled: Option<bool>,
}

impl SelectOption {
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

/// The options a search shows; every option while the search is blank.
fn matching(options: &[SelectOption], query: &str) -> Vec<SelectOption> {
    let needle = query.trim().to_lowercase();
    options
        .iter()
        .filter(|option| option.matches(&needle))
        .cloned()
        .collect()
}

/// What the trigger and the open list share.
#[derive(Clone, Copy)]
pub struct SelectState {
    pub value: Signal<String>,
    pub options: Signal<Vec<SelectOption>>,
    pub on_change: Callback<String>,
    pub list_min_width: f64,
    pub trigger: NodeRef<html::Button>,
    /// Where the list is open, or `None` while it is closed.
    pub placement: RwSignal<Option<SelectPlacement>>,
    pub query: RwSignal<String>,
    pub highlight: RwSignal<usize>,
    pub visible: Memo<Vec<SelectOption>>,
}

impl SelectState {
    pub fn new(
        value: Signal<String>,
        options: Signal<Vec<SelectOption>>,
        on_change: Callback<String>,
        list_min_width: f64,
    ) -> Self {
        let query = RwSignal::new(String::new());
        Self {
            value,
            options,
            on_change,
            list_min_width,
            trigger: NodeRef::new(),
            placement: RwSignal::new(None),
            query,
            highlight: RwSignal::new(0),
            visible: Memo::new(move |_| matching(&options.read(), &query.read())),
        }
    }

    pub fn searchable(self) -> bool {
        self.options.read().len() > SEARCH_THRESHOLD
    }

    pub fn show(self) {
        let Some(trigger) = self.trigger.get_untracked() else {
            return;
        };
        let rect = trigger.get_bounding_client_rect();
        let anchor = Anchor {
            left: rect.left(),
            top: rect.top(),
            bottom: rect.bottom(),
            width: rect.width(),
        };
        let chosen = self.value.read_untracked();
        let index = self
            .options
            .read_untracked()
            .iter()
            .position(|option| option.id == *chosen);
        self.query.set(String::new());
        self.highlight.set(index.unwrap_or(0));
        let (width, height) = viewport_size();
        let placed = place(anchor, Viewport { width, height }, self.list_min_width);
        self.placement.set(Some(placed));
    }

    pub fn hide(self, refocus: bool) {
        self.placement.set(None);
        if let (true, Some(trigger)) = (refocus, self.trigger.get_untracked()) {
            focus(&trigger);
        }
    }

    /// Picks the option at `index` of the visible ones.
    pub fn choose(self, index: usize) {
        let picked = self.visible.read_untracked().get(index).cloned();
        if let Some(option) = picked.filter(|option| option.disabled != Some(true)) {
            self.on_change.run(option.id);
            self.hide(true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SelectOption, matching};

    fn option(id: &str, label: &str, hint: Option<&str>) -> SelectOption {
        SelectOption {
            id: id.to_owned(),
            label: label.to_owned(),
            hint: hint.map(str::to_owned),
            ..SelectOption::default()
        }
    }

    #[test]
    fn a_search_looks_at_every_text_in_any_case() {
        let options = [
            option("a", "Alpha", None),
            option("b", "Bravo", Some("Offline")),
        ];
        let ids = |query| -> Vec<String> {
            matching(&options, query)
                .into_iter()
                .map(|option| option.id)
                .collect()
        };
        assert_eq!(ids(" ALP "), ["a"]);
        assert_eq!(ids("off"), ["b"]);
        assert_eq!(ids("  "), ["a", "b"]);
        assert!(ids("zzz").is_empty());
    }
}
