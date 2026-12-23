//! What is on an item: stickers, charms, their highlight reels, and the user's note.

use super::attachment_image::AttachmentImage;
use super::chip::Chip;
use super::item_action::{ItemAction, ItemContext};
use super::text::text;
use super::tooltip::Tooltip;
use crate::assets::icons;
use crate::theme::{TypeScale, colors};
use gpui::{App, Div, Role, SharedString, Stateful, div, prelude::*, px};
use oi_core::copy::highlight::PLAY;
use oi_core::items::tooltips::{charm_tooltip_detail, sticker_tooltip_detail};
use oi_core::items::types::{CharmView, ItemView, StickerView};
use std::rc::Rc;

pub const MAX_STICKERS: usize = 5;
const NOTE_PREFIX: &str = "Note:";

/// The stickers that can be shown. One without a picture is only a name, which the item's panel
/// has.
pub fn pictured(stickers: &[StickerView]) -> impl Iterator<Item = (&StickerView, &String)> {
    let stickers = stickers.iter();
    stickers.filter_map(|sticker| Some((sticker, sticker.image_url.as_ref()?)))
}

pub fn sticker(
    index: usize,
    (sticker, url): (&StickerView, &String),
    side: f32,
    currency: &str,
) -> impl IntoElement + use<> {
    let detail = sticker_tooltip_detail(sticker.price, Some(currency));
    let picture = AttachmentImage {
        url: url.clone().into(),
        name: sticker.name.clone().into(),
        side,
    };
    let tooltip = Tooltip::new(("sticker", index), sticker.name.clone()).image(url.clone());
    let tooltip = match detail {
        Some(detail) => tooltip.detail(detail),
        None => tooltip,
    };
    tooltip.child(picture)
}

/// A charm's picture, or its name as a chip without one, and its pattern.
pub fn charm(index: usize, charm: &CharmView, side: f32, currency: &str, cx: &App) -> Div {
    let picture = match &charm.image_url {
        Some(url) => AttachmentImage {
            url: url.clone().into(),
            name: charm.name.clone().into(),
            side,
        }
        .into_any_element(),
        None => Chip::new("name", charm.name.clone()).into_any_element(),
    };
    let mut tooltip = Tooltip::new(("charm", index), charm.name.clone());
    if let Some(url) = &charm.image_url {
        tooltip = tooltip.image(url.clone());
    }
    if let Some(detail) = charm_tooltip_detail(charm, Some(currency)) {
        tooltip = tooltip.detail(detail);
    }
    let pattern = charm.pattern.map(|pattern| text(format!("#{pattern}")));
    let content = div()
        .flex()
        .items_center()
        .gap(px(2.0))
        .child(picture)
        .children(pattern);
    div()
        .flex_none()
        .text_size(px(11.0))
        .tabular()
        .text_color(colors(cx).muted_foreground)
        .child(tooltip.child(content))
}

/// Plays the highlight reel of a souvenir charm.
fn play_button(index: usize, video_url: &str, title: &str, context: &ItemContext) -> Chip {
    let act = Rc::clone(&context.act);
    let title = SharedString::from(title.to_owned());
    let label = format!("{PLAY}: {title}");
    let action = ItemAction::PlayHighlight {
        video_url: video_url.to_owned().into(),
        title,
    };
    Chip::new(("play", index), PLAY)
        .icon(icons::PLAY)
        .on_click(label, move |_, window, cx| act(action.clone(), window, cx))
}

/// The button of the item's own reel.
pub fn own_play_button(item: &ItemView, context: &ItemContext) -> Option<Chip> {
    let video = item.video_url.as_ref()?;
    Some(play_button(0, video, &item.name, context))
}

/// The button of the reel of the charm at `index`.
pub fn charm_play_button(index: usize, charm: &CharmView, context: &ItemContext) -> Option<Chip> {
    let video = charm.video_url.as_ref()?;
    // The item's own comes first.
    Some(play_button(index + 1, video, &charm.name, context))
}

/// A button for every reel: the item's own, and those of its charms.
pub fn play_buttons(item: &ItemView, context: &ItemContext) -> Vec<Chip> {
    let charms = item.charms.iter().enumerate();
    let charms = charms.filter_map(|(index, charm)| charm_play_button(index, charm, context));
    own_play_button(item, context)
        .into_iter()
        .chain(charms)
        .collect()
}

/// A note as HTML shows it, where the end of a line is a space.
pub fn on_one_line(note: &str) -> String {
    note.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn note_chip(note: &str) -> Stateful<Div> {
    div()
        .id("note")
        .role(Role::Label)
        .aria_label(format!("{NOTE_PREFIX} {note}"))
        .min_w(px(0.0))
        .child(Chip::new("words", on_one_line(note)).icon(icons::NOTE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_of_several_lines_is_shown_on_one() {
        let note = "Bought in 2019.\n\nAsking  price is firm.\n";
        assert_eq!(on_one_line(note), "Bought in 2019. Asking price is firm.");
    }
}
