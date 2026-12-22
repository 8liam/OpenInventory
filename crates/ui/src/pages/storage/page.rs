use super::contents::CONTENTS_GAP;
use super::header::Reload;
use super::units::{UnitState, contents};
use crate::components::item_collection::{ItemCollection, ItemFilter, Place};
use crate::components::load_error::load_error;
use crate::components::organiser_panel::{Organised, OrganiserPanel};
use crate::components::page_header::{page_header, page_title};
use crate::components::text::paragraph;
use crate::components::transfer_bar::{self, TransferBar};
use crate::components::unit_card::UnitContents;
use crate::pages::item_list::{act, look, sync_bar};
use crate::state::{AppState, Remote, RemoteData};
use crate::theme::colors;
use crate::viewport::Viewport;
use gpui::{
    AnyElement, App, Context, Entity, IntoElement, Render, ScrollHandle, Subscription, Window, div,
    prelude::*, px,
};
use oi_core::copy::storage::{DESCRIPTION, NO_UNITS, TITLE};
use oi_core::items::listed_inventory::ListedInventory;
use oi_core::storage::config::storage_api;
use oi_core::storage::types::{AccountState, StorageUnit, TransferState};
use std::collections::HashMap;
use std::rc::Rc;

/// The shell opens this page for one account only, and makes another one for another account.
pub struct StoragePage {
    pub(super) app: Entity<AppState>,
    remote: Entity<Remote<ListedInventory>>,
    /// What is on screen; `None` while it loads or after it failed.
    pub(super) inventory: Option<Rc<ListedInventory>>,
    /// The revision of the app's state when that came in.
    pub(super) arrived_at: u64,
    pub(super) contents: HashMap<String, UnitContents>,
    pub(super) units: HashMap<String, UnitState>,
    /// The unit the user chose. It may be gone since.
    chosen: Option<String>,
    pub(super) collection: Entity<ItemCollection>,
    pub(super) bar: Entity<TransferBar>,
    pub(super) scroll: ScrollHandle,
    pub(super) reload: Reload,
    /// Takes the place of the units while it is open.
    pub(super) organiser: Option<Entity<OrganiserPanel>>,
    _watches: [Subscription; 5],
}

impl StoragePage {
    pub fn new(app: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let remote = cx.new(|cx| Remote::new(app.clone(), cx));
        let state = app.read(cx);
        let shown = look(state, state.currency().into(), false);
        let (view, sort) = (state.item_view(), state.settings().default_sort);
        let collection = cx.new(|cx| ItemCollection::new(shown, view, sort, cx));
        let bar = cx.new(|cx| TransferBar::new(cx).in_gap(CONTENTS_GAP));
        let watches = [
            cx.observe(&app, |this, _, cx| {
                this.sync(cx);
                cx.notify();
            }),
            cx.observe(&remote, |this, _, cx| this.sync_items(cx)),
            cx.observe(&collection, |this, collection, cx| {
                sync_bar(&this.app, &collection, &this.bar, cx);
                cx.notify();
            }),
            cx.subscribe_in(
                &collection,
                window,
                |this, collection, action, window, cx| {
                    let currency = this.app.read(cx).currency().into();
                    act(action, &this.app, collection, currency, window, cx);
                },
            ),
            transfer_bar::connect(&app, &collection, &bar, window, cx),
        ];
        let mut page = Self {
            app,
            remote,
            inventory: None,
            arrived_at: 0,
            contents: HashMap::new(),
            units: HashMap::new(),
            chosen: None,
            collection,
            bar,
            scroll: ScrollHandle::new(),
            reload: Reload::new(cx),
            organiser: None,
            _watches: watches,
        };
        page.sync(cx);
        page.sync_items(cx);
        page
    }

    pub(super) fn account(&self, cx: &App) -> Option<AccountState> {
        let account = self.app.read(cx).scoped_accounts().into_iter().next();
        account.cloned()
    }

    pub(super) fn has_units(&self, cx: &App) -> bool {
        let accounts = self.app.read(cx).scoped_accounts();
        accounts
            .iter()
            .any(|account| !account.snapshot.units.is_empty())
    }

    /// The chosen unit, or the first one.
    pub(super) fn selected_unit<'a>(&self, units: &'a [StorageUnit]) -> Option<&'a StorageUnit> {
        let chosen = units
            .iter()
            .find(|unit| self.chosen.as_ref() == Some(&unit.id));
        chosen.or(units.first())
    }

    pub(super) fn select(&mut self, unit_id: &str, cx: &mut Context<Self>) {
        self.chosen = Some(unit_id.to_owned());
        self.collection.update(cx, ItemCollection::clear_selection);
        self.show_unit(cx);
        cx.notify();
    }

    /// Shows the items of the selected unit.
    fn show_unit(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.account(cx) else {
            return;
        };
        // Without a unit there is nothing to show, and no place has an empty id.
        let unit = self.selected_unit(&account.snapshot.units);
        let filter = ItemFilter {
            place: Some(Place {
                account_id: account.account.steam_id.clone(),
                location_id: unit.map(|unit| unit.id.clone()).unwrap_or_default(),
            }),
            ..ItemFilter::default()
        };
        self.collection
            .update(cx, |collection, cx| collection.set_filter(filter, cx));
    }

    /// Follows the settings and the account.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let app = self.app.read(cx);
        let query = app.settings().price_query();
        let path = app.scoped_path(&format!("{}?{query}", storage_api::ITEMS));
        let (revision, view) = (app.revision(), app.item_view());
        let look = look(app, app.currency().into(), false);
        self.remote
            .update(cx, |remote, cx| remote.sync(path, revision, cx));
        self.collection.update(cx, |collection, cx| {
            collection.set_look(look, cx);
            collection.set_view(view, cx);
        });
        self.sync_units(cx);
        self.show_unit(cx);
        sync_bar(&self.app, &self.collection, &self.bar, cx);
        self.sync_organiser(cx);
    }

    fn sync_units(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.account(cx) else {
            return;
        };
        let units = &account.snapshot.units;
        self.units
            .retain(|id, _| units.iter().any(|unit| unit.id == *id));
        for unit in units {
            if let Some(state) = self.units.get(&unit.id) {
                state
                    .editor
                    .update(cx, |editor, _| editor.set_saved(unit.name.clone().into()));
            } else {
                let state = UnitState::new(&account.account.steam_id, unit, cx);
                self.units.insert(unit.id.clone(), state);
            }
        }
    }

    /// Takes over what was loaded.
    fn sync_items(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let inventory = match self.remote.read(cx).data(cx) {
            RemoteData::Ready(inventory) => Some(inventory),
            RemoteData::Loading | RemoteData::Error { .. } => None,
        };
        let is_same = match (&self.inventory, &inventory) {
            (Some(before), Some(now)) => Rc::ptr_eq(before, now),
            (None, None) => true,
            _ => false,
        };
        if is_same {
            return;
        }
        self.inventory = inventory;
        self.arrived_at = self.app.read(cx).revision();
        let inventory = self.inventory.as_deref();
        self.contents = contents(inventory);
        let items = inventory.map_or(&[][..], |inventory| &inventory.items);
        self.collection
            .update(cx, |collection, cx| collection.set_items(items, cx));
        self.sync_organiser(cx);
    }

    /// What the rules work on now.
    fn organised(&self, cx: &App) -> Option<Organised> {
        let account = self.account(cx)?;
        let name = self.app.read(cx).single_account_label();
        Some(Organised {
            account_id: account.account.steam_id,
            account_name: name,
            busy: matches!(account.snapshot.transfer, TransferState::Running { .. }),
            units: account.snapshot.units,
            inventory: self.inventory.clone(),
        })
    }

    fn sync_organiser(&self, cx: &mut Context<Self>) {
        if let (Some(organiser), Some(now)) = (&self.organiser, self.organised(cx)) {
            organiser.update(cx, |organiser, cx| organiser.set(now, cx));
        }
    }

    pub(super) fn toggle_organiser(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.organiser = match self.organiser {
            Some(_) => None,
            None => self
                .organised(cx)
                .map(|now| cx.new(|cx| OrganiserPanel::new(now, window, cx))),
        };
        cx.notify();
    }

    fn body(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if let RemoteData::Error { message, retrying } = self.remote.read(cx).data(cx) {
            let retry = cx.listener(|this, _, _, cx| {
                this.remote.update(cx, Remote::retry);
            });
            return load_error(message, retrying, retry, cx).into_any_element();
        }
        let account = self.account(cx);
        let account = account.filter(|account| !account.snapshot.units.is_empty());
        let Some(account) = account else {
            return paragraph(NO_UNITS, None)
                .text_color(colors(cx).muted_foreground)
                .into_any_element();
        };
        match &self.organiser {
            Some(organiser) => organiser.clone().into_any_element(),
            None => self.split(&account, window, cx).into_any_element(),
        }
    }
}

impl Render for StoragePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let gap = if Viewport::of(window).is_medium_up() {
            20.0
        } else {
            16.0
        };
        let title = page_title(TITLE, self.app.read(cx).single_account_label(), cx);
        let actions = self.actions(cx);
        let header = page_header(title, DESCRIPTION.to_owned(), actions, window, cx);
        div()
            .flex()
            .flex_1()
            .min_h(px(0.0))
            .flex_col()
            .gap(px(gap))
            .child(header)
            .children(self.reload_error(cx))
            .child(self.body(window, cx))
    }
}
