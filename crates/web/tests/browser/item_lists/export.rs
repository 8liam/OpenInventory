//! `export-items.test.tsx`, ported.

use super::samples::priced;
use crate::support::{all, button, click, mount};
use leptos::prelude::*;
use oi_web::components::export_items::{
    CSV_LABEL, CSV_MIME_TYPE, ExportItems, JSON_LABEL, JSON_MIME_TYPE,
};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::js_sys::{Array, Function, Reflect};
use web_sys::{Blob, HtmlButtonElement};

/// Collects what would be saved instead of saving it, and hands back how to undo that.
const CATCH_DOWNLOADS: &str = "
    const click = HTMLAnchorElement.prototype.click;
    const create = URL.createObjectURL;
    let last = null;
    URL.createObjectURL = (blob) => { last = blob; return create.call(URL, blob); };
    HTMLAnchorElement.prototype.click = function () { saved.push([this.download, last]); };
    return () => {
        HTMLAnchorElement.prototype.click = click;
        URL.createObjectURL = create;
    };";

struct Downloads {
    saved: Array,
    restore: Function,
}

impl Downloads {
    fn catch() -> Self {
        let saved = Array::new();
        let install = Function::new_with_args("saved", CATCH_DOWNLOADS);
        let restore = install.call1(&JsValue::NULL, &saved).unwrap();
        Self {
            saved,
            restore: restore.unchecked_into(),
        }
    }

    /// The name, type and text of the only file.
    async fn only(&self) -> (String, String, String) {
        assert_eq!(self.saved.length(), 1);
        let file = self.saved.get(0);
        let part = |index: u32| Reflect::get_u32(&file, index).unwrap();
        let blob: Blob = part(1).unchecked_into();
        let text = JsFuture::from(blob.text()).await.unwrap();
        (
            part(0).as_string().unwrap(),
            blob.type_(),
            text.as_string().unwrap(),
        )
    }
}

impl Drop for Downloads {
    fn drop(&mut self) {
        let _ = self.restore.call0(&JsValue::NULL);
    }
}

#[wasm_bindgen_test]
async fn the_buttons_save_the_items_as_csv_and_json() {
    let host = mount(|| {
        let items = vec![priced("a", "AK-47 | Redline", Some(12.5))];
        view! { <ExportItems items=items currency="USD" /> }
    })
    .await;
    for (label, mime_type, extension) in [
        (CSV_LABEL, CSV_MIME_TYPE, ".csv"),
        (JSON_LABEL, JSON_MIME_TYPE, ".json"),
    ] {
        let downloads = Downloads::catch();
        click(&button(&host, label)).await;
        let (name, kind, text) = downloads.only().await;
        assert!(name.ends_with(extension), "{name}");
        assert_eq!(kind, mime_type);
        assert!(text.contains("AK-47 | Redline"), "{text}");
    }
}

#[wasm_bindgen_test]
async fn with_nothing_to_export_both_buttons_are_disabled() {
    let host = mount(|| view! { <ExportItems items=vec![] currency="USD" /> }).await;
    let buttons = all(&host, "button");
    assert_eq!(buttons.len(), 2);
    for button in buttons {
        assert!(button.unchecked_into::<HtmlButtonElement>().disabled());
    }
}
