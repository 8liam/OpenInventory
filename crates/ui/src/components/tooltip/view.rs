use super::config::{
    DETAIL_SIZE, GAP, IMAGE_SIDE, KIND_SIZE, KIND_TRACKING, MAX_WIDTH, MIN_ROOM_ABOVE,
    NAME_SEPARATOR, PRIORITY, TITLE_SIZE, WINDOW_MARGIN,
};
use super::state::TooltipState;
use crate::components::button::focus_ring;
use crate::components::item_thumb::picture;
use crate::components::spaced_text::spaced;
use crate::components::text::paragraph;
use crate::theme::{TypeScale, colors, fonts};
use gpui::{
    Anchor, AnyElement, App, Bounds, Deferred, Div, ElementId, FontWeight, IntoElement, Pixels,
    Role, SharedString, Stateful, Window, anchored, canvas, deferred, div, point, prelude::*, px,
    size,
};
use std::rc::Rc;

/// "Sticker | Natus Vincere | Katowice 2014" becomes the kind "Sticker" and the rest as the title.
/// A name without a type is all title.
fn split_name(name: &str) -> (Option<&str>, &str) {
    match name.split_once(NAME_SEPARATOR) {
        Some((kind, title)) if !kind.is_empty() => (Some(kind), title),
        _ => (None, name),
    }
}

/// Names what it is around, for the pointer after a moment and for the keyboard at once:
/// `Tooltip::new(id, "Sticker | Crown").child(picture)`.
#[derive(IntoElement)]
pub struct Tooltip {
    id: ElementId,
    name: SharedString,
    image: Option<SharedString>,
    detail: Option<SharedString>,
    child: Option<AnyElement>,
}

impl Tooltip {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            image: None,
            detail: None,
            child: None,
        }
    }

    /// The address of a picture beside the words.
    pub fn image(mut self, url: impl Into<SharedString>) -> Self {
        self.image = Some(url.into());
        self
    }

    /// A quiet line under the name.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }

    fn bubble(&self, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let image = self.image.clone().filter(|url| !url.is_empty());
        let side = size(px(IMAGE_SIDE), px(IMAGE_SIDE));
        let image = image.map(|url| picture(url, side, side, window, cx));
        let colors = colors(cx);
        let (kind, title) = split_name(&self.name);
        let kind = kind.map(|kind| {
            spaced(kind.to_uppercase(), KIND_TRACKING)
                .text_size(KIND_SIZE)
                .line_height(px(15.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(colors.muted_foreground)
        });
        let title = paragraph(title.to_owned(), None)
            .text_size(TITLE_SIZE)
            .line_height(px(19.0))
            .font_weight(FontWeight::MEDIUM);
        let detail = self.detail.clone().map(|detail| {
            paragraph(detail, None)
                .mt(px(2.0))
                .mono()
                .tabular()
                .text_size(DETAIL_SIZE)
                .line_height(px(16.0))
                .text_color(colors.muted_foreground)
        });
        let words = div().min_w(px(0.0)).children(kind).child(title);
        div()
            .id("tooltip")
            .role(Role::Tooltip)
            .aria_label(self.name.clone())
            .flex()
            .items_center()
            .gap(px(12.0))
            .max_w(MAX_WIDTH)
            .rounded_md()
            .border_1()
            .border_color(colors.border_strong)
            .bg(colors.card)
            .px(px(10.0))
            .py(px(8.0))
            // The trigger can be inside something with a style of its own.
            .font_family(fonts::SANS)
            .text_color(colors.foreground)
            .children(image)
            .child(words.children(detail))
    }
}

/// Above the middle of the trigger, or below it when that is too close to the window's edge.
fn beside(trigger: Bounds<Pixels>, bubble: impl IntoElement) -> Deferred {
    let place = anchored().snap_to_window_with_margin(WINDOW_MARGIN);
    let place = if trigger.top() < MIN_ROOM_ABOVE {
        place
            .anchor(Anchor::TopCenter)
            .attach(trigger, Anchor::BottomCenter)
            .offset(point(px(0.0), GAP))
    } else {
        place
            .anchor(Anchor::BottomCenter)
            .attach(trigger, Anchor::TopCenter)
            .offset(point(px(0.0), -GAP))
    };
    deferred(place.child(bubble)).with_priority(PRIORITY)
}

impl RenderOnce for Tooltip {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, TooltipState::new);
        let (focus, place, is_open) = {
            let state = state.read(cx);
            (
                state.trigger.clone(),
                Rc::clone(&state.place),
                state.is_open(),
            )
        };
        let bubble = is_open.then(|| beside(place.get(), self.bubble(window, cx)));
        let moved = state.clone();
        let measure = canvas(
            move |bounds, _, cx| {
                // What is under it scrolled away, or was laid out again.
                let is_elsewhere = place.replace(bounds) != bounds;
                if is_open && is_elsewhere {
                    cx.defer(move |cx| moved.update(cx, |state, cx| state.hide(cx)));
                }
            },
            |_, (), _, _| {},
        );
        let trigger = div()
            .id(self.id.clone())
            .role(Role::Group)
            .aria_label(self.name.clone())
            .when_some(self.detail.clone(), |trigger, detail| {
                trigger.aria_description(detail)
            })
            .track_focus(&focus)
            .on_hover(move |inside, _, cx| {
                state.update(cx, |state, cx| state.on_pointer(*inside, cx))
            })
            .relative()
            .flex()
            .flex_none()
            .rounded_sm()
            .child(measure.absolute().size_full())
            .children(self.child.take())
            .children(bubble);
        focus_ring(trigger, colors(cx))
    }
}

#[cfg(test)]
mod tests {
    use super::split_name;

    #[test]
    fn a_name_is_split_at_its_first_bar() {
        assert_eq!(
            split_name("Sticker | Natus Vincere | Katowice 2014"),
            (Some("Sticker"), "Natus Vincere | Katowice 2014")
        );
        assert_eq!(split_name("Plain"), (None, "Plain"));
        assert_eq!(split_name(" | Odd"), (None, " | Odd"));
    }
}
