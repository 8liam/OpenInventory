use super::button::focus_ring;
use super::highlight_disclosure::HighlightDisclosure;
use super::item_action::{ItemAction, ItemContext};
use super::item_attachments::{
    MAX_STICKERS, charm, charm_play_button, note_chip, own_play_button, pictured, sticker,
};
use super::item_highlights::highlight_line;
use super::item_label::{Item, ItemLabel, NameFit};
use super::text::{paragraph, text, truncated};
use crate::platform::local_date_time;
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{AnyElement, App, Div, FontWeight, Pixels, Role, Stateful, Window, div, prelude::*, px};
use oi_core::copy::terminal;
use oi_core::items::listed_item::ListedItem;
use oi_core::items::types::INVENTORY_LOCATION_ID;
use oi_core::utils::format::format_float;
use std::rc::Rc;
use std::sync::Arc;

pub const PICTURE_SIDE: f32 = 48.0;
const ATTACHMENT_SIDE: f32 = 18.0;
const PATTERN: &str = "Pattern";
/// Between the parts of a compact row's detail line.
const SEPARATOR: &str = " · ";
const NARROW_DETAIL_LINES: usize = 2;

impl From<&ListedItem> for Item {
    fn from(item: &ListedItem) -> Self {
        Self {
            name: item.name.clone().into(),
            image_url: item.image_url.clone().map(Into::into),
            rarity: item.rarity_color.clone().map(Into::into),
        }
    }
}

/// An item in a table that has a column for everything else.
pub fn item_cell(item: &Arc<ListedItem>, context: &ItemContext, width: Pixels, cx: &App) -> Div {
    fitted_item_cell(item, context, NameFit::Single, width, cx)
}

/// The same with a name that may take more than one line.
pub fn fitted_item_cell(
    item: &Arc<ListedItem>,
    context: &ItemContext,
    fit: NameFit,
    width: Pixels,
    cx: &App,
) -> Div {
    let highlights = item.highlights(context.threshold);
    let room = width - px(PICTURE_SIDE + ItemLabel::GAP);
    let extras = extras(item, context, cx).map(IntoElement::into_any_element);
    let line = highlight_line(highlights, extras, room);
    let pattern = item
        .pattern
        .map(|pattern| quiet(format!("{PATTERN} #{pattern}"), cx));
    let mut label = label(item, PICTURE_SIDE, fit);
    label
        .below
        .extend(pattern.map(IntoElement::into_any_element));
    label.below.extend(terminal_lines(item, context, cx));
    label.below.extend(line.map(IntoElement::into_any_element));
    label.element(cx)
}

/// An item in a compact table: where it is, its float and its pattern are under its name.
pub fn compact_item_cell(
    item: &Arc<ListedItem>,
    context: &ItemContext,
    window: &Window,
    cx: &App,
) -> Div {
    let is_narrow = !Viewport::of(window).is_small_up();
    let muted = colors(cx).muted_foreground;
    let detail = Some(detail(item, context)).filter(|detail| !detail.is_empty());
    let detail = detail.map(|words| {
        let line = if is_narrow {
            paragraph(words, None)
                .text_ellipsis()
                .line_clamp(NARROW_DETAIL_LINES)
        } else {
            truncated(words)
        };
        line.mt(px(2.0)).type_xs().text_color(muted)
    });
    let account = context.account_name(item).cloned();
    let account = account.map(|name| truncated(name).mt(px(2.0)).type_xs().text_color(muted));
    let highlights = item.highlights(context.threshold);
    let extras = extras(item, context, cx);
    let has_line = extras.is_some() || highlights.tier.is_some() || !highlights.reasons.is_empty();
    let line = has_line.then(|| {
        div()
            .flex()
            .min_w(px(0.0))
            .items_center()
            .overflow_hidden()
            .gap(px(6.0))
            .mt(px(4.0))
            .child(HighlightDisclosure {
                item: Arc::clone(item),
                threshold: context.threshold,
                shows_count: true,
            })
            .children(extras)
    });
    let mut label = label(item, PICTURE_SIDE, NameFit::Double).compact_on_narrow(window);
    let lines = detail.into_iter().chain(account);
    label.below.extend(lines.map(IntoElement::into_any_element));
    label.below.extend(terminal_lines(item, context, cx));
    label.below.extend(line.map(IntoElement::into_any_element));
    label.element(cx)
}

fn label(item: &ListedItem, side: f32, fit: NameFit) -> ItemLabel {
    ItemLabel {
        custom_name: item.custom_name.clone().map(Into::into),
        ..ItemLabel::new(Item::from(item), side, fit)
    }
}

fn detail(item: &ListedItem, context: &ItemContext) -> String {
    let location = context.show_location.then(|| item.location_name.clone());
    let float = item.wear.map(format_float);
    let pattern = item.pattern.map(|pattern| format!("{PATTERN} #{pattern}"));
    let parts = [location, float, pattern].into_iter().flatten();
    let parts: Vec<_> = parts.filter(|part| !part.is_empty()).collect();
    parts.join(SEPARATOR)
}

fn quiet(words: String, cx: &App) -> Div {
    truncated(words)
        .mt(px(2.0))
        .type_xs()
        .text_color(colors(cx).muted_foreground)
}

/// The reel, the note, the stickers and the charms with their own reels on one line, or `None` without any.
fn extras(item: &ListedItem, context: &ItemContext, cx: &App) -> Option<Div> {
    let stickers: Vec<_> = pictured(&item.stickers)
        .take(MAX_STICKERS)
        .enumerate()
        .map(|(index, one)| sticker(index, one, ATTACHMENT_SIDE, &context.currency))
        .collect();
    let charms = item.charms.iter().enumerate();
    let charms: Vec<_> = charms
        .map(|(index, one)| {
            // Whatever does not fit is cut off at the end of the line. Nothing gets narrower.
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(2.0))
                .ml(px(4.0))
                .child(charm(index, one, ATTACHMENT_SIDE, &context.currency, cx))
                .children(charm_play_button(index, one, context))
        })
        .collect();
    let play = own_play_button(item, context);
    let note = item.note.as_ref().map(|note| note_chip(note));
    let has_attachments = !stickers.is_empty() || !charms.is_empty();
    if !has_attachments && play.is_none() && note.is_none() {
        return None;
    }
    let row = || div().flex().min_w(px(0.0)).items_center().overflow_hidden();
    let attachments =
        has_attachments.then(|| row().gap(px(2.0)).children(stickers).children(charms));
    Some(
        row()
            .gap(px(6.0))
            .children(play)
            .children(note)
            .children(attachments),
    )
}

/// Whether a Terminal is sealed or running out, and what can be done with it from here.
fn terminal_lines(item: &Arc<ListedItem>, context: &ItemContext, cx: &App) -> Vec<AnyElement> {
    let Some(state) = &item.terminal else {
        return Vec::new();
    };
    let name = if state.is_active {
        terminal::ACTIVE
    } else {
        terminal::SEALED
    };
    let words = match state.expires_at {
        Some(at) => format!(
            "{name}{SEPARATOR}{} {}",
            terminal::EXPIRES,
            local_date_time(at, cx)
        ),
        None => name.to_owned(),
    };
    let mut lines = vec![quiet(words, cx).into_any_element()];
    if item.location_id == INVENTORY_LOCATION_ID {
        let link = if state.is_active {
            let color = colors(cx).muted_foreground;
            let link = link(
                terminal::VIEW_OFFER,
                Role::Link,
                ItemAction::BrowseOffers,
                context,
                cx,
            );
            link.text_color(color)
        } else {
            let action = ItemAction::ActivateTerminal(Arc::clone(item));
            link(terminal::ACTIVATE, Role::Button, action, context, cx)
                .font_weight(FontWeight::MEDIUM)
                .underline()
        };
        lines.push(div().flex().child(link).into_any_element());
    }
    lines
}

fn link(
    words: &'static str,
    role: Role,
    action: ItemAction,
    context: &ItemContext,
    cx: &App,
) -> Stateful<Div> {
    let act = Rc::clone(&context.act);
    let link = div()
        .id(words)
        .role(role)
        .aria_label(words)
        .tab_index(0)
        .cursor_pointer()
        .rounded_sm()
        .text_size(px(11.0))
        .child(text(words))
        .on_click(move |_, window, cx| {
            // The row has a click of its own.
            cx.stop_propagation();
            act(action.clone(), window, cx);
        });
    focus_ring(link, colors(cx))
}
