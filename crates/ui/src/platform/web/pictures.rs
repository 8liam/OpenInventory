use super::dom::{describe, document};
use crate::platform::{PictureError, PictureSource};
use gpui::RenderImage;
use js_sys::Reflect;
use std::sync::Arc;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlImageElement};

/// `web-sys` has no method for it.
const SMOOTHING_PROPERTY: &str = "imageSmoothingQuality";
const BEST_SMOOTHING: &str = "high";

/// Lets the browser fetch, decode and scale the picture, then takes the pixels.
pub async fn load(source: PictureSource) -> Result<Arc<RenderImage>, PictureError> {
    let pixels = pixels(&source).await;
    source.render(pixels.map_err(|cause| PictureError::new(describe(&cause)))?)
}

async fn pixels(source: &PictureSource) -> Result<Vec<u8>, JsValue> {
    let image = HtmlImageElement::new()?;
    image.set_src(&source.path());
    JsFuture::from(image.decode()).await?;

    let canvas: HtmlCanvasElement = document()?.create_element("canvas")?.unchecked_into();
    canvas.set_width(source.side);
    canvas.set_height(source.side);
    let context = canvas.get_context("2d")?;
    let context: CanvasRenderingContext2d = context
        .ok_or_else(|| JsValue::from_str("the browser has no 2D canvas"))?
        .unchecked_into();
    Reflect::set(&context, &SMOOTHING_PROPERTY.into(), &BEST_SMOOTHING.into())?;
    let place = source.fit(image.natural_width(), image.natural_height());
    context.draw_image_with_html_image_element_and_dw_and_dh(
        &image,
        place.x.into(),
        place.y.into(),
        place.width.into(),
        place.height.into(),
    )?;
    let side = f64::from(source.side);
    Ok(context.get_image_data(0.0, 0.0, side, side)?.data().0)
}
