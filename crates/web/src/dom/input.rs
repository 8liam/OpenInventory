use leptos::prelude::{Callable, Callback, GetUntracked, Signal};
use leptos::prelude::{event_target, event_target_checked, event_target_value};
use web_sys::{Event, HtmlInputElement};

/// The `change` handler of a checkbox whose state lives in a signal. React puts the box back
/// when the handler did not change the state; the browser alone would leave it ticked.
pub fn controlled_checkbox(
    checked: Signal<bool>,
    on_change: Callback<bool>,
) -> impl Fn(Event) + Clone + 'static {
    move |event| {
        on_change.run(event_target_checked(&event));
        event_target::<HtmlInputElement>(&event).set_checked(checked.get_untracked());
    }
}

/// The `input` handler of a text field whose text lives in a signal. As with
/// `controlled_checkbox`, text the handler refused does not stay in the field.
pub fn controlled_input(
    value: Signal<String>,
    on_change: Callback<String>,
) -> impl Fn(Event) + Clone + 'static {
    move |event| {
        on_change.run(event_target_value(&event));
        let input = event_target::<HtmlInputElement>(&event);
        let shown = value.get_untracked();
        // Writing an equal value would still move the caret to the end.
        if input.value() != shown {
            input.set_value(&shown);
        }
    }
}
