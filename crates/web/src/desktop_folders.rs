//! The App Store's "desktop folder" action for a bundle, shared by the web host and its tests.
//!
//! The host owns the desktop grid, so the `folder_request` of the App Store is served here: the
//! folder for the bundle lands on the next free cell and carries the bundle's modules. The pure
//! path lives in this module without browser APIs so a native test can drive it against a real
//! SQLite store, like the pin path in `desktop_pins.rs`.

use socdof_core::app_store::{self, StoreBundle};
use socdof_ui::desktop::{AppId, FolderSet};

/// Bundle with the given identifier, or `None` for an unknown id.
pub fn bundle(bundle_id: &str) -> Option<&'static StoreBundle> {
    app_store::BUNDLES
        .iter()
        .find(|bundle| bundle.id == bundle_id)
}

/// Drops a folder holding the bundle's apps on the next free desktop cell.
///
/// `icon_count` is the number of desktop tiles, exactly like the desktop shell uses for the first
/// candidate cell. Returns the new folder's identifier, or `None` for an unknown bundle.
pub fn create_bundle_folder(
    folders: &mut FolderSet,
    bundle_id: &str,
    name: &str,
    icon_count: u32,
) -> Option<String> {
    let bundle = bundle(bundle_id)?;
    let apps: Vec<AppId> = bundle
        .modules
        .iter()
        .map(|module| AppId::new(module.as_str()))
        .collect();
    let cell = folders.free_cell(icon_count);
    Some(folders.create(name, apps, cell))
}
