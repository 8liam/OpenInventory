//! The items of `tools/goldens/items.cases.tsx`, and what the item tests share.

use crate::support::SPACER_ID;
use leptos::prelude::*;
use oi_core::items::listed_item::ListedItem;
use oi_core::items::types::{CharmView, ItemView, StickerView};
use oi_web::router::provide_router;
use serde_json::Value;
use std::sync::Arc;
use web_sys::Element;

const SAMPLES: &str = include_str!("samples.json");

/// The sample item called `name` in `samples.json`.
pub fn view_of(name: &str) -> ItemView {
    let mut samples: Value = serde_json::from_str(SAMPLES).unwrap();
    serde_json::from_value(samples[name].take()).unwrap()
}

pub fn sample(name: &str) -> Arc<ListedItem> {
    listed(view_of(name))
}

pub fn listed(item: ItemView) -> Arc<ListedItem> {
    Arc::new(ListedItem::new(item))
}

pub fn sticker(name: &str, price: Option<f64>) -> StickerView {
    StickerView {
        name: name.to_owned(),
        image_url: None,
        market_hash_name: None,
        price,
    }
}

pub fn charm(name: &str) -> CharmView {
    CharmView {
        name: name.to_owned(),
        image_url: None,
        pattern: None,
        video_url: None,
        market_hash_name: None,
        price: None,
    }
}

/// Its children inside a router, for components with links.
#[component]
pub fn Routed(children: Children) -> impl IntoView {
    provide_router();
    children()
}

/// Pushes whatever is mounted next far below the screen, where lazy images do not load. The
/// recorded DOM has images that are still on their way, and none of the addresses exist.
pub struct OutOfSight(Element);

impl OutOfSight {
    pub fn new() -> Self {
        let spacer = document().create_element("div").unwrap();
        spacer.set_attribute("style", "height: 50000px").unwrap();
        // A failed test leaves its spacer behind, and only one may have the id.
        if let Some(left) = document().get_element_by_id(SPACER_ID) {
            left.remove();
        }
        spacer.set_id(SPACER_ID);
        let body = document().body().unwrap();
        body.prepend_with_node_1(&spacer).unwrap();
        Self(spacer)
    }
}

impl Drop for OutOfSight {
    fn drop(&mut self) {
        self.0.remove();
    }
}
