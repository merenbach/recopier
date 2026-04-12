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

    pub fn created_at_timestamp(&self) -> String {
        self.created_at
            .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
    }

    pub fn is_hidden(&self) -> bool {
        self.hidden_at.is_some()
    }

    pub fn hidden_at_timestamp(&self) -> Option<String> {
        if let Some(datetime) = self.hidden_at {
            Some(datetime.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
        } else {
            None
        }
    }

    /// Hide this clipping.
    pub fn hide(&mut self) {
        self.hidden_at = Some(Utc::now())
    }

    /// Show this clipping.
    pub fn show(&mut self) {
        self.hidden_at = None
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AppState {
    pub items: BTreeMap<Uuid, Clipping>,

    pub reverse: bool,
    pub show_hidden: bool,
    pub trim_spaces: bool,
    pub show_debug: bool,
    // other stuff worth persisting
}

impl AppState {
    // pub fn items_json(self) -> Result<String, Error> {
    //     serde_json::to_string(&self.items).map_err(|e| "could not export")
    // }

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

    /// Add a new clipping with the given string, optionally trimming spaces.
    /// Add will replace any existing clippings with the same contents.
    pub fn add_one(&mut self, x: &str, trim: bool) {
        let trimmed = if trim { x.trim() } else { &x };

        if trimmed.is_empty() {
            return;
        }

        let item = Clipping::new(&trimmed);
        self.items.retain(|_, y| y.text != trimmed);
        // _ = self.items.push(item);
        _ = self.items.insert(Uuid::now_v7(), item);

        // self.items.sort_by_key(|x| Reverse(x.touched_at.get()));
        // self.items.dedup_by_key(|x| x.text); // not so useful with retain() call above
    }

    /// Delete all hidden clippings.
    pub fn delete_all_hidden(&mut self) {
        self.items.retain(|_, x| !x.is_hidden())
    }

    /// Delete a clipping matching the given UUID.
    /// Returns a boolean indicating whether a clipping was found to delete.
    pub fn delete_one(&mut self, id: &Uuid) -> bool {
        self.items.remove(&id).is_some()
    }

    /// Hide all clippings.
    pub fn hide_all(&mut self) {
        for x in self.items.values_mut() {
            x.hide()
        }
    }

    /// Hide one clipping.
    /// Returns `true` if a clipping was found, `false` otherwise.
    pub fn hide_one(&mut self, id: &Uuid) -> bool {
        if let Some(x) = self.items.get_mut(&id) {
            x.hide();
            true
        } else {
            false
        }
    }

    /// Show all clippings.
    pub fn show_all(&mut self) {
        for x in self.items.values_mut() {
            x.show()
        }
    }

    /// Show one clipping.
    /// Returns `true` if a clipping was found, `false` otherwise.
    pub fn show_one(&mut self, id: &Uuid) -> bool {
        if let Some(x) = self.items.get_mut(&id) {
            x.show();
            true
        } else {
            false
        }
    }

    // /// Touch an item to update its Uuid.
    // TODO: shouldn't this replace created at?
    // pub fn touch(&mut self, id: &Uuid) {
    //     if let Some(x) = self.items.remove(&id) {
    //         _ = self.items.insert(Uuid::now_v7(), x);
    //     }
    // }
}
