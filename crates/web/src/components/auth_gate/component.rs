use crate::client::{use_app_snapshot, use_snapshot_connection, use_snapshot_received};
use crate::components::app_shell_skeleton::AppShellSkeleton;
use crate::components::connection_problem::{ConnectionProblem, Problem};
use crate::components::sign_in_screen::SignInScreen;
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Loading,
    Problem,
    SignIn,
    App,
}

/// Everything inside needs at least one tracked Steam account; each account's own connection is
/// handled further in.
#[component]
pub fn AuthGate(children: ChildrenFn) -> impl IntoView {
    let snapshot = use_app_snapshot();
    let received = use_snapshot_received();
    let connection = use_snapshot_connection();
    let stage = Memo::new(move |_| {
        if !received.get() {
            match Problem::of(connection.get()) {
                Some(_) => Stage::Problem,
                None => Stage::Loading,
            }
        } else if snapshot.read().accounts.is_empty() {
            Stage::SignIn
        } else {
            Stage::App
        }
    });
    let login = Memo::new(move |_| snapshot.read().login.clone());
    let reason = Signal::derive(move || {
        // The fallback is never seen: without a problem this screen is on its way out.
        Problem::of(connection.get()).unwrap_or(Problem::Disconnected)
    });
    move || match stage.get() {
        Stage::Loading => view! { <AppShellSkeleton /> }.into_any(),
        Stage::Problem => view! { <ConnectionProblem reason=reason /> }.into_any(),
        Stage::SignIn => view! { <SignInScreen login=login /> }.into_any(),
        Stage::App => children().into_any(),
    }
}
