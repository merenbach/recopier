// MIT License
//
// Copyright (c) 2026 Andrew Merenbach
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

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

const EXPORT_FILENAME: &str = "data.json";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Entry {
    created_at: DateTime<Utc>,
    text: String,
    hidden_at: Option<DateTime<Utc>>,
}

impl Entry {
    fn new(text: &str) -> Self {
        Self {
            created_at: Utc::now(),
            text: text.to_string(),
            hidden_at: None,
        }
    }

    fn is_hidden(&self) -> bool {
        self.hidden_at.is_some()
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
struct AppState {
    items: BTreeMap<Uuid, Entry>,

    reverse: bool,
    show_hidden: bool,
    trim_spaces: bool,
    // other stuff worth persisting
}

impl AppState {
    fn filtered(self) -> Vec<(Uuid, Entry)> {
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

fn copy_text(x: &str) {
    let text_to_copy = x.to_string();
    spawn_local(async move {
        let window = window().expect("should have a window in this context");
        let navigator = window.navigator();

        let clipboard = navigator.clipboard();

        // The write_text method returns a Promise, which is converted to a JsFuture
        let promise = clipboard.write_text(&text_to_copy);

        // Await the promise result
        match JsFuture::from(promise).await {
            Ok(_) => console::log_1(&JsValue::from_str("Text copied to clipboard!")),
            // Ok(_) => console::log_1(&format!("Copied text to clipboard: {}", &text_to_copy).into()),
            Err(err) => console::error_1(&format!("Failed to copy text: {:?}", err).into()),
        }
    });
}

/// A List representing the contents of the clipboard manager.
#[component]
pub fn List() -> impl IntoView {
    let (state, set_state, _dispose) =
        use_local_storage::<AppState, JsonSerdeCodec>("app-state-key");

    let on_copy_item = move |ev| {
        let input = event_target_value(&ev);
        if let Some(id) = Uuid::try_parse(&input).ok() {
            if let Some(item) = state.get().items.get(&id) {
                copy_text(&item.text);
            }
        }
    };

    let on_hide_item = move |ev| {
        if let Some(id) = Uuid::try_parse(&event_target_value(&ev)).ok() {
            set_state.update(|s| {
                if let Some(x) = s.items.get_mut(&id) {
                    x.hidden_at = Some(Utc::now());
                }
            });
        }
    };

    let on_show_item = move |ev| {
        if let Some(id) = Uuid::try_parse(&event_target_value(&ev)).ok() {
            set_state.update(|s| {
                if let Some(x) = s.items.get_mut(&id) {
                    x.hidden_at = None;
                }
            });
        }
    };

    let on_dispose = move |_| {
        _dispose();
    };

    /*let on_toggle_hidden_status_for_item = move |ev| {
        let text = event_target_value(&ev);
        set_state.update(|s| {
            let x = Entry::new(&text);
            if let Some(mut y) = s.take(&x) {
                y.is_hidden = !y.is_hidden;
                _ = s.insert(y);
            }
        });
    };*/

    /*let on_cut_item = move |ev| {
        let text_to_cut = event_target_value(&ev);

        set_state.update(|s| {
            // new stuff
            //

            // _ = s.remove(&text_to_cut);
            let x = Entry::new(&text_to_cut);
            if let Some(mut y) = s.take(&x) {
                y.is_hidden = true;
                _ = s.insert(y);
            }

            //
            // end new stuff

            _ = s.names.remove(&text_to_cut);
            console::log_1(&format!("Removed item: {}", &text_to_cut).into());
        });
        copy_text(&text_to_cut);
    };*/

    let on_hide_all = move |_| {
        set_state.update(|s| {
            for x in s.items.values_mut() {
                x.hidden_at = Some(Utc::now());
            }
        });
    };

    let on_show_all = move |_| {
        set_state.update(|s| {
            for x in s.items.values_mut() {
                x.hidden_at = None;
            }
        });
    };

    let on_clear_items = move |_| {
        set_state.update(|s| s.items.clear());
    };

    let on_clear_hidden_items = move |_| {
        set_state.update(|s| s.items.retain(|_, x| !x.is_hidden()));
    };

    let count_entries = move || {
        state
            .read()
            .items
            .values()
            .filter(|&x| !x.is_hidden())
            .count()
    };

    let is_empty = move || state.get().items.is_empty();
    let is_empty_shown = move || {
        state
            .get()
            .items
            .values()
            .filter(|x| !x.is_hidden())
            .next()
            .is_none()
    };
    let is_empty_hidden = move || {
        state
            .get()
            .items
            .values()
            .filter(|x| x.is_hidden())
            .next()
            .is_none()
    };

    let on_export_items = move |_| {
        // TODO: how important are async and spawn_local here?
        spawn_local(async move {
            console::log_1(&JsValue::from_str("Exporting!"));
            let exportable = serde_json::to_string(&state.get().items);
            match exportable {
                Ok(json_string) => {
                    console::log_1(&JsValue::from_str(&json_string));

                    // let encoded = urlencoding::encode(&json_string);
                    // let data_uri = format!("data:application/json;charset=utf-8,{}", encoded);
                    // let json_str = serde_json::to_string(&state.get().names).map_err(|e| e.to_string())?;
                    /*let json_str = serde_json::to_string(&state.get().items)
                    .map_err(|e| e.to_string())
                    .unwrap();*/

                    // let object_url = create_object_url_from_string(&json_str);
                    let blob =
                        Blob::new_with_options(json_string.as_str(), Some("application/json"));
                    let object_url = ObjectUrl::from(blob);

                    // 3. Create anchor, 4. Simulate click
                    let window = web_sys::window().expect("should have a window in this context");
                    let document = window.document().unwrap();
                    let link = document.create_element("a").unwrap();
                    match link.dyn_into::<HtmlAnchorElement>() {
                        Ok(link) => {
                            link.set_href(object_url.as_ref());
                            link.set_download(EXPORT_FILENAME);
                            link.click();

                            link.remove();
                        }
                        Err(e) => {
                            console::error_1(
                                &format!("Failed to create download link: {:?}", e).into(),
                            );
                        }
                    };
                    // console::log_1(&JsValue::from_str("Exporting!"));
                }
                Err(e) => {
                    console::error_1(&format!("Failed to read text: {:?}", e).into());
                }
            };

            /*let array = js_sys::Uint8Array::from(text_bytes.as_slice());
            let blob_parts = js_sys::Array::new();
            blob_parts.push(&array);

            let mut blob_property_bag = BlobPropertyBag::new();
            blob_property_bag.type_("text/plain");

            let blob = Blob::new_with_u8_array_sequence_and_options(
                &blob_parts,
                &blob_property_bag
            ).expect("Failed to create blob");

                    // 2. Create an object URL
            let url = Url::create_object_url_with_blob(&blob).expect("Failed to create object URL");

            // 3. Create a link element and trigger download
            let link = document.create_element("a").expect("Failed to create anchor element");
            link.set_attribute("href", &url).expect("Failed to set href");
            link.set_attribute("download", "my_download_file.txt").expect("Failed to set download attribute");

            // Append to body and click
            document.body().expect("body not found").append_child(&link).expect("Failed to append link");
            link.dyn_ref::<web_sys::HtmlElement>().expect("Failed to cast to HtmlElement").click();

            // Cleanup: remove link and revoke object URL
            document.body().expect("body not found").remove_child(&link).expect("Failed to remove link");
            Url::revoke_object_url(&url).expect("Failed to revoke object URL");
            */
        });
    };

    let on_paste_item = move |_| {
        spawn_local(async move {
            let window = window().expect("should have a window in this context");
            let navigator = window.navigator();
            let clipboard = navigator.clipboard();
            let promise = clipboard.read_text();

            // Await the promise result
            match JsFuture::from(promise).await {
                Ok(x) => {
                    console::log_1(&JsValue::from_str("Text read from clipboard!"));
                    if let Some(pasted) = x.as_string() {
                        let trimmed = if state.with(|s| s.trim_spaces) {
                            pasted.trim()
                        } else {
                            &pasted
                        };
                        set_state.update(|s| {
                            // No blanks
                            if trimmed.is_empty() {
                                return;
                            }

                            let item = Entry::new(&trimmed);
                            s.items.retain(|_, x| x.text != trimmed);
                            // _ = s.items.push(item);
                            _ = s.items.insert(Uuid::now_v7(), item);

                            // s.items.sort_by_key(|x| Reverse(x.touched_at.get()));
                            // s.dedup_by_key(|x| x.text); // not so useful with retain() call above
                        });
                    }
                }
                Err(err) => console::error_1(&format!("Failed to read text: {:?}", err).into()),
            }
        });
    };

    let on_delete_item = move |ev| {
        let input = event_target_value(&ev);

        match Uuid::try_parse(&input) {
            Ok(id) => {
                set_state.update(|s| {
                    _ = s.items.remove(&id);
                });
            }
            Err(e) => console::error_1(&format!("Failed to delete item: {:?}", e).into()),
        }
    };

    let on_touch_item = move |ev| {
        let input = event_target_value(&ev);

        match Uuid::try_parse(&input) {
            Ok(id) => {
                set_state.update(|s| {
                    if let Some(mut x) = s.items.remove(&id) {
                        _ = s.items.insert(Uuid::now_v7(), x);
                    }
                });
            }
            Err(e) => console::error_1(&format!("Failed to touch item: {:?}", e).into()),
        }
    };

    let handle_files_upload = move |ev| {
        let input: HtmlInputElement = event_target(&ev);
        spawn_local(async move {
            if let Some(file_list) = input.files() {
                let files: FileList = file_list.into();
                // Iterate over selected files
                for file in files.iter() {
                    console::log_1(&JsValue::from_str(&format!(
                        "Processing file: {}",
                        file.name()
                    )));
                    match read_as_text(file).await {
                        Ok(data) => {
                            console::log_1(&JsValue::from_str(&format!(
                                "Successfully read {} bytes. Content: {}",
                                data.len(),
                                data,
                            )));
                            let import: BTreeMap<Uuid, Entry> =
                                serde_json::from_str(&data).unwrap();
                            set_state.update(|s| {
                                for (id, entry) in import {
                                    _ = s.items.insert(id, entry);
                                }
                            });
                            input.set_value("");
                        }
                        Err(e) => {
                            console::log_1(&JsValue::from_str(&format!(
                                "Error reading file: {:?}",
                                e
                            )));
                        }
                    }
                }
            }
        });
    };

    /*
         let handle_input = move |ev: web_sys::Event| {
           let target = event_target_text(&ev);
           set_content.set(target);
       };
    */

    // TODO: can we do the reversal (if any) here?
    let filtered_items = move || state.get().filtered();

    // let reverse_sort_direction = move |_| {
    //     set_state.update(|s| {
    //         s.reverse = true;
    //     })
    // };
    let on_set_show_hidden = move |ev| {
        let checked = event_target_checked(&ev);
        set_state.update(|s| s.show_hidden = checked);
    };

    let on_set_reverse_list = move |ev| {
        let checked = event_target_checked(&ev);
        set_state.update(|s| s.reverse = checked);
    };

    let on_set_trim_spaces = move |ev| {
        let checked = event_target_checked(&ev);
        set_state.update(|s| s.trim_spaces = checked);
    };

    view! {
        <h2>"Entries ("{count_entries}")"</h2>
        <menu class="text-buttons">
            <li>
                <button on:click=on_paste_item>"Paste"</button>
            </li>
        </menu>
        <div class="buttons">
            <label>
                <input
                    type="checkbox"
                    on:change=on_set_show_hidden
                    prop:checked=move || state.get().show_hidden
                />
                "Show hidden"
            </label>
            <label>
                <input
                    type="checkbox"
                    on:change=on_set_reverse_list
                    prop:checked=move || state.get().reverse
                />
                "Reverse sort"
            </label>
            <label>
                <input
                    type="checkbox"
                    on:change=on_set_trim_spaces
                    prop:checked=move || state.get().trim_spaces
                />
                // <input type="checkbox" bind:checked=state.get().reverse />
                "Trim spaces on paste"
            </label>
        </div>

        <dl class="entries">
            <For
                each=filtered_items
                key=|(item_id, item)| (item_id.to_string(), item.is_hidden())
                children=move |(item_id, item)| {
                    let fallbacktext = item.text.clone();
                    let maintext = item.text.clone();
                    view! {
                        <Show
                            when=move || !item.is_hidden()
                            fallback=move || {
                                view! {
                                    <dt>
                                        <del>{fallbacktext.clone()}</del>
                                    </dt>
                                    <dd>
                                        <menu class="text-buttons">
                                            <li>
                                                <button
                                                    on:click=on_show_item
                                                    prop:value=item_id.to_string()
                                                >
                                                    "Show"
                                                </button>
                                            </li>

                                            <li>
                                                <button
                                                    on:click=on_delete_item
                                                    prop:value=item_id.to_string()
                                                >
                                                    "Delete"
                                                </button>
                                            </li>
                                        </menu>
                                    </dd>
                                }
                            }
                        >
                            <dt>{maintext.clone()}</dt>
                            <dd>
                                <menu class="text-buttons">
                                    <li>
                                        <button
                                            on:click=on_hide_item
                                            prop:value=item_id.to_string()
                                        >
                                            "Hide"
                                        </button>
                                    </li>

                                    <li>
                                        <button
                                            on:click=on_copy_item
                                            prop:value=item_id.to_string()
                                        >
                                            "Copy"
                                        </button>
                                    </li>

                                    <li>
                                        <button
                                            on:click=on_touch_item
                                            prop:value=item_id.to_string()
                                        >
                                            "Touch"
                                        </button>
                                    </li>
                                </menu>
                            </dd>
                        </Show>
                    }
                }
            />
        </dl>

        <details>
            <summary>"Advanced"</summary>
            <menu class="text-buttons">
                <li>
                    <button on:click=on_clear_items prop:disabled=is_empty>
                        "Clear"
                    </button>
                </li>
                <li>
                    <button on:click=on_hide_all prop:disabled=is_empty_shown>
                        "Hide all"
                    </button>
                </li>
                <li>
                    <button on:click=on_show_all prop:disabled=is_empty_hidden>
                        "Show all"
                    </button>
                </li>
                <li>
                    <button on:click=on_export_items prop:disabled=is_empty>
                        "Export"
                    </button>
                </li>
                <li>
                    <button on:click=on_dispose>"Debug delete"</button>
                </li>
                <li>
                    <button on:click=on_clear_hidden_items prop:disabled=is_empty_hidden>
                        "Clear hidden"
                    </button>
                </li>
                <li>
                    <input type="file" on:change=handle_files_upload multiple />
                </li>
            </menu>
        </details>
    }
}
