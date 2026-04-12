use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Clipboard, Document, Window, window};

/// Get the window or return an error.
fn get_window() -> Result<Window, JsValue> {
    window().ok_or_else(|| JsValue::from("no window found"))
}

/// Get the window.document or return an error.
pub fn get_document() -> Result<Document, JsValue> {
    get_window()?
        .document()
        .ok_or_else(|| JsValue::from("no window.document found"))
}

/// Get the window.navigator.clipboard or return an error.
fn get_clipboard() -> Result<Clipboard, JsValue> {
    let window = get_window()?;
    Ok(window.navigator().clipboard())
}

/// Get clipboard text contents.
pub async fn get_clipboard_text() -> Result<String, JsValue> {
    let clipboard = get_clipboard()?;
    let promise = clipboard.read_text();
    let x = JsFuture::from(promise).await?;
    x.as_string()
        .ok_or_else(|| JsValue::from("could not read text from clipboard"))
}

/// Set clipboard text contents.
pub async fn set_clipboard_text(x: &str) -> Result<(), JsValue> {
    let clipboard = get_clipboard()?;
    let promise = clipboard.write_text(&x);
    _ = JsFuture::from(promise).await?;
    Ok(())
}
