use super::config::{
    FADE_AFTER_CLASS, FADE_BEFORE_CLASS, FADE_BOTH_CLASS, FOCUS_TARGET, ICON_SIZE, MORE_CLASS,
    REDUCED_MOTION_QUERY, ROOT_CLASS, SCROLL_LABEL, more, show_more,
};
use super::overflow::{Overflow, cards, first_card_after, measure_overflow};
use crate::dom::{ResizeWatch, after_render, focus_without_scroll};
use crate::icons::{self, Icon};
use crate::signals::{depend_on, set_if_new};
use leptos::html::Div;
use leptos::prelude::*;
use oi_core::cn;
use wasm_bindgen::JsCast;
use web_sys::{ScrollBehavior, ScrollIntoViewOptions, ScrollLogicalPosition};

/// Storage's unit cards. While they scroll sideways, the cut-off edge fades and a "+N more" button
/// says there are more units beyond it (and brings the next one into view).
#[component]
pub fn UnitStrip(
    /// How many cards there are, so new ones are measured too.
    #[prop(into)]
    count: Signal<usize>,
    /// Layout classes from the page: a sideways strip while narrow, a column once wide.
    #[prop(into)]
    class: Signal<String>,
    children: Children,
) -> impl IntoView {
    let scroller = NodeRef::<Div>::new();
    let overflow = RwSignal::new(Overflow::default());
    let measure = move || {
        if let Some(scroller) = scroller.try_get_untracked().flatten() {
            set_if_new(overflow, measure_overflow(&scroller));
        }
    };

    let watch = StoredValue::new_local(None::<ResizeWatch>);
    Effect::new(move |_| {
        depend_on(&count);
        scroller.track();
        after_render(move || {
            let Some(scroller) = scroller.try_get_untracked().flatten() else {
                return;
            };
            measure();
            let sizes = ResizeWatch::new(move |_| measure());
            sizes.observe(&scroller);
            for card in cards(&scroller) {
                sizes.observe(&card);
            }
            // Drops the watch on the cards of before.
            watch.set_value(Some(sizes));
        });
    });

    // The button disappears once the last card is in view, so focus moves to the card it revealed
    // instead of falling to the page.
    let reveal_next = move |_| {
        let scroller = scroller.get_untracked();
        let Some(card) = scroller.and_then(|scroller| first_card_after(&scroller)) else {
            return;
        };
        let query = window().match_media(REDUCED_MOTION_QUERY).ok().flatten();
        let reduced = query.is_some_and(|query| query.matches());
        let options = ScrollIntoViewOptions::new();
        options.set_inline(ScrollLogicalPosition::Nearest);
        options.set_block(ScrollLogicalPosition::Nearest);
        options.set_behavior(if reduced {
            ScrollBehavior::Auto
        } else {
            ScrollBehavior::Smooth
        });
        card.scroll_into_view_with_scroll_into_view_options(&options);
        let target = card.query_selector(FOCUS_TARGET).ok().flatten();
        if let Some(target) = target.and_then(|target| target.dyn_into().ok()) {
            focus_without_scroll(&target);
        }
    };

    let fade = move || match overflow.get() {
        Overflow {
            after: 0,
            before: 0,
        } => None,
        Overflow { before: 0, .. } => Some(FADE_AFTER_CLASS),
        Overflow { after: 0, .. } => Some(FADE_BEFORE_CLASS),
        Overflow { .. } => Some(FADE_BOTH_CLASS),
    };
    let after = Memo::new(move |_| overflow.get().after);
    let has_more = Memo::new(move |_| after.get() > 0);
    let more_button = move || {
        has_more.get().then(|| {
            view! {
                <button
                    type="button"
                    class=MORE_CLASS
                    aria-label=move || show_more(after.get())
                    on:click=reveal_next
                >
                    {move || more(after.get())}
                    <Icon icon=&icons::CHEVRON_RIGHT size=ICON_SIZE />
                </button>
            }
        })
    };
    view! {
        <div class=ROOT_CLASS>
            <div
                node_ref=scroller
                role="group"
                aria-label=SCROLL_LABEL
                class=move || cn!(class.get(), fade())
                on:scroll=move |_| measure()
            >
                {children()}
            </div>
            {more_button}
        </div>
    }
}
