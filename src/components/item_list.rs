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

use crate::state::{AppState, Clipping};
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
use web_sys::{FileReader, HtmlAnchorElement, HtmlInputElement, console, window};

const EXPORT_FILENAME: &str = "data.json";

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

fn export_text(x: &str) {
    // TODO: how important are async and spawn_local here?
    let json_string = x.to_string();
    spawn_local(async move {
        // console::log_1(&JsValue::from_str(&x));

        // let encoded = urlencoding::encode(&json_string);
        // let data_uri = format!("data:application/json;charset=utf-8,{}", encoded);
        // let json_str = serde_json::to_string(&state.get().names).map_err(|e| e.to_string())?;
        /*let json_str = serde_json::to_string(&state.get().items)
        .map_err(|e| e.to_string())
        .unwrap();*/

        // let object_url = create_object_url_from_string(&json_str);
        let blob = Blob::new_with_options(json_string.as_str(), Some("application/json"));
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
                console::error_1(&format!("Failed to create download link: {:?}", e).into());
            }
        };
        // console::log_1(&JsValue::from_str("Exporting!"));
    });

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
}

/// A List representing the contents of the clipboard manager.
#[component]
pub fn List() -> impl IntoView {
    let (state, set_state, delete_state) =
        use_local_storage::<AppState, JsonSerdeCodec>("app-state-key");

    let on_copy_item = move |id: &Uuid| {
        if let Some(item) = state.get().items.get(&id) {
            copy_text(&item.text);
        }
    };

    let on_hide_item = move |id: &Uuid| {
        set_state.update(|s| {
            if let Some(x) = s.items.get_mut(&id) {
                x.hide()
            }
        })
    };

    let on_show_item = move |id: &Uuid| {
        set_state.update(|s| {
            if let Some(x) = s.items.get_mut(&id) {
                x.show()
            }
        })
    };

    let on_dispose = move |_| {
        delete_state();
    };

    /*let on_toggle_hidden_status_for_item = move |ev| {
        let text = event_target_value(&ev);
        set_state.update(|s| {
            let x = Clipping::new(&text);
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
            let x = Clipping::new(&text_to_cut);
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

    let on_hide_all = move |_| set_state.update(|s| s.hide_all());
    let on_show_all = move |_| set_state.update(|s| s.show_all());

    let on_clear_hidden_items = move |_| set_state.update(|s| s.delete_hidden());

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
        let exportable = serde_json::to_string(&state.get().items);
        match exportable {
            Ok(json_string) => {
                console::log_1(&JsValue::from_str("Exporting!"));
                export_text(&json_string);
            }
            Err(e) => {
                console::error_1(&format!("Failed to read text: {:?}", e).into());
            }
        };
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
                        set_state.update(|s| s.add(trimmed));
                    }
                }
                Err(err) => console::error_1(&format!("Failed to read text: {:?}", err).into()),
            }
        });
    };

    let on_delete_item = move |id: &Uuid| {
        set_state.update(|s| s.delete_one(&id));
    };

    let on_touch_item = move |id: &Uuid| {
        set_state.update(|s| {
            if let Some(mut x) = s.items.remove(&id) {
                _ = s.items.insert(Uuid::now_v7(), x);
            }
        });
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
                            let import: BTreeMap<Uuid, Clipping> =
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
        <fieldset>
            <menu class="text-buttons">
                <li>
                    <button on:click=on_paste_item>"Paste"</button>
                </li>
                <li>
                    <button on:click=on_export_items prop:disabled=is_empty>
                        "Export"
                    </button>
                </li>
            </menu>
            <div class="buttons text-buttons">
                <label>
                    <input
                        type="checkbox"
                        on:change=on_set_show_hidden
                        prop:checked=move || state.get().show_hidden
                    />
                    <span class="x">"x"</span>
                    " Show hidden"
                </label>
                <label>
                    <input
                        type="checkbox"
                        on:change=on_set_reverse_list
                        prop:checked=move || state.get().reverse
                    />
                    <span class="x">"x"</span>
                    " Reverse sort"
                </label>
                <label>
                    <input
                        type="checkbox"
                        on:change=on_set_trim_spaces
                        prop:checked=move || state.get().trim_spaces
                    />
                    // <input type="checkbox" bind:checked=state.get().reverse />
                    <span class="x">"x"</span>
                    " Trim spaces on paste"
                </label>
                <label>
                    <input
                        type="checkbox"
                        on:change=move |ev| {
                            set_state.update(|s| s.show_debug = event_target_checked(&ev))
                        }
                        prop:checked=move || state.get().show_debug
                    />
                    // <input type="checkbox" bind:checked=state.get().reverse />
                    <span class="x">"x"</span>
                    " Show debug info"
                </label>
                <label>
                    <input name="yo" type="radio" />
                    <span class="x">"x"</span>
                    " Hello"
                </label>
                <label>
                    <input name="yo" type="radio" />
                    <span class="x">"x"</span>
                    " Goodbye"
                </label>
            </div>
        </fieldset>

        <dl id="entries">
            <For
                each=filtered_items
                key=|(item_id, item)| (item_id.to_string(), item.is_hidden())
                children=move |(item_id, item)| {
                    let fallbacktext = item.text.clone();
                    let maintext = item.text.clone();
                    let hidden_at_timestamp = item.hidden_at_timestamp().unwrap_or_default();
                    let created_at_timestamp2 = item.created_at_timestamp();
                    let hidden_at_timestamp2 = item.hidden_at_timestamp().unwrap_or_default();
                    let item_is_hidden = item.is_hidden();
                    let item_debug_modal_id = format!("debug_{}", item_id.to_string());
                    let item_debug_modal_title = format!("debug_title_{}", item_id.to_string());
                    view! {
                        <dt>
                            <pre>
                                <Show
                                    when=move || item_is_hidden
                                    fallback=move || maintext.to_string()
                                >
                                    <del datetime=hidden_at_timestamp
                                        .to_string()>{fallbacktext.to_string()}</del>
                                </Show>
                            </pre>
                        </dt>
                        <dd>
                            <menu class="text-buttons">
                                <Show
                                    when=move || item_is_hidden
                                    fallback=move || {
                                        view! {
                                            <li>
                                                <button on:click=move |_| on_hide_item(
                                                    &item_id,
                                                )>"Hide"</button>
                                            </li>

                                            <li>
                                                <button on:click=move |_| on_copy_item(
                                                    &item_id,
                                                )>"Copy"</button>
                                            </li>

                                            <li>
                                                <button on:click=move |_| on_touch_item(
                                                    &item_id,
                                                )>"Touch"</button>
                                            </li>
                                        }
                                    }
                                >
                                    <li>
                                        <button on:click=move |_| on_show_item(
                                            &item_id,
                                        )>"Show"</button>
                                    </li>

                                    <li>
                                        <button on:click=move |_| on_delete_item(
                                            &item_id,
                                        )>"Delete"</button>
                                    </li>
                                </Show>
                                <li>
                                    <dialog
                                        id=item_debug_modal_id.to_string()
                                        aria-labelledby=item_debug_modal_title.to_string()
                                    >
                                        <header>
                                            <h2 id=item_debug_modal_title.to_string()>"Debug"</h2>
                                        </header>
                                        <main>
                                            <p>"All data will be erased."</p>
                                            <dl>
                                                // <dt>Text</dt>
                                                // <dd>
                                                // <pre>{maintext.to_string()}</pre>
                                                // </dd>
                                                <dt>
                                                    <abbr title="Universally Unique Identifier">UUID</abbr>
                                                </dt>
                                                <dd>{item_id.to_string()}</dd>
                                                <dt>Created at</dt>
                                                <dd>{created_at_timestamp2.to_string()}</dd>
                                                <dt>Hidden at</dt>
                                                <dd>{hidden_at_timestamp2.to_string()}</dd>
                                            </dl>
                                            <menu class="text-buttons">
                                                <li>
                                                    <button
                                                        commandfor=item_debug_modal_id.to_string()
                                                        command="close"
                                                    >
                                                        Cancel
                                                    </button>
                                                </li>
                                            </menu>
                                        </main>
                                    </dialog>
                                    <button
                                        command="show-modal"
                                        commandfor=item_debug_modal_id.to_string()
                                    >
                                        "Debug"
                                    </button>
                                </li>
                            </menu>
                        </dd>
                    }
                }
            />
        </dl>

        <fieldset>
            <details>
                <summary>"Advanced"</summary>
                <menu class="text-buttons">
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
                        <button command="show-modal" commandfor="factory_reset">
                            "Factory reset"
                        </button>

                        <dialog id="factory_reset" aria-labelledby="factory_reset_title">
                            <header>
                                <h2 id="factory_reset_title">
                                    "Are you sure you want to factory reset?"
                                </h2>
                            </header>
                            <main>
                                <p>"All data will be erased."</p>
                                <menu class="text-buttons">
                                    <li>
                                        <button
                                            commandfor="factory_reset"
                                            command="close"
                                            on:click=on_dispose
                                        >
                                            "Reset"
                                        </button>
                                    </li>
                                    <li>
                                        <button commandfor="factory_reset" command="close">
                                            Cancel
                                        </button>
                                    </li>
                                </menu>
                            </main>
                        </dialog>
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
        </fieldset>
    }
}
