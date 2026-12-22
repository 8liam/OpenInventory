use crate::support::{sleep, until};
use oi_web::client::preload_images;
use oi_web::loaded_images::{is_image_loaded, mark_image_loaded};
use std::time::Duration;
use wasm_bindgen_test::wasm_bindgen_test;

/// A one-pixel picture; `name` makes its URL one of a kind.
fn picture(name: &str) -> String {
    format!(
        "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' id='{name}' width='1' height='1'/>"
    )
}

#[wasm_bindgen_test]
async fn preloaded_images_count_as_loaded_once_the_browser_has_them() {
    let pictures: Vec<_> = (0..25).map(|index| picture(&format!("p{index}"))).collect();
    let broken = "data:image/png,nothing".to_owned();
    assert!(!is_image_loaded(&pictures[0]));
    preload_images(pictures.iter().cloned().chain([broken.clone()]));
    until(|| pictures.iter().all(|url| is_image_loaded(url))).await;
    sleep(Duration::from_millis(50)).await;
    assert!(!is_image_loaded(&broken));
}

#[wasm_bindgen_test]
fn a_thumb_that_loaded_itself_is_remembered() {
    let url = picture("thumb");
    assert!(!is_image_loaded(&url));
    mark_image_loaded(url.clone());
    assert!(is_image_loaded(&url));
}
