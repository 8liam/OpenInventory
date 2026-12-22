use crate::components::button::focus_ring;
use crate::components::icon::icon;
use crate::components::text::{named, text};
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{
    App, Div, ElementId, FocusHandle, FontWeight, IntoElement, KeyDownEvent, Pixels, Role,
    SharedString, Stateful, Toggled, Window, div, prelude::*, px,
};
use oi_core::utils::radio_group::next_radio_index;
use std::rc::Rc;

const ICON_SIZE: f32 = 14.0;
const GROUP: &str = "segment";
/// GPUI's names for the keys, and the browser's, which oi-core knows.
const KEYS: [(&str, &str); 6] = [
    ("right", "ArrowRight"),
    ("down", "ArrowDown"),
    ("left", "ArrowLeft"),
    ("up", "ArrowUp"),
    ("home", "Home"),
    ("end", "End"),
];

/// The part of the page a segmented control stands for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SegmentedLook {
    /// A setting: a radio group as high as a button.
    #[default]
    Choice,
    /// Tabs above what they change, a little lower.
    Tabs,
}

impl SegmentedLook {
    /// The control's height, with its frame. A finger needs more of it.
    const fn height(self, is_wide: bool) -> Pixels {
        match (self, is_wide) {
            (Self::Choice, true) => px(32.0),
            (Self::Choice, false) => px(40.0),
            (Self::Tabs, _) => px(30.0),
        }
    }

    const fn padding(self) -> Pixels {
        match self {
            Self::Choice => px(10.0),
            Self::Tabs => px(8.0),
        }
    }

    const fn roles(self) -> (Role, Role) {
        match self {
            Self::Choice => (Role::RadioGroup, Role::RadioButton),
            Self::Tabs => (Role::TabList, Role::Tab),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Segment<T> {
    pub value: T,
    pub label: SharedString,
    /// Drawn in place of the words, which then are only the name.
    pub icon: Option<&'static str>,
}

impl<T> Segment<T> {
    pub fn new(value: T, label: impl Into<SharedString>) -> Self {
        Self {
            value,
            label: label.into(),
            icon: None,
        }
    }

    pub fn icon(value: T, label: impl Into<SharedString>, icon: &'static str) -> Self {
        Self {
            icon: Some(icon),
            ..Self::new(value, label)
        }
    }
}

type OnChange<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;

/// A few choices side by side, of which one is taken. It is one stop for Tab; the arrows, Home and
/// End choose. Without `on_change` it only shows them, for a skeleton.
#[derive(IntoElement)]
pub struct Segmented<T: PartialEq + 'static> {
    id: ElementId,
    label: SharedString,
    segments: Rc<[Segment<T>]>,
    value: T,
    look: SegmentedLook,
    on_change: Option<OnChange<T>>,
}

impl<T: PartialEq + 'static> Segmented<T> {
    /// `label` is its name for screen readers.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        segments: impl Into<Rc<[Segment<T>]>>,
        value: T,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            segments: segments.into(),
            value,
            look: SegmentedLook::default(),
            on_change: None,
        }
    }

    pub fn look(mut self, look: SegmentedLook) -> Self {
        self.look = look;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(&T, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(on_change));
        self
    }

    fn segment(&self, index: usize, active: bool, is_wide: bool, cx: &App) -> Stateful<Div> {
        let colors = colors(cx);
        let Segment {
            label,
            icon: drawing,
            ..
        } = &self.segments[index];
        let least = match (drawing.is_some(), is_wide) {
            (_, false) => px(40.0),
            (true, true) => px(28.0),
            (false, true) => px(0.0),
        };
        let ink = if active {
            colors.accent_foreground
        } else {
            colors.muted_foreground
        };
        let content = match drawing {
            Some(drawing) => {
                named(label).child(icon(drawing, ICON_SIZE, ink).when(!active, |icon| {
                    icon.group_hover(GROUP, |style| style.text_color(colors.foreground))
                }))
            }
            None => text(label.clone()),
        };
        let segment = div()
            .id(index)
            .role(self.look.roles().1)
            .aria_label(label.clone())
            .map(|segment| match self.look {
                SegmentedLook::Tabs => segment.aria_selected(active),
                SegmentedLook::Choice if active => segment.aria_toggled(Toggled::True),
                SegmentedLook::Choice => segment.aria_toggled(Toggled::False),
            })
            .group(GROUP)
            .flex()
            .h_full()
            .min_w(if self.look == SegmentedLook::Tabs {
                px(0.0)
            } else {
                least
            })
            .items_center()
            .justify_center()
            .rounded_sm()
            .border_1()
            .px(if drawing.is_some() {
                px(8.0)
            } else {
                self.look.padding()
            })
            .type_xs()
            .whitespace_nowrap()
            .text_color(ink)
            .child(content);
        if active {
            segment
                .border_color(colors.accent_edge)
                .bg(colors.accent)
                .font_weight(FontWeight::SEMIBOLD)
        } else {
            segment
                .border_color(gpui::transparent_black())
                .hover(|style| style.bg(colors.muted).text_color(colors.foreground))
        }
    }

    /// `handles` has the focus of each segment. Only the taken one is a stop for Tab.
    fn with_input(
        &self,
        segment: Stateful<Div>,
        index: usize,
        handles: &Rc<[FocusHandle]>,
        on_change: &OnChange<T>,
        cx: &App,
    ) -> Stateful<Div> {
        let chosen = self.segments.iter().position(|one| one.value == self.value);
        let focus = handles[index].clone().tab_index(0);
        let focus = focus.tab_stop(index == chosen.unwrap_or(0) || index > 0);
        let choose = {
            let (segments, on_change) = (Rc::clone(&self.segments), Rc::clone(on_change));
            move |index: usize, window: &mut Window, cx: &mut App| {
                on_change(&segments[index].value, window, cx);
            }
        };
        let handles = Rc::clone(handles);
        let press = choose.clone();
        focus_ring(segment.track_focus(&focus).cursor_pointer(), colors(cx))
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

impl<T: PartialEq + 'static> RenderOnce for Segmented<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_wide = Viewport::of(window).is_small_up();
        let count = self.segments.len();
        // The number of segments is part of the key: other segments have a focus of their own.
        let key = ElementId::from((self.id.clone(), count.to_string()));
        let handles = window.use_keyed_state(key, cx, |_, cx| -> Rc<[FocusHandle]> {
            (0..count).map(|_| cx.focus_handle()).collect()
        });
        let handles = Rc::clone(handles.read(cx));
        let segments: Vec<_> = (0..count)
            .map(|index| {
                let active = self.segments[index].value == self.value;
                let segment = self.segment(index, active, is_wide, cx);
                match &self.on_change {
                    Some(on_change) => self.with_input(segment, index, &handles, on_change, cx),
                    None => segment,
                }
            })
            .collect();
        div()
            .id(self.id)
            .role(self.look.roles().0)
            .aria_label(self.label)
            .flex()
            .flex_none()
            .h(self.look.height(is_wide))
            .gap(px(2.0))
            .rounded_md()
            .border_1()
            .border_color(colors(cx).control)
            .p(px(2.0))
            .children(segments)
    }
}
