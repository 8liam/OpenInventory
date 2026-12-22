use super::config::{
    COUNT_SHARE, COUNT_TEXT_SHARE, GAP, MARKER_SIZE, NARROW_SIDE, PRIORITY, WIDTH, WINDOW_MARGIN,
    trigger_label,
};
use super::panel::{details, heading, reasons};
use crate::assets::icons;
use crate::components::button::pressable;
use crate::components::icon::icon;
use crate::components::item_highlights::{tier_badge, tier_label};
use crate::components::text::text;
use crate::keys::{Dismiss, FocusNext, FocusPrevious};
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{
    Anchor, AnchoredPositionMode, App, Bounds, Context, Deferred, Entity, FocusHandle, IntoElement,
    Pixels, Role, Subscription, Window, anchored, canvas, deferred, div, point, prelude::*, px,
};
use oi_core::items::listed_item::ListedItem;
use oi_core::settings::config::FloatThresholdId;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

/// An item's tier, or a mark that it has highlights, as a button. It opens a panel with every
/// reason, the seed, the exact float and what is on the item. Nothing at all for an item without
/// highlights.
///
/// The panel belongs to the button: it moves with the row and closes when the row leaves the list.
#[derive(IntoElement)]
pub struct HighlightDisclosure {
    pub item: Arc<ListedItem>,
    pub threshold: FloatThresholdId,
    /// Shows how many reasons there are beside the tier.
    pub shows_count: bool,
}

struct Disclosure {
    is_open: bool,
    trigger: FocusHandle,
    panel: FocusHandle,
    close: FocusHandle,
    /// Where the button was last drawn.
    place: Rc<Cell<Bounds<Pixels>>>,
    _resize: Subscription,
}

impl Disclosure {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let resize = cx.observe_window_bounds(window, |this, window, cx| this.hide(window, cx));
        Self {
            is_open: false,
            trigger: cx.focus_handle().tab_index(0).tab_stop(true),
            panel: cx.focus_handle(),
            close: cx.focus_handle().tab_index(0).tab_stop(true),
            place: Rc::default(),
            _resize: resize,
        }
    }

    fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_open = !self.is_open;
        if self.is_open {
            window.focus(&self.panel, cx);
        }
        cx.notify();
    }

    /// Closes the panel, and gives the button the focus back if the panel had it.
    fn hide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_open {
            return;
        }
        if self.panel.contains_focused(window, cx) {
            window.focus(&self.trigger, cx);
        }
        self.is_open = false;
        cx.notify();
    }

    /// Tab goes from the panel to its button and then back out to the one that opened it.
    fn step(&mut self, forwards: bool, window: &mut Window, cx: &mut Context<Self>) {
        let on_close = self.close.is_focused(window);
        match (forwards, on_close) {
            (true, false) => window.focus(&self.close, cx),
            (false, true) => window.focus(&self.panel, cx),
            _ => self.hide(window, cx),
        }
    }
}

impl RenderOnce for HighlightDisclosure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let highlights = self.item.highlights(self.threshold);
        let count = highlights.reasons.len();
        if highlights.tier.is_none() && count == 0 {
            return div();
        }
        let state = window.use_keyed_state("disclosure", cx, Disclosure::new);
        let colors = colors(cx);
        let tier = tier_label(highlights);
        let label = trigger_label(tier.as_deref(), &self.item.name, count, self.shows_count);
        let shown = match tier_badge(highlights, cx) {
            Some(badge) => badge.into_any_element(),
            None => div()
                .m(px(2.0))
                .child(icon(icons::SPARKLE, MARKER_SIZE, colors.muted_foreground))
                .into_any_element(),
        };
        let more = (self.shows_count && count > 0).then(|| {
            text(format!("+{count}"))
                .flex_none()
                .rounded(px(4.0))
                .px(px(6.0))
                .py(px(1.0))
                .bg(colors.foreground.opacity(COUNT_SHARE))
                .text_size(px(11.0))
                .line_height(px(16.0))
                .tabular()
                .text_color(colors.foreground.opacity(COUNT_TEXT_SHARE))
        });
        let (is_open, trigger, place) = {
            let state = state.read(cx);
            (
                state.is_open,
                state.trigger.clone(),
                Rc::clone(&state.place),
            )
        };
        let press = state.clone();
        let trigger = pressable("trigger", label.clone(), cx)
            .debug_selector(|| format!("text:{label}"))
            .track_focus(&trigger)
            .aria_expanded(is_open)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(4.0))
            .rounded_md()
            .p(px(2.0))
            .when(!Viewport::of(window).is_small_up(), |trigger| {
                trigger.min_h(NARROW_SIDE).min_w(NARROW_SIDE)
            })
            .when(is_open, |trigger| trigger.bg(colors.muted))
            .hover(|style| style.bg(colors.muted))
            .child(shown)
            .children(more)
            .on_click(move |_, window, cx| {
                // The row has a click of its own.
                cx.stop_propagation();
                press.update(cx, |state, cx| state.toggle(window, cx));
            });
        let measure = canvas(move |bounds, _, _| place.set(bounds), |_, (), _, _| {});
        let panel = is_open.then(|| self.panel(&state, window, cx));
        div()
            .relative()
            .flex_none()
            .child(measure.absolute().size_full())
            .child(trigger)
            .children(panel.map(|panel| div().absolute().top_0().left_0().child(panel)))
    }
}

impl HighlightDisclosure {
    fn panel(&self, state: &Entity<Disclosure>, window: &Window, cx: &App) -> Deferred {
        let colors = colors(cx);
        let highlights = self.item.highlights(self.threshold);
        let Disclosure {
            panel,
            close,
            place,
            ..
        } = state.read(cx);
        let trigger = place.get();
        let viewport = window.viewport_size();
        let below = viewport.height - trigger.bottom();
        let room = below.max(trigger.top()) - GAP - WINDOW_MARGIN;
        let act = |act: fn(&mut Disclosure, &mut Window, &mut Context<Disclosure>)| {
            let state = state.clone();
            move |window: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| act(state, window, cx));
            }
        };
        let hide = act(Disclosure::hide);
        let (next, previous) = (
            act(|state, window, cx| state.step(true, window, cx)),
            act(|state, window, cx| state.step(false, window, cx)),
        );
        let outside = act(|state, _, cx| {
            // The press moves the focus itself.
            state.is_open = false;
            cx.notify();
        });
        let card = div()
            .id("panel")
            .role(Role::Region)
            .aria_label(self.item.name.clone())
            .track_focus(panel)
            .occlude()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .w(WIDTH.min(viewport.width - WINDOW_MARGIN * 2.0))
            .max_h(room)
            .overflow_y_scroll()
            .rounded_md()
            .border_1()
            .border_color(colors.border_strong)
            .bg(colors.card)
            .p(px(12.0))
            .type_xs()
            .text_color(colors.foreground)
            .text_left()
            .whitespace_normal()
            .cursor_default()
            .child(heading(
                &self.item,
                highlights,
                close,
                act(Disclosure::hide),
                cx,
            ))
            .children(reasons(highlights, cx))
            .child(details(&self.item, cx))
            .on_click(|_, _, cx| cx.stop_propagation())
            .on_action(move |_: &FocusNext, window, cx| next(window, cx))
            .on_action(move |_: &FocusPrevious, window, cx| previous(window, cx))
            .on_action(move |_: &Dismiss, window, cx| hide(window, cx))
            .on_mouse_down_out(move |event, window, cx| {
                // A press on the button closes the panel by itself.
                if !trigger.contains(&event.position) {
                    outside(window, cx);
                }
            });
        let button = Bounds {
            origin: point(px(0.0), px(0.0)),
            size: trigger.size,
        };
        let place = anchored()
            .anchor(Anchor::TopRight)
            // Beside the button in this frame, not where it was in the last one.
            .position_mode(AnchoredPositionMode::Local)
            .attach(button, Anchor::BottomRight)
            .offset(point(px(0.0), GAP))
            .snap_to_window_with_margin(WINDOW_MARGIN)
            .child(card);
        deferred(place).with_priority(PRIORITY)
    }
}
