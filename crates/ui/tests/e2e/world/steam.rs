//! The fixture's Steam with a [`Tap`] on every account: each request is written down before it
//! is carried out, and may be held or refused first.

use super::sign_in::Qr;
use super::tap::Tap;
use oi_core::organiser::types::PlanRequest;
use oi_core::storage::types::{StorageSnapshot, TransferRequest};
use oi_server::{GatewayParts, SteamSource};
use oi_steam::accounts::{CreateGateway, CreateSignIn, SavedSession};
use oi_steam::gateway::{GatewayFuture, StorageGateway, UnitContents, UserFacingError};
use oi_steam::net::BoxFuture;
use oi_steam::{GcItem, WebCookies};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::watch;

pub struct TappedSteam {
    pub fixture: Arc<dyn SteamSource>,
    pub tap: Arc<Tap>,
    pub qr: Arc<Qr>,
    /// The saved login Steam hands out for each account that can approve a sign-in.
    pub sessions: HashMap<String, SavedSession>,
}

impl SteamSource for TappedSteam {
    fn create_gateway(&self, parts: GatewayParts) -> CreateGateway {
        let create = self.fixture.create_gateway(parts);
        let tap = Arc::clone(&self.tap);
        Box::new(move |session: SavedSession| {
            let steam_id = session.steam_id.clone();
            let inner = create(session)?;
            tap.track(&steam_id, Arc::clone(&inner));
            let gateway: Arc<dyn StorageGateway> = Arc::new(Tapped {
                inner,
                tap: Arc::clone(&tap),
            });
            Ok(gateway)
        })
    }

    fn create_sign_in(&self) -> CreateSignIn {
        let (qr, sessions) = (Arc::clone(&self.qr), self.sessions.clone());
        Box::new(move |on_signed_in| {
            qr.plug_in(on_signed_in, sessions);
            qr
        })
    }
}

struct Tapped {
    inner: Arc<dyn StorageGateway>,
    tap: Arc<Tap>,
}

impl Tapped {
    /// Writes the request down, waits while it is held, and fails if it is to be refused.
    async fn asked(&self, operation: &'static str, detail: &str) -> Result<(), UserFacingError> {
        let entry = format!("{operation} {} {detail}", self.inner.steam_id());
        self.tap.note(entry.trim_end().to_owned());
        self.tap.pass(operation).await;
        self.tap.refusal(operation).map_or(Ok(()), Err)
    }

    fn is_offline(&self) -> bool {
        self.tap.trouble_of(self.inner.steam_id()).is_offline()
    }
}

fn moved(from: &str, to: &str, item_ids: &[String]) -> String {
    format!("{from}>{to} {}", item_ids.join(","))
}

impl StorageGateway for Tapped {
    fn steam_id(&self) -> &str {
        self.inner.steam_id()
    }

    fn snapshot(&self) -> StorageSnapshot {
        let mut snapshot = self.inner.snapshot();
        let trouble = self.tap.trouble_of(self.inner.steam_id());
        if trouble.is_offline() {
            snapshot.units.clear();
            snapshot.loading_units = false;
        }
        if let Some(auth) = trouble.auth {
            snapshot.auth = auth;
        }
        if trouble.sync_error.is_some() {
            snapshot.sync_error = trouble.sync_error;
        }
        snapshot
    }

    fn subscribe(&self) -> watch::Receiver<u64> {
        self.inner.subscribe()
    }

    fn subscribe_ready(&self) -> watch::Receiver<u64> {
        self.inner.subscribe_ready()
    }

    fn notify_changed(&self) {
        self.inner.notify_changed();
    }

    fn ensure_connected(&self) {
        self.inner.ensure_connected();
    }

    fn reconnect(&self) -> GatewayFuture<'_, ()> {
        Box::pin(async move {
            self.asked("reconnect", "").await?;
            self.tap
                .trouble(self.inner.steam_id(), |trouble| trouble.auth = None);
            self.inner.reconnect().await
        })
    }

    fn disconnect(&self) -> BoxFuture<'_, ()> {
        self.tap
            .note(format!("disconnect {}", self.inner.steam_id()));
        self.inner.disconnect()
    }

    fn logout(&self) -> GatewayFuture<'_, ()> {
        Box::pin(async move {
            self.asked("logout", "").await?;
            self.inner.logout().await
        })
    }

    fn inventory(&self) -> Vec<Arc<GcItem>> {
        if self.is_offline() {
            return Vec::new();
        }
        self.inner.inventory()
    }

    fn units(&self) -> Vec<UnitContents> {
        if self.is_offline() {
            return Vec::new();
        }
        self.inner.units()
    }

    fn refresh_units(&self, force: bool) -> GatewayFuture<'_, ()> {
        Box::pin(async move {
            self.asked("refresh", if force { "forced" } else { "" })
                .await?;
            self.inner.refresh_units(force).await
        })
    }

    fn transfer_items(&self, request: TransferRequest) -> GatewayFuture<'_, ()> {
        Box::pin(async move {
            let detail = moved(&request.from, &request.to, &request.item_ids);
            self.asked("move", &detail).await?;
            self.inner.transfer_items(request).await
        })
    }

    fn transfer_plan(&self, request: PlanRequest) -> GatewayFuture<'_, ()> {
        Box::pin(async move {
            let steps = request.steps.iter();
            let steps: Vec<_> = steps
                .map(|step| moved(&step.from, &step.to, &step.item_ids))
                .collect();
            self.asked("plan", &steps.join(" then ")).await?;
            self.inner.transfer_plan(request).await
        })
    }

    fn cancel_transfer(&self) {
        self.tap.note(format!("cancel {}", self.inner.steam_id()));
        self.inner.cancel_transfer();
    }

    fn dismiss_transfer(&self) {
        self.tap.note(format!("dismiss {}", self.inner.steam_id()));
        self.inner.dismiss_transfer();
    }

    fn rename_unit(&self, unit_id: &str, name: &str) -> GatewayFuture<'_, ()> {
        let (unit_id, name) = (unit_id.to_owned(), name.to_owned());
        Box::pin(async move {
            self.asked("rename", &format!("{unit_id} {name}")).await?;
            self.inner.rename_unit(&unit_id, &name).await
        })
    }

    fn activate_terminal(&self, terminal_id: &str) -> GatewayFuture<'_, ()> {
        let terminal_id = terminal_id.to_owned();
        Box::pin(async move {
            self.asked("activate", &terminal_id).await?;
            self.inner.activate_terminal(&terminal_id).await
        })
    }

    fn terminal_offer(&self, terminal_id: &str) -> GatewayFuture<'_, Vec<Arc<GcItem>>> {
        let terminal_id = terminal_id.to_owned();
        Box::pin(async move {
            self.asked("offer", &terminal_id).await?;
            self.inner.terminal_offer(&terminal_id).await
        })
    }

    fn request_next_offer(
        &self,
        terminal_id: &str,
        seen: Option<&str>,
    ) -> GatewayFuture<'_, Vec<Arc<GcItem>>> {
        let terminal_id = terminal_id.to_owned();
        let seen = seen.map(str::to_owned);
        Box::pin(async move {
            let given_up = seen.as_deref().unwrap_or("whatever is there");
            let detail = format!("{terminal_id} giving up {given_up}");
            self.asked("next-offer", &detail).await?;
            let seen = seen.as_deref();
            self.inner.request_next_offer(&terminal_id, seen).await
        })
    }

    fn web_cookies(&self, refresh: bool) -> GatewayFuture<'_, WebCookies> {
        Box::pin(async move {
            self.asked("cookies", if refresh { "fresh" } else { "" })
                .await?;
            self.inner.web_cookies(refresh).await
        })
    }
}
