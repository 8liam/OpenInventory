use gpui::{App, SharedString, Window};
use oi_core::items::listed_item::ListedItem;
use oi_core::settings::config::FloatThresholdId;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

/// What a press on something inside an item asks for. The lists open no dialogs and no pages; that
/// is up to the page they are on.
#[derive(Clone, Debug)]
pub enum ItemAction {
    Inspect(Arc<ListedItem>),
    PlayHighlight {
        video_url: SharedString,
        title: SharedString,
    },
    ActivateTerminal(Arc<ListedItem>),
    BrowseOffers,
}

type Act = Rc<dyn Fn(ItemAction, &mut Window, &mut App)>;

/// What an item is drawn with, besides itself.
#[derive(Clone)]
pub struct ItemContext {
    pub currency: SharedString,
    pub threshold: FloatThresholdId,
    /// Off on Storage, where every item is in the same place.
    pub show_location: bool,
    /// By SteamID, while items of several accounts are in one list.
    pub account_names: Option<Rc<HashMap<String, SharedString>>>,
    pub act: Act,
}

impl ItemContext {
    pub fn account_name(&self, item: &ListedItem) -> Option<&SharedString> {
        self.account_names.as_ref()?.get(&item.account_id)
    }
}
