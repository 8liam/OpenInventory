use super::{focused, settle};
use leptos::prelude::window;
use wasm_bindgen::JsCast;
use web_sys::{
    Element, Event, EventInit, FocusOptions, HtmlButtonElement, HtmlElement, HtmlInputElement,
    KeyboardEvent, KeyboardEventInit, PointerEvent, PointerEventInit,
};

/// What takes focus when clicked.
const FOCUSABLE: &str = "button:enabled, input:enabled, a[href], [tabindex], summary";

fn pointer(target: &Element, kind: &str) -> bool {
    let options = PointerEventInit::new();
    let bubbles = !matches!(
        kind,
        "pointerenter" | "pointerleave" | "mouseenter" | "mouseleave"
    );
    options.set_bubbles(bubbles);
    options.set_cancelable(true);
    options.set_view(Some(&window()));
    let event = PointerEvent::new_with_event_init_dict(kind, &options).unwrap();
    target.dispatch_event(&event).unwrap()
}

/// Presses and releases the pointer on `target`, moving focus as a browser does.
pub async fn click(target: &HtmlElement) {
    pointer(target, "pointerdown");
    if pointer(target, "mousedown") {
        match target.closest(FOCUSABLE).unwrap() {
            Some(focusable) => {
                let options = FocusOptions::new();
                options.set_prevent_scroll(true);
                let _ = focusable
                    .unchecked_into::<HtmlElement>()
                    .focus_with_options(&options);
            }
            None => {
                if let Some(focused) = focused() {
                    let _ = focused.blur();
                }
            }
        }
    }
    pointer(target, "pointerup");
    pointer(target, "mouseup");
    target.click();
    settle().await;
}

/// Moves the pointer onto `target`, or off it.
pub async fn hover(target: &Element, over: bool) {
    let kinds = if over {
        ["pointerover", "pointerenter", "mouseover", "mouseenter"]
    } else {
        ["pointerout", "pointerleave", "mouseout", "mouseleave"]
    };
    for kind in kinds {
        pointer(target, kind);
    }
    settle().await;
}

/// Moves the pointer over `target`, `offset` px from its left edge.
pub async fn hover_at(target: &Element, offset: f64) {
    let options = PointerEventInit::new();
    options.set_bubbles(true);
    options.set_client_x((target.get_bounding_client_rect().left() + offset) as i32);
    let event = PointerEvent::new_with_event_init_dict("pointermove", &options).unwrap();
    target.dispatch_event(&event).unwrap();
    settle().await;
}

/// Sends a plain bubbling event, such as `transitionend`.
pub async fn fire(target: &Element, kind: &str) {
    let options = EventInit::new();
    options.set_bubbles(true);
    target
        .dispatch_event(&Event::new_with_event_init_dict(kind, &options).unwrap())
        .unwrap();
    settle().await;
}

/// Presses a key where the focus is. Enter and Space also click a button, and Enter in a field
/// submits its form, as in a browser.
pub async fn press(key: &str) {
    let target = focused().unwrap();
    let options = KeyboardEventInit::new();
    options.set_key(key);
    options.set_bubbles(true);
    options.set_cancelable(true);
    let event = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &options).unwrap();
    let proceed = target.dispatch_event(&event).unwrap();
    if proceed && matches!(key, "Enter" | " ") && target.is_instance_of::<HtmlButtonElement>() {
        target.click();
    } else if proceed && key == "Enter" {
        let field = target.dyn_ref::<HtmlInputElement>();
        if let Some(form) = field.and_then(HtmlInputElement::form) {
            form.request_submit().unwrap();
        }
    }
    settle().await;
}

/// Replaces the text of the focused field, as typing it would.
pub async fn type_text(text: &str) {
    let field: HtmlInputElement = focused().unwrap().dyn_into().unwrap();
    field.set_value(text);
    fire(&field, "input").await;
}
