use super::button::pressable;
use super::icon::icon;
use super::text::{named, truncated};
use crate::assets::icons;
use crate::theme::{Colors, TypeScale, colors};
use gpui::{
    App, ClickEvent, Div, ElementId, Hsla, IntoElement, Pixels, SharedString, Stateful, Window,
    div, prelude::*, px,
};

const ICON_SIZE: f32 = 11.0;
const REMOVE_ICON_SIZE: f32 = 10.0;
const REMOVE_SIDE: Pixels = px(16.0);
const REMOVE_OPACITY: f32 = 0.7;
const REMOVING_OPACITY: f32 = 0.4;
const REMOVE_HOVER_SHARE: f32 = 0.15;
const TEXT_SIZE: Pixels = px(10.5);
const DOT_SIDE: Pixels = px(8.0);
const DOT_RADIUS: Pixels = px(1.0);
const LINE: Pixels = px(16.0);

/// Content is grey. Colour is for a status.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChipTone {
    #[default]
    Neutral,
    Accent,
    Success,
    Warning,
}

impl ChipTone {
    /// The border, and the words.
    fn colors(self, colors: Colors) -> (Hsla, Hsla) {
        match self {
            Self::Neutral => (colors.border_strong, colors.muted_foreground),
            Self::Accent => (colors.control, colors.foreground),
            Self::Success => (colors.success.opacity(0.5), colors.success),
            Self::Warning => (colors.warning.opacity(0.6), colors.warning),
        }
    }
}

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// What pressing something in the chip does.
struct Action {
    /// The name for screen readers.
    label: SharedString,
    act: OnClick,
}

/// A small label: a float, a pattern, a note, "+3". It can be pressed, or have a button that
/// removes what it stands for.
#[derive(IntoElement)]
pub struct Chip {
    id: ElementId,
    text: SharedString,
    tone: ChipTone,
    icon: Option<&'static str>,
    dot: Option<Hsla>,
    press: Option<Action>,
    remove: Option<Action>,
    removing: bool,
}

impl Chip {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            tone: ChipTone::default(),
            icon: None,
            dot: None,
            press: None,
            remove: None,
            removing: false,
        }
    }

    pub fn tone(mut self, tone: ChipTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    /// A square key in this colour before the words.
    pub fn dot(mut self, color: Hsla) -> Self {
        self.dot = Some(color);
        self
    }

    /// Makes the whole chip a button. `label` is its name for screen readers.
    pub fn on_click(
        mut self,
        label: impl Into<SharedString>,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.press = Some(Action {
            label: label.into(),
            act: Box::new(act),
        });
        self
    }

    /// Adds the button with the cross. A chip that is a button itself does not get one.
    pub fn on_remove(
        mut self,
        label: impl Into<SharedString>,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.remove = Some(Action {
            label: label.into(),
            act: Box::new(act),
        });
        self
    }

    /// While the server is asked, the cross waits.
    pub fn removing(mut self, removing: bool) -> Self {
        self.removing = removing;
        self
    }
}

fn remove_button(remove: Action, removing: bool, color: Hsla, cx: &App) -> Stateful<Div> {
    let Action { label, act } = remove;
    let hover = colors(cx).foreground.opacity(REMOVE_HOVER_SHARE);
    let button = pressable("remove", label.clone(), cx)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(REMOVE_SIDE)
        .ml(px(2.0))
        .mr(px(-4.0))
        .rounded_sm()
        .child(named(&label).child(icon(icons::X, REMOVE_ICON_SIZE, color)));
    if removing {
        return button
            .opacity(REMOVING_OPACITY)
            .tab_stop(false)
            .cursor_default();
    }
    button
        .opacity(REMOVE_OPACITY)
        .hover(|style| style.bg(hover).opacity(1.0))
        .on_click(move |event, window, cx| {
            // The row the chip is in may have a click of its own.
            cx.stop_propagation();
            act(event, window, cx);
        })
}

impl RenderOnce for Chip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = colors(cx);
        let (border, ink) = self.tone.colors(colors);
        let is_button = self.press.is_some();
        let remove = self.remove.filter(|_| !is_button);
        let chip = match self.press {
            Some(Action { label, act }) => pressable(self.id, label, cx)
                .hover(|style| style.bg(colors.muted))
                .on_click(move |event, window, cx| {
                    cx.stop_propagation();
                    act(event, window, cx);
                }),
            None => div().id(self.id),
        };
        chip.flex()
            .min_w(px(0.0))
            .items_center()
            .gap(px(4.0))
            .rounded_sm()
            .border_1()
            .border_color(border)
            .px(px(6.0))
            .py(px(1.0))
            .mono()
            .tabular()
            .text_size(TEXT_SIZE)
            .line_height(LINE)
            .text_color(ink)
            .children(self.icon.map(|drawing| icon(drawing, ICON_SIZE, ink)))
            .children(self.dot.map(|color| {
                let dot = div().flex_none().size(DOT_SIDE);
                dot.rounded(DOT_RADIUS).bg(color)
            }))
            .child(truncated(self.text))
            .children(remove.map(|remove| remove_button(remove, self.removing, ink, cx)))
    }
}

/// A wrapping line of chips, with the same room above it everywhere.
pub fn chip_row(chips: impl IntoIterator<Item = impl IntoElement>) -> Div {
    div()
        .flex()
        .flex_wrap()
        .min_w(px(0.0))
        .mt(px(4.0))
        .items_center()
        .gap(px(4.0))
        .children(chips)
}
