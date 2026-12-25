//! Desktop membership of the App Store's pin in the browser host.
//!
//! The host owns the tiles, so the pin toggle, the stored order and the grid rebuilt after a
//! sign-in all run here. The module needs no browser API, so the whole path — pin, save, rebuild —
//! is testable on the desktop target, where the host itself is not compiled.

use socdof_core::domain::permission::AppModule;
use socdof_core::settings_service::DesktopLayout;
use socdof_ui::chrome::app_chrome;
use socdof_ui::desktop::{AppId, DesktopIcon, IconGrid};
use socdof_ui::i18n::UiTexts;

/// Module slugs the grid shows, in reading order.
///
/// This is the order the desktop paints and the order that is stored in the account layout.
pub(crate) fn slugs(icons: &IconGrid) -> Vec<String> {
    icons
        .icons()
        .iter()
        .map(|icon| icon.app().as_str().to_owned())
        .collect()
}

/// Adds or removes the module and returns the new stored order.
///
/// A pin without a stored list starts from the tiles on screen, so the first pin keeps the desktop
/// the user sees and only appends the new module. Pinning appends — the module lands on the next
/// free cell — and unpinning removes without re-sorting the rest.
pub(crate) fn toggled(
    pins: Option<Vec<String>>,
    icons: &IconGrid,
    module: AppModule,
) -> Vec<String> {
    let mut pins = match pins {
        Some(pins) => pins,
        None => slugs(icons),
    };
    let slug = module.as_str();
    match pins.iter().position(|entry| entry == slug) {
        Some(index) => {
            pins.remove(index);
        }
        None => pins.push(slug.to_owned()),
    }
    pins
}

/// Grid of the given module slugs, in that order, on the modules that are enabled.
///
/// A slug that names no module, or a module that is not enabled, drops out instead of leaving a
/// hole. The stock tile opens the products module's journal, so it follows that permission.
pub(crate) fn grid(texts: &UiTexts, active: &[AppModule], pins: &[String]) -> IconGrid {
    let slugs: Vec<&str> = pins.iter().map(String::as_str).collect();
    grid_for(texts, active, &slugs)
}

/// Grid of a fixed slug list, so the per-account start table shares the builder of [`grid`].
pub(crate) fn grid_for(texts: &UiTexts, active: &[AppModule], slugs: &[&str]) -> IconGrid {
    let mut icons = Vec::new();
    for slug in slugs {
        let required = match *slug {
            "stock" => Some(AppModule::Products),
            // The manual is a desktop utility and quick-link target even before the App Store
            // module "Documentation" is activated.
            "documentation" => None,
            other => AppModule::from_storage(other),
        };
        if let Some(module) = required {
            if !active.contains(&module) {
                continue;
            }
        }
        let app = app_chrome(slug);
        // `app_chrome` falls back to the settings app for an unknown slug; such a slug is not a
        // tile, so it drops out instead of painting the wrong module.
        if app.slug != *slug {
            continue;
        }
        icons.push(DesktopIcon::new(
            AppId::new(app.slug),
            texts.get(app.title_key),
            app.icon,
        ));
    }
    IconGrid::new(icons)
}

/// Applies the stored order to the grid and keeps the state the account left behind.
///
/// The grid is rebuilt from the stored slugs, then the hidden marks and the stored cells are put
/// back on top of it: a tile hidden with "Vom Desktop entfernen" stays hidden, and a dragged tile
/// keeps its cell. Slugs of modules that no longer exist never reach this point, because [`grid`]
/// drops them.
pub(crate) fn apply(icons: &mut IconGrid, texts: &UiTexts, active: &[AppModule], pins: &[String]) {
    let hidden = icons.hidden();
    let positions = icons.positions();
    *icons = grid(texts, active, pins);
    for app in hidden {
        icons.hide(app);
    }
    icons.restore_positions(&positions);
}

/// Writes the visible order into the account layout.
///
/// Only the visible tiles are stored; the hidden ones keep their mark in the layout and come back
/// with it, exactly like on the desktop build.
pub(crate) fn store(layout: &mut DesktopLayout, icons: &IconGrid) {
    layout.desktop_pins = Some(slugs(icons));
}
