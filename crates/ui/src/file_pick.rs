//! Hidden browser file input used by the wasm build for contact import.
//!
//! The desktop build uses `rfd`, which cannot run in the browser. The web host therefore creates
//! a hidden `<input type="file">`, opens the browser's own file dialog with a click, and reads the
//! chosen text file through a `FileReader`. The result waits in a thread-local slot until the
//! contacts screen polls [`take_picked`] on its next frame.

use std::cell::RefCell;

thread_local! {
    /// Name and text of the last file the user picked, or `Err(())` when reading failed.
    static PICKED: RefCell<Option<Result<(String, String), ()>>> = const { RefCell::new(None) };
}

/// Takes the last picked file, if one arrived since the previous frame.
pub fn take_picked() -> Option<Result<(String, String), ()>> {
    PICKED.with(|slot| slot.borrow_mut().take())
}

/// Stores a picked file for the next [`take_picked`] call.
#[cfg(any(target_arch = "wasm32", test))]
fn store(result: Result<(String, String), ()>) {
    PICKED.with(|slot| {
        *slot.borrow_mut() = Some(result);
    });
}

/// Opens the browser file dialog and reads the chosen text file.
///
/// `id` names the hidden input in the DOM, `accept` is the input's hint for allowed types.
#[cfg(target_arch = "wasm32")]
pub fn pick_text_file(ctx: &egui::Context, id: &str, accept: &str) {
    use wasm_bindgen::JsCast;

    let Some(window) = web_sys::window() else {
        store(Err(()));
        return;
    };
    let Some(document) = window.document() else {
        store(Err(()));
        return;
    };
    let Ok(element) = document.create_element("input") else {
        store(Err(()));
        return;
    };
    let Ok(input) = element.dyn_into::<web_sys::HtmlInputElement>() else {
        store(Err(()));
        return;
    };
    let _ = input.set_attribute("data-picker", id);
    input.set_type("file");
    input.set_accept(accept);
    // A 1px transparent input off-screen stays focusable for the browser's file chooser;
    // `display: none` made headless Chromium drop the chooser request.
    let style = input.style();
    let _ = style.set_property("position", "fixed");
    let _ = style.set_property("left", "-9999px");
    let _ = style.set_property("top", "0");
    let _ = style.set_property("width", "1px");
    let _ = style.set_property("height", "1px");
    let _ = style.set_property("opacity", "0");
    if let Ok(Some(old)) = document.query_selector(&format!("input[data-picker=\"{id}\"]")) {
        old.remove();
    }

    let repaint = ctx.clone();
    let repaint_error = ctx.clone();
    let on_change = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::Event)>::new(
        move |_event: web_sys::Event| {
            let Some(input) = _event
                .target()
                .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
            else {
                store(Err(()));
                return;
            };
            let Some(file) = input.files().and_then(|list| list.get(0)) else {
                return;
            };
            let name = file.name();
            let Ok(reader) = web_sys::FileReader::new() else {
                store(Err(()));
                return;
            };
            let loaded_reader = reader.clone();
            let repaint_load = repaint.clone();
            let on_load = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::Event)>::new(
                move |_event: web_sys::Event| {
                    let text = loaded_reader
                        .result()
                        .ok()
                        .and_then(|value| value.as_string());
                    match text {
                        Some(text) => store(Ok((name.clone(), text))),
                        None => store(Err(())),
                    }
                    repaint_load.request_repaint();
                },
            );
            let failed_reader = reader.clone();
            let repaint_fail = repaint_error.clone();
            let on_error = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::Event)>::new(
                move |_event: web_sys::Event| {
                    let _ = &failed_reader;
                    store(Err(()));
                    repaint_fail.request_repaint();
                },
            );
            reader.set_onload(Some(on_load.as_ref().unchecked_ref()));
            reader.set_onerror(Some(on_error.as_ref().unchecked_ref()));
            on_load.forget();
            on_error.forget();
            if reader.read_as_text(&file).is_err() {
                store(Err(()));
            }
            input.remove();
        },
    );
    input.set_onchange(Some(on_change.as_ref().unchecked_ref()));
    on_change.forget();

    if let Some(body) = document.body() {
        let _ = body.append_child(input.as_ref());
    }
    input.click();
    // Keep the input in the DOM while the browser picker is open; removing it right away can
    // cancel the chooser. The change handler removes it after reading the file.
}

/// Native builds never create a hidden input; the desktop host uses `rfd` instead.
#[cfg(not(target_arch = "wasm32"))]
pub fn pick_text_file(_ctx: &egui::Context, _id: &str, _accept: &str) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picked_file_is_handed_over_once() {
        store(Ok(("kontakte.csv".to_string(), "name;email\n".to_string())));
        let picked = take_picked().expect("picked");
        assert_eq!(
            picked,
            Ok(("kontakte.csv".to_string(), "name;email\n".to_string()))
        );
        assert!(take_picked().is_none());
    }
}
