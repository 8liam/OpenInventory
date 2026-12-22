mod body;
mod sync;

use self::body::CasesBody;
use self::sync::use_history_sync;
use crate::client::{
    RemoteStatus, use_remote_data, use_restore_focus_on_recovery, use_scoped_path,
    use_single_account_label,
};
use crate::components::cases_skeleton::CasesSkeleton;
use crate::components::kind_pills::KindPills;
use crate::components::load_error::LoadError;
use crate::components::page_header::PageHeader;
use crate::components::sync_banner::SyncBanner;
use crate::view::while_some;
use leptos::prelude::*;
use oi_core::cases::config::DEFAULT_OPENING_KIND;
use oi_core::cases::types::{CasesResponse, HistorySyncState};
use oi_core::copy::cases::{DESCRIPTION, TITLE};
use oi_core::layout::page_config::SCROLL_REGION;
use oi_core::storage::config::storage_api;
use std::sync::Arc;

/// What the account's cases, capsules, trade-ups and drops brought, from its Steam history.
#[component]
pub fn CasesPage() -> impl IntoView {
    let kind = RwSignal::new(DEFAULT_OPENING_KIND);
    let reload = RwSignal::new(0_u64);
    let path = Signal::derive(move || format!("{}?kind={}", storage_api::CASES, kind.get()));
    let data = use_remote_data::<CasesResponse>(use_scoped_path(path), reload);
    use_restore_focus_on_recovery(data.status());

    let running = Memo::new(move |_| {
        let response = data.ready().get();
        response.is_some_and(|response| response.sync.state == HistorySyncState::Running)
    });
    let sync = use_history_sync(running.into(), reload);
    let waiting = move || match data.status().get() {
        RemoteStatus::Loading => Some(view! { <CasesSkeleton /> }.into_any()),
        RemoteStatus::Error => Some(
            view! {
                <LoadError
                    message=data.message()
                    on_retry=data.retry()
                    retrying=data.retrying()
                />
            }
            .into_any(),
        ),
        RemoteStatus::Ready => None,
    };
    let content = move |response: Signal<Arc<CasesResponse>>| {
        let status = Memo::new(move |_| response.read().sync.clone());
        let counts = Memo::new(move |_| Some(response.read().stats.kind_counts));
        view! {
            <div role="region" aria-label=TITLE tabindex="0" class=SCROLL_REGION>
                <SyncBanner
                    sync=status
                    on_sync=sync.start
                    request_pending=sync.pending
                    request_error=sync.error
                />
                <KindPills selected=kind counts=counts on_select=move |next| kind.set(next) />
                <CasesBody response=response kind=kind running=running />
            </div>
        }
    };
    view! {
        <PageHeader title=TITLE description=DESCRIPTION account=use_single_account_label() />
        {waiting}
        {while_some(data.ready(), content)}
    }
}
