use super::button::focus_ring;
use crate::theme::colors;
use gpui::{App, Div, ElementId, FocusHandle, KeyDownEvent, Stateful, Toggled, Window, prelude::*};
use oi_core::utils::radio_group::next_radio_index;
use std::rc::Rc;

/// Told the index of the choice.
type Choose = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// GPUI's names for the keys, and the browser's, which oi-core knows.
const KEYS: [(&str, &str); 6] = [
    ("right", "ArrowRight"),
    ("down", "ArrowDown"),
    ("left", "ArrowLeft"),
    ("up", "ArrowUp"),
    ("home", "Home"),
    ("end", "End"),
];

/// The keyboard and the pointer of a few choices of which one is taken. The group is one stop for
/// Tab; the arrows, Home and End choose. What the choices look like is the caller's.
pub struct RadioGroup {
    handles: Rc<[FocusHandle]>,
    /// The choice Tab stops at.
    stop: usize,
    choose: Choose,
}

impl RadioGroup {
    /// `chosen` is the place of the choice taken now, and `choose` gets the place of the next.
    pub fn new(
        id: impl Into<ElementId>,
        count: usize,
        chosen: Option<usize>,
        choose: impl Fn(usize, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        // The number of choices is part of the key: other choices have a focus of their own.
        let key = ElementId::from((id.into(), count.to_string()));
        let handles = window.use_keyed_state(key, cx, |_, cx| -> Rc<[FocusHandle]> {
            (0..count).map(|_| cx.focus_handle()).collect()
        });
        Self {
            handles: Rc::clone(handles.read(cx)),
            stop: chosen.unwrap_or(0),
            choose: Rc::new(choose),
        }
    }

    /// Whether the keyboard is on the choice at `index`.
    pub fn has_keyboard(&self, index: usize, window: &Window) -> bool {
        self.handles[index].is_focused(window) && window.last_input_was_keyboard()
    }

    /// Makes `choice` the one at `index`.
    pub fn choice(&self, choice: Stateful<Div>, index: usize, cx: &App) -> Stateful<Div> {
        let focus = self.handles[index].clone().tab_index(0);
        let focus = focus.tab_stop(index == self.stop);
        let (handles, choose) = (Rc::clone(&self.handles), Rc::clone(&self.choose));
        let press = Rc::clone(&choose);
        focus_ring(choice.track_focus(&focus).cursor_pointer(), colors(cx))
            .on_click(move |_, window, cx| press(index, window, cx))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                let known = KEYS.iter().find(|(name, _)| *name == key);
                let next = known.and_then(|(_, key)| next_radio_index(key, index, handles.len()));
                if let Some(next) = next {
                    cx.stop_propagation();
                    window.focus(&handles[next], cx);
                    choose(next, window, cx);
                }
            })
    }
}

/// `aria-checked`.
pub const fn checked(is_chosen: bool) -> Toggled {
    if is_chosen {
        Toggled::True
    } else {
        Toggled::False
    }
}
