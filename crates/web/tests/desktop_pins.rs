//! The App Store's desktop pin, end to end, through the path the web host runs.
//!
//! The browser build needs a C compiler for `sqlite-wasm-rs` and cannot be built in this
//! environment, so the test drives the host path without the browser: pin -> store in
//! `DesktopLayout::desktop_pins` -> rebuild after a sign-in, against a real SQLite store. It also
//! covers the two cases that a plain pin does not touch: a hidden tile stays hidden, and a dragged
//! tile keeps its cell.

#[path = "../src/desktop_pins.rs"]
mod desktop_pins;

use socdof_core::app_store;
use socdof_core::domain::permission::AppModule;
use socdof_core::domain::settings::Language;
use socdof_core::domain::user::{User, UserRole};
use socdof_core::now_millis;
use socdof_core::settings_service;
use socdof_core::store::Store;
use socdof_ui::auth::SetupAccountType;
use socdof_ui::desktop::{AppId, IconGrid};
use socdof_ui::gallery::pinned_desktop;
use socdof_ui::i18n::UiTexts;
use uuid::Uuid;

/// The cell the test drags a tile to; it is outside the reading order of the start table.
const DRAGGED_CELL: (u32, u32) = (3, 2);

/// A store with one signed-in-looking account, like the host has after a registration.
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

/// The grid the host builds when a sign-in finds no stored pin list.
fn start_grid(texts: &UiTexts, active: &[AppModule]) -> IconGrid {
    let slugs = pinned_desktop(SetupAccountType::Business);
    desktop_pins::grid_for(texts, active, &slugs)
}

/// Enabled modules of this store.
fn active_modules(store: &Store) -> Vec<AppModule> {
    app_store::active_modules(store).expect("active modules")
}

/// Saves the way `save_desktop_state` does with the pin, hidden-tile and cell flags set: the visible
/// order, the hidden tiles and the stored cells go into the account layout together.
fn save_pins(store: &Store, user_id: Uuid, icons: &IconGrid) {
    let mut layout = settings_service::desktop_layout(store, user_id).expect("stored layout");
    desktop_pins::store(&mut layout, icons);
    layout.hidden_icons = icons
        .hidden()
        .iter()
        .map(|app| app.as_str().to_owned())
        .collect();
    layout.icon_positions = icons
        .positions()
        .into_iter()
        .map(|(app, cell)| (app.as_str().to_owned(), cell))
        .collect();
    settings_service::save_desktop_layout(store, user_id, &layout).expect("save layout");
}

/// Rebuilds the desktop the way the host does after a sign-in: the stored order first, then the
/// hidden tiles, then the stored cells.
fn restore(store: &Store, user_id: Uuid, texts: &UiTexts, icons: &mut IconGrid) -> Vec<String> {
    let layout = settings_service::desktop_layout(store, user_id).expect("stored layout");
    let pins = layout.desktop_pins.clone().expect("stored desktop pins");
    desktop_pins::apply(icons, texts, &active_modules(store), &pins);
    for slug in &layout.hidden_icons {
        if let Some(app) = icons.app_by_slug(slug) {
            icons.hide(app);
        }
    }
    icons.restore_positions(
        &layout
            .icon_positions
            .iter()
            .filter_map(|(slug, cell)| icons.app_by_slug(slug).map(|app| (app, *cell)))
            .collect::<Vec<_>>(),
    );
    pins
}

#[test]
fn a_pin_survives_a_reload_keeps_hidden_tiles_and_keeps_dragged_cells() {
    let (store, user_id) = store_with_account();
    let texts = UiTexts::embedded(Language::De).expect("German catalogue");
    let active = active_modules(&store);

    // The desktop of a fresh account, with one hidden tile and one dragged tile.
    let mut icons = start_grid(&texts, &active);
    let base_len = icons.icons().len();
    assert!(base_len > 2, "the start table has tiles");
    assert!(icons.hide(AppId::new("contacts")), "hide the contacts tile");
    assert!(icons.is_hidden(AppId::new("contacts")));
    icons.restore_positions(&[(AppId::new("products"), DRAGGED_CELL)]);
    let start = desktop_pins::slugs(&icons);

    // A module that is enabled but not on the start table, so pinning really adds a tile.
    let module = active
        .iter()
        .copied()
        .find(|module| icons.app_by_slug(module.as_str()).is_none())
        .expect("a module outside the start table");

    // Pin: the module is appended and lands on the next free cell.
    let pins = desktop_pins::toggled(None, &icons, module);
    desktop_pins::apply(&mut icons, &texts, &active, &pins);
    assert_eq!(pins.len(), base_len + 1);
    assert_eq!(pins.last().map(String::as_str), Some(module.as_str()));
    assert_eq!(
        desktop_pins::slugs(&icons),
        pins,
        "the grid follows the stored order"
    );
    let pinned = icons
        .index_of(AppId::new(module.as_str()))
        .expect("pinned tile");
    assert_eq!(pinned, base_len, "the pin is appended, nothing re-sorts");
    // The tile takes the cell the builder assigns when the same list is loaded again, and no other
    // tile sits on it.
    let rebuilt = desktop_pins::grid(&texts, &active, &pins);
    assert_eq!(icons.icons()[pinned].cell(), rebuilt.icons()[pinned].cell());
    assert_eq!(
        icons
            .icons()
            .iter()
            .filter(|icon| icon.cell() == icons.icons()[pinned].cell())
            .count(),
        1,
        "no other tile sits on the pinned cell"
    );
    // The two cases the pin must not disturb.
    assert!(icons.is_hidden(AppId::new("contacts")));
    assert_eq!(
        icons
            .positions()
            .into_iter()
            .find(|(app, _)| *app == AppId::new("products"))
            .map(|(_, cell)| cell),
        Some(DRAGGED_CELL)
    );

    // Save the way the host does, then reload and rebuild a fresh desktop.
    save_pins(&store, user_id, &icons);
    let stored = settings_service::desktop_layout(&store, user_id)
        .expect("stored layout")
        .desktop_pins
        .expect("desktop pins are stored");
    assert_eq!(stored, pins);

    let mut reloaded = start_grid(&texts, &active);
    let restored = restore(&store, user_id, &texts, &mut reloaded);
    assert_eq!(restored, stored, "the order survives the reload");
    assert_eq!(desktop_pins::slugs(&reloaded), pins);
    assert_eq!(
        reloaded.icons().len(),
        base_len + 1,
        "the pinned tile is back"
    );
    assert!(reloaded.is_hidden(AppId::new("contacts")));
    assert_eq!(
        reloaded
            .positions()
            .into_iter()
            .find(|(app, _)| *app == AppId::new("products"))
            .map(|(_, cell)| cell),
        Some(DRAGGED_CELL),
        "the dragged tile keeps its cell"
    );

    // Unpin: the tile leaves, the rest keeps its order, and the reload agrees.
    let pins_off = desktop_pins::toggled(Some(restored), &reloaded, module);
    desktop_pins::apply(&mut reloaded, &texts, &active, &pins_off);
    assert_eq!(pins_off, start, "unpinning restores the start order");
    assert!(reloaded.index_of(AppId::new(module.as_str())).is_none());
    save_pins(&store, user_id, &reloaded);
    let mut reloaded_off = start_grid(&texts, &active);
    let restored_off = restore(&store, user_id, &texts, &mut reloaded_off);
    assert_eq!(restored_off, start);
    assert!(reloaded_off.index_of(AppId::new(module.as_str())).is_none());
    assert!(reloaded_off.is_hidden(AppId::new("contacts")));
    assert_eq!(
        reloaded_off
            .positions()
            .into_iter()
            .find(|(app, _)| *app == AppId::new("products"))
            .map(|(_, cell)| cell),
        Some(DRAGGED_CELL)
    );
}

#[test]
fn an_empty_stored_desktop_stays_empty_and_a_disabled_module_drops_out() {
    let (store, user_id) = store_with_account();
    let texts = UiTexts::embedded(Language::De).expect("German catalogue");
    let active = active_modules(&store);

    // A desktop the user emptied: an empty list is stored, not "nothing stored yet".
    let empty = IconGrid::new(Vec::new());
    assert!(empty.icons().is_empty());
    save_pins(&store, user_id, &empty);
    let stored = settings_service::desktop_layout(&store, user_id)
        .expect("stored layout")
        .desktop_pins
        .expect("desktop pins are stored");
    assert!(stored.is_empty());

    let mut reloaded = start_grid(&texts, &active);
    let restored = restore(&store, user_id, &texts, &mut reloaded);
    assert!(restored.is_empty(), "an empty desktop stays empty");
    assert!(reloaded.icons().is_empty());

    // A slug of a module that is not enabled never becomes a tile.
    let pins = vec!["projects".to_string(), "unknown-module".to_string()];
    desktop_pins::apply(&mut reloaded, &texts, &active, &pins);
    assert_eq!(desktop_pins::slugs(&reloaded), vec!["projects".to_string()]);
}
