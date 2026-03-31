use chrono::{DateTime, Utc};
use gloo_file::futures::{read_as_bytes, read_as_text};
use gloo_file::{Blob, FileList, ObjectUrl};
use leptos::prelude::codee::string::JsonSerdeCodec;
use leptos::prelude::*;
use leptos_use::storage::use_local_storage;
use serde::{Deserialize, Serialize};
use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_futures::spawn_local;
use web_sys::{FileReader, HtmlAnchorElement, HtmlInputElement, console, window};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub created_at: DateTime<Utc>,
    pub text: String,
    pub hidden_at: Option<DateTime<Utc>>,
}

impl Entry {
    pub fn new(text: &str) -> Self {
        Self {
            created_at: Utc::now(),
            text: text.to_string(),
            hidden_at: None,
        }
    }

    pub fn is_hidden(&self) -> bool {
        self.hidden_at.is_some()
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AppState {
    pub items: BTreeMap<Uuid, Entry>,

    pub reverse: bool,
    pub show_hidden: bool,
    pub trim_spaces: bool,
    // other stuff worth persisting
}

impl AppState {
    pub fn filtered(self) -> Vec<(Uuid, Entry)> {
        let items = self
            .items
            .into_iter()
            .filter(|(_, n)| self.show_hidden || !n.is_hidden());

        if self.reverse {
            items.rev().collect()
        } else {
            items.collect()
        }
    }
}
