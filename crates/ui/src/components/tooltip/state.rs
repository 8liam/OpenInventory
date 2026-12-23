use super::config::{CLOSE_KEY, DELAY};
use gpui::{Bounds, Context, FocusHandle, Pixels, Subscription, Task, Window};
use std::cell::Cell;
use std::rc::Rc;

/// The part of a tooltip that is remembered between two frames.
pub struct TooltipState {
    pub trigger: FocusHandle,
    /// Where the trigger was last drawn.
    pub place: Rc<Cell<Bounds<Pixels>>>,
    /// While the bubble is open it listens for Escape, wherever the focus is.
    open: Option<Subscription>,
    delay: Option<Task<()>>,
    _watches: [Subscription; 3],
}

impl TooltipState {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let trigger = cx.focus_handle().tab_index(0).tab_stop(true);
        Self {
            _watches: [
                cx.on_focus(&trigger, window, |this, _, cx| this.show(cx)),
                cx.on_blur(&trigger, window, |this, _, cx| this.hide(cx)),
                cx.observe_window_bounds(window, |this, _, cx| this.hide(cx)),
            ],
            trigger,
            place: Rc::default(),
            open: None,
            delay: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    fn show(&mut self, cx: &mut Context<Self>) {
        self.delay = None;
        self.open = Some(cx.observe_keystrokes(|this, event, _, cx| {
            if event.keystroke.key == CLOSE_KEY {
                this.hide(cx);
            }
        }));
        cx.notify();
    }

    pub fn hide(&mut self, cx: &mut Context<Self>) {
        self.delay = None;
        if self.open.take().is_some() {
            cx.notify();
        }
    }

    pub fn on_pointer(&mut self, inside: bool, cx: &mut Context<Self>) {
        if !inside {
            return self.hide(cx);
        }
        if self.is_open() {
            return;
        }
        self.delay = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(DELAY).await;
            // A tooltip that is gone by now has nothing to show.
            let _ = this.update(cx, |this, cx| this.show(cx));
        }));
    }
}
