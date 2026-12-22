use leptos::prelude::*;
use leptos::tachys::view::{Mountable, Render};
use send_wrapper::SendWrapper;

/// Renders its children at the end of `<body>`, so no ancestor's overflow can clip them. Unlike
/// Leptos' own `Portal` it adds no wrapper element. The children live as long as this component.
#[component]
pub fn BodyPortal(children: Children) -> impl IntoView {
    let mut state = children().build();
    if let Some(body) = document().body() {
        state.mount(&body, None);
    }
    let state = SendWrapper::new(state);
    on_cleanup(move || state.take().unmount());
}
