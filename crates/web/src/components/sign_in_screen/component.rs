use super::config::{CONTENT_CLASS, FOOTNOTE_CLASS, LOGO_CLASS, ROOT_CLASS};
use crate::components::login_card::LoginCard;
use crate::components::logo::Logo;
use leptos::prelude::*;
use oi_core::copy::sign_in::{BODY, BUTTON, FOOTNOTE, TITLE};
use oi_core::storage::types::AuthState;

/// First run: no account is tracked yet, so the only thing to do is add one.
#[component]
pub fn SignInScreen(#[prop(into)] login: Signal<AuthState>) -> impl IntoView {
    view! {
        <div class=ROOT_CLASS>
            <div class=CONTENT_CLASS>
                <Logo class=LOGO_CLASS />
                <LoginCard
                    login=login
                    title=TITLE
                    body=BODY
                    button_label=BUTTON
                    main_heading=true
                />
                <p class=FOOTNOTE_CLASS>{FOOTNOTE}</p>
            </div>
        </div>
    }
}
