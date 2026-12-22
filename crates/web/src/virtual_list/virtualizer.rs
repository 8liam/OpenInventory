use super::layout::{Align, Layout, Resize, Spacing, Viewport};
use crate::dom::{Frame, Guard, Phase, Timer, listen, next_frame, observe_resize, timeout};
use crate::signals::set_if_new;
use leptos::html::Div;
use leptos::prelude::*;
use std::collections::HashMap;
use std::ops::Range;
use std::time::Duration;
use web_sys::Event;

/// The user counts as having stopped scrolling this long after the last scroll event.
const SCROLL_IDLE: Duration = Duration::from_millis(150);
/// Rows are measured as they appear, which can move a target; it has to stay put this many frames.
const STABLE_FRAMES: u32 = 2;
/// Most frames spent chasing a target that keeps moving (5 s at 60 Hz).
const MAX_FRAMES: u32 = 300;
/// Offsets this close are the same: browsers round `scrollTop`.
const TOLERANCE: f64 = 1.5;

/// A row being scrolled to.
#[derive(Clone, Copy)]
struct Target {
    index: usize,
    align: Align,
    offset: f64,
    stable_frames: u32,
    frames: u32,
}

/// See `use_virtualizer`.
#[derive(Clone, Copy)]
pub struct Virtualizer {
    container: NodeRef<Div>,
    layout: Memo<Layout>,
    window: Memo<Range<usize>>,
    measured: RwSignal<HashMap<usize, f64>>,
    offset: RwSignal<f64>,
    height: RwSignal<f64>,
    /// Whether the user is scrolling up right now.
    backward: StoredValue<bool>,
    idle: StoredValue<Option<Timer>, LocalStorage>,
    target: StoredValue<Option<Target>>,
    frame: StoredValue<Option<Frame>, LocalStorage>,
}

/// Mounts only the rows of a long list that are near the visible part of `container`. Rows are
/// `estimate` px tall until `measure_row` says otherwise.
pub fn use_virtualizer(
    container: NodeRef<Div>,
    count: Signal<usize>,
    estimate: Signal<f64>,
    spacing: Spacing,
) -> Virtualizer {
    let measured = RwSignal::new(HashMap::new());
    let offset = RwSignal::new(0.0);
    let height = RwSignal::new(0.0);
    let layout =
        Memo::new(move |_| Layout::new(count.get(), estimate.get(), &measured.read(), spacing));
    let window = Memo::new(move |_| layout.read().window(offset.get(), height.get()));
    let virtualizer = Virtualizer {
        container,
        layout,
        window,
        measured,
        offset,
        height,
        backward: StoredValue::new(false),
        idle: StoredValue::new_local(None),
        target: StoredValue::new(None),
        frame: StoredValue::new_local(None),
    };
    Effect::new(move |_| {
        let Some(element) = container.get() else {
            return;
        };
        let measured = element.clone();
        let update = move || set_if_new(height, f64::from(measured.offset_height()));
        update();
        virtualizer.read_offset();
        observe_resize(&element, update).until_cleanup();
        listen(&element, "scroll", Phase::Bubble, move |_: Event| {
            virtualizer.on_scroll();
        })
        .until_cleanup();
    });
    virtualizer
}

impl Virtualizer {
    /// The rows to mount, in order.
    pub fn window(self) -> Range<usize> {
        self.window.get()
    }

    /// Where the row at `index` starts, from the top of the list.
    pub fn start(self, index: usize) -> f64 {
        self.layout.read().start(index)
    }

    pub fn size(self, index: usize) -> f64 {
        self.layout.read().size(index)
    }

    /// Height of the whole list: the element holding the rows gets it, so the scrollbar is right.
    pub fn total_size(self) -> f64 {
        self.layout.read().total_size()
    }

    /// Scrolls until the row at `index` is in view, no further than needed. The rows around it
    /// are mounted at once.
    pub fn scroll_to(self, index: usize) {
        let Some(viewport) = self.viewport() else {
            return;
        };
        let layout = self.layout.read_untracked();
        let Some(align) = layout.nearest_edge(index, viewport) else {
            self.target.set_value(None);
            return;
        };
        let offset = layout.aligned_offset(index, align, viewport);
        drop(layout);
        self.target.set_value(Some(Target {
            index,
            align,
            offset,
            stable_frames: 0,
            frames: 0,
        }));
        self.write_offset(offset);
        self.read_offset();
        self.chase_target();
    }

    /// Takes the height of `row` from the browser, now and whenever it changes.
    pub fn measure_row(self, row: NodeRef<Div>, index: Signal<usize>) {
        Effect::new(move |_| {
            let Some(element) = row.get() else { return };
            let index = index.get();
            let measured = element.clone();
            observe_resize(&element, move || {
                self.resize(index, f64::from(measured.offset_height()));
            })
            .until_cleanup();
        });
    }

    fn viewport(self) -> Option<Viewport> {
        let element = self.container.get_untracked()?;
        let max_offset = f64::from(element.scroll_height() - element.client_height());
        Some(Viewport {
            offset: self.offset.get_untracked(),
            height: self.height.get_untracked(),
            max_offset,
        })
    }

    fn write_offset(self, offset: f64) {
        if let Some(element) = self.container.get_untracked() {
            let element: &web_sys::Element = &element;
            element.scroll_to_with_x_and_y(f64::from(element.scroll_left()), offset);
        }
    }

    fn read_offset(self) {
        let Some(element) = self.container.get_untracked() else {
            return;
        };
        let now = f64::from(element.scroll_top());
        let before = self.offset.get_untracked();
        if now != before {
            self.backward.set_value(now < before);
            self.offset.set(now);
        }
    }

    fn on_scroll(self) {
        self.read_offset();
        let now = self.offset.get_untracked();
        // Not where we sent it: the user has taken over.
        let moved_away = |target: Target| (target.offset - now).abs() > TOLERANCE;
        if self.target.get_value().is_some_and(moved_away) {
            self.target.set_value(None);
        }
        let stopped = move || self.backward.set_value(false);
        self.idle.set_value(Some(timeout(SCROLL_IDLE, stopped)));
    }

    fn resize(self, index: usize, size: f64) {
        let layout = self.layout.read_untracked();
        // A row that is hidden, or no longer listed, says nothing about its size.
        if size == 0.0 || layout.size(index) == size {
            return;
        }
        let resize = Resize {
            index,
            size,
            measured: self.measured.read_untracked().contains_key(&index),
            backward: self.backward.get_value(),
        };
        // A row being scrolled to finds its own place again once the sizes are in.
        let shift = match self.target.get_value() {
            Some(_) => 0.0,
            None => layout.shift(resize, self.offset.get_untracked()),
        };
        drop(layout);
        self.measured.update(|measured| {
            measured.insert(index, size);
        });
        if shift != 0.0 {
            let offset = (self.offset.get_untracked() + shift).max(0.0);
            self.offset.set(offset);
            // The list has to have its new height, or the browser would stop short.
            crate::dom::after_render(move || self.write_offset(offset));
        }
    }

    /// Follows the target while rows are measured on the way.
    fn chase_target(self) {
        let step = move || {
            let (Some(mut target), Some(viewport)) = (self.target.get_value(), self.viewport())
            else {
                return;
            };
            let layout = self.layout.read_untracked();
            let offset = layout.aligned_offset(target.index, target.align, viewport);
            drop(layout);
            target.frames += 1;
            if offset == target.offset && (offset - viewport.offset).abs() <= TOLERANCE {
                target.stable_frames += 1;
            } else {
                target.stable_frames = 0;
                target.offset = offset;
                self.write_offset(offset);
                self.read_offset();
            }
            let done = target.stable_frames >= STABLE_FRAMES || target.frames >= MAX_FRAMES;
            self.target.set_value((!done).then_some(target));
            if !done {
                self.chase_target();
            }
        };
        self.frame.set_value(Some(next_frame(step)));
    }
}
