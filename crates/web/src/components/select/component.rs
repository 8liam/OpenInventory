use super::config::{
    FIELD_TRIGGER_CLASS, ICON_SIZE, ICON_TRIGGER_CLASS, MIN_LIST_WIDTH, OPEN_KEYS,
    TRIGGER_ICON_SIZE,
};
use super::list::SelectList;
use super::state::{SelectOption, SelectState};
use crate::dom::{Guard, Phase, aria, listen, use_id};
use crate::icons::{self, Icon, IconRef};
use crate::view::Slot;
use leptos::ev::{FocusEvent, KeyboardEvent};
use leptos::html;
use leptos::prelude::*;
use oi_core::cn;
use wasm_bindgen::JsCast;
use web_sys::{Event, Node};

/// The app's one dropdown: a styled trigger and list, with search once the list is long.
#[component]
pub fn Select(
    #[prop(into)] value: Signal<String>,
    #[prop(into)] options: Signal<Vec<SelectOption>>,
    #[prop(into)] on_change: Callback<String>,
    #[prop(into)] aria_label: Signal<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] class: Signal<String>,
    /// The open list is at least this wide (px), so long names aren't cut short in a narrow trigger.
    #[prop(default = MIN_LIST_WIDTH)]
    list_min_width: f64,
    /// Swaps the bordered field for a small icon button that opens the same list.
    #[prop(optional)]
    icon_trigger: Option<IconRef>,
    /// Id of extra text read after the trigger's name, e.g. the chosen account's connection status.
    #[prop(optional, into)]
    described_by: MaybeProp<String>,
) -> impl IntoView {
    let id = use_id();
    let list_id = format!("{id}-list");
    let root = NodeRef::<html::Div>::new();
    let state = SelectState::new(value, options, on_change, list_min_width);
    let open = Memo::new(move |_| state.placement.read().is_some());
    close_when_out_of_place(state, open, root);

    let toggle = move |_| {
        if open.get_untracked() {
            state.hide(false);
        } else if !disabled.get_untracked() {
            state.show();
        }
    };
    let on_key_down = move |event: KeyboardEvent| {
        if !open.get_untracked() && OPEN_KEYS.contains(&event.key().as_str()) {
            event.prevent_default();
            if !disabled.get_untracked() {
                state.show();
            }
        }
    };
    let on_focus_out = move |event: FocusEvent| {
        // Focus moved to something outside (a click elsewhere, or assistive tech jumping away).
        // Removing a focused select fires this too, once its signals are gone: hence `try_`.
        let next = event
            .related_target()
            .and_then(|target| target.dyn_into::<Node>().ok());
        if open.try_get_untracked() == Some(true) && next.is_some_and(|next| !holds(root, &next)) {
            state.hide(false);
        }
    };
    let face = match icon_trigger {
        Some(icon) => view! { <Icon icon=icon size=TRIGGER_ICON_SIZE /> }.into_any(),
        None => view! { <Chosen state=state /> }.into_any(),
    };
    view! {
        <div node_ref=root class=move || cn!("relative", class.get()) on:focusout=on_focus_out>
            <button
                node_ref=state.trigger
                type="button"
                role="combobox"
                aria-label=move || aria_label.get()
                aria-describedby=move || described_by.get()
                aria-haspopup="listbox"
                aria-expanded=move || aria(open.get())
                aria-controls=list_id
                disabled=disabled
                title=move || icon_trigger.map(|_| aria_label.get())
                class=if icon_trigger.is_some() { ICON_TRIGGER_CLASS } else { FIELD_TRIGGER_CLASS }
                on:click=toggle
                on:keydown=on_key_down
            >
                {face}
            </button>
            {move || {
                open.get().then(|| view! { <SelectList state=state id=id label=aria_label /> })
            }}
        </div>
    }
}

/// The chosen option inside the trigger field.
#[component]
fn Chosen(state: SelectState) -> impl IntoView {
    let chosen = Memo::new(move |_| {
        let value = state.value.read();
        state
            .options
            .read()
            .iter()
            .find(|option| option.id == *value)
            .cloned()
            .unwrap_or_default()
    });
    let label = move || {
        let SelectOption {
            trigger_label,
            label,
            ..
        } = chosen.get();
        trigger_label.unwrap_or(label)
    };
    let detail =
        move || {
            chosen.get().trigger_detail.filter(|detail| !detail.is_empty()).map(|detail| {
            view! {
                <span class="shrink-0 text-[11px] text-muted-foreground tabular">{detail}</span>
            }
        })
        };
    view! {
        <span class="flex min-w-0 items-center gap-1.5">
            {move || chosen.read().leading.as_ref().map(Slot::render)}
            <span class="truncate">{label}</span>
            {detail}
        </span>
        <Icon
            icon=&icons::CHEVRONS_UP_DOWN
            size=ICON_SIZE
            class="shrink-0 text-muted-foreground"
        />
    }
}

fn holds(root: NodeRef<html::Div>, node: &Node) -> bool {
    root.get_untracked()
        .is_some_and(|root| root.contains(Some(node)))
}

/// Closes the list on a press outside it, and when the page moves the trigger away from it.
fn close_when_out_of_place(state: SelectState, open: Memo<bool>, root: NodeRef<html::Div>) {
    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        listen(
            &document(),
            "pointerdown",
            Phase::Bubble,
            move |event: Event| {
                let target = event
                    .target()
                    .and_then(|target| target.dyn_into::<Node>().ok());
                if !target.is_some_and(|target| holds(root, &target)) {
                    state.hide(false);
                }
            },
        )
        .until_cleanup();
        listen(&window(), "resize", Phase::Bubble, move |_: Event| {
            state.hide(false)
        })
        .until_cleanup();
        // Opening scrolls the highlighted row into view, which fires scroll events inside the
        // list; only a scroll of something holding the trigger leaves the list in the wrong place.
        listen(&window(), "scroll", Phase::Capture, move |event: Event| {
            let target = event
                .target()
                .and_then(|target| target.dyn_into::<Node>().ok());
            let root = root.get_untracked();
            if target.is_some_and(|target| target.contains(root.as_deref().map(AsRef::as_ref))) {
                state.hide(false);
            }
        })
        .until_cleanup();
    });
}
