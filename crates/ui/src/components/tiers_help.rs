use super::button::button;
use super::icon::icon;
use super::popover::{self, WINDOW_MARGIN};
use super::text::{named, paragraph, text};
use crate::assets::icons;
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{
    App, Bounds, Context, Div, FocusHandle, FontWeight, IntoElement, Pixels, Role, SharedString,
    Stateful, Subscription, Window, canvas, div, prelude::*, px,
};
use oi_core::copy::items::tiers_help::{INTRO, POINTS, SIGNALS, TITLE, TRIGGER};
use std::cell::Cell;
use std::rc::Rc;

const ICON_SIZE: f32 = 14.0;
const WIDTH: Pixels = px(304.0);
/// The panel's height at most, as a part of the window's.
const MAX_HEIGHT_SHARE: f32 = 0.7;
/// The button in a narrow window, where a finger may press it.
const NARROW_SIDE: Pixels = px(36.0);
const CLOSE_KEY: &str = "escape";
const BULLET: &str = "\u{2022}";
const BULLET_WIDTH: Pixels = px(16.0);

/// A button that explains highlights and pattern tiers. The panel is only words, so the keyboard
/// stays on the button.
#[derive(IntoElement)]
pub struct TiersHelp;

struct Help {
    trigger: FocusHandle,
    /// Where the button was last drawn.
    place: Rc<Cell<Bounds<Pixels>>>,
    /// While the panel is open it listens for Escape, wherever the focus is.
    open: Option<Subscription>,
    _resize: Subscription,
}

impl Help {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            trigger: cx.focus_handle().tab_index(0).tab_stop(true),
            place: Rc::default(),
            open: None,
            _resize: cx.observe_window_bounds(window, |this, _, cx| this.close(cx)),
        }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.open = None;
        cx.notify();
    }

    fn toggle(&mut self, cx: &mut Context<Self>) {
        if self.open.is_some() {
            return self.close(cx);
        }
        self.open = Some(cx.observe_keystrokes(|this, event, window, cx| {
            if event.keystroke.key == CLOSE_KEY {
                window.focus(&this.trigger, cx);
                this.close(cx);
            }
        }));
        cx.notify();
    }
}

fn panel(window: &Window, cx: &App) -> Stateful<Div> {
    let colors = colors(cx);
    let viewport = window.viewport_size();
    let title = text(TITLE).type_sm().font_weight(FontWeight::MEDIUM);
    let quiet = || {
        div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .mt(px(8.0))
            .text_color(colors.muted_foreground)
    };
    let signals = SIGNALS.iter().map(|signal| {
        let words = SharedString::from(format!("{}: {}", signal.label, signal.text));
        let strong = gpui::HighlightStyle {
            color: Some(colors.foreground),
            font_weight: Some(FontWeight::MEDIUM),
            ..gpui::HighlightStyle::default()
        };
        // The colon belongs to the label.
        let label = 0..signal.label.len() + 1;
        let styled = gpui::StyledText::new(words.clone()).with_highlights([(label, strong)]);
        named(&words).child(styled)
    });
    let points = POINTS.iter().map(|point| {
        let bullet = div().flex_none().w(BULLET_WIDTH).child(BULLET);
        let words = paragraph(*point, None).min_w(px(0.0));
        div().flex().child(bullet).child(words)
    });
    div()
        .id("panel")
        .role(Role::Region)
        .aria_label(TITLE)
        .occlude()
        .w(WIDTH.min(viewport.width - WINDOW_MARGIN * 2.0))
        .max_h(viewport.height * MAX_HEIGHT_SHARE)
        .overflow_y_scroll()
        .rounded_md()
        .border_1()
        .border_color(colors.border_strong)
        .bg(colors.card)
        .p(px(12.0))
        .type_xs()
        .text_color(colors.foreground)
        .whitespace_normal()
        .child(title)
        .child(
            paragraph(INTRO, None)
                .mt(px(4.0))
                .text_color(colors.muted_foreground),
        )
        .child(quiet().children(signals))
        .child(quiet().children(points))
}

impl RenderOnce for TiersHelp {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state("tiers-help", cx, Help::new);
        let help = state.read(cx);
        let (is_open, place) = (help.open.is_some(), Rc::clone(&help.place));
        let trigger = help.trigger.clone();
        let colors = colors(cx);
        let press = state.clone();
        let button = button("trigger", TRIGGER, false, cx)
            .track_focus(&trigger)
            .aria_expanded(is_open)
            .px(px(8.0))
            .when(!Viewport::of(window).is_small_up(), |button| {
                button.size(NARROW_SIDE)
            })
            .when(is_open, |button| button.bg(colors.muted))
            .child(named(&TRIGGER.into()).child(icon(
                icons::CIRCLE_HELP,
                ICON_SIZE,
                colors.foreground,
            )))
            .on_click(move |_, _, cx| press.update(cx, Help::toggle));
        let trigger = place.get();
        let panel = is_open.then(|| {
            let panel = panel(window, cx).on_mouse_down_out(move |event, _, cx| {
                // A press on the button closes the panel by itself.
                if !trigger.contains(&event.position) {
                    state.update(cx, Help::close);
                }
            });
            popover::below(trigger.size, panel)
        });
        let measure = canvas(move |bounds, _, _| place.set(bounds), |_, (), _, _| {});
        div()
            .relative()
            .flex_none()
            .child(measure.absolute().size_full())
            .child(button)
            .children(panel.map(|panel| div().absolute().top_0().left_0().child(panel)))
    }
}
