use leptos::prelude::window;
use oi_core::utils::random_id::random_id;
use oi_core::utils::random_id_config::RANDOM_ID_BYTES;
use wasm_bindgen::JsValue;

/// A new id for something the user made, unique for good.
pub fn new_random_id() -> Result<String, JsValue> {
    let mut bytes = [0; RANDOM_ID_BYTES];
    window()
        .crypto()?
        .get_random_values_with_u8_array(&mut bytes)?;
    Ok(random_id(bytes))
}
