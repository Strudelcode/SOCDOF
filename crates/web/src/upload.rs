//! Browser file picker of the host.
//!
//! The desktop asks the host for an upload — the wallpaper menu wants an image, a storage folder
//! wants files. A browser page has no native dialog, so this module creates a hidden
//! `<input type="file">`, opens the browser's picker on the click of the menu entry and reads the
//! chosen files through their `array_buffer()` promise. A cancelled picker fires no `change` event,
//! so the previous wallpaper and the file list stay untouched.

use std::cell::RefCell;
use std::rc::Rc;

use socdof_ui::desktop::UploadTarget;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{spawn_local, JsFuture};

/// One file the browser delivered, with its name and bytes.
pub struct PickedFile {
    /// File name as the browser reports it.
    pub name: String,
    /// File bytes; the wallpaper target decodes them, a folder keeps the size.
    pub bytes: Vec<u8>,
}

/// One file picker for a text document, used by the invoice import.
///
/// The desktop opens a native dialog (feature `dialogs`); a browser page has none, so the host
/// creates a hidden `<input type="file" accept=".xml">`, opens the picker and reads the chosen file
/// through its `array_buffer()` promise. A dismissed picker reports an empty selection, which counts
/// as a cancel and leaves every value untouched.
#[derive(Default)]
pub struct TextPicker {
    pending: Rc<RefCell<Option<TextPending>>>,
    /// The input element and its handler stay alive until the next picker replaces them.
    input: Option<web_sys::HtmlInputElement>,
    handler: Option<Closure<dyn FnMut()>>,
}

/// Text upload in flight.
struct TextPending {
    done: bool,
    bytes: Option<Vec<u8>>,
}

impl TextPicker {
    /// Empty picker.
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens the browser picker for one text file.
    pub fn open(&mut self) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(document) = window.document() else {
            return;
        };
        let Ok(element) = document.create_element("input") else {
            return;
        };
        let Ok(input) = element.dyn_into::<web_sys::HtmlInputElement>() else {
            return;
        };
        input.set_type("file");
        input.set_multiple(false);
        input.set_accept(".xml,application/xml,text/xml");
        *self.pending.borrow_mut() = Some(TextPending {
            done: false,
            bytes: None,
        });

        let pending = Rc::clone(&self.pending);
        let source = input.clone();
        let handler = Closure::<dyn FnMut()>::new(move || {
            let Some(list) = source.files() else {
                return;
            };
            if list.length() == 0 {
                if let Some(queued) = pending.borrow_mut().as_mut() {
                    queued.done = true;
                }
                return;
            }
            let Some(file) = list.get(0) else {
                return;
            };
            let promise = file.array_buffer();
            let pending = Rc::clone(&pending);
            spawn_local(async move {
                let bytes = match JsFuture::from(promise).await {
                    Ok(value) => js_sys::Uint8Array::new(&value).to_vec(),
                    Err(_) => Vec::new(),
                };
                if let Some(queued) = pending.borrow_mut().as_mut() {
                    queued.bytes = Some(bytes);
                    queued.done = true;
                }
            });
        });
        input.set_onchange(Some(handler.as_ref().unchecked_ref()));
        self.handler = Some(handler);
        self.input = Some(input.clone());
        input.click();
    }

    /// Takes the finished selection: `Some(Some(bytes))` for a file, `Some(None)` for a cancel.
    pub fn take(&mut self) -> Option<Option<Vec<u8>>> {
        let mut slot = self.pending.borrow_mut();
        if !slot.as_ref()?.done {
            return None;
        }
        Some(slot.take().and_then(|pending| pending.bytes))
    }
}

/// Upload the desktop queued, filled while the browser reads the files.
struct Pending {
    target: UploadTarget,
    files: Vec<PickedFile>,
    /// Whether the picker reported a selection; until then the request is still waiting for the user.
    started: bool,
    /// Reads still in flight.
    remaining: usize,
}

/// File picker of one browser session.
#[derive(Default)]
pub struct FilePicker {
    pending: Rc<RefCell<Option<Pending>>>,
    /// The input element and its handler stay alive until the next picker replaces them.
    input: Option<web_sys::HtmlInputElement>,
    handler: Option<Closure<dyn FnMut()>>,
}

impl FilePicker {
    /// Empty picker.
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens the browser picker for an upload target.
    ///
    /// The image target of the wallpaper menu filters on `image/*`; a folder accepts every file. A
    /// request while another picker is still open is ignored, so one click never opens two dialogs.
    pub fn open(&mut self, target: UploadTarget) {
        // A request that never reported a selection belongs to a dismissed or still open dialog; a new
        // click replaces it, so a cancelled dialog can never block the next upload.
        if self
            .pending
            .borrow()
            .as_ref()
            .is_some_and(|queued| queued.started)
        {
            return;
        }
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(document) = window.document() else {
            return;
        };
        let Ok(element) = document.create_element("input") else {
            return;
        };
        let Ok(input) = element.dyn_into::<web_sys::HtmlInputElement>() else {
            return;
        };
        input.set_type("file");
        input.set_multiple(matches!(target, UploadTarget::Folder(_)));
        if matches!(target, UploadTarget::Desktop) {
            input.set_accept("image/*");
        }
        *self.pending.borrow_mut() = Some(Pending {
            target,
            files: Vec::new(),
            started: false,
            remaining: 0,
        });

        let pending = Rc::clone(&self.pending);
        let source = input.clone();
        let handler = Closure::<dyn FnMut()>::new(move || {
            let Some(list) = source.files() else {
                return;
            };
            let count = list.length() as usize;
            if count == 0 {
                // The browser reports an empty selection when the picker was dismissed.
                *pending.borrow_mut() = None;
                return;
            }
            if let Some(queued) = pending.borrow_mut().as_mut() {
                queued.started = true;
                queued.remaining = queued.remaining.saturating_add(count);
            }
            for index in 0..count {
                let Some(file) = list.get(index as u32) else {
                    continue;
                };
                let name = file.name();
                let promise = file.array_buffer();
                let pending = Rc::clone(&pending);
                spawn_local(async move {
                    let bytes = match JsFuture::from(promise).await {
                        Ok(value) => js_sys::Uint8Array::new(&value).to_vec(),
                        Err(_) => Vec::new(),
                    };
                    if let Some(queued) = pending.borrow_mut().as_mut() {
                        queued.files.push(PickedFile { name, bytes });
                        queued.remaining = queued.remaining.saturating_sub(1);
                    }
                });
            }
        });
        input.set_onchange(Some(handler.as_ref().unchecked_ref()));
        self.handler = Some(handler);
        self.input = Some(input.clone());
        // A programmatic click on a file input is allowed without a popup permission; Chromium opens
        // the picker in the same event loop task as the menu click.
        input.click();
    }

    /// Takes the finished selection, if every file has been read.
    pub fn take(&mut self) -> Option<(UploadTarget, Vec<PickedFile>)> {
        let mut slot = self.pending.borrow_mut();
        let queued = slot.as_ref()?;
        if !queued.started || queued.remaining > 0 {
            return None;
        }
        let queued = slot.take()?;
        Some((queued.target, queued.files))
    }
}
