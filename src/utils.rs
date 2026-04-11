use wasm_bindgen::prelude::*;
use web_sys::{Clipboard, Document, window};

/// Get the window.document or return an error.
pub fn get_document() -> Result<Document, JsValue> {
    window()
        .ok_or_else(|| JsValue::from("no window found"))?
        .document()
        .ok_or_else(|| JsValue::from("no document found"))
}

/// Get the window.navigator.clipboard or return an error.
pub fn get_clipboard() -> Result<Clipboard, JsValue> {
    let window = window().ok_or_else(|| JsValue::from("no window found"))?;
    Ok(window.navigator().clipboard())
}
