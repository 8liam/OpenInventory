use super::config::{
    CLOSE_KEY, GAP, ICON_SIZE, INTRO_CLASS, PANEL_CLASS, POINTS_CLASS, ROOT_CLASS,
    SIGNAL_LABEL_CLASS, SIGNALS_CLASS, TITLE_CLASS, TRIGGER_CLASS, VIEWPORT_MARGIN, WIDTH,
};
use crate::components::button::Button;
use crate::dom::{Guard, Phase, aria, focus, listen, px, use_id, viewport_size};
use crate::icons::{self, Icon};
use leptos::html::{self, Div};
use leptos::prelude::*;
use oi_core::copy::items::tiers_help as copy;
use wasm_bindgen::JsCast;
use web_sys::{Element, Event, KeyboardEvent, Node};

/// The panel's CSS place: right-aligned under its trigger, kept inside the viewport on narrow
/// screens.
fn place_under(trigger: &Element) -> String {
    let rect = trigger.get_bounding_client_rect();
    let (viewport_width, _) = viewport_size();
    let width = WIDTH.min(viewport_width - VIEWPORT_MARGIN * 2.0);
    let left = (rect.right() - width).max(VIEWPORT_MARGIN);
    let left = left.min(viewport_width - width - VIEWPORT_MARGIN);
    let top = rect.bottom() + GAP;
    format!("left: {}; top: {}; width: {}", px(left), px(top), px(width))
}

/// A disclosure explaining highlights and pattern tiers. It is plain content (no focus trap), so
/// Tab moves on naturally; Escape or a click outside closes it, and Escape returns focus to the
/// button.
#[component]
pub fn TiersHelp() -> impl IntoView {
    let root = NodeRef::<Div>::new();
    let trigger = NodeRef::<html::Button>::new();
    let place = RwSignal::new(None::<String>);
    let open = Memo::new(move |_| place.read().is_some());
    let panel_id = use_id();
    let heading_id = use_id();

    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        let close_outside = move |event: Event| {
            let target = event.target().and_then(|target| target.dyn_into().ok());
            let inside = root
                .get_untracked()
                .zip(target)
                .is_some_and(|(root, target): (_, Node)| root.contains(Some(&target)));
            if !inside {
                place.set(None);
            }
        };
        let close_on_escape = move |event: KeyboardEvent| {
            if event.key() == CLOSE_KEY {
                place.set(None);
                if let Some(trigger) = trigger.get_untracked() {
                    focus(&trigger);
                }
            }
        };
        listen(&document(), "pointerdown", Phase::Bubble, close_outside).until_cleanup();
        listen(&document(), "keydown", Phase::Bubble, close_on_escape).until_cleanup();
        listen(&window(), "resize", Phase::Bubble, move |_: Event| {
            place.set(None)
        })
        .until_cleanup();
    });

    let toggle = move |_| {
        let trigger = trigger.get_untracked().filter(|_| !open.get_untracked());
        place.set(trigger.map(|trigger| place_under(&trigger)));
    };
    let signals = copy::SIGNALS.map(|signal| {
        view! {
            <li>
                <span class=SIGNAL_LABEL_CLASS>{signal.label}":"</span>
                " "
                {signal.text}
            </li>
        }
    });
    let points = copy::POINTS.map(|point| view! { <li>{point}</li> });
    view! {
        <div node_ref=root class=ROOT_CLASS>
            <Button
                node_ref=trigger
                attr:aria-label=copy::TRIGGER
                attr:title=copy::TRIGGER
                attr:aria-expanded=move || aria(open.get())
                attr:aria-controls=panel_id
                class=TRIGGER_CLASS
                on:click=toggle
            >
                <Icon icon=&icons::HELP_CIRCLE size=ICON_SIZE />
            </Button>
            <section
                id=panel_id
                aria-labelledby=heading_id
                hidden=move || !open.get()
                style=place
                class=PANEL_CLASS
            >
                <h2 id=heading_id class=TITLE_CLASS>
                    {copy::TITLE}
                </h2>
                <p class=INTRO_CLASS>{copy::INTRO}</p>
                <ul class=SIGNALS_CLASS>{signals.collect_view()}</ul>
                <ul class=POINTS_CLASS>{points.collect_view()}</ul>
            </section>
        </div>
    }
}
