use super::config::{
    ACTIONS_CLASS, CHIP_CLASS, CHIP_ICON_CLASS, CHIP_TEXT_CLASS, DESCRIPTION_CLASS, HEADING_CLASS,
    HEADING_ID, ICON_SIZE, ROOT_CLASS, TITLE_BLOCK_CLASS, TITLE_ROW_CLASS, account_chip,
};
use crate::icons::{self, Icon};
use crate::view::shown;
use leptos::prelude::*;

#[component]
pub fn PageHeader(
    #[prop(into)] title: Signal<String>,
    #[prop(optional, into)] description: MaybeProp<String>,
    /// The one account a single-account page acts on, shown as a chip beside the title.
    #[prop(optional, into)]
    account: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let chip = move || {
        shown(account).map(|account| {
            view! {
                <span class=CHIP_CLASS>
                    <Icon icon=&icons::USER_ROUND size=ICON_SIZE class=CHIP_ICON_CLASS />
                    <span class=CHIP_TEXT_CLASS>{account_chip(&account)}</span>
                </span>
            }
        })
    };
    let description =
        move || shown(description).map(|text| view! { <p class=DESCRIPTION_CLASS>{text}</p> });
    view! {
        <header class=ROOT_CLASS>
            <div class=TITLE_BLOCK_CLASS>
                <div class=TITLE_ROW_CLASS>
                    <h1 id=HEADING_ID tabindex="-1" class=HEADING_CLASS>
                        {title}
                    </h1>
                    {chip}
                </div>
                {description}
            </div>
            {children.map(|children| view! { <div class=ACTIONS_CLASS>{children()}</div> })}
        </header>
    }
}
