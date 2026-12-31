//! The App Store's "desktop folder" action for a bundle, end to end through the path the web host
//! runs: request -> folder on the next free cell -> `DesktopLayout::folders` -> restore after a
//! reload. The host owns the grid, so the pure path lives in `src/desktop_folders.rs` and this
//! test drives it against a real SQLite store, like the pin test next to it.

#[path = "../src/desktop_folders.rs"]
mod desktop_folders;

use socdof_core::app_store;
use socdof_core::domain::settings::Language;
use socdof_core::domain::user::{User, UserRole};
use socdof_core::now_millis;
use socdof_core::settings_service;
use socdof_core::store::Store;
use socdof_ui::desktop::{AppId, DesktopFolder, FolderSet};
use socdof_ui::i18n::UiTexts;
use uuid::Uuid;

fn store_with_account() -> (Store, Uuid) {
    let store = Store::open_in_memory().expect("in-memory store");
    let now = now_millis();
    let user = User {
        id: Uuid::new_v4(),
        username: "owner".to_string(),
        display_name: "Owner".to_string(),
        role: UserRole::Admin,
        role_id: None,
        active: true,
        password_hash: "test-hash".to_string(),
        must_change_password: false,
        passwordless: false,
        created_at: now,
        updated_at: now,
    };
    store.insert_user(&user).expect("insert account");
    (store, user.id)
}

/// Saves the folder list the way `save_desktop_state` does with the folder flag set.
fn save_folders(store: &Store, user_id: Uuid, folders: &FolderSet) {
    let mut layout = settings_service::desktop_layout(store, user_id).expect("stored layout");
    layout.folders = folders
        .folders()
        .iter()
        .map(|folder| settings_service::DesktopFolderLayout {
            id: folder.id().to_owned(),
            name: folder.name().to_owned(),
            modules: folder
                .apps()
                .iter()
                .map(|app| app.as_str().to_owned())
                .collect(),
            cell: folder.cell(),
        })
        .collect();
    layout.hidden_folders = folders.hidden_ids();
    settings_service::save_desktop_layout(store, user_id, &layout).expect("save layout");
}

/// Rebuilds the folder set the way the host does after a sign-in.
fn restore_folders(store: &Store, user_id: Uuid) -> FolderSet {
    let layout = settings_service::desktop_layout(store, user_id).expect("stored layout");
    let folders = layout
        .folders
        .iter()
        .map(|folder| {
            DesktopFolder::from_persisted(&folder.id, &folder.name, &folder.modules, folder.cell)
        })
        .collect::<Vec<_>>();
    let mut set = FolderSet::new();
    set.restore(folders);
    set.restore_hidden(layout.hidden_folders.iter().cloned());
    set
}

#[test]
fn a_bundle_folder_lands_on_the_desktop_and_survives_a_reload() {
    let (store, user_id) = store_with_account();
    let texts = UiTexts::embedded(Language::De).expect("German catalogue");
    let mut folders = FolderSet::new();

    // Five desktop tiles sit in front of the folders, like on a real desktop.
    let icon_count = 5;
    let bundle = desktop_folders::bundle("business_bundle").expect("business bundle");
    let name = texts.get(bundle.folder_key).to_owned();

    let first_id =
        desktop_folders::create_bundle_folder(&mut folders, "business_bundle", &name, icon_count)
            .expect("the business bundle creates a folder");
    assert_eq!(folders.len(), 1);
    let first_name = folders
        .get(&first_id)
        .expect("new folder")
        .name()
        .to_owned();
    let first_apps = folders.get(&first_id).expect("new folder").apps().to_vec();
    let first_cell = folders.get(&first_id).expect("new folder").cell();
    assert_eq!(first_name, texts.get("app_store_bundle_business_folder"));
    assert_eq!(
        first_apps,
        bundle
            .modules
            .iter()
            .map(|module| AppId::new(module.as_str()))
            .collect::<Vec<_>>(),
        "the folder carries every module of the bundle in bundle order"
    );
    assert_eq!(
        first_cell,
        FolderSet::slot_cell(icon_count),
        "the folder lands on the cell after the desktop tiles"
    );

    // A second folder skips the occupied cell instead of stacking on it.
    let second_id = desktop_folders::create_bundle_folder(
        &mut folders,
        "gastro_bundle",
        texts.get("app_store_bundle_gastro_folder"),
        icon_count,
    )
    .expect("the gastro bundle creates a folder");
    assert_ne!(second_id, first_id);
    let second_cell = folders.get(&second_id).expect("second folder").cell();
    let second_apps = folders
        .get(&second_id)
        .expect("second folder")
        .apps()
        .to_vec();
    assert_eq!(second_cell, FolderSet::slot_cell(icon_count + 1));
    assert_ne!(second_cell, first_cell);
    let gastro = desktop_folders::bundle("gastro_bundle").expect("gastro bundle");
    assert_eq!(
        second_apps,
        gastro
            .modules
            .iter()
            .map(|module| AppId::new(module.as_str()))
            .collect::<Vec<_>>(),
        "the second folder carries every module of its own bundle"
    );

    // An unknown bundle changes nothing.
    let before = folders.len();
    assert!(desktop_folders::create_bundle_folder(
        &mut folders,
        "unknown_bundle",
        "Nope",
        icon_count
    )
    .is_none());
    assert_eq!(folders.len(), before);

    // Save the way the host does, reload, and find the same folders.
    save_folders(&store, user_id, &folders);
    let reloaded = restore_folders(&store, user_id);
    assert_eq!(reloaded.len(), 2);
    let restored = reloaded
        .get(&first_id)
        .expect("business folder after reload");
    assert_eq!(restored.name(), first_name);
    assert_eq!(restored.apps(), first_apps);
    assert_eq!(restored.cell(), first_cell);
    let restored_second = reloaded
        .get(&second_id)
        .expect("gastro folder after reload");
    assert_eq!(restored_second.cell(), second_cell);
    assert_eq!(restored_second.apps(), second_apps);
}

#[test]
fn every_store_bundle_creates_its_folder_with_its_own_name_and_modules() {
    let texts = UiTexts::embedded(Language::En).expect("English catalogue");
    for bundle in &app_store::BUNDLES {
        let mut folders = FolderSet::new();
        let name = texts.get(bundle.folder_key).to_owned();
        let id = desktop_folders::create_bundle_folder(&mut folders, bundle.id, &name, 0)
            .expect("known bundle");
        let folder = folders.get(&id).expect("folder");
        assert_eq!(folder.name(), name);
        assert_eq!(folder.apps().len(), bundle.modules.len());
        assert!(!folder.name().is_empty(), "the folder name is translated");
    }
}
