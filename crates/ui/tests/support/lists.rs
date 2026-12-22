//! The item lists at the place they have in a page, for the tests and for pictures of them.

use super::Stage;
use gpui::{
    Context, Edges, Entity, IntoElement, Pixels, Render, SharedString, Subscription, Window, div,
    prelude::*, px,
};
use oi_core::accounts::account_names::account_name;
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::items::item_sort_config::DEFAULT_ITEM_SORT;
use oi_core::items::listed_inventory::ListedInventory;
use oi_core::items::listed_item::ListedItem;
use oi_core::items::types::ItemView;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::settings::config::DEFAULT_FLOAT_THRESHOLD;
use oi_core::settings::types::Settings;
use oi_core::storage::config::storage_api::ITEMS;
use oi_core::storage::types::{AccountState, StorageUnit};
use oi_ui::components::item_action::ItemAction;
use oi_ui::components::item_collection::{ItemCollection, ItemFilter, ItemsLook};
use oi_ui::components::transfer_bar::{Move, TransferBar, TransferBarEvent};
use oi_ui::viewport::Viewport;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

/// The ids of the items on screen that a test can tell apart: `Skin 00012` is number 12.
const DIGITS: usize = 5;

pub fn skin(number: usize) -> String {
    format!("Skin {number:0DIGITS$}")
}

/// Items called after their number, which is their price too.
#[expect(clippy::cast_precision_loss, reason = "a few thousand")]
pub fn numbered(count: usize) -> Vec<Arc<ListedItem>> {
    let item = |number: usize| ItemView {
        price: Some(number as f64),
        wear: Some(0.2 + 0.7 * number as f64 / count as f64),
        category: if number.is_multiple_of(2) {
            "Rifles"
        } else {
            "Pistols"
        }
        .to_owned(),
        ..super::test_items::test_item(&number.to_string(), &format!("AK-47 | {}", skin(number)))
    };
    (0..count)
        .map(|number| Arc::new(ListedItem::new(item(number))))
        .collect()
}

/// A page with nothing but the bar and the list.
pub struct Lists {
    pub collection: Entity<ItemCollection>,
    pub bar: Entity<TransferBar>,
    pub units: Vec<StorageUnit>,
    pub account_name: Option<SharedString>,
    /// Around the two.
    pub margin: Edges<Pixels>,
    /// What the parts told the page, in order.
    pub log: Vec<String>,
    _watches: [Subscription; 3],
}

pub fn look() -> ItemsLook {
    ItemsLook {
        currency: "USD".into(),
        threshold: DEFAULT_FLOAT_THRESHOLD,
        show_location: true,
        account_names: None,
        account_texts: Rc::new(HashMap::new()),
    }
}

impl Lists {
    pub fn new(items: &[Arc<ListedItem>], view: ItemViewMode, cx: &mut Context<Self>) -> Self {
        let collection = cx.new(|cx| {
            let mut collection = ItemCollection::new(look(), view, DEFAULT_ITEM_SORT, cx);
            collection.set_items(items, cx);
            collection
        });
        let bar = cx.new(TransferBar::new);
        let watches = [
            cx.observe(&collection, |this, collection, cx| {
                let now = Move {
                    selected: collection.read(cx).selected().to_vec(),
                    units: this.units.clone(),
                    account_name: this.account_name.clone(),
                    busy: false,
                };
                this.bar.update(cx, |bar, cx| bar.set(now, cx));
            }),
            cx.subscribe(&collection, |this, _, action, _| {
                this.log.push(match action {
                    ItemAction::Inspect(item) => format!("inspect {}", item.id),
                    ItemAction::PlayHighlight { title, .. } => format!("play {title}"),
                    ItemAction::ActivateTerminal(item) => format!("activate {}", item.id),
                    ItemAction::BrowseOffers => "offers".to_owned(),
                });
            }),
            cx.subscribe(&bar, |this, _, event, cx| match event {
                TransferBarEvent::Clear => {
                    this.collection
                        .update(cx, |collection, cx| collection.clear_selection(cx));
                }
                TransferBarEvent::Move(request) => {
                    let ids = request.item_ids.join(",");
                    this.log.push(format!(
                        "move {ids} from {} to {}",
                        request.from, request.to
                    ));
                }
            }),
        ];
        Self {
            collection,
            bar,
            units: Vec::new(),
            account_name: None,
            margin: Edges::all(px(16.0)),
            log: Vec::new(),
            _watches: watches,
        }
    }
}

impl Stage<Lists> {
    /// Shows what an account of the fixture has, or what all of them have.
    pub fn show_account(&mut self, account: &str) {
        let accounts = self.host.settled_state().accounts;
        let path = format!(
            "{ITEMS}?{}&account={account}",
            Settings::default().price_query()
        );
        let inventory: ListedInventory = self.host.fetch(&path);
        let name = |account: &AccountState| {
            let name = account_name(account).to_owned();
            (account.account.steam_id.clone(), SharedString::from(name))
        };
        let is_all = account == ALL_ACCOUNTS;
        self.update(|lists, _, cx| {
            let shown = accounts.iter().find(|one| one.account.steam_id == account);
            if let Some(shown) = shown {
                lists.units.clone_from(&shown.snapshot.units);
                lists.account_name = Some(name(shown).1);
            }
            let look = ItemsLook {
                account_names: is_all.then(|| Rc::new(accounts.iter().map(name).collect())),
                ..look()
            };
            lists.collection.update(cx, |collection, cx| {
                collection.set_look(look, cx);
                collection.set_items(&inventory.items, cx);
            });
        });
    }

    pub fn collection<R>(
        &mut self,
        act: impl FnOnce(&mut ItemCollection, &mut Context<ItemCollection>) -> R,
    ) -> R {
        self.update(|lists, _, cx| lists.collection.update(cx, act))
    }

    pub fn filter(&mut self, change: impl FnOnce(&mut ItemFilter)) {
        let mut filter = ItemFilter::default();
        change(&mut filter);
        self.collection(|collection, cx| collection.set_filter(filter, cx));
    }

    /// The ids of what is ticked.
    pub fn selected(&mut self) -> String {
        let ids = self.collection(|collection, _| {
            let selected = collection.selected().iter();
            selected.map(|item| item.id.clone()).collect::<Vec<_>>()
        });
        ids.join(",")
    }

    pub fn log(&mut self) -> Vec<String> {
        self.update(|lists, _, _| std::mem::take(&mut lists.log))
    }
}

impl Render for Lists {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let gap = if Viewport::of(window).is_medium_up() {
            20.0
        } else {
            16.0
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(gap))
            .pt(self.margin.top)
            .pr(self.margin.right)
            .pb(self.margin.bottom)
            .pl(self.margin.left)
            .child(self.bar.clone())
            .child(self.collection.clone())
    }
}
