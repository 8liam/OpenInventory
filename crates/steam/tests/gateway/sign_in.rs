use std::sync::{Arc, Mutex};

use oi_core::storage::types::AuthState;
use oi_steam::accounts::{
    AccountsError, OnSignedIn, SavedSession, SignIn, SteamSignIn, StoreError,
};
use steam_vent_proto_steam::steammessages_auth_steamclient::{
    CAuthentication_BeginAuthSessionViaQR_Response as BeginResponse,
    CAuthentication_PollAuthSessionStatus_Response as PollResponse,
};
use tokio::task::JoinHandle;

use crate::fake_qr::{answer, begin_and_answer, begun};
use crate::fake_steam::{Accepting, Cm, FakeSteam};
use crate::goldens::RECORDED;
use crate::world::settle;

struct Dialog {
    sign_in: Arc<SteamSignIn>,
    accepting: Accepting,
    signed_in: Arc<Mutex<Vec<SavedSession>>>,
}

impl Dialog {
    fn new(fails: bool) -> Self {
        let (steam, accepting) = FakeSteam::new([]);
        let signed_in: Arc<Mutex<Vec<SavedSession>>> = Arc::default();
        let store = Arc::clone(&signed_in);
        let on_signed_in: OnSignedIn = Arc::new(move |session| {
            store.lock().unwrap().push(session);
            Box::pin(async move {
                if fails {
                    return Err(AccountsError::from(StoreError::new("the disk is full")));
                }
                Ok(())
            })
        });
        Self {
            sign_in: Arc::new(SteamSignIn::new(steam, on_signed_in)),
            accepting,
            signed_in,
        }
    }

    fn start(&self) -> JoinHandle<()> {
        let sign_in = Arc::clone(&self.sign_in);
        tokio::spawn(async move { sign_in.start().await })
    }

    /// Starts an attempt and waits for its code.
    async fn showing(&mut self) -> Cm {
        let starting = self.start();
        let mut cm = self.accepting.next().await;
        begin_and_answer(&mut cm, &begun()).await;
        starting.await.unwrap();
        cm
    }

    fn code(&self) -> String {
        match self.sign_in.state() {
            AuthState::QrPending { qr_svg } => qr_svg,
            other => panic!("{other:?}"),
        }
    }

    fn error(&self) -> String {
        match self.sign_in.state() {
            AuthState::Error { message } => message,
            other => panic!("{other:?}"),
        }
    }
}

fn challenge(url: &str) -> PollResponse {
    PollResponse {
        new_challenge_url: Some(url.into()),
        ..Default::default()
    }
}

fn scanned() -> PollResponse {
    PollResponse {
        had_remote_interaction: Some(true),
        ..Default::default()
    }
}

fn approved() -> PollResponse {
    PollResponse {
        refresh_token: Some(RECORDED.refresh_token.clone()),
        account_name: Some("someone".into()),
        ..Default::default()
    }
}

async fn poll(cm: &mut Cm, response: &PollResponse) {
    let request = cm.next().await;
    answer(cm, &request, response);
    settle().await;
}

fn waiting() -> AuthState {
    AuthState::Connecting {
        detail: "Approve the sign-in in the Steam app…".into(),
    }
}

#[tokio::test(start_paused = true)]
async fn shows_the_code_then_the_approval_then_hands_over_the_login() {
    let mut dialog = Dialog::new(false);
    assert_eq!(dialog.sign_in.state(), AuthState::SignedOut);
    let mut cm = dialog.showing().await;
    let first = dialog.code();
    assert!(first.starts_with("<svg"));

    // Steam changes the code every now and then, and the old one stops working.
    poll(&mut cm, &challenge("https://s.team/q/1/2")).await;
    let second = dialog.code();
    assert_ne!(first, second);

    poll(&mut cm, &scanned()).await;
    assert_eq!(dialog.sign_in.state(), waiting());
    poll(&mut cm, &challenge("https://s.team/q/1/3")).await;
    assert_eq!(dialog.sign_in.state(), waiting(), "the code did its job");

    poll(&mut cm, &approved()).await;
    assert_eq!(dialog.sign_in.state(), AuthState::SignedOut);
    let expected = SavedSession {
        refresh_token: RECORDED.refresh_token.clone(),
        account_name: "someone".into(),
        steam_id: RECORDED.steam_id.clone(),
        display_name: None,
    };
    assert_eq!(*dialog.signed_in.lock().unwrap(), [expected]);
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_attempt_changes_nothing_any_more() {
    let mut dialog = Dialog::new(false);
    let mut cm = dialog.showing().await;
    let request = cm.next().await;
    dialog.sign_in.cancel();
    assert_eq!(dialog.sign_in.state(), AuthState::SignedOut);
    answer(&cm, &request, &approved());
    settle().await;
    assert!(dialog.signed_in.lock().unwrap().is_empty());
    assert_eq!(dialog.sign_in.state(), AuthState::SignedOut);
    assert!(cm.try_next().await.is_none(), "it hangs up");
}

#[tokio::test(start_paused = true)]
async fn a_new_attempt_replaces_the_old_one() {
    let mut dialog = Dialog::new(false);
    let mut old = dialog.showing().await;
    old.next().await;
    let changes = *dialog.sign_in.subscribe().borrow();
    let _new = dialog.showing().await;
    assert!(old.try_next().await.is_none());
    assert_eq!(
        *dialog.sign_in.subscribe().borrow(),
        changes + 1,
        "from one code straight to the next"
    );
}

#[tokio::test(start_paused = true)]
async fn an_attempt_that_is_replaced_before_its_code_lets_its_caller_go() {
    let mut dialog = Dialog::new(false);
    let first = dialog.start();
    let _silent = dialog.accepting.next().await;
    dialog.sign_in.cancel();
    first.await.unwrap();
    assert_eq!(dialog.sign_in.state(), AuthState::SignedOut);
}

#[tokio::test(start_paused = true)]
async fn says_why_it_did_not_work() {
    let mut dialog = Dialog::new(false);
    let starting = dialog.start();
    let mut cm = dialog.accepting.next().await;
    begin_and_answer(&mut cm, &BeginResponse::new()).await;
    starting.await.unwrap();
    assert_eq!(
        dialog.error(),
        "Could not start Steam QR login: Steam did not return a QR challenge"
    );

    let mut cm = dialog.showing().await;
    while let Some(request) = cm.try_next().await {
        answer(&cm, &request, &PollResponse::new());
    }
    settle().await;
    assert_eq!(dialog.error(), "QR login timed out. Start again.");

    let mut dialog = Dialog::new(true);
    let mut cm = dialog.showing().await;
    poll(&mut cm, &approved()).await;
    assert_eq!(dialog.error(), "Login failed: the disk is full");
}
