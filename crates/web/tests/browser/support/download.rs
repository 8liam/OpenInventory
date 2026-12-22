use super::click;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::js_sys::{Function, Promise, Uint8Array};
use web_sys::{Blob, HtmlAnchorElement, HtmlElement};

#[wasm_bindgen]
extern "C" {
    type Fetched;
    #[wasm_bindgen(js_name = fetch)]
    fn fetch(url: &str) -> Promise;
    #[wasm_bindgen(method)]
    fn blob(this: &Fetched) -> Promise;
}

/// Puts `sink` in place of a click on any link and returns what undoes it. A download link is
/// never in the document, so no listener could see its click.
const INTERCEPT: &str = "
    const { prototype } = HTMLAnchorElement;
    const click = prototype.click;
    prototype.click = function () { sink(this); };
    return () => { prototype.click = click; };";

/// The file a button gave the browser to save.
pub struct Download {
    pub name: String,
    pub mime_type: String,
    pub text: String,
}

/// Clicks `button` and catches the file.
pub async fn download(button: &HtmlElement) -> Download {
    let caught: Rc<RefCell<Option<HtmlAnchorElement>>> = Rc::default();
    let sink = Rc::clone(&caught);
    let sink = Closure::<dyn FnMut(HtmlAnchorElement)>::new(move |link| {
        *sink.borrow_mut() = Some(link);
    });
    let restore = Function::new_with_args("sink", INTERCEPT)
        .call1(&JsValue::NULL, sink.as_ref())
        .unwrap();
    click(button).await;
    restore
        .unchecked_into::<Function>()
        .call0(&JsValue::NULL)
        .unwrap();

    let link = caught.borrow_mut().take().unwrap();
    let response: Fetched = resolved(fetch(&link.href())).await.unchecked_into();
    let blob: Blob = resolved(response.blob()).await.unchecked_into();
    let bytes = Uint8Array::new(&resolved(blob.array_buffer()).await);
    Download {
        name: link.download(),
        mime_type: blob.type_(),
        // Not `blob.text()`, which drops the byte order mark.
        text: String::from_utf8(bytes.to_vec()).unwrap(),
    }
}

async fn resolved(promise: Promise) -> JsValue {
    JsFuture::from(promise).await.unwrap()
}
