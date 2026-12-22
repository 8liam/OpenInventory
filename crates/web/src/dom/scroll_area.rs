use super::{Guard, observe_resize};
use leptos::html::Div;
use leptos::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollArea {
    /// Width in px that content can use: the client width, inside any vertical scrollbar.
    pub width: f64,
    /// Width in px of the vertical scrollbar (0 for overlay scrollbars).
    pub gutter: f64,
}

/// A scroll container's usable width (inside its vertical scrollbar) and the scrollbar's width,
/// kept current with a ResizeObserver. `None` until measured after mount.
pub fn use_scroll_area(container: NodeRef<Div>) -> Signal<Option<ScrollArea>> {
    let area = RwSignal::new(None);
    Effect::new(move |_| {
        let Some(element) = container.get() else {
            return;
        };
        let measured = element.clone();
        let update = move || {
            let width = f64::from(measured.client_width());
            // The element has no border of its own, so what offsetWidth adds over clientWidth
            // is scrollbar.
            let gutter = f64::from(measured.offset_width()) - width;
            let next = Some(ScrollArea { width, gutter });
            if area.get_untracked() != next {
                area.set(next);
            }
        };
        update();
        observe_resize(&element, update).until_cleanup();
    });
    area.into()
}
