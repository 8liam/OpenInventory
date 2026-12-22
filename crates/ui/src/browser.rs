use crate::app::{Fonts, open_window, prepare};
use crate::assets::Assets;
use crate::platform::web::{WebHost, fetch_bytes, reload_when_lost};
use futures::future::join_all;
use gpui::ApplicationHandle;
use std::borrow::Cow;
use std::cell::RefCell;

/// GPUI has no fonts of its own in the browser. The page's folder has these.
const FONT_FILES: [&str; 6] = [
    "/fonts/Inter-Regular.ttf",
    "/fonts/Inter-Medium.ttf",
    "/fonts/Inter-SemiBold.ttf",
    "/fonts/JetBrainsMono-Regular.ttf",
    "/fonts/JetBrainsMono-Medium.ttf",
    "/fonts/Newsreader-Regular.ttf",
];

thread_local! {
    /// The app lives as long as the page; letting go of the handle would end it.
    static RUNNING: RefCell<Option<ApplicationHandle>> = const { RefCell::new(None) };
}

async fn fonts() -> Fonts {
    let files = join_all(FONT_FILES.map(fetch_bytes)).await;
    let read = FONT_FILES.iter().zip(files).filter_map(|(file, bytes)| {
        let missing = |error: &String| tracing::error!("{file}: {error}");
        bytes.inspect_err(missing).ok().map(Cow::Owned)
    });
    read.collect()
}

pub fn run() {
    gpui_platform::web_init();
    reload_when_lost();
    wasm_bindgen_futures::spawn_local(async {
        // Text laid out before its font is there would keep the wrong one.
        let fonts = fonts().await;
        let application = gpui_platform::single_threaded_web().with_assets(Assets);
        let handle = application.run_embedded(|cx| {
            prepare(WebHost::shared(), fonts, cx);
            open_window(cx);
        });
        RUNNING.set(Some(handle));
    });
}
