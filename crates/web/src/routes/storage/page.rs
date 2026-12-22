use super::contents::UnitContents;
use super::header::StorageHeader;
use super::units::{Units, use_units};
use crate::client::{
    Remote, RemoteStatus, post_json, use_remote_data, use_restore_focus_on_recovery,
    use_scoped_path, use_single_account_id, use_single_account_label, use_storage_snapshot,
};
use crate::components::load_error::LoadError;
use crate::components::organiser_panel::OrganiserPanel;
use crate::components::unit_card::UnitCard;
use crate::components::unit_strip::UnitStrip;
use crate::signals::row_memo;
use crate::stores::SETTINGS;
use crate::view::keyed;
use leptos::prelude::*;
use oi_core::copy::accounts::CHOOSE_ONE_TITLE;
use oi_core::copy::storage as copy;
use oi_core::items::listed_inventory::ListedInventory;
use oi_core::storage::config::storage_api::{ITEMS, RENAME_UNIT};
use oi_core::storage::page_config::{CONTAINER_CLASS, SPLIT_CLASS, UNITS_CLASS, classes};
use oi_core::storage::types::{RenameUnitRequest, StorageUnit, TransferState};
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Body {
    Failed,
    NoUnits,
    Organiser,
    Units,
}

/// The storage units of one account.
#[component]
pub fn StoragePage() -> impl IntoView {
    let snapshot = use_storage_snapshot();
    let revision = Memo::new(move |_| snapshot.read().revision);
    let path = Memo::new(|_| SETTINGS.with(|s| format!("{ITEMS}?{}", s.price_query())));
    let data: Remote<ListedInventory> = use_remote_data(use_scoped_path(path), revision);
    let status = data.status();
    use_restore_focus_on_recovery(status);
    let units = use_units(snapshot, data);
    let account_id = use_single_account_id();
    let account_name = use_single_account_label();
    let currency = Memo::new(|_| SETTINGS.with(|settings| settings.currency.to_string()));
    let busy =
        Memo::new(move |_| matches!(snapshot.read().transfer, TransferState::Running { .. }));
    let selected_id = RwSignal::new(None::<String>);
    let picked = RwSignal::new(HashSet::<String>::new());
    let organising = RwSignal::new(false);
    let no_units = Memo::new(move |_| units.all.read().is_empty());

    let body = Memo::new(move |_| {
        if status.get() == RemoteStatus::Error {
            Body::Failed
        } else if no_units.get() {
            Body::NoUnits
        } else if organising.get() {
            Body::Organiser
        } else {
            Body::Units
        }
    });
    // The unit whose contents show: the chosen one, or else the first.
    let selected = Memo::new(move |_| {
        let (units, id) = (units.all.read(), selected_id.read());
        let chosen = units.iter().find(|unit| Some(&unit.id) == id.as_ref());
        chosen.or_else(|| units.first()).cloned()
    });
    let select = move |id: String| {
        selected_id.set(Some(id));
        picked.set(HashSet::new());
    };
    let body = move || match body.get() {
        Body::Failed => view! {
            <LoadError message=data.message() on_retry=data.retry() retrying=data.retrying() />
        }
        .into_any(),
        Body::NoUnits => view! { <p class=classes::MUTED>{copy::NO_UNITS}</p> }.into_any(),
        Body::Organiser => view! {
            <OrganiserPanel
                items=units.items
                items_ready=Signal::derive(move || status.get() == RemoteStatus::Ready)
                units=units.all
                account_id=account_id
                account_name=account_name
                busy=busy
            />
        }
        .into_any(),
        Body::Units => {
            let card = move |unit: Signal<StorageUnit>| {
                view! {
                    <Card
                        units=units
                        unit=unit
                        currency=currency.into()
                        selected=selected
                        account_id=account_id
                        on_select=select
                    />
                }
            };
            view! {
                <div class=CONTAINER_CLASS>
                    <div class=SPLIT_CLASS>
                        <UnitStrip
                            count=Memo::new(move |_| units.all.read().len())
                            class=UNITS_CLASS
                        >
                            {keyed(units.all.into(), |_, unit| unit.id.clone(), card)}
                        </UnitStrip>
                        <UnitContents
                            units=units
                            selected=selected
                            picked=picked
                            currency=currency.into()
                            account_name=account_name
                            busy=busy
                        />
                    </div>
                </div>
            }
            .into_any()
        }
    };
    view! {
        <StorageHeader
            organising=organising
            no_units=no_units
            loading_units=Memo::new(move |_| snapshot.read().loading_units)
        />
        {body}
    }
}

/// The card of one unit, with its share of the items.
#[component]
fn Card(
    units: Units,
    unit: Signal<StorageUnit>,
    currency: Signal<String>,
    selected: Memo<Option<StorageUnit>>,
    account_id: Memo<Option<String>>,
    #[prop(into)] on_select: Callback<String>,
) -> impl IntoView {
    // Its id never changes: a card is told apart by it.
    let id = StoredValue::new(unit.read_untracked().id.clone());
    let items = row_memo(move |_| id.with_value(|id| units.items_in(id)));
    let is_selected = Memo::new(move |_| {
        let selected = selected.read();
        id.with_value(|id| selected.as_ref().is_some_and(|unit| unit.id == *id))
    });
    let rename = move |name: String| {
        let account_id = account_id.get_untracked();
        let id = id.get_value();
        async move {
            let account_id = account_id.ok_or_else(|| CHOOSE_ONE_TITLE.to_owned())?;
            let request = RenameUnitRequest {
                account_id,
                id,
                name,
            };
            Ok(post_json(RENAME_UNIT, &request).await?)
        }
    };
    view! {
        <UnitCard
            unit=unit
            items=items
            currency=currency
            selected=is_selected
            loading=Memo::new(move |_| units.is_pending(&unit.read()))
            on_select=move |()| on_select.run(id.get_value())
            on_rename=rename
        />
    }
}
