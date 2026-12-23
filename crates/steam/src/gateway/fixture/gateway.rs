use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use oi_core::organiser::types::PlanRequest;
use oi_core::storage::gc_config::{FINAL_OFFER_POINTS, gc_attribute};
use oi_core::storage::types::{
    AuthState, PlanProgress, StorageSnapshot, StorageUnit, TransferRequest, TransferState,
};
use tokio::sync::watch;

use super::config::{ACTIVATED_FOR, FIRST_REVISION};
use super::files::{AccountFixture, AccountSetup, UnitFixture};
use super::state::State;
use crate::accounts::SessionFile;
use crate::gateway::config::message;
use crate::gateway::request::{MoveStep, count, distinct};
use crate::gateway::{GatewayFuture, NowMs, StorageGateway, UnitContents, UserFacingError};
use crate::net::BoxFuture;
use crate::sync::lock;
use crate::{GcItem, WebCookies, blocking};

pub(super) struct FixtureGateway {
    fixture: AccountFixture,
    setup: AccountSetup,
    session_file: SessionFile,
    now: NowMs,
    state: Mutex<State>,
    /// Holds the revision.
    changes: watch::Sender<u64>,
    ready: watch::Sender<u64>,
}

fn now_or_later<T: Send + 'static>(
    result: Result<T, UserFacingError>,
) -> GatewayFuture<'static, T> {
    Box::pin(std::future::ready(result))
}

impl FixtureGateway {
    pub(super) fn new(
        fixture: AccountFixture,
        setup: AccountSetup,
        session_file: SessionFile,
        now: NowMs,
    ) -> Self {
        let (inventory, units) = if setup.empty {
            (Vec::new(), Vec::new())
        } else {
            (fixture.inventory.clone(), fixture.units.clone())
        };
        let state = State {
            connected: false,
            auth: AuthState::Idle,
            transfer: TransferState::Idle,
            inventory,
            units,
            offer_index: HashMap::new(),
        };
        let gateway = Self {
            fixture,
            setup,
            session_file,
            now,
            state: Mutex::new(state),
            changes: watch::Sender::new(FIRST_REVISION),
            ready: watch::Sender::new(0),
        };
        if !gateway.setup.lazy {
            gateway.apply_connected(&mut lock(&gateway.state));
        }
        gateway
    }

    fn apply_connected(&self, state: &mut State) {
        let setup = &self.setup.snapshot;
        state.connected = true;
        state.auth = setup.auth.clone().unwrap_or_else(|| AuthState::Ready {
            display_name: self.fixture.session.display_name.clone(),
        });
        state.transfer = setup.transfer.clone().unwrap_or(TransferState::Idle);
    }

    /// Makes one change and bumps the revision, unless `change` fails.
    fn change<T, E>(&self, change: impl FnOnce(&mut State) -> Result<T, E>) -> Result<T, E> {
        let mut state = lock(&self.state);
        let result = change(&mut state)?;
        self.changes.send_modify(|revision| *revision += 1);
        Ok(result)
    }

    fn offer(&self, state: &State, terminal_id: &str) -> Vec<Arc<GcItem>> {
        let index = state.offer_index.get(terminal_id).copied().unwrap_or(0);
        let offers = self.fixture.offers.get(terminal_id);
        offers
            .and_then(|offers| offers.get(index))
            .map(|offer| offer.items.clone())
            .unwrap_or_default()
    }

    fn next_offer(
        &self,
        terminal_id: &str,
        seen: Option<&str>,
    ) -> Result<Vec<Arc<GcItem>>, UserFacingError> {
        self.change(|state| {
            let offers = self.fixture.offers.get(terminal_id);
            let offers = offers.ok_or_else(|| UserFacingError::conflict(message::NO_OFFER))?;
            let next = state.offer_index.get(terminal_id).copied().unwrap_or(0) + 1;
            let offer = offers
                .get(next)
                .ok_or_else(|| UserFacingError::conflict(message::FINAL_OFFER))?;
            let current = self.offer(state, terminal_id);
            let current = current.first().map(|offer| offer.id.to_string());
            if seen.is_some_and(|seen| current.as_deref() != Some(seen)) {
                return Err(UserFacingError::conflict(message::OFFER_CHANGED));
            }
            let points = offer.points.min(FINAL_OFFER_POINTS);
            state.offer_index.insert(terminal_id.to_owned(), next);
            state.set_item_attribute(terminal_id, gc_attribute::QUEST_POINTS_REMAINING, points);
            Ok(offer.items.clone())
        })
    }

    fn sign_out(&self) -> Result<(), UserFacingError> {
        self.change(|state| {
            state.auth = AuthState::SignedOut;
            Ok(())
        })
    }
}

impl StorageGateway for FixtureGateway {
    fn steam_id(&self) -> &str {
        &self.fixture.session.steam_id
    }

    fn snapshot(&self) -> StorageSnapshot {
        let state = lock(&self.state);
        let revision = *self.changes.borrow();
        let setup = &self.setup.snapshot;
        let is_ready = state.is_ready();
        let units = state.units.iter().filter(|_| is_ready);
        StorageSnapshot {
            auth: state.auth.clone(),
            units: units
                .map(|unit| StorageUnit {
                    id: unit.id.clone(),
                    name: unit.name.clone(),
                    item_count: unit.item_count,
                    loaded: self.setup.is_loaded(unit),
                })
                .collect(),
            loading_units: is_ready && setup.loading_units,
            transfer: state.transfer.clone(),
            sync_error: setup.sync_error.clone().filter(|_| is_ready),
            revision,
        }
    }

    fn subscribe(&self) -> watch::Receiver<u64> {
        self.changes.subscribe()
    }

    fn subscribe_ready(&self) -> watch::Receiver<u64> {
        self.ready.subscribe()
    }

    fn notify_changed(&self) {
        self.changes.send_modify(|revision| *revision += 1);
    }

    fn ensure_connected(&self) {
        let mut state = lock(&self.state);
        if state.connected {
            return;
        }
        self.apply_connected(&mut state);
        self.changes.send_modify(|revision| *revision += 1);
        self.ready.send_modify(|count| *count += 1);
    }

    fn reconnect(&self) -> GatewayFuture<'_, ()> {
        now_or_later(self.change(|state| {
            if let Some(error) = &self.setup.reconnect_error {
                return Err(UserFacingError::conflict(error));
            }
            self.apply_connected(state);
            Ok(())
        }))
    }

    fn disconnect(&self) -> BoxFuture<'_, ()> {
        // Signing out here never fails.
        let _ = self.sign_out();
        Box::pin(std::future::ready(()))
    }

    fn logout(&self) -> GatewayFuture<'_, ()> {
        Box::pin(async move {
            let file = self.session_file.clone();
            blocking::run(move || file.clear())
                .await
                .map_err(UserFacingError::internal)?
                .map_err(UserFacingError::internal)?;
            self.sign_out()
        })
    }

    fn inventory(&self) -> Vec<Arc<GcItem>> {
        let state = lock(&self.state);
        if state.is_ready() {
            state.inventory.clone()
        } else {
            Vec::new()
        }
    }

    fn units(&self) -> Vec<UnitContents> {
        let state = lock(&self.state);
        let shown = |unit: &&UnitFixture| state.is_ready() && self.setup.is_loaded(unit);
        let units = state.units.iter().filter(shown);
        units
            .map(|unit| UnitContents {
                id: unit.id.clone(),
                name: unit.name.clone(),
                items: Arc::clone(&unit.items),
            })
            .collect()
    }

    fn refresh_units(&self, _force: bool) -> GatewayFuture<'_, ()> {
        self.notify_changed();
        now_or_later(Ok(()))
    }

    fn transfer_items(&self, request: TransferRequest) -> GatewayFuture<'_, ()> {
        now_or_later(self.change(|state| {
            let checked = state.check(
                &self.setup,
                MoveStep {
                    from: &request.from,
                    to: &request.to,
                    item_ids: &request.item_ids,
                },
            )?;
            state.transfer = checked.started(checked.items, None);
            Ok(())
        }))
    }

    fn transfer_plan(&self, request: PlanRequest) -> GatewayFuture<'_, ()> {
        now_or_later(self.change(|state| {
            let first = request
                .steps
                .first()
                .ok_or_else(|| UserFacingError::bad_request(message::EMPTY_PLAN))?;
            let checked = state.check(
                &self.setup,
                MoveStep {
                    from: &first.from,
                    to: &first.to,
                    item_ids: &first.item_ids,
                },
            )?;
            let items = request.steps.iter().map(|step| distinct(&step.item_ids));
            let total = count(items.map(|items| items.len()).sum());
            let steps = count(request.steps.len());
            state.transfer = checked.started(total, Some(PlanProgress { step: 1, steps }));
            Ok(())
        }))
    }

    fn cancel_transfer(&self) {
        let _ = self.change(|state| {
            let TransferState::Running {
                total,
                done,
                from_name,
                to_name,
                plan,
            } = state.transfer.clone()
            else {
                return Err(());
            };
            state.transfer = TransferState::Finished {
                total,
                done,
                from_name,
                to_name,
                plan,
                cancelled: true,
                failures: Vec::new(),
            };
            Ok(())
        });
    }

    fn dismiss_transfer(&self) {
        let _ = self.change(|state| {
            if !matches!(state.transfer, TransferState::Finished { .. }) {
                return Err(());
            }
            state.transfer = TransferState::Idle;
            Ok(())
        });
    }

    fn rename_unit(&self, unit_id: &str, name: &str) -> GatewayFuture<'_, ()> {
        now_or_later(self.change(|state| {
            let mut units = state.units.iter_mut();
            let unit = units
                .find(|unit| unit.id == unit_id)
                .ok_or_else(|| UserFacingError::not_found(message::UNIT_NOT_FOUND))?;
            name.clone_into(&mut unit.name);
            Ok(())
        }))
    }

    fn activate_terminal(&self, terminal_id: &str) -> GatewayFuture<'_, ()> {
        let now = u64::try_from((self.now)()).unwrap_or(0) / 1000;
        let expiry = u32::try_from(now + ACTIVATED_FOR.as_secs()).unwrap_or(u32::MAX);
        now_or_later(self.change(|state| {
            state.set_item_attribute(terminal_id, gc_attribute::EXPIRATION_DATE, expiry);
            Ok(())
        }))
    }

    fn terminal_offer(&self, terminal_id: &str) -> GatewayFuture<'_, Vec<Arc<GcItem>>> {
        now_or_later(Ok(self.offer(&lock(&self.state), terminal_id)))
    }

    fn request_next_offer(
        &self,
        terminal_id: &str,
        seen: Option<&str>,
    ) -> GatewayFuture<'_, Vec<Arc<GcItem>>> {
        now_or_later(self.next_offer(terminal_id, seen))
    }

    fn web_cookies(&self, _refresh: bool) -> GatewayFuture<'_, WebCookies> {
        now_or_later(Err(UserFacingError::new(
            "Steam Community is not in the fixture",
            500,
        )))
    }
}
