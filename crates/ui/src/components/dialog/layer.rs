use super::config::{BACKDROP_OPACITY, MARGIN, MAX_WIDTH_SHARE};
use crate::components::bring_into_view::bring_focus_into_view;
use crate::components::text::named;
use crate::theme::colors;
use gpui::{
    AnyView, App, Context, FocusHandle, Global, IntoElement, Pixels, Render, Role, SharedString,
    Stateful, Subscription, WeakEntity, WeakFocusHandle, Window, div, prelude::*,
};

/// How a dialog behaves. `DialogOptions { backdrop_closes: true, ..DialogOptions::new(name, width) }`
#[derive(Clone, Debug)]
pub struct DialogOptions {
    /// Its name for screen readers.
    pub label: SharedString,
    pub width: Pixels,
    /// It is never wider than this share of the window.
    pub max_width_share: f32,
    /// Whether a click beside the dialog closes it, for one that only shows something.
    pub backdrop_closes: bool,
    /// `Dialog`, or `AlertDialog` for one that asks before something happens.
    pub role: Role,
}

impl DialogOptions {
    /// How wide the dialog is in a window that is `window_width` wide.
    pub fn width_in(&self, window_width: Pixels) -> Pixels {
        let room = (window_width * self.max_width_share).min(window_width - MARGIN * 2.0);
        self.width.min(room)
    }

    pub fn new(label: impl Into<SharedString>, width: Pixels) -> Self {
        Self {
            label: label.into(),
            width,
            max_width_share: MAX_WIDTH_SHARE,
            backdrop_closes: false,
            role: Role::Dialog,
        }
    }
}

struct OpenDialog {
    options: DialogOptions,
    view: AnyView,
    focus: FocusHandle,
    /// What had the focus before, and gets it back.
    before: Option<FocusHandle>,
    /// While it is locked, nothing the user does closes it.
    locked: bool,
}

/// The dialogs over the page. `window_root` draws it last, over the whole window, and sends Tab and
/// Escape here first.
pub struct DialogLayer {
    open: Vec<OpenDialog>,
    /// The focus of the window itself, for when nothing in it has the focus. GPUI sends keys only to
    /// what is around the focus, so without it Tab would do nothing then.
    base: FocusHandle,
    /// Where the focus goes instead, once, when what had it is gone.
    fallback: Option<FocusHandle>,
    /// What had the focus in the last frame.
    seen: Option<WeakFocusHandle>,
    _watch: Subscription,
}

/// Where `open_dialog` finds the layer of the window with the app in it.
struct Layer(WeakEntity<DialogLayer>);

impl Global for Layer {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Forwards,
    Backwards,
}

impl DialogLayer {
    /// Makes this the layer that `open_dialog` uses.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.set_global(Layer(cx.weak_entity()));
        Self::for_message(window, cx)
    }

    /// The layer of a window with a message in it. `open_dialog` keeps using the app's, because what
    /// the app asks belongs in its own window.
    pub fn for_message(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let base = cx.focus_handle();
        if window.focused(cx).is_none() {
            window.focus(&base, cx);
        }
        Self {
            open: Vec::new(),
            base,
            fallback: None,
            seen: None,
            // What had the focus is no longer drawn.
            _watch: cx.on_focus_lost(window, |this, window, cx| {
                let next = match this.open.last() {
                    Some(top) => top.focus.clone(),
                    None => {
                        let fallback = this.fallback.take();
                        let fallback = fallback.filter(|fallback| fallback.is_rendered(window));
                        fallback.unwrap_or_else(|| this.base.clone())
                    }
                };
                window.focus(&next, cx);
            }),
        }
    }

    pub fn base_focus(&self) -> &FocusHandle {
        &self.base
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(closed) = self.open.pop() else {
            return;
        };
        match closed.before.filter(|before| before.is_rendered(window)) {
            Some(before) => window.focus(&before, cx),
            // It is gone, and so is what the user was at. Without a better place Tab starts again at
            // the top. The place may be drawn only now; if it is not, the focus is lost once more.
            None => {
                let next = self.fallback.take().unwrap_or_else(|| self.base.clone());
                window.focus(&next, cx);
            }
        }
        cx.notify();
    }

    /// Escape, or a click beside the dialog. Returns whether there was a dialog.
    pub fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(top) = self.open.last() else {
            return false;
        };
        if !top.locked {
            self.close(window, cx);
        }
        true
    }

    /// Tab, which stays inside the topmost dialog. Returns whether there was a dialog.
    pub fn move_focus(&self, direction: Direction, window: &mut Window, cx: &mut App) -> bool {
        let Some(top) = self.open.last() else {
            return false;
        };
        let inside = &top.focus;
        let was_inside = inside.contains_focused(window, cx);
        match direction {
            Direction::Forwards => window.focus_next(cx),
            Direction::Backwards => window.focus_prev(cx),
        }
        let is_inside = inside.contains_focused(window, cx) && !inside.is_focused(window);
        if !(was_inside && is_inside) {
            let end = match direction {
                Direction::Forwards => stops(inside, window, cx).into_iter().next(),
                Direction::Backwards => stops(inside, window, cx).pop(),
            };
            window.focus(end.as_ref().unwrap_or(inside), cx);
        }
        true
    }

    /// Shows the keyboard's user where the focus went. A pointer is there already.
    fn follow_focus(&mut self, window: &Window, cx: &mut Context<Self>) {
        let focused = window.focused(cx).map(|focus| focus.downgrade());
        if focused != self.seen {
            self.seen = focused;
            if window.last_input_was_keyboard() {
                bring_focus_into_view(window, cx);
            }
        }
    }

    fn dialog(&self, index: usize, window: &Window, cx: &mut Context<Self>) -> Stateful<gpui::Div> {
        let colors = colors(cx);
        let OpenDialog {
            options,
            view,
            focus,
            ..
        } = &self.open[index];
        let size = window.viewport_size();
        let card = named(&options.label)
            .id("dialog")
            .role(options.role)
            .aria_label(options.label.clone())
            .track_focus(focus)
            .occlude()
            .flex_none()
            .w(options.width_in(size.width))
            .max_h(size.height - MARGIN * 2.0)
            .overflow_y_scroll()
            .rounded_lg()
            .border_1()
            .border_color(colors.border_strong)
            .bg(colors.card)
            .child(view.clone());
        div()
            .id(index)
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .bg(gpui::black().opacity(BACKDROP_OPACITY))
            // A click starts and ends on the backdrop, so a selection dragged out of a field is none.
            .when(options.backdrop_closes, |backdrop| {
                backdrop.on_click(cx.listener(|this, _, window, cx| {
                    this.dismiss(window, cx);
                }))
            })
            .child(card)
    }
}

/// Everything in `inside` that Tab stops at, in order. The focus is somewhere else afterwards.
fn stops(inside: &FocusHandle, window: &mut Window, cx: &mut App) -> Vec<FocusHandle> {
    let mut stops: Vec<FocusHandle> = Vec::new();
    window.focus(inside, cx);
    loop {
        window.focus_next(cx);
        let next = window.focused(cx).filter(|next| {
            next != inside && inside.contains(next, window) && !stops.contains(next)
        });
        match next {
            Some(next) => stops.push(next),
            None => return stops,
        }
    }
}

impl Render for DialogLayer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Moving the focus draws the whole window, so no change is missed here.
        self.follow_focus(window, cx);
        let dialogs: Vec<_> = (0..self.open.len())
            .map(|index| self.dialog(index, window, cx))
            .collect();
        if dialogs.is_empty() {
            return div();
        }
        div().absolute().inset_0().children(dialogs)
    }
}

fn layer(cx: &App) -> Option<gpui::Entity<DialogLayer>> {
    let layer = cx.try_global::<Layer>().and_then(|layer| layer.0.upgrade());
    if layer.is_none() {
        tracing::error!("there is no window to show a dialog in");
    }
    layer
}

/// Opens a dialog over the page, and over a dialog that is open already. The keyboard goes to the
/// dialog, or to whatever `build` gives the focus.
pub fn open_dialog<V: Render>(
    options: DialogOptions,
    window: &mut Window,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V,
) {
    let Some(layer) = layer(cx) else { return };
    let before = window.focused(cx);
    let focus = cx.focus_handle();
    window.focus(&focus, cx);
    let view = cx.new(|cx| build(window, cx)).into();
    layer.update(cx, |layer, cx| {
        layer.fallback = None;
        layer.open.push(OpenDialog {
            options,
            view,
            focus,
            before,
            locked: false,
        });
        cx.notify();
    });
}

/// Closes the topmost dialog, locked or not, and gives the focus back.
pub fn close_dialog(window: &mut Window, cx: &mut App) {
    if let Some(layer) = layer(cx) {
        layer.update(cx, |layer, cx| layer.close(window, cx));
    }
}

/// Whether the focus is on nothing the user sees, because what had it is gone.
pub fn is_focus_lost(window: &Window, cx: &App) -> bool {
    layer(cx).is_some_and(|layer| layer.read(cx).base.is_focused(window))
}

/// Says where the focus goes when what opened the dialog goes away because of it, such as the button
/// that removed its own row. Without it the keyboard starts again at the top of the window. It holds
/// for one time, and until the next dialog opens.
pub fn fall_back_to(place: FocusHandle, cx: &mut App) {
    if let Some(layer) = layer(cx) {
        layer.update(cx, |layer, _| layer.fallback = Some(place));
    }
}

/// Keeps the topmost dialog open against Escape and the backdrop, while something is under way.
pub fn lock_dialog(locked: bool, cx: &mut App) {
    if let Some(layer) = layer(cx) {
        layer.update(cx, |layer, _| {
            if let Some(top) = layer.open.last_mut() {
                top.locked = locked;
            }
        });
    }
}
