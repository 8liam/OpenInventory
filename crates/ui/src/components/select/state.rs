use super::config::{SEARCH, SEARCH_THRESHOLD};
use super::options::{SelectOption, Step, matching, step};
use crate::components::text_field::{FieldLook, FieldOptions, TextField, TextFieldEvent};
use gpui::{
    App, Bounds, Context, Entity, FocusHandle, Pixels, ScrollHandle, Subscription, Window,
    prelude::*,
};
use std::cell::Cell;
use std::rc::Rc;

/// The part of a select that is remembered between two frames.
pub struct SelectState {
    pub open: Option<OpenList>,
    pub trigger: FocusHandle,
    /// Where the trigger was last drawn.
    pub place: Rc<Cell<Bounds<Pixels>>>,
    _resize: Subscription,
}

pub struct OpenList {
    /// Which option the keyboard or the pointer is on; `None` stands for the first one.
    active: Option<usize>,
    pub focus: FocusHandle,
    pub search: Option<Entity<TextField>>,
    pub scroll: ScrollHandle,
    _search_watch: Option<Subscription>,
}

impl SelectState {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            open: None,
            trigger: cx.focus_handle().tab_index(0).tab_stop(true),
            place: Rc::default(),
            _resize: cx.observe_window_bounds(window, |this, _, cx| {
                if this.open.take().is_some() {
                    cx.notify();
                }
            }),
        }
    }
}

pub type OnChange<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;

/// A select while it is drawn: what the page gave it, and what it remembers.
pub struct Parts<T> {
    pub options: Rc<[SelectOption<T>]>,
    pub value: T,
    pub on_change: OnChange<T>,
    pub state: Entity<SelectState>,
}

impl<T: Clone> Clone for Parts<T> {
    fn clone(&self) -> Self {
        Self {
            options: Rc::clone(&self.options),
            value: self.value.clone(),
            on_change: Rc::clone(&self.on_change),
            state: self.state.clone(),
        }
    }
}

impl<T: Clone + PartialEq + 'static> Parts<T> {
    pub fn chosen(&self) -> Option<usize> {
        let mut options = self.options.iter();
        options.position(|option| option.value == self.value)
    }

    pub fn is_open(&self, cx: &App) -> bool {
        self.state.read(cx).open.is_some()
    }

    /// The places of the options in the list, under the current search.
    pub fn shown(&self, cx: &App) -> Vec<usize> {
        let open = self.state.read(cx).open.as_ref();
        let search = open.and_then(|open| open.search.as_ref());
        let query = search.map(|search| search.read(cx).text(cx));
        matching(&self.options, query.as_deref().unwrap_or_default())
    }

    /// The option the keyboard is on.
    pub fn active(&self, cx: &App) -> Option<usize> {
        let open = self.state.read(cx).open.as_ref()?;
        let first = || step(&self.options, &self.shown(cx), None, Step::First);
        open.active.or_else(first)
    }

    fn open(&self, window: &mut Window, cx: &mut App) {
        let active = self.chosen();
        let is_searched = self.options.len() > SEARCH_THRESHOLD;
        self.state.update(cx, |state, cx| {
            let search = is_searched.then(|| cx.new(|cx| search_field(window, cx)));
            let watch = search.as_ref().map(|search| {
                cx.subscribe(search, |state: &mut SelectState, _, event, cx| {
                    if let (TextFieldEvent::Changed(_), Some(open)) = (event, &mut state.open) {
                        open.active = None;
                        open.scroll.scroll_to_item(0);
                        cx.notify();
                    }
                })
            });
            let focus = cx.focus_handle();
            match &search {
                Some(search) => search.update(cx, |search, cx| search.focus(window, cx)),
                None => window.focus(&focus, cx),
            }
            let scroll = ScrollHandle::new();
            if let Some(active) = active {
                scroll.scroll_to_item(active);
            }
            state.open = Some(OpenList {
                active,
                focus,
                search,
                scroll,
                _search_watch: watch,
            });
            cx.notify();
        });
    }

    /// Closes the list and gives the focus back to the trigger.
    pub fn close(&self, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            if state.open.take().is_some() {
                window.focus(&state.trigger, cx);
                cx.notify();
            }
        });
    }

    pub fn toggle(&self, window: &mut Window, cx: &mut App) {
        if self.is_open(cx) {
            self.close(window, cx);
        } else {
            self.open(window, cx);
        }
    }

    pub fn point_at(&self, index: usize, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            let open = state.open.as_mut();
            if let Some(open) = open.filter(|open| open.active != Some(index)) {
                open.active = Some(index);
                cx.notify();
            }
        });
    }

    pub fn step(&self, key: Step, cx: &mut App) {
        let shown = self.shown(cx);
        let active = self.active(cx);
        self.state.update(cx, |state, cx| {
            let Some(open) = &mut state.open else { return };
            open.active = step(&self.options, &shown, active, key);
            let row = shown.iter().position(|index| Some(*index) == open.active);
            if let Some(row) = row {
                open.scroll.scroll_to_item(row);
            }
            cx.notify();
        });
    }

    pub fn choose_active(&self, window: &mut Window, cx: &mut App) {
        if let Some(active) = self.active(cx) {
            self.choose(active, window, cx);
        }
    }

    /// The list closes first, so what the choice opens can give the focus back to the trigger.
    pub fn choose(&self, index: usize, window: &mut Window, cx: &mut App) {
        let option = self.options.get(index).filter(|option| !option.disabled);
        if let Some(option) = option {
            self.close(window, cx);
            (self.on_change)(&option.value, window, cx);
        }
    }
}

fn search_field(window: &mut Window, cx: &mut Context<TextField>) -> TextField {
    let options = FieldOptions {
        placeholder: SEARCH.into(),
        look: FieldLook::Bare,
        ..FieldOptions::new(SEARCH)
    };
    TextField::new(options, "", window, cx)
}
