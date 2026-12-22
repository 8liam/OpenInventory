use super::config::{BADGE_CLASS, DIALOG_CLASS, VIDEO_CLASS};
use crate::components::chip::Chip;
use crate::icons;
use leptos::ev::MouseEvent;
use leptos::html;
use leptos::prelude::*;
use oi_core::copy::highlight as copy;

/// Play button that opens a souvenir charm's highlight reel in a modal.
#[component]
pub fn HighlightPlayer(
    #[prop(into)] video_url: Signal<String>,
    #[prop(into)] title: Signal<String>,
) -> impl IntoView {
    let dialog = NodeRef::<html::Dialog>::new();
    let open = RwSignal::new(false);
    let show = move |()| {
        open.set(true);
        if let Some(dialog) = dialog.get_untracked() {
            // Fails only for a dialog that is not on the page.
            let _ = dialog.show_modal();
        }
    };
    let on_click = move |event: MouseEvent| {
        if let Some(dialog) = dialog.get_untracked()
            && event.target() == event.current_target()
        {
            dialog.close();
        }
    };
    // Mounted only while open, so closing stops playback and loading.
    let video = move || {
        open.get().then(|| {
            view! {
                <video
                    src=video_url
                    controls=true
                    autoplay=true
                    class=VIDEO_CLASS
                    title=title
                >
                    {copy::UNSUPPORTED}
                </video>
            }
        })
    };
    view! {
        <Chip
            icon=&icons::PLAY
            on_click=show
            aria_label=Signal::derive(move || format!("{}: {}", copy::PLAY, title.read()))
            class=BADGE_CLASS
        >
            {copy::PLAY}
        </Chip>
        <dialog
            node_ref=dialog
            class=DIALOG_CLASS
            on:close=move |_| open.set(false)
            on:click=on_click
        >
            {video}
        </dialog>
    }
}
