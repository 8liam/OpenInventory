use super::focus;
use leptos::html::Button;
use leptos::prelude::*;
use oi_core::utils::radio_group::next_radio_index;
use web_sys::KeyboardEvent;

/// See `use_radio_group`.
pub struct RadioGroup<T: Send + Sync + 'static> {
    ids: StoredValue<Vec<T>>,
    buttons: StoredValue<Vec<NodeRef<Button>>>,
    selected: Memo<usize>,
    on_change: Callback<T>,
}

impl<T: Send + Sync + 'static> Clone for RadioGroup<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Send + Sync + 'static> Copy for RadioGroup<T> {}

/// Roving-tabindex radio behaviour: one tab stop on the selected option, arrows/Home/End move
/// focus and select, like native radios.
pub fn use_radio_group<T>(ids: Vec<T>, value: Signal<T>, on_change: Callback<T>) -> RadioGroup<T>
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let buttons = StoredValue::new(ids.iter().map(|_| NodeRef::new()).collect());
    let ids = StoredValue::new(ids);
    let selected = Memo::new(move |_| {
        value.with(|value| ids.with_value(|ids| ids.iter().position(|id| id == value).unwrap_or(0)))
    });
    RadioGroup {
        ids,
        buttons,
        selected,
        on_change,
    }
}

impl<T: Clone + Send + Sync + 'static> RadioGroup<T> {
    /// The `node_ref` of the option at `index`.
    pub fn button(self, index: usize) -> NodeRef<Button> {
        self.buttons
            .with_value(|buttons| buttons.get(index).copied().unwrap_or_default())
    }

    /// The index of the chosen option, or of the first when none is.
    pub fn selected(self) -> Memo<usize> {
        self.selected
    }

    pub fn tab_index(self, index: usize) -> &'static str {
        if self.selected.get() == index {
            "0"
        } else {
            "-1"
        }
    }

    pub fn on_key_down(self, event: &KeyboardEvent, index: usize) {
        let count = self.ids.with_value(Vec::len);
        let Some(next) = next_radio_index(&event.key(), index, count) else {
            return;
        };
        let Some(id) = self.ids.with_value(|ids| ids.get(next).cloned()) else {
            return;
        };
        event.prevent_default();
        self.on_change.run(id);
        if let Some(button) = self.button(next).get_untracked() {
            focus(&button);
        }
    }
}
