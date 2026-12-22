use js_sys::Array;
use leptos::prelude::{document, set_timeout};
use std::time::Duration;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

/// How long the browser gets to start reading the file before its memory is released. Safari
/// reads it late.
const REVOKE_DELAY: Duration = Duration::from_secs(10);

/// Saves `content` as a file, as if a link to it had been clicked.
pub fn download_text(name: &str, mime_type: &str, content: &str) {
    if let Err(error) = try_download(name, mime_type, content) {
        leptos::logging::error!("could not save {name}: {error:?}");
    }
}

fn try_download(name: &str, mime_type: &str, content: &str) -> Result<(), JsValue> {
    let options = BlobPropertyBag::new();
    options.set_type(mime_type);
    let parts = Array::of1(&content.into());
    let blob = Blob::new_with_str_sequence_and_options(&parts, &options)?;
    let url = Url::create_object_url_with_blob(&blob)?;
    let link: HtmlAnchorElement = document().create_element("a")?.unchecked_into();
    link.set_href(&url);
    link.set_download(name);
    link.click();
    // Not tied to the component: the download outlives it.
    set_timeout(
        move || {
            // Fails only for something that is not a URL.
            let _ = Url::revoke_object_url(&url);
        },
        REVOKE_DELAY,
    );
    Ok(())
}
