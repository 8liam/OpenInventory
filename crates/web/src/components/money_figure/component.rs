use super::config::{FRACTION_CLASS, ROOT_CLASS, SIGN_CLASS, WHOLE_CLASS};
use leptos::prelude::*;
use oi_core::cn;
use oi_core::utils::format::{format_money, format_money_parts};

/// A large money amount set like a ledger: serif, lining, tabular, with sign and cents muted.
#[component]
pub fn MoneyFigure(
    #[prop(into)] amount: Signal<f64>,
    #[prop(into)] currency: Signal<String>,
    /// Size and spacing utilities; the figure scales its sign and cents from the font size.
    #[prop(optional, into)]
    class: Signal<String>,
) -> impl IntoView {
    let parts = move || {
        let parts = format_money_parts(amount.get(), &currency.read());
        let filled = |text: String| (!text.is_empty()).then_some(text);
        view! {
            {filled(parts.sign).map(|sign| view! { <span class=SIGN_CLASS>{sign}</span> })}
            <span class=WHOLE_CLASS>{parts.whole}</span>
            {filled(parts.fraction)
                .map(|fraction| view! { <span class=FRACTION_CLASS>{fraction}</span> })}
        }
    };
    view! {
        <span class=move || cn!(ROOT_CLASS, class.get())>
            <span class="sr-only">{move || format_money(amount.get(), &currency.read())}</span>
            <span aria-hidden="true">{parts}</span>
        </span>
    }
}
