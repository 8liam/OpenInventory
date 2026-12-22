use super::config::{
    CONTROL_CLASS, DESCRIPTION_CLASS, LABEL_CLASS, ROW_CLASS, STACKED_CLASS, STACKED_TEXT_CLASS,
    TEXT_CLASS,
};
use crate::view::{Slot, shown};
use leptos::prelude::*;

/// One setting: its name and a muted one-line description, with the control beside (or under) it.
#[component]
pub fn SettingsRow(
    #[prop(into)] label: Signal<String>,
    #[prop(optional, into)] description: MaybeProp<String>,
    /// Extra lines under the description, such as a status or error message.
    #[prop(optional, into)]
    detail: Option<Slot>,
    #[prop(optional)] children: Option<Children>,
    /// Puts the control under the label at full width instead of beside it.
    #[prop(optional)]
    stacked: bool,
    /// Id of the label element, for a control that names itself by it.
    #[prop(optional, into)]
    label_id: Option<String>,
) -> impl IntoView {
    let control_class = (!stacked).then_some(CONTROL_CLASS);
    let description =
        move || shown(description).map(|text| view! { <p class=DESCRIPTION_CLASS>{text}</p> });
    view! {
        <div class=if stacked { STACKED_CLASS } else { ROW_CLASS }>
            <div class=if stacked { STACKED_TEXT_CLASS } else { TEXT_CLASS }>
                <div id=label_id class=LABEL_CLASS>
                    {label}
                </div>
                {description}
                {detail.map(|detail| detail.render())}
            </div>
            {children.map(|children| view! { <div class=control_class>{children()}</div> })}
        </div>
    }
}
