use super::config::{
    COMPACT_ROOT_CLASS, COMPACT_THUMB_CLASS, NameFit, ROOT_CLASS, WEAPON_CLASS,
    WEAPON_TRUNCATE_CLASS, WEAPON_WRAP_CLASS,
};
use super::split_item_name;
use crate::components::item_thumb::ItemThumb;
use crate::view::shown;
use leptos::prelude::*;
use oi_core::cn;

/// Thumbnail plus weapon / skin name: the one way items are identified across the app.
#[component]
pub fn ItemLabel(
    #[prop(into)] name: Signal<String>,
    #[prop(optional, into)] image_url: MaybeProp<String>,
    #[prop(optional, into)] rarity_color: MaybeProp<String>,
    size: u32,
    #[prop(optional, into)] custom_name: MaybeProp<String>,
    /// A fixed-height row passes the fit its height allows.
    #[prop(optional)]
    name_fit: NameFit,
    /// Use a smaller thumbnail on narrow compact tables.
    #[prop(optional)]
    compact_on_narrow: bool,
    /// Rendered under the name, e.g. stickers.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let weapon_fit = if name_fit == NameFit::Wrap {
        WEAPON_WRAP_CLASS
    } else {
        WEAPON_TRUNCATE_CLASS
    };
    let weapon = move || {
        let name = name.read();
        let weapon = split_item_name(&name).0.filter(|weapon| !weapon.is_empty());
        weapon
            .map(|weapon| view! { <p class=cn!(WEAPON_CLASS, weapon_fit)>{weapon.to_owned()}</p> })
    };
    let custom = move || {
        shown(custom_name)
            .map(|name| view! { <span class="text-muted-foreground">{format!(" “{name}”")}</span> })
    };
    let thumb_class = compact_on_narrow.then(|| COMPACT_THUMB_CLASS.to_owned());
    view! {
        <div class=cn!(ROOT_CLASS, compact_on_narrow.then_some(COMPACT_ROOT_CLASS))>
            <ItemThumb image_url=image_url rarity_color=rarity_color size=size class=thumb_class />
            // Fills the row, so the highlight line's container query sees the real space available.
            <div class="min-w-0 flex-1">
                {weapon}
                <p class=name_fit.name_class() title=move || name.get()>
                    {move || split_item_name(&name.read()).1.to_owned()}
                    {custom}
                </p>
                {children.map(|children| children())}
            </div>
        </div>
    }
}
