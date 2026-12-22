use super::config::{CODE_PADDING, CODE_SIDE};
use crate::components::button::{focus_ring, primary_button};
use crate::components::connection_problem::lone_title;
use crate::components::svg_picture::SvgPicture;
use crate::components::text::{named, paragraph, text};
use crate::state::AppState;
use crate::theme::{TypeScale, colors};
use gpui::{
    App, Context, Div, Entity, FocusHandle, FontWeight, IntoElement, Render, Role, SharedString,
    Stateful, Subscription, Task, Window, div, prelude::*, px,
};
use oi_core::accounts::account_names::account_name;
use oi_core::copy::{accounts, sign_in};
use oi_core::storage::types::AuthState;

/// Why somebody signs in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Nobody has signed in yet.
    FirstAccount,
    AddAccount,
    /// The account with this id lost its saved login.
    Again(String),
}

impl Purpose {
    /// The name of the account to sign in again, while it is tracked.
    fn target<'a>(&self, app: &'a AppState) -> Option<&'a str> {
        match self {
            Self::Again(id) => app.account(id).map(account_name),
            Self::FirstAccount | Self::AddAccount => None,
        }
    }

    pub fn title(&self, app: &AppState) -> SharedString {
        match (self, self.target(app)) {
            (Self::FirstAccount, _) => sign_in::TITLE.into(),
            (_, Some(name)) => accounts::reauth_title(name).into(),
            (_, None) => accounts::ADD_TITLE.into(),
        }
    }

    fn body(&self, app: &AppState) -> SharedString {
        match (self, self.target(app)) {
            (Self::FirstAccount, _) => sign_in::BODY.into(),
            (_, Some(name)) => accounts::reauth_body(name).into(),
            (_, None) => accounts::ADD_BODY.into(),
        }
    }
}

/// The sign-in with a QR code, for the first account and in the dialog for another. Each step takes
/// the place of the one before it, and the focus.
pub struct LoginCard {
    app: Entity<AppState>,
    purpose: Purpose,
    /// Ends with the card, so an answer that comes too late does nothing.
    request: Option<Task<()>>,
    failure: Option<SharedString>,
    /// The focus of the step on screen.
    step: FocusHandle,
    _watch: Subscription,
}

impl LoginCard {
    pub fn new(app: Entity<AppState>, purpose: Purpose, cx: &mut Context<Self>) -> Self {
        Self {
            _watch: cx.observe(&app, |_, _, cx| cx.notify()),
            app,
            purpose,
            request: None,
            failure: None,
            step: cx.focus_handle(),
        }
    }

    /// Whether the server has been asked for a code and has not answered.
    pub fn is_starting(&self) -> bool {
        self.request.is_some()
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        if self.is_starting() {
            return;
        }
        self.failure = None;
        let answer = self.app.read(cx).start_sign_in(cx);
        self.request = Some(cx.spawn(async move |this, cx| {
            let answer = answer.await;
            // The card may be gone by now.
            let _ = this.update(cx, |this, cx| {
                this.request = None;
                this.failure = answer.err().map(|error| error.to_string().into());
                cx.notify();
            });
        }));
        cx.notify();
    }

    /// The code, on white. The server makes it from the address Steam gave it.
    fn code(&self, svg: &str, cx: &App) -> Div {
        let focus = self.step.clone().tab_index(0).tab_stop(false);
        let side = CODE_SIDE - CODE_PADDING * 2.0;
        let code = named(&sign_in::QR_LABEL.into())
            .id("code")
            .role(Role::Image)
            .aria_label(sign_in::QR_LABEL)
            .track_focus(&focus)
            .flex_none()
            .size(CODE_SIDE)
            .p(CODE_PADDING)
            .rounded_md()
            .bg(gpui::white())
            .child(SvgPicture::new("svg", svg.to_owned(), side, side));
        let waiting = paragraph(sign_in::WAITING, None).mt(px(12.0)).type_xs();
        div()
            .flex()
            .flex_col()
            .items_center()
            .mt(px(20.0))
            .child(focus_ring(code, colors(cx)))
            .child(waiting.text_color(colors(cx).muted_foreground))
    }

    /// What happens once the code was scanned.
    fn progress(&self, detail: &str, cx: &App) -> Stateful<Div> {
        let focus = self.step.clone().tab_index(0).tab_stop(false);
        let detail = paragraph(detail.to_owned(), None)
            .id("progress")
            .role(Role::Status)
            .aria_label(detail.to_owned())
            .track_focus(&focus)
            .mt(px(20.0))
            .text_color(colors(cx).muted_foreground);
        focus_ring(detail, colors(cx))
    }

    fn button(&self, label: &'static str, cx: &Context<Self>) -> Stateful<Div> {
        let focus = self.step.clone().tab_index(0).tab_stop(true);
        primary_button("start", label, false, cx)
            .track_focus(&focus)
            .mt(px(20.0))
            .w_full()
            .child(text(label))
            .on_click(cx.listener(|this, _, _, cx| this.start(cx)))
    }
}

impl Render for LoginCard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = colors(cx);
        let app = self.app.read(cx);
        let title = self.purpose.title(app);
        let title = if self.purpose.target(app).is_some() {
            // With a name in it, it can be longer than a line, and `lone_title` cannot break.
            let title = paragraph(title, None).type_title();
            title.font_weight(FontWeight::SEMIBOLD)
        } else {
            lone_title(title)
        };
        let body = paragraph(self.purpose.body(app), None);
        let login = app.login();
        let failure = login
            .error_message()
            .map(|message| message.to_owned().into());
        let error = failure.or_else(|| self.failure.clone());
        let step = match login {
            AuthState::QrPending { qr_svg } => Some(self.code(qr_svg, cx).into_any_element()),
            AuthState::Connecting { detail } => Some(self.progress(detail, cx).into_any_element()),
            AuthState::SignedOut
            | AuthState::Error { .. }
            | AuthState::Idle
            | AuthState::Ready { .. } => None,
        };
        let button = match login {
            AuthState::SignedOut => Some(self.button(sign_in::BUTTON, cx)),
            AuthState::Error { .. } => Some(self.button(accounts::TRY_AGAIN, cx)),
            _ => None,
        };
        let error = error.map(|message: SharedString| {
            div()
                .id("error")
                .role(Role::Alert)
                .aria_label(message.clone())
                .mt(px(16.0))
                .text_color(colors.destructive)
                .child(paragraph(message, None))
        });
        div()
            .flex()
            .flex_col()
            .child(title)
            .child(body.mt(px(6.0)).text_color(colors.muted_foreground))
            .children(step)
            .children(error)
            .children(button)
    }
}
