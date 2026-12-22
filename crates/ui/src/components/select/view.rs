use super::config::{HEIGHT, MIN_LIST_WIDTH, NARROW_HEIGHT, TRIGGER_ICON_SIZE};
use super::list::{detail, list};
use super::options::SelectOption;
use super::state::{OnChange, Parts, SelectState};
use crate::assets::icons;
use crate::components::button::{DISABLED_OPACITY, pressable};
use crate::components::icon::icon;
use crate::components::text::{named, truncated};
use crate::theme::colors;
use crate::viewport::Viewport;
use gpui::{
    App, Div, ElementId, IntoElement, KeyDownEvent, Pixels, Role, SharedString, Stateful, Window,
    canvas, div, prelude::*, px,
};
use std::rc::Rc;

/// The keys that open the list, besides Enter and Space.
const OPEN_KEYS: [&str; 2] = ["down", "up"];
const GROUP: &str = "select";

/// A choice out of a list. The page has the value; the select tells it about a new one:
///
/// ```ignore
/// Select::new("sort", "Sort by", options, self.sort, cx.listener(|this, sort, _, cx| {
///     this.sort = *sort;
///     cx.notify();
/// }))
/// ```
///
/// A list of more than seven options has a search field.
#[derive(IntoElement)]
pub struct Select<T: Clone + PartialEq + 'static> {
    id: ElementId,
    label: SharedString,
    options: Rc<[SelectOption<T>]>,
    value: T,
    on_change: OnChange<T>,
    disabled: bool,
    list_min_width: Pixels,
    icon: Option<&'static str>,
    description: Option<SharedString>,
}

impl<T: Clone + PartialEq + 'static> Select<T> {
    /// `label` is its name for screen readers.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        options: impl Into<Rc<[SelectOption<T>]>>,
        value: T,
        on_change: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            options: options.into(),
            value,
            on_change: Rc::new(on_change),
            disabled: false,
            list_min_width: MIN_LIST_WIDTH,
            icon: None,
            description: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// For long names below a narrow trigger.
    pub fn list_min_width(mut self, width: Pixels) -> Self {
        self.list_min_width = width;
        self
    }

    /// A small button with this drawing in place of the field.
    pub fn icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Read after the name, such as the status of the chosen account.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    fn icon_trigger(
        trigger: Stateful<Div>,
        drawing: &'static str,
        is_open: bool,
        cx: &App,
    ) -> Stateful<Div> {
        let colors = colors(cx);
        let color = if is_open {
            colors.foreground
        } else {
            colors.muted_foreground
        };
        trigger
            .justify_center()
            .when(is_open, |trigger| trigger.bg(colors.muted))
            .child(
                icon(drawing, TRIGGER_ICON_SIZE, color)
                    .group_hover(GROUP, |style| style.text_color(colors.foreground)),
            )
    }

    fn field_trigger(
        trigger: Stateful<Div>,
        chosen: Option<&SelectOption<T>>,
        cx: &App,
    ) -> Stateful<Div> {
        let colors = colors(cx);
        let words = chosen.map(|option| {
            let label = option.trigger_label.as_ref().unwrap_or(&option.label);
            div()
                .flex()
                .flex_1()
                .min_w(px(0.0))
                .items_center()
                .gap(px(8.0))
                .children(option.leading.as_ref().map(|leading| leading(cx)))
                .child(truncated(label.clone()))
                .children(option.trigger_detail.clone().map(|words| detail(words, cx)))
        });
        trigger
            .w_full()
            .justify_between()
            .gap(px(8.0))
            .border_1()
            .border_color(colors.control)
            .bg(colors.background)
            // Whatever the words around it are.
            .text_color(colors.foreground)
            .pl(px(10.0))
            .pr(px(8.0))
            .child(words.unwrap_or_else(div))
            .child(icon(
                icons::UNFOLD,
                TRIGGER_ICON_SIZE,
                colors.muted_foreground,
            ))
    }
}

impl<T: Clone + PartialEq + 'static> RenderOnce for Select<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, SelectState::new);
        let parts = Parts {
            options: self.options,
            value: self.value,
            on_change: self.on_change,
            state: state.clone(),
        };
        let place = Rc::clone(&state.read(cx).place);
        let focus = state.read(cx).trigger.clone().tab_stop(!self.disabled);
        let is_open = parts.is_open(cx) && !self.disabled;
        let chosen = parts.chosen().map(|index| &parts.options[index]);
        let side = if Viewport::of(window).is_small_up() {
            HEIGHT
        } else {
            NARROW_HEIGHT
        };
        let muted = colors(cx).muted;
        let trigger = pressable("trigger", self.label.clone(), cx)
            .role(Role::ComboBox)
            .track_focus(&focus)
            .aria_expanded(is_open)
            .when_some(chosen, |trigger, option| {
                trigger.aria_value(option.label.clone())
            })
            .when_some(self.description, |trigger, words| {
                trigger.aria_description(words)
            })
            .group(GROUP)
            .flex()
            .flex_none()
            .items_center()
            .h(side)
            .rounded_md();
        let trigger = match self.icon {
            Some(drawing) => Self::icon_trigger(trigger.w(side), drawing, is_open, cx),
            None => Self::field_trigger(trigger, chosen, cx),
        };
        let trigger = if self.disabled {
            trigger.opacity(DISABLED_OPACITY).cursor_default()
        } else {
            let (press, key) = (parts.clone(), parts.clone());
            trigger
                .hover(|style| style.bg(muted))
                .on_click(move |_, window, cx| press.toggle(window, cx))
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if OPEN_KEYS.contains(&event.keystroke.key.as_str()) {
                        cx.stop_propagation();
                        key.toggle(window, cx);
                    }
                })
        };
        let measure = canvas(move |bounds, _, _| place.set(bounds), |_, (), _, _| {});
        let list = state
            .read(cx)
            .open
            .as_ref()
            .filter(|_| is_open)
            .map(|open| {
                list(
                    &parts,
                    open,
                    self.label.clone(),
                    self.list_min_width,
                    window,
                    cx,
                )
            });
        named(&self.label)
            .id(self.id)
            .relative()
            .min_w(px(0.0))
            .map(|root| {
                if self.icon.is_some() {
                    root.flex_none()
                } else {
                    root.w_full()
                }
            })
            .child(measure.absolute().size_full())
            .child(trigger)
            .children(list)
    }
}
