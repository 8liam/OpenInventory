use super::config::{
    BUBBLE_CLASS, CLOSE_KEY, DETAIL_CLASS, IMAGE_CLASS, IMAGE_SIZE, KIND_CLASS, MAX_WIDTH,
    SHOW_DELAY, TEXT_CLASS, TITLE_CLASS, TRIGGER_CLASS,
};
use super::placement::{Anchor, TooltipPlacement, Viewport, place_tooltip, split_name};
use crate::components::attachment_image::AttachmentImage;
use crate::dom::{BodyPortal, Guard, Phase, Timer, listen, px, timeout, use_id, viewport_size};
use crate::view::shown;
use leptos::ev::KeyboardEvent;
use leptos::html;
use leptos::prelude::*;
use web_sys::Event;

/// Names a sticker, charm or patch icon on hover and keyboard focus. The bubble is portalled and
/// fixed, so card and row overflow can't clip it, and Escape, scrolling or leaving dismisses it.
#[component]
pub fn Tooltip(
    /// Full item name, e.g. "Sticker | Natus Vincere | Katowice 2014".
    #[prop(into)]
    name: Signal<String>,
    #[prop(optional, into)] image_url: MaybeProp<String>,
    /// Extra line under the name, such as a charm's pattern.
    #[prop(optional, into)]
    detail: MaybeProp<String>,
    /// The icon the tooltip describes.
    children: Children,
) -> impl IntoView {
    let id = use_id();
    let trigger = NodeRef::<html::Span>::new();
    let timer = StoredValue::new_local(None::<Timer>);
    let placement = RwSignal::new(None::<TooltipPlacement>);
    let open = Memo::new(move |_| placement.read().is_some());

    let show = move || {
        if let Some(trigger) = trigger.get_untracked() {
            let rect = trigger.get_bounding_client_rect();
            let anchor = Anchor {
                left: rect.left(),
                right: rect.right(),
                top: rect.top(),
                bottom: rect.bottom(),
            };
            let (width, height) = viewport_size();
            placement.set(Some(place_tooltip(anchor, Viewport { width, height })));
        }
    };
    let hide = move || {
        timer.set_value(None);
        placement.set(None);
    };

    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        listen(
            &document(),
            "keydown",
            Phase::Bubble,
            move |event: KeyboardEvent| {
                if event.key() == CLOSE_KEY {
                    hide();
                }
            },
        )
        .until_cleanup();
        listen(&window(), "scroll", Phase::Capture, move |_: Event| hide()).until_cleanup();
        listen(&window(), "resize", Phase::Bubble, move |_: Event| hide()).until_cleanup();
    });

    let bubble = move || {
        placement.get().map(|TooltipPlacement { left, top, bottom }| {
            let image = move || {
                shown(image_url).map(|src| {
                    view! { <AttachmentImage src=src name="" size=IMAGE_SIZE class=IMAGE_CLASS /> }
                })
            };
            let kind = move || {
                let name = name.read();
                let (kind, _) = split_name(&name);
                kind.map(|kind| view! { <p class=KIND_CLASS>{kind.to_owned()}</p> })
            };
            view! {
                <BodyPortal>
                    <div
                        id=id
                        role="tooltip"
                        style:left=px(left)
                        style:top=top.map(px)
                        style:bottom=bottom.map(px)
                        style:max-width=px(MAX_WIDTH)
                        class=BUBBLE_CLASS
                    >
                        {image}
                        <div class=TEXT_CLASS>
                            {kind}
                            <p class=TITLE_CLASS>
                                {move || split_name(&name.read()).1.to_owned()}
                            </p>
                            {move || {
                                shown(detail).map(|text| view! { <p class=DETAIL_CLASS>{text}</p> })
                            }}
                        </div>
                    </div>
                </BodyPortal>
            }
        })
    };
    view! {
        <span
            node_ref=trigger
            tabindex="0"
            aria-describedby=move || open.get().then(|| id.to_string())
            class=TRIGGER_CLASS
            on:mouseenter=move |_| timer.set_value(Some(timeout(SHOW_DELAY, show)))
            on:mouseleave=move |_| hide()
            on:focusin=move |_| show()
            on:focusout=move |_| hide()
        >
            {children()}
        </span>
        {bubble}
    }
}
