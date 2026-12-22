use super::config::{
    BOUNDS_SELECTOR, COUNT_CLASS, FOCUSABLE_SELECTOR, KEY_CLOSE, KEY_TAB, LIST_SEPARATOR,
    MARKER_CLASS, PANEL_CLASS, TRIGGER_CLASS, trigger_label,
};
use super::panel::PanelContent;
use super::placement::{Placement, Room, Trigger};
use crate::components::item_highlights::{
    ItemTierBadge, MARKER_ICON, MARKER_ICON_SIZE, TIER_PREFIX,
};
use crate::dom::{
    BodyPortal, Guard, Phase, after_render, aria, focus, focus_without_scroll, listen, use_id,
    viewport_size,
};
use crate::icons::Icon;
use crate::stores::float_threshold;
use leptos::ev::{KeyboardEvent, MouseEvent, PointerEvent};
use leptos::html;
use leptos::prelude::*;
use oi_core::items::listed_item::ListedItem;
use std::sync::Arc;
use wasm_bindgen::JsCast;
use web_sys::{Element, Event, EventTarget, HtmlElement, Node};

/// The open panel's place beside `trigger`, inside the page content.
fn place(trigger: &Element) -> Placement {
    let rect = trigger.get_bounding_client_rect();
    let (width, height) = viewport_size();
    let bounds = trigger.closest(BOUNDS_SELECTOR).ok().flatten();
    let bounds = bounds.map(|bounds| bounds.get_bounding_client_rect());
    let room = Room {
        width,
        height,
        ceiling: bounds.as_ref().map_or(0.0, |bounds| bounds.top().max(0.0)),
        floor: bounds.map_or(height, |bounds| bounds.bottom().min(height)),
    };
    let trigger = Trigger {
        right: rect.right(),
        top: rect.top(),
        bottom: rect.bottom(),
    };
    Placement::beside(trigger, room)
}

fn contains(element: Option<&Element>, target: Option<&EventTarget>) -> bool {
    let target = target.and_then(|target| target.dyn_ref::<Node>());
    element.is_some_and(|element| target.is_some() && element.contains(target))
}

/// The top and bottom of what `event` scrolled, when `trigger` is in it; else the viewport's.
fn scrolled_box(event: &Event, trigger: &Element) -> (f64, f64) {
    let scrolled = event
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok());
    match scrolled.filter(|scrolled| scrolled.contains(Some(trigger))) {
        Some(scrolled) => {
            let rect = scrolled.get_bounding_client_rect();
            (rect.top(), rect.bottom())
        }
        None => (0.0, viewport_size().1),
    }
}

/// The trigger, the panel and what opens, moves and closes it.
#[derive(Clone, Copy)]
struct Disclosure {
    trigger: NodeRef<html::Button>,
    panel: NodeRef<html::Section>,
    placement: RwSignal<Option<Placement>>,
}

impl Disclosure {
    /// Focus moves before the panel goes, so removing it can leave focus nowhere but the button.
    fn hide(self, refocus: bool) {
        if let (true, Some(trigger)) = (refocus, self.trigger.get_untracked()) {
            focus(&trigger);
        }
        self.placement.set(None);
    }

    fn toggle(self) {
        if self.placement.read_untracked().is_some() {
            self.hide(false);
        } else if let Some(trigger) = self.trigger.get_untracked() {
            self.placement.set(Some(place(&trigger)));
        }
    }

    /// Closing on scroll or resize must not strand focus in the panel as it unmounts.
    fn close(self) {
        let panel = self.panel.get_untracked();
        let active = document().active_element();
        let inside = contains(
            panel.as_deref().map(AsRef::as_ref),
            active.as_deref().map(AsRef::as_ref),
        );
        if let (true, Some(trigger)) = (inside, self.trigger.get_untracked()) {
            focus_without_scroll(&trigger);
        }
        self.placement.set(None);
    }

    /// The panel follows its trigger as the row (or the page) scrolls, including the scroll that
    /// brings a half-hidden row into view on click, and closes once the trigger scrolls out of
    /// the container that scrolled.
    fn on_scroll(self, event: &Event) {
        let panel = self.panel.get_untracked();
        let Some(trigger) = self.trigger.get_untracked() else {
            return;
        };
        let target = event.target();
        if contains(panel.as_deref().map(AsRef::as_ref), target.as_ref()) {
            return;
        }
        let rect = trigger.get_bounding_client_rect();
        let (top, bottom) = scrolled_box(event, &trigger);
        if rect.bottom() <= top || rect.top() >= bottom {
            self.close();
        } else {
            self.placement.set(Some(place(&trigger)));
        }
    }

    /// A press elsewhere moves focus there itself, so focus is left alone.
    fn on_pointer_down(self, event: &PointerEvent) {
        let target = event.target();
        let panel = self.panel.get_untracked();
        let trigger = self.trigger.get_untracked();
        let inside = contains(panel.as_deref().map(AsRef::as_ref), target.as_ref())
            || contains(trigger.as_deref().map(AsRef::as_ref), target.as_ref());
        if !inside {
            self.placement.set(None);
        }
    }

    fn on_panel_key_down(self, event: &KeyboardEvent) {
        event.stop_propagation();
        match event.key().as_str() {
            KEY_CLOSE => {
                event.prevent_default();
                self.hide(true);
            }
            KEY_TAB => self.on_tab(event),
            _ => {}
        }
    }

    /// Walks the panel and then its controls.
    fn on_tab(self, event: &KeyboardEvent) {
        let Some(panel) = self.panel.get_untracked() else {
            return;
        };
        let active = document().active_element();
        let panel: HtmlElement = HtmlElement::clone(&panel);
        let controls = Element::query_selector_all(&panel, FOCUSABLE_SELECTOR).ok();
        let controls = controls.iter().flat_map(|controls| {
            (0..controls.length()).filter_map(|index| controls.get(index)?.dyn_into().ok())
        });
        let stops: Vec<HtmlElement> = std::iter::once(panel).chain(controls).collect();
        let at = stops
            .iter()
            .position(|stop| Some(AsRef::<Element>::as_ref(stop)) == active.as_ref());
        // Focus on none of them counts as being before the first.
        let next = match (at, event.shift_key()) {
            (Some(at), false) => Some(at + 1),
            (None, false) => Some(0),
            (Some(at), true) => at.checked_sub(1),
            (None, true) => None,
        };
        match next.map(|next| stops.get(next)) {
            // Past the end: back on the button, and the browser's own Tab carries on from there.
            Some(None) => self.hide(true),
            Some(Some(stop)) => {
                event.prevent_default();
                focus(stop);
            }
            None => {
                event.prevent_default();
                self.hide(true);
            }
        }
    }
}

/// The item's tier (or a highlight marker) as a button that opens every highlight reason with
/// its seed, exact float and attachments. The panel is portalled out of the virtualised row but
/// behaves as if it sat right after the button: focus moves into it on open, Tab walks through
/// it, Tab past its end or Shift+Tab before its start returns to the button (and Tab carries on
/// from there), and Escape, Close or anything that closes it returns focus to the button.
#[component]
pub fn HighlightDisclosure(
    item: Arc<ListedItem>,
    /// Adds the number of reasons beside the tier badge, for rows with no room for chips.
    #[prop(optional)]
    show_count: bool,
) -> impl IntoView {
    let highlights = item.highlights(float_threshold());
    let reasons = &highlights.reasons;
    if highlights.tier.is_none() && reasons.is_empty() {
        return None;
    }
    let disclosure = Disclosure {
        trigger: NodeRef::new(),
        panel: NodeRef::new(),
        placement: RwSignal::new(None),
    };
    let Disclosure {
        trigger,
        panel,
        placement,
    } = disclosure;
    let open = Memo::new(move |_| placement.read().is_some());
    let panel_id = use_id();
    let title_id = use_id();

    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        after_render(move || {
            if let Some(panel) = panel.try_get_untracked().flatten() {
                focus(&panel);
            }
        });
        let on_pointer_down = move |event: PointerEvent| disclosure.on_pointer_down(&event);
        listen(&document(), "pointerdown", Phase::Bubble, on_pointer_down).until_cleanup();
        let on_scroll = move |event: Event| disclosure.on_scroll(&event);
        listen(&window(), "scroll", Phase::Capture, on_scroll).until_cleanup();
        let on_resize = move |_: Event| disclosure.close();
        listen(&window(), "resize", Phase::Bubble, on_resize).until_cleanup();
    });

    let tier = highlights.tier.as_ref();
    let tier = tier.map(|tier| format!("{TIER_PREFIX}{}", tier.tier));
    let label = trigger_label(tier.as_deref(), &item.name, reasons.len(), show_count);
    let labels: Vec<&str> = reasons.iter().map(|reason| reason.label.as_str()).collect();
    let badge = if tier.is_some() {
        view! { <ItemTierBadge item=Arc::clone(&item) decorative=true /> }.into_any()
    } else {
        view! { <Icon icon=MARKER_ICON size=MARKER_ICON_SIZE class=MARKER_CLASS /> }.into_any()
    };
    let count = (show_count && !reasons.is_empty()).then(|| {
        view! {
            <span class=COUNT_CLASS aria-hidden="true">
                {format!("+{}", reasons.len())}
            </span>
        }
    });
    let title = labels.join(LIST_SEPARATOR);
    // Rows toggle selection on click; nothing inside the disclosure should reach them.
    let on_click = move |event: MouseEvent| {
        event.stop_propagation();
        disclosure.toggle();
    };
    let content = move || {
        open.get().then(|| {
            let item = Arc::clone(&item);
            view! {
                <BodyPortal>
                    <section
                        node_ref=panel
                        id=panel_id
                        tabindex="-1"
                        aria-labelledby=title_id
                        style=move || placement.get().map(|placement| placement.style())
                        class=PANEL_CLASS
                        on:keydown=move |event| disclosure.on_panel_key_down(&event)
                    >
                        <PanelContent
                            item=item
                            title_id=title_id
                            on_close=move |()| disclosure.hide(true)
                        />
                    </section>
                </BodyPortal>
            }
        })
    };
    Some(view! {
        <button
            node_ref=trigger
            type="button"
            aria-label=label
            aria-expanded=move || aria(open.get())
            aria-controls=panel_id
            title=title
            class=TRIGGER_CLASS
            on:click=on_click
        >
            {badge}
            {count}
        </button>
        {content}
    })
}
