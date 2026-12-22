use crate::viewport::Viewport;
use gpui::{
    Animation, AnimationExt, AnyElement, App, Context, Pixels, Task, Window, canvas, div,
    ease_out_quint, prelude::*, px,
};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

const DURATION: Duration = Duration::from_millis(200);
/// The room between the parts of a page, which a closed part must not take.
const GAP: Pixels = px(20.0);
const NARROW_GAP: Pixels = px(16.0);

/// Lets a part of a page grow in and out of it instead of popping up. The view that owns it keeps
/// the last content while it closes.
#[derive(Default)]
pub struct Reveal {
    open: bool,
    /// Ends the closing. While it runs, the content is still there.
    closing: Option<Task<()>>,
    /// The room between the parts around it, if that is not the page's.
    gap: Option<Pixels>,
    /// The height of the content when it was last drawn.
    height: Rc<Cell<Pixels>>,
}

impl Reveal {
    /// For a place among parts that stand `gap` apart, at any width of the window.
    pub fn in_gap(gap: Pixels) -> Self {
        Self {
            gap: Some(gap),
            ..Self::default()
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn has_content(&self) -> bool {
        self.open || self.closing.is_some()
    }

    /// `ended` finds this again in its owner, once the closing is over.
    pub fn set_open<V: 'static>(
        &mut self,
        open: bool,
        ended: fn(&mut V) -> &mut Self,
        cx: &mut Context<V>,
    ) {
        if open == self.open {
            return;
        }
        self.open = open;
        self.closing = (!open && !cx.reduce_motion()).then(|| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(DURATION).await;
                // The owner is gone when this fails.
                let _ = this.update(cx, |this, cx| {
                    ended(this).closing = None;
                    cx.notify();
                });
            })
        });
        cx.notify();
    }

    pub fn show(&self, content: impl IntoElement, window: &Window, _: &App) -> AnyElement {
        let is_wide = Viewport::of(window).is_medium_up();
        let gap = self.gap.unwrap_or(if is_wide { GAP } else { NARROW_GAP });
        let place = div().flex_none();
        if !self.has_content() {
            return place.mb(-gap).into_any_element();
        }
        let height = Rc::clone(&self.height);
        let measure = {
            let height = Rc::clone(&height);
            canvas(
                move |bounds, _, _| height.set(bounds.size.height),
                |_, (), _, _| {},
            )
        };
        let content = div()
            .relative()
            .flex_none()
            .w_full()
            .child(measure.absolute().size_full())
            .child(content);
        let open = self.open;
        let animation = Animation::new(DURATION).with_easing(ease_out_quint());
        place
            .flex()
            .flex_col()
            .child(content)
            .with_animation(
                ("reveal", usize::from(open)),
                animation,
                move |place, done| {
                    let shown = if open { done } else { 1.0 - done };
                    if shown >= 1.0 {
                        return place;
                    }
                    place
                        .overflow_hidden()
                        .h(height.get() * shown)
                        .mb(-gap * (1.0 - shown))
                        .opacity(shown)
                },
            )
            .into_any_element()
    }
}
