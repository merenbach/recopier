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
pub struct Clipping {
    pub created_at: DateTime<Utc>,
    pub text: String,
    pub hidden_at: Option<DateTime<Utc>>,
}

impl Clipping {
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

    pub fn hide(&mut self) {
        self.hidden_at = Some(Utc::now())
    }

    pub fn show(&mut self) {
        self.hidden_at = None
    }

    pub fn hidden_at_timestamp(&self) -> String {
        if let Some(datetime) = self.hidden_at {
            datetime.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
        } else {
            "".to_string()
        }
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AppState {
    pub items: BTreeMap<Uuid, Clipping>,

    pub reverse: bool,
    pub show_hidden: bool,
    pub trim_spaces: bool,
    // other stuff worth persisting
}

impl AppState {
    pub fn filtered(self) -> Vec<(Uuid, Clipping)> {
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

    pub fn delete_one(&mut self, id: &Uuid) {
        _ = self.items.remove(&id);
    }

    pub fn hide_all(&mut self) {
        for x in self.items.values_mut() {
            x.hide()
        }
    }

    pub fn show_all(&mut self) {
        for x in self.items.values_mut() {
            x.show()
        }
    }

    pub fn delete_all(&mut self) {
        self.items.clear()
    }

    pub fn delete_hidden(&mut self) {
        self.items.retain(|_, x| !x.is_hidden())
    }
}
