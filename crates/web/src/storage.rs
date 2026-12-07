//! Browser persistence for the SQLite image.
//!
//! The browser has no writable file system, so the database is kept as a serialized SQLite image in
//! IndexedDB. Reading happens once at startup (before the first screen is drawn) and writing happens
//! whenever the image changed, so accounts, roles, sessions and business data survive a reload, a
//! hard reload and a new tab.
//!
//! The image lives under a *data folder* key (`folder:<path>`), and a pointer in `localStorage`
//! names the active folder. Moving the data to another folder therefore works like on the desktop:
//! the current image is written under the new folder, the pointer switches only after that write
//! succeeded, and the old folder keeps its copy as a backup. A failed write leaves the pointer
//! untouched, so the next start still opens the previous data.
//!
//! IndexedDB is asynchronous, therefore the host starts on a loading screen and applies the image as
//! soon as the browser answered. When IndexedDB is unavailable (private modes that block storage),
//! the host falls back to an in-memory database and reports it instead of pretending to save.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{IdbDatabase, IdbRequest, IdbTransactionMode};

/// Name of the IndexedDB database.
const DB_NAME: &str = "socdof";
/// Object store that holds the snapshots.
const STORE_NAME: &str = "app";
/// Prefix of the snapshot keys; the rest is the data folder path.
const FOLDER_PREFIX: &str = "folder:";
/// Key the builds before folders used; kept readable so an existing browser keeps its accounts.
const LEGACY_KEY: &str = "sqlite";
/// Key of the folder pointer inside `localStorage`.
const POINTER_KEY: &str = "socdof.data-folder";
/// Folder a fresh browser starts in.
pub const DEFAULT_FOLDER: &str = "/SOCDOF";

/// Shared state between the IndexedDB callbacks and the host.
#[derive(Default)]
struct Slots {
    /// Open database handle, `None` while opening or when storage is unavailable.
    database: Option<IdbDatabase>,
    /// Snapshot that was read from storage.
    snapshot: Option<Vec<u8>>,
    /// Whether the read finished (with or without data).
    finished: bool,
    /// Whether opening or reading failed.
    failed: bool,
    /// Result of the last folder switch, consumed by the host; `Err` is a catalogue key.
    switched: Option<Result<(), &'static str>>,
}

/// IndexedDB handle of this browser tab.
pub struct Storage {
    slots: Rc<RefCell<Slots>>,
    /// Folder the snapshots are read from and written to.
    folder: String,
    /// Whether the folder came from the pointer instead of the default.
    portable: bool,
    /// Folder a running switch is writing to, taken over once IndexedDB confirmed it.
    pending: Option<String>,
}

impl Storage {
    /// Opens IndexedDB and starts reading the stored snapshot of the active folder.
    pub fn start() -> Self {
        let (folder, portable) = read_pointer();
        let slots = Rc::new(RefCell::new(Slots::default()));
        let storage = Self {
            slots: slots.clone(),
            folder,
            portable,
            pending: None,
        };
        let Some(window) = web_sys::window() else {
            slots.borrow_mut().finished = true;
            return storage;
        };
        let Ok(Some(factory)) = window.indexed_db() else {
            slots.borrow_mut().finished = true;
            return storage;
        };
        let Ok(request) = factory.open(DB_NAME) else {
            slots.borrow_mut().finished = true;
            return storage;
        };

        // First start of this browser: create the object store that keeps the snapshots.
        let upgrade = Closure::<dyn FnMut(web_sys::Event)>::new(|event: web_sys::Event| {
            let database = event
                .target()
                .and_then(|target| target.dyn_into::<web_sys::IdbOpenDbRequest>().ok())
                .and_then(|request| request.result().ok())
                .and_then(|value| value.dyn_into::<IdbDatabase>().ok());
            if let Some(database) = database {
                let _ = database.create_object_store(STORE_NAME);
            }
        });
        request.set_onupgradeneeded(Some(upgrade.as_ref().unchecked_ref()));
        upgrade.forget();

        let opened = slots.clone();
        let primary = folder_key(&storage.folder);
        let fall_back = !storage.portable;
        let success = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
            let database = event
                .target()
                .and_then(|target| target.dyn_into::<IdbRequest>().ok())
                .and_then(|request| request.result().ok())
                .and_then(|value| value.dyn_into::<IdbDatabase>().ok());
            let Some(database) = database else {
                let mut slots = opened.borrow_mut();
                slots.failed = true;
                slots.finished = true;
                return;
            };
            opened.borrow_mut().database = Some(database.clone());
            read_snapshot(&database, opened.clone(), primary.clone(), fall_back);
        });
        request.set_onsuccess(Some(success.as_ref().unchecked_ref()));
        success.forget();

        let failed = slots.clone();
        let error = Closure::<dyn FnMut(web_sys::Event)>::new(move |_event: web_sys::Event| {
            let mut slots = failed.borrow_mut();
            slots.failed = true;
            slots.finished = true;
        });
        request.set_onerror(Some(error.as_ref().unchecked_ref()));
        error.forget();

        storage
    }

    /// Returns the read result once the browser answered.
    ///
    /// `None` means the read is still running, `Ok(None)` means this browser has no snapshot yet.
    pub fn take_load(&mut self) -> Option<Result<Option<Vec<u8>>, ()>> {
        let mut slots = self.slots.borrow_mut();
        if !slots.finished {
            return None;
        }
        slots.finished = false;
        if slots.failed {
            return Some(Err(()));
        }
        Some(Ok(slots.snapshot.take()))
    }

    /// Whether the snapshot is stored in IndexedDB (storage is writable).
    pub fn is_writable(&self) -> bool {
        self.slots.borrow().database.is_some()
    }

    /// Folder the snapshots are written to.
    pub fn active_folder(&self) -> &str {
        &self.folder
    }

    /// Whether the active folder comes from the pointer (portable mode).
    pub fn is_portable(&self) -> bool {
        self.portable
    }

    /// Writes the database image to the active folder.
    pub fn save(&self, bytes: &[u8]) {
        let slots = self.slots.borrow();
        let Some(database) = slots.database.as_ref() else {
            return;
        };
        let Ok(transaction) =
            database.transaction_with_str_and_mode(STORE_NAME, IdbTransactionMode::Readwrite)
        else {
            return;
        };
        let Ok(store) = transaction.object_store(STORE_NAME) else {
            return;
        };
        let array = js_sys::Uint8Array::from(bytes);
        let _ = store.put_with_key(
            array.as_ref(),
            &JsValue::from_str(&folder_key(&self.folder)),
        );
    }

    /// Copies the image into `target` and switches to it once the write succeeded.
    ///
    /// The pointer only moves after IndexedDB confirmed the write, so a failing disk, a full quota
    /// or a blocked storage leaves the previous folder in charge. The old snapshot is kept.
    pub fn switch_folder(&mut self, target: &str, bytes: &[u8]) {
        let target = target.trim().to_string();
        if let Err(problem) = socdof_core::data_folder::validate_path_text(
            std::path::Path::new(&self.folder),
            &target,
        ) {
            self.slots.borrow_mut().switched = Some(Err(problem.message_key()));
            return;
        }
        let unavailable = "settings_folder_error_not_writable";
        let Some(database) = self.slots.borrow().database.clone() else {
            self.slots.borrow_mut().switched = Some(Err(unavailable));
            return;
        };
        let Ok(transaction) =
            database.transaction_with_str_and_mode(STORE_NAME, IdbTransactionMode::Readwrite)
        else {
            self.slots.borrow_mut().switched = Some(Err(unavailable));
            return;
        };
        let Ok(store) = transaction.object_store(STORE_NAME) else {
            self.slots.borrow_mut().switched = Some(Err(unavailable));
            return;
        };
        let array = js_sys::Uint8Array::from(bytes);
        let Ok(request) =
            store.put_with_key(array.as_ref(), &JsValue::from_str(&folder_key(&target)))
        else {
            self.slots.borrow_mut().switched = Some(Err(unavailable));
            return;
        };

        let slots = self.slots.clone();
        let pointer = target.clone();
        let success = Closure::<dyn FnMut(web_sys::Event)>::new(move |_event: web_sys::Event| {
            write_pointer(&pointer);
            slots.borrow_mut().switched = Some(Ok(()));
        });
        request.set_onsuccess(Some(success.as_ref().unchecked_ref()));
        success.forget();

        let slots = self.slots.clone();
        let error = Closure::<dyn FnMut(web_sys::Event)>::new(move |_event: web_sys::Event| {
            slots.borrow_mut().switched = Some(Err("settings_folder_error_copy"));
        });
        request.set_onerror(Some(error.as_ref().unchecked_ref()));
        error.forget();

        // The host reports the outcome and switches its folder on the next frame.
        self.pending = Some(target);
    }

    /// Consumes the result of the last folder switch; `Err` is a catalogue key.
    pub fn take_switch(&mut self) -> Option<Result<String, &'static str>> {
        let result = self.slots.borrow_mut().switched.take();
        match result {
            Some(Ok(())) => {
                let folder = self.pending.take().unwrap_or_else(|| self.folder.clone());
                self.folder = folder.clone();
                self.portable = self.folder != DEFAULT_FOLDER;
                Some(Ok(folder))
            }
            Some(Err(key)) => {
                self.pending = None;
                Some(Err(key))
            }
            None => None,
        }
    }
}

/// Reads the stored snapshot of `primary` and reports it through the shared slots.
///
/// A fresh browser falls back to the key of the folder-less builds, so an installation that already
/// holds an account keeps it when the folder support arrives.
fn read_snapshot(database: &IdbDatabase, slots: Rc<RefCell<Slots>>, primary: String, legacy: bool) {
    let transaction = database.transaction_with_str(STORE_NAME);
    let Ok(transaction) = transaction else {
        finish_failed(&slots);
        return;
    };
    let Ok(store) = transaction.object_store(STORE_NAME) else {
        finish_failed(&slots);
        return;
    };
    let Ok(request) = store.get(&JsValue::from_str(&primary)) else {
        finish_failed(&slots);
        return;
    };

    let loaded = slots.clone();
    let database = database.clone();
    let fall_back = legacy;
    let success = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
        let value = event
            .target()
            .and_then(|target| target.dyn_into::<IdbRequest>().ok())
            .and_then(|request| request.result().ok());
        let mut slots = loaded.borrow_mut();
        // A browser without a stored image answers with `undefined`, which is a first start and
        // not an error. A value that is present but cannot be decoded is different: reporting it
        // as "empty" would make the host write a blank database over the user's data.
        if let Some(value) = value {
            if !value.is_null() && !value.is_undefined() {
                match decode_snapshot(&value) {
                    Some(bytes) => slots.snapshot = Some(bytes),
                    None => slots.failed = true,
                }
                slots.finished = true;
                return;
            }
        }
        if fall_back {
            drop(slots);
            read_legacy(&database, loaded.clone());
            return;
        }
        slots.finished = true;
    });
    request.set_onsuccess(Some(success.as_ref().unchecked_ref()));
    success.forget();

    let failed = slots;
    let error = Closure::<dyn FnMut(web_sys::Event)>::new(move |_event: web_sys::Event| {
        finish_failed(&failed);
    });
    request.set_onerror(Some(error.as_ref().unchecked_ref()));
    error.forget();
}

/// Reads the snapshot of the builds without folders.
fn read_legacy(database: &IdbDatabase, slots: Rc<RefCell<Slots>>) {
    let Ok(transaction) = database.transaction_with_str(STORE_NAME) else {
        finish_failed(&slots);
        return;
    };
    let Ok(store) = transaction.object_store(STORE_NAME) else {
        finish_failed(&slots);
        return;
    };
    let Ok(request) = store.get(&JsValue::from_str(LEGACY_KEY)) else {
        finish_failed(&slots);
        return;
    };
    let loaded = slots.clone();
    let success = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
        let value = event
            .target()
            .and_then(|target| target.dyn_into::<IdbRequest>().ok())
            .and_then(|request| request.result().ok());
        let mut slots = loaded.borrow_mut();
        if let Some(value) = value {
            if !value.is_null() && !value.is_undefined() {
                match decode_snapshot(&value) {
                    Some(bytes) => slots.snapshot = Some(bytes),
                    None => slots.failed = true,
                }
            }
        }
        slots.finished = true;
    });
    request.set_onsuccess(Some(success.as_ref().unchecked_ref()));
    success.forget();

    let failed = slots;
    let error = Closure::<dyn FnMut(web_sys::Event)>::new(move |_event: web_sys::Event| {
        finish_failed(&failed);
    });
    request.set_onerror(Some(error.as_ref().unchecked_ref()));
    error.forget();
}

/// Key of the snapshot of one folder.
fn folder_key(folder: &str) -> String {
    format!("{FOLDER_PREFIX}{folder}")
}

/// Reads the folder pointer of this browser.
fn read_pointer() -> (String, bool) {
    let raw = web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(POINTER_KEY).ok().flatten());
    match raw {
        Some(value) if !value.trim().is_empty() => {
            let folder = value.trim().to_string();
            let portable = folder != DEFAULT_FOLDER;
            (folder, portable)
        }
        _ => (DEFAULT_FOLDER.to_string(), false),
    }
}

/// Stores the folder pointer, so the next start reads from the new folder.
fn write_pointer(folder: &str) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(POINTER_KEY, folder);
    }
}

/// Decodes a stored database image.
///
/// IndexedDB hands a stored `Uint8Array` back as `Uint8Array`, but an `ArrayBuffer` (an older build
/// or a browser that clones it differently) has to be accepted as well; anything else is reported
/// as a failed read instead of an empty database.
fn decode_snapshot(value: &JsValue) -> Option<Vec<u8>> {
    if let Some(array) = value.dyn_ref::<js_sys::Uint8Array>() {
        return Some(array.to_vec());
    }
    if let Some(buffer) = value.dyn_ref::<js_sys::ArrayBuffer>() {
        return Some(js_sys::Uint8Array::new(buffer).to_vec());
    }
    None
}

/// Marks the read as finished and failed.
fn finish_failed(slots: &Rc<RefCell<Slots>>) {
    let mut slots = slots.borrow_mut();
    slots.failed = true;
    slots.finished = true;
}
