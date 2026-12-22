//! What the page keeps of each unit: its contents, and the editor of its name.

use crate::components::inline_editor::InlineEditor;
use crate::components::unit_card::{NAME_EDITOR, UnitContents};
use crate::state::post_json;
use gpui::{App, Entity, FocusHandle, Subscription, prelude::*};
use oi_core::items::listed_inventory::ListedInventory;
use oi_core::items::listed_item::ListedItem;
use oi_core::storage::config::storage_api;
use oi_core::storage::types::{RenameUnitRequest, StorageUnit};
use std::collections::HashMap;
use std::sync::Arc;

pub struct UnitState {
    pub editor: Entity<InlineEditor>,
    /// The focus of its card.
    pub focus: FocusHandle,
    _watch: Subscription,
}

impl UnitState {
    /// `P` is the page, which draws the editor's button and so has to follow it.
    pub fn new<P: 'static>(
        account_id: &str,
        unit: &StorageUnit,
        cx: &mut gpui::Context<P>,
    ) -> Self {
        let (account_id, id) = (account_id.to_owned(), unit.id.clone());
        let rename = move |name: String, cx: &App| {
            let request = RenameUnitRequest {
                account_id: account_id.clone(),
                id: id.clone(),
                name,
            };
            post_json(storage_api::RENAME_UNIT.to_owned(), &request, cx)
        };
        let name = unit.name.clone().into();
        let editor = cx.new(|cx| InlineEditor::new(NAME_EDITOR, name, rename, cx));
        Self {
            _watch: cx.observe(&editor, |_, _, cx| cx.notify()),
            editor,
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
        }
    }
}

/// The contents by the unit's id. A unit without items is not in it.
pub fn contents(inventory: Option<&ListedInventory>) -> HashMap<String, UnitContents> {
    let mut by_place: HashMap<&str, Vec<Arc<ListedItem>>> = HashMap::new();
    for item in inventory.iter().flat_map(|inventory| &inventory.items) {
        let place = by_place.entry(item.location_id.as_str());
        place.or_default().push(Arc::clone(item));
    }
    let contents = by_place.into_iter();
    contents
        .map(|(place, items)| (place.to_owned(), UnitContents::of(items)))
        .collect()
}
