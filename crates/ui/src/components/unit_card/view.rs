use super::config::{
    BORDER, FULL, ITEMS, MOST_PICTURES, NEARLY_FULL, NEARLY_FULL_AT, PADDING, PENCIL, PENCIL_SIDE,
    PICTURE, RENAME, WARNING_ICON, capacity, rename_label,
};
use super::crate_dots::crate_dots;
use crate::assets::icons;
use crate::components::button::pressable;
use crate::components::icon::icon;
use crate::components::icon_button::IconButton;
use crate::components::inline_editor::InlineEditor;
use crate::components::item_thumb::{ItemThumb, ThumbSize};
use crate::components::panel::card;
use crate::components::skeleton::Skeleton;
use crate::components::text::{named, text, truncated};
use crate::theme::{TypeScale, colors, fonts};
use gpui::{
    App, ClickEvent, Div, Entity, FocusHandle, FontWeight, Pixels, SharedString, Stateful, Toggled,
    Window, div, prelude::*, px,
};
use oi_core::copy::common;
use oi_core::items::listed_item::ListedItem;
use oi_core::storage::config::storage_limits::UNIT_CAPACITY;
use oi_core::storage::types::StorageUnit;
use oi_core::utils::format::{format_integer, format_money};
use oi_core::utils::plural::format_count;
use std::sync::Arc;

/// What is known of the items in a unit, worked out once for each answer of the server.
#[derive(Default)]
pub struct UnitContents {
    pub is_empty: bool,
    pub value: f64,
    /// The most valuable ones that have a picture.
    pictured: Vec<Arc<ListedItem>>,
}

impl UnitContents {
    pub fn of(mut items: Vec<Arc<ListedItem>>) -> Self {
        let value = items.iter().filter_map(|item| item.price).sum();
        let is_empty = items.is_empty();
        let price = |item: &ListedItem| item.price.unwrap_or(0.0);
        // Stable, so equal prices stay in the server's order.
        items.sort_by(|a, b| price(b).total_cmp(&price(a)));
        items.retain(|item| item.image_url.as_ref().is_some_and(|url| !url.is_empty()));
        items.truncate(MOST_PICTURES);
        Self {
            is_empty,
            value,
            pictured: items,
        }
    }
}

/// A unit and how its card is drawn.
pub struct UnitCard<'a> {
    pub unit: &'a StorageUnit,
    pub contents: &'a UnitContents,
    pub currency: &'a str,
    pub width: Pixels,
    pub is_selected: bool,
    pub is_loading: bool,
    /// Changes the name.
    pub editor: &'a Entity<InlineEditor>,
    /// The focus of what selects the unit.
    pub focus: &'a FocusHandle,
}

impl UnitCard<'_> {
    /// The whole card selects the unit. The button that renames it lies above that.
    pub fn element(
        &self,
        on_select: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &App,
    ) -> Stateful<Div> {
        let colors = colors(cx);
        let skeleton = self.is_loading.then(|| Skeleton::of(window, cx));
        let select = pressable("select", self.unit.name.clone(), cx)
            .track_focus(self.focus)
            .aria_toggled(if self.is_selected {
                Toggled::True
            } else {
                Toggled::False
            })
            .absolute()
            .inset_0()
            .rounded(px(7.0))
            // Inside the card, or the edge of the list would cut it off.
            .focus_visible(|style| {
                style
                    .shadow(Vec::new())
                    .border_2()
                    .border_color(colors.accent_ink)
            })
            .on_click(on_select);
        let inside = self.width - (PADDING + BORDER) * 2.0;
        let shown = card(cx)
            .id(SharedString::from(self.unit.id.clone()))
            .relative()
            .flex_none()
            .w(self.width)
            .p(PADDING)
            .border_color(colors.control)
            .hover(|style| style.bg(colors.muted));
        let shown = if self.is_selected {
            shown.border_color(colors.accent_ink).bg(colors.muted)
        } else {
            shown
        };
        shown
            .child(select)
            .child(self.header(skeleton, cx))
            .child(crate_dots(self.unit.item_count, inside, cx).mt(px(12.0)))
            .child(self.footer(skeleton, cx))
    }

    fn header(&self, skeleton: Option<Skeleton>, cx: &App) -> Div {
        let count = format_count(self.unit.item_count as usize, ITEMS);
        let count = text(count)
            .mt(px(2.0))
            .type_xs()
            .text_color(colors(cx).muted_foreground);
        let value = match skeleton {
            Some(skeleton) => skeleton.block(px(64.0), px(19.0)),
            None => {
                let value = if self.unit.loaded {
                    format_money(self.contents.value, self.currency)
                } else {
                    common::EMPTY.to_owned()
                };
                text(value).flex_none().type_body().mono().tabular()
            }
        };
        div()
            .flex()
            .items_start()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .child(self.name(cx))
                    .child(count),
            )
            .child(value)
    }

    fn name(&self, cx: &App) -> Div {
        if self.editor.read(cx).is_open() {
            // Clicks in the field are not for the card.
            return div().occlude().child(self.editor.clone());
        }
        let editor = self.editor.clone();
        let pencil = IconButton {
            label: RENAME.into(),
            drawing: icons::PENCIL,
            icon_size: PENCIL,
            side: PENCIL_SIDE,
            disabled: false,
        };
        let pencil = pencil
            .element("rename", cx)
            .track_focus(self.editor.read(cx).button())
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                editor.update(cx, |editor, cx| editor.open(window, cx));
            });
        let name = truncated(self.unit.name.clone()).font_weight(FontWeight::MEDIUM);
        div()
            .flex()
            .min_w(px(0.0))
            .items_center()
            .gap(px(4.0))
            .child(name)
            // Every card has one, so its name says whose it is.
            .child(named(&rename_label(&self.unit.name).into()).child(pencil))
    }

    fn footer(&self, skeleton: Option<Skeleton>, cx: &App) -> Div {
        let colors = colors(cx);
        let count = self.unit.item_count;
        let number = |count: u32| format_integer(f64::from(count));
        let numbers = text(capacity(&number(count), &number(UNIT_CAPACITY)));
        let line = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.0))
            .type_xs()
            .mono()
            .tabular();
        let line = if count >= UNIT_CAPACITY {
            line.text_color(colors.destructive)
                .child(icon(icons::CIRCLE_X, WARNING_ICON, colors.destructive))
                .child(numbers)
                .child(text(FULL).font_family(fonts::SANS))
        } else if count >= NEARLY_FULL_AT {
            let warning = icon(icons::WARNING, WARNING_ICON, colors.warning);
            let warning = named(&NEARLY_FULL.into())
                .id("nearly-full")
                .role(gpui::Role::Image)
                .aria_label(NEARLY_FULL)
                .child(warning);
            line.text_color(colors.warning)
                .child(warning)
                .child(numbers)
        } else {
            line.child(numbers)
        };
        let pictures = || {
            div()
                .flex()
                .flex_1()
                .min_w(px(0.0))
                .h(px(PICTURE))
                // One row: a picture that does not fit wraps out of sight instead of being cut.
                .flex_wrap()
                .justify_end()
                .gap(px(4.0))
                .overflow_hidden()
        };
        let pictures = match skeleton {
            Some(skeleton) => {
                let shown = (count as usize).min(MOST_PICTURES);
                let blocks = (0..shown).map(|_| skeleton.block(px(PICTURE), px(PICTURE)));
                (shown > 0).then(|| pictures().children(blocks))
            }
            None => (!self.contents.pictured.is_empty()).then(|| {
                pictures().children(self.contents.pictured.iter().map(|item| ItemThumb {
                    url: item.image_url.clone().map(Into::into),
                    rarity: item.rarity_color.clone().map(Into::into),
                    size: ThumbSize::Square(PICTURE),
                }))
            }),
        };
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .mt(px(10.0))
            .child(line)
            .children(pictures)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::test_items::test_item;
    use oi_core::items::types::ItemView;

    #[test]
    fn the_pictures_are_of_the_most_valuable_items_that_have_one() {
        let item = |id: &str, price: Option<f64>, has_picture: bool| {
            Arc::new(ListedItem::new(ItemView {
                price,
                image_url: has_picture.then(|| id.to_owned()),
                ..test_item(id, "Name")
            }))
        };
        let contents = UnitContents::of(vec![
            item("a", None, true),
            item("b", Some(2.0), true),
            item("c", Some(9.0), false),
            item("d", Some(3.0), true),
            item("e", Some(2.0), true),
            item("f", Some(1.0), true),
        ]);
        let shown = contents.pictured.iter().map(|item| item.id.as_str());
        assert_eq!(shown.collect::<String>(), "dbef");
        assert!((contents.value - 17.0).abs() < f64::EPSILON);
        assert!(!contents.is_empty);
        assert!(UnitContents::of(Vec::new()).is_empty);
    }
}
