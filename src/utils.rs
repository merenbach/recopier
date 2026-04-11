use chrono::Utc;
use gloo_file::futures::{read_as_bytes, read_as_text};
use gloo_file::{Blob, FileList, ObjectUrl};
use leptos::prelude::codee::string::JsonSerdeCodec;
use leptos::prelude::*;
use leptos_use::storage::use_local_storage;
use std::collections::BTreeMap;
use uuid::Uuid;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_futures::spawn_local;
use web_sys::{
    Clipboard, Document, FileReader, HtmlAnchorElement, HtmlInputElement, Navigator, console,
    window,
};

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
