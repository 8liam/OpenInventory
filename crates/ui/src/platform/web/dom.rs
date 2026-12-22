use crate::platform::Download;
use js_sys::{Array, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, BlobPropertyBag, Document, HtmlAnchorElement, Response, Url, Window};

/// What the page's performance timeline calls the first frame with data in it. CI reads it.
const FIRST_PICTURE_MARK: &str = "openinventory:first-picture";

pub fn window() -> Option<Window> {
    web_sys::window()
}

pub fn document() -> Result<Document, JsValue> {
    window()
        .and_then(|window| window.document())
        .ok_or_else(|| JsValue::from_str("there is no document"))
}

/// What the browser threw, in its own words.
pub fn describe(cause: &JsValue) -> String {
    cause.dyn_ref::<js_sys::Error>().map_or_else(
        || format!("{cause:?}"),
        |error| String::from(error.message()),
    )
}

/// The bytes at `path`, for files this app is served with.
pub async fn fetch_bytes(path: &str) -> Result<Vec<u8>, String> {
    let fetched = async {
        let window = window().ok_or_else(|| JsValue::from_str("there is no window"))?;
        let response = JsFuture::from(window.fetch_with_str(path)).await?;
        let response: Response = response.unchecked_into();
        if !response.ok() {
            return Err(JsValue::from_str("it is missing"));
        }
        JsFuture::from(response.array_buffer()?).await
    };
    let buffer = fetched.await.map_err(|cause| describe(&cause))?;
    Ok(Uint8Array::new(&buffer).to_vec())
}

/// Marks the moment the page first drew the user's data.
pub fn note_first_picture() {
    if let Some(performance) = window().and_then(|window| window.performance()) {
        // A mark that is not made is only missed by the measurement.
        let _ = performance.mark(FIRST_PICTURE_MARK);
    }
}

pub fn save(download: &Download) -> Result<(), JsValue> {
    let options = BlobPropertyBag::new();
    options.set_type(download.mime_type);
    let parts = Array::of1(&download.content.as_str().into());
    let blob = Blob::new_with_str_sequence_and_options(&parts, &options)?;
    let url = Url::create_object_url_with_blob(&blob)?;
    let link: HtmlAnchorElement = document()?.create_element("a")?.unchecked_into();
    link.set_href(&url);
    link.set_download(&download.name);
    link.click();
    // The browser has its own hold on the file once the click is handled.
    Url::revoke_object_url(&url)
}
