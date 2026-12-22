use super::config::{
    ACCOUNT_CLASS, ACCOUNT_DOT_CLASS, ACCOUNT_NAME_CLASS, CARD_CLASS, CARD_COUNT, CHIP_CLASS,
    DESCRIPTION_CLASS, FADE_MUTED, FADE_NAV_ICON, FADE_NAV_LABEL, FADE_NAV_LABEL_ACTIVE, FADE_TEXT,
    FADE_TINT, FILTER_CLASS, GRID_CLASS, LOGO_CLASS, LOGO_MARK_CLASS, LOGO_NAME_CLASS, MAIN_CLASS,
    NAME_LINE_CLASS, NAV_ICON_CLASS, NAV_ITEM_CLASS, NAV_LABEL_CLASS, NAV_ROWS, PRICE_LINE_CLASS,
    SEARCH_CLASS, SEARCH_ICON_CLASS, SEARCH_LINE_CLASS, SIDEBAR_CLASS, THUMB_CLASS, TITLE_CLASS,
    TOOLBAR_CLASS, UI_CLASS, WEAPON_LINE_CLASS,
};
use leptos::prelude::*;
use oi_core::theme::ThemeVariant;

type Variant = Signal<&'static ThemeVariant>;

fn fill(color: &str) -> String {
    format!("background-color: {color}")
}

fn mix(color: &str, percent: u32) -> String {
    format!("color-mix(in srgb, {color} {percent}%, transparent)")
}

fn faded(color: &str, percent: u32) -> String {
    fill(&mix(color, percent))
}

fn hairline(variant: &ThemeVariant) -> String {
    format!("border-color: {}", variant.border)
}

fn panel(background: &str, variant: &ThemeVariant) -> String {
    format!("{}; {}", fill(background), hairline(variant))
}

/// A tiny Items page painted with one theme variant's own colours (not the live theme's).
#[component]
pub fn MiniUi(variant: Variant) -> impl IntoView {
    let text = move || faded(variant.get().foreground, FADE_TEXT);
    let muted = move || faded(variant.get().muted_foreground, FADE_MUTED);
    let surface = move || panel(variant.get().card, variant.get());
    let thumb = move || {
        format!(
            "background: {}",
            mix(variant.get().muted_foreground, FADE_TINT)
        )
    };
    let line = move || hairline(variant.get());
    let cards = (0..CARD_COUNT).map(|_| {
        view! {
            <div class=CARD_CLASS style=surface>
                <div
                    class=THUMB_CLASS
                    style=thumb
                ></div>
                <span class=WEAPON_LINE_CLASS style=muted></span>
                <span class=NAME_LINE_CLASS style=text></span>
                <span class=PRICE_LINE_CLASS style=text></span>
                <span class=CHIP_CLASS style=muted></span>
            </div>
        }
    });
    let rows = NAV_ROWS.map(|active| view! { <NavRow variant=variant active=active /> });
    view! {
        <div class=UI_CLASS style=move || panel(variant.get().background, variant.get())>
            <div class=SIDEBAR_CLASS style=line>
                <div class=LOGO_CLASS>
                    <span class=LOGO_MARK_CLASS style=move || fill(variant.get().accent_strong)></span>
                    <span class=LOGO_NAME_CLASS style=text></span>
                </div>
                {rows.collect_view()}
                <div class=ACCOUNT_CLASS style=line>
                    <span class=ACCOUNT_DOT_CLASS style=move || fill(variant.get().success)></span>
                    <span class=ACCOUNT_NAME_CLASS style=text></span>
                </div>
            </div>
            <div class=MAIN_CLASS>
                <div>
                    <div class=TITLE_CLASS style=text></div>
                    <div class=DESCRIPTION_CLASS style=muted></div>
                </div>
                <div class=TOOLBAR_CLASS>
                    <div class=SEARCH_CLASS style=surface>
                        <span class=SEARCH_ICON_CLASS style=line></span>
                        <span class=SEARCH_LINE_CLASS style=muted></span>
                    </div>
                    <span class=FILTER_CLASS style=surface></span>
                    <span class=FILTER_CLASS style=surface></span>
                </div>
                <div class=GRID_CLASS>{cards.collect_view()}</div>
            </div>
        </div>
    }
}

#[component]
fn NavRow(variant: Variant, active: bool) -> impl IntoView {
    let row = move || active.then(|| fill(variant.get().accent));
    let icon = move || {
        let variant = variant.get();
        if active {
            fill(variant.accent_foreground)
        } else {
            faded(variant.muted_foreground, FADE_NAV_ICON)
        }
    };
    let label = move || {
        let variant = variant.get();
        if active {
            faded(variant.accent_foreground, FADE_NAV_LABEL_ACTIVE)
        } else {
            faded(variant.muted_foreground, FADE_NAV_LABEL)
        }
    };
    view! {
        <div class=NAV_ITEM_CLASS style=row>
            <span class=NAV_ICON_CLASS style=icon></span>
            <span class=NAV_LABEL_CLASS style=label></span>
        </div>
    }
}
