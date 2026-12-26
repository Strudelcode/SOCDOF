//! App Store: browse the core module catalogue and activate or deactivate modules.
//!
//! The screen never keeps a module list of its own. [`AppStoreState::refresh`] loads the catalogue
//! and activation state from [`socdof_core::app_store`], and every switch writes back through the
//! same service. The host observes [`AppStoreState::changed`] to refresh the dashboard and desktop
//! navigation immediately.
//!
//! Errors stay as catalogue keys. Core validation codes are mapped to dedicated messages, while
//! database, serialization and IO failures use the storage message.

use egui::{Context, RichText};
use socdof_core::app_store::{
    self, BundleAccent, ModuleLicense, StoreBundle, StoreCategory, StoreModule,
};
use socdof_core::domain::permission::AppModule;
use socdof_core::error::CoreError;
use socdof_core::store::Store;

use crate::chrome::{app_chrome, tint};
use crate::components::{
    badge, button, card, icon_button, modal_scrim, search_field, ButtonVariant, Tone,
};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::icons::Icon;
use crate::theme::Theme;
use crate::tokens::{CONTROL_HEIGHT, FONT_SMALL, FONT_TITLE};

/// Main switch of the store, like the `apps`/`bundles` tab of the reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppStoreTab {
    /// The module catalogue.
    #[default]
    Apps,
    /// The installable app bundles.
    Bundles,
}

/// Status filter of the reference filter bar (`AppStoreModule.tsx:868-955`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppStoreFilter {
    /// Every module of the catalogue.
    #[default]
    All,
    /// Modules that are switched on.
    Installed,
    /// Modules that are switched off.
    Available,
    /// Active modules that handle money.
    Financial,
    /// Modules whose tile currently sits on the desktop.
    Desktop,
}

impl AppStoreFilter {
    /// Every filter in the order of the reference bar.
    pub const ALL: [Self; 5] = [
        Self::All,
        Self::Installed,
        Self::Available,
        Self::Financial,
        Self::Desktop,
    ];

    /// Catalogue key of the filter label.
    pub fn label_key(self) -> &'static str {
        match self {
            Self::All => "app_store_filter_all",
            Self::Installed => "app_store_filter_installed",
            Self::Available => "app_store_filter_available",
            Self::Financial => "app_store_filter_financial",
            Self::Desktop => "app_store_filter_desktop",
        }
    }
}

/// State of the App Store screen.
#[derive(Debug, Clone, Default)]
pub struct AppStoreState {
    /// Selected main tab.
    pub tab: AppStoreTab,
    /// Selected status filter of the app grid.
    pub filter: AppStoreFilter,
    /// Selected category chip of the app grid; `None` shows every category.
    pub category: Option<StoreCategory>,
    /// Module whose detail dialog is open, like `selectedAppDetail` of the reference.
    pub detail: Option<AppModule>,
    /// Catalogue entries loaded from the core.
    pub modules: Vec<StoreModule>,
    /// Search text over translated names, descriptions and module identifiers.
    pub query: String,
    /// Catalogue key of the last error.
    pub error: Option<&'static str>,
    /// Catalogue key of the last success message.
    pub status: Option<&'static str>,
    /// Set when a module was activated or deactivated, consumed by the host.
    pub changed: bool,
    /// Set when the back button or Escape was used.
    pub back: bool,
    /// Module whose card asked to be opened; the host opens it and clears the field.
    pub open_request: Option<AppModule>,
    /// Bundle whose desktop folder was requested; the host creates it and clears the field.
    pub folder_request: Option<&'static str>,
    /// Module whose desktop pin was toggled; the host adds or removes the tile and clears the field.
    pub pin_request: Option<AppModule>,
    loaded: bool,
}

impl AppStoreState {
    /// Creates an unloaded screen; the first [`AppStoreState::refresh`] loads the catalogue.
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads the catalogue once.
    pub fn refresh(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        if self.loaded {
            return Ok(());
        }
        self.reload(store)
    }

    /// Reloads the catalogue and activation state from the store.
    pub fn reload(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        self.modules = app_store::modules(store)?;
        self.loaded = true;
        Ok(())
    }

    /// Clears transient messages and reloads when the screen is opened.
    pub fn reset_for_open(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        self.error = None;
        self.status = None;
        self.back = false;
        self.changed = false;
        self.query.clear();
        self.tab = AppStoreTab::Apps;
        self.filter = AppStoreFilter::All;
        self.category = None;
        self.detail = None;
        self.reload(store)
    }

    /// Active modules of a bundle, resolved from the already loaded catalogue.
    pub fn bundle_active_count(&self, bundle: &StoreBundle) -> usize {
        bundle
            .modules
            .iter()
            .filter(|module| {
                self.modules
                    .iter()
                    .any(|entry| entry.module == **module && entry.active)
            })
            .count()
    }

    /// Bundles matching the search text.
    pub fn filtered_bundles(&self, texts: &UiTexts) -> Vec<&'static StoreBundle> {
        let needle = self.query.trim().to_lowercase();
        app_store::BUNDLES
            .iter()
            .filter(|bundle| {
                needle.is_empty()
                    || texts.get(bundle.title_key).to_lowercase().contains(&needle)
                    || texts
                        .get(bundle.tagline_key)
                        .to_lowercase()
                        .contains(&needle)
                    || texts
                        .get(bundle.description_key)
                        .to_lowercase()
                        .contains(&needle)
            })
            .collect()
    }

    /// Switches on every inactive module of a bundle through the core, then reloads the catalogue.
    pub fn install_bundle(&mut self, store: &Store, bundle: &StoreBundle) -> bool {
        self.error = None;
        self.status = None;
        match app_store::install_bundle(store, bundle) {
            Ok(_) => {
                if self.reload(store).is_err() {
                    self.error = Some("app_store_error_storage");
                    return false;
                }
                self.status = Some("app_store_bundle_installed");
                self.changed = true;
                true
            }
            Err(error) => {
                self.error = Some(error_key(&error));
                false
            }
        }
    }

    /// Modules matching the search text.
    /// Whether a card belongs to a status filter.
    ///
    /// `on_desktop` holds the module slugs of the desktop grid, which the host restores from the
    /// stored layout, so `Auf Desktop` counts what the user really sees on the desktop.
    pub fn matches_filter(
        &self,
        module: &StoreModule,
        filter: AppStoreFilter,
        on_desktop: &[&str],
    ) -> bool {
        match filter {
            AppStoreFilter::All => true,
            AppStoreFilter::Installed => module.active,
            AppStoreFilter::Available => !module.active,
            AppStoreFilter::Financial => module.active && module.is_financial(),
            AppStoreFilter::Desktop => on_desktop.contains(&module.module.as_str()),
        }
    }

    /// Cards one filter shows, before the search text is applied.
    pub fn filter_count(&self, filter: AppStoreFilter, on_desktop: &[&str]) -> usize {
        self.modules
            .iter()
            .filter(|module| self.matches_filter(module, filter, on_desktop))
            .count()
    }

    /// Modules of the active filter and search text, in catalogue order.
    pub fn filtered(&self, texts: &UiTexts, on_desktop: &[&str]) -> Vec<&StoreModule> {
        let needle = self.query.trim().to_lowercase();
        self.modules
            .iter()
            .filter(|module| self.matches_filter(module, self.filter, on_desktop))
            .filter(|module| self.category.is_none() || Some(module.category()) == self.category)
            .filter(|module| {
                needle.is_empty()
                    || module.module.as_str().contains(&needle)
                    || texts.get(module.name_key).to_lowercase().contains(&needle)
                    || texts
                        .get(module.description_key)
                        .to_lowercase()
                        .contains(&needle)
            })
            .collect()
    }

    /// Number of active modules.
    pub fn active_count(&self) -> usize {
        self.modules.iter().filter(|module| module.active).count()
    }

    /// Activates or deactivates one module through the core, then reloads the catalogue.
    pub fn toggle(&mut self, store: &Store, module: AppModule) -> bool {
        // Tests, command actions and keyboard shortcuts may request a toggle before the
        // catalogue screen has been rendered. Resolve the source of truth lazily instead of
        // treating an unloaded catalogue as an unknown module.
        if !self.loaded && self.refresh(store).is_err() {
            self.error = Some("app_store_error_load");
            return false;
        }
        let Some(entry) = self
            .modules
            .iter()
            .find(|entry| entry.module == module)
            .cloned()
        else {
            self.error = Some("app_store_error_unknown");
            return false;
        };
        if !entry.can_toggle() {
            self.error = Some(if entry.required {
                "app_store_error_required"
            } else {
                "app_store_error_locked"
            });
            return false;
        }
        let activate = !entry.active;
        self.error = None;
        self.status = None;
        match app_store::set_active(store, module.as_str(), activate) {
            Ok(()) => {
                if self.reload(store).is_err() {
                    self.error = Some("app_store_error_storage");
                    return false;
                }
                self.status = Some(if activate {
                    "app_store_activated"
                } else {
                    "app_store_deactivated"
                });
                self.changed = true;
                true
            }
            Err(error) => {
                self.error = Some(error_key(&error));
                false
            }
        }
    }
}

/// Maps a core error to a translated catalogue key.
pub fn error_key(error: &CoreError) -> &'static str {
    match error {
        CoreError::NotFound(_) => "app_store_error_unknown",
        CoreError::Validation(code) => match code.as_str() {
            "app_module_already_active" => "app_store_error_already_active",
            "app_module_already_inactive" => "app_store_error_already_inactive",
            "app_module_required" => "app_store_error_required",
            "app_module_not_licensed" => "app_store_error_locked",
            _ => "app_store_error_storage",
        },
        CoreError::Database(_)
        | CoreError::Serialization(_)
        | CoreError::Io(_)
        | CoreError::Document(_) => "app_store_error_storage",
    }
}

fn messages(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &AppStoreState) {
    // Same feedback as the other modules: success badge after an action, danger badge on errors.
    if let Some(key) = state.status {
        badge(ui, theme, texts.get(key), Tone::Success);
    }
    if let Some(key) = state.error {
        badge(ui, theme, texts.get(key), Tone::Danger);
    }
}

fn header(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AppStoreState,
) {
    crate::chrome::module_header(
        ui,
        theme,
        texts,
        focus,
        crate::chrome::ModuleHeader {
            app: crate::chrome::app_chrome("app-store"),
            title: texts.get("app_store_title"),
            subtitle: texts.get("app_store_subtitle"),
            status: None,
        },
        &mut state.back,
    );
}
/// Renders the App Store into the context.
/// Renders app_store in the full application work area.
pub fn app_store(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AppStoreState,
    store: &Store,
    on_desktop: &[&str],
) {
    egui::CentralPanel::default()
        .frame(
            egui::Frame::none()
                .fill(theme.palette.background)
                .inner_margin(egui::Margin::same(24.0)),
        )
        .show(ctx, |ui| {
            app_store_window(ctx, true, ui, theme, texts, focus, state, store, on_desktop);
        });
}
/// Renders app_store inside one native desktop child window.
#[allow(clippy::too_many_arguments)]
pub fn app_store_window(
    ctx: &Context,
    active: bool,
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AppStoreState,
    store: &Store,
    on_desktop: &[&str],
) {
    if active && ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        // The detail dialog sits above the list, so Escape closes it first, like the reference
        // modal that keeps the store behind it.
        if state.detail.is_some() {
            state.detail = None;
            if focus.overlay_key() == Some(egui::Id::new("socdof-app-store-detail")) {
                focus.close_overlay();
            }
        } else {
            state.back = true;
        }
    }
    if state.refresh(store).is_err() {
        state.error = Some("app_store_error_load");
    }

    egui::ScrollArea::vertical().show(ui, |ui| {
        header(ui, theme, texts, focus, state);
        ui.add_space(12.0);
        hero(ui, texts, state);
        ui.add_space(12.0);
        tabs(ui, theme, texts, focus, state);
        ui.add_space(6.0);
        ui.label(
            RichText::new(texts.get("app_store_hero_hint"))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
        ui.add_space(10.0);
        search_field(
            ui,
            theme,
            focus,
            &mut state.query,
            texts.get("app_store_search"),
        );
        ui.add_space(8.0);
        filter_bar(ui, theme, texts, focus, state, on_desktop);
        ui.add_space(6.0);
        category_bar(ui, theme, texts, focus, state);
        ui.add_space(8.0);
        messages(ui, theme, texts, state);
        ui.add_space(6.0);
        if state.tab == AppStoreTab::Bundles {
            bundles_list(ui, theme, texts, focus, state, store);
            return;
        }

        let ids: Vec<AppModule> = state
            .filtered(texts, on_desktop)
            .into_iter()
            .map(|module| module.module)
            .collect();
        if ids.is_empty() {
            card(ui, theme, |ui| {
                if crate::components::empty_state_action(
                    ui,
                    theme,
                    focus,
                    texts.get("app_store_empty_title"),
                    texts.get("app_store_empty_hint"),
                    texts.get("empty_reset_filter"),
                )
                .activated
                {
                    state.query.clear();
                    state.filter = AppStoreFilter::All;
                    state.category = None;
                }
            });
            return;
        }

        // The reference lays the catalogue out as a card grid (`AppStoreModule.tsx:1012`), three
        // columns on a wide window and one on a phone; a single full-width column left most of the
        // page empty and did not read like the App Store.
        let gap = 12.0;
        let total = ui.available_width();
        let columns = if total >= 980.0 {
            3
        } else if total >= 640.0 {
            2
        } else {
            1
        };
        let card_width = ((total - gap * (columns as f32 - 1.0)) / columns as f32).max(180.0);
        let mut open: Option<AppModule> = None;
        let mut pin: Option<AppModule> = None;
        let mut detail: Option<AppModule> = None;
        let inner = card_width - 32.0;
        for chunk in ids.chunks(columns) {
            // The reference stretches every card of a row to the tallest one (`items-stretch` of
            // its grid), so the footers line up even when the tags wrap to a second line. The body
            // height is measured per card and the tallest value of the row wins.
            let body_height = chunk
                .iter()
                .filter_map(|id| state.modules.iter().find(|module| module.module == *id))
                .map(|module| card_body_height(ui, texts, module, inner))
                .fold(0.0_f32, f32::max);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for id in chunk {
                    let Some(module) = state
                        .modules
                        .iter()
                        .find(|module| module.module == *id)
                        .cloned()
                    else {
                        continue;
                    };
                    // The reference puts the status pill on the right of the card header and, for
                    // installed modules, the desktop pin next to it (`AppStoreModule.tsx:1030-1108`).
                    let pinned = on_desktop.contains(&module.module.as_str());
                    // A click on the card body opens the detail dialog; the footer buttons stop
                    // that click in the reference. The area is registered before the widgets, so
                    // the pin and the action buttons still win the pointer in their rectangles.
                    let card_rect = egui::Rect::from_min_size(
                        ui.cursor().min,
                        egui::vec2(card_width, body_height + 32.0),
                    );
                    let body_rect = egui::Rect::from_min_max(
                        card_rect.min,
                        egui::pos2(
                            card_rect.max.x,
                            card_rect.max.y - 16.0 - CONTROL_HEIGHT - 4.0,
                        ),
                    );
                    let card_hit = ui
                        .interact(
                            body_rect,
                            egui::Id::new(("app-store-card", module.module.as_str())),
                            egui::Sense::click(),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if card_hit.clicked() {
                        detail = Some(module.module);
                    }
                    card(ui, theme, |ui| {
                        // The grid row is horizontal and `card` inherits that layout, so the body
                        // needs its own vertical layout; `set_width` is only a minimum, so the
                        // maximum has to be set as well or the frame grows past its cell.
                        let right = 92.0;
                        ui.vertical(|ui| {
                            let body_top = ui.cursor().top();
                            // Every gap below is explicit, so the measured height matches the
                            // painted one and the filler before the footer is exact.
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.set_width(inner);
                            ui.set_max_width(inner);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                // Header: a bounded left block (tile, name, version) and a bounded
                                // right block (pin, status). Without the bounds the right-to-left
                                // layout of the reference takes the whole row and the name wraps
                                // one letter per line (`AppStoreModule.tsx:1030-1108`).
                                ui.allocate_ui_with_layout(
                                    egui::vec2(inner - right, 40.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.set_max_width(inner - right);
                                        let (tile, _) = ui.allocate_exact_size(
                                            egui::vec2(36.0, 36.0),
                                            egui::Sense::hover(),
                                        );
                                        let chrome = app_chrome(module.module.as_str());
                                        ui.painter().rect(
                                            tile,
                                            egui::Rounding::same(10.0),
                                            tint(chrome),
                                            egui::Stroke::NONE,
                                        );
                                        chrome.icon.draw(
                                            ui.painter(),
                                            egui::Rect::from_center_size(
                                                tile.center(),
                                                egui::Vec2::splat(18.0),
                                            ),
                                            egui::Color32::WHITE,
                                            1.7,
                                        );
                                        ui.add_space(8.0);
                                        ui.vertical(|ui| {
                                            ui.set_max_width((inner - right - 44.0).max(40.0));
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(texts.get(module.name_key))
                                                        .strong(),
                                                )
                                                .truncate(true),
                                            );
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(format!(
                                                        "v{} · {}",
                                                        module.version,
                                                        texts.get(module.license_key())
                                                    ))
                                                    .size(FONT_SMALL)
                                                    .color(theme.palette.text_muted),
                                                )
                                                .truncate(true),
                                            );
                                        });
                                    },
                                );
                                ui.allocate_ui_with_layout(
                                    egui::vec2(right, 40.0),
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        badge(
                                            ui,
                                            theme,
                                            texts.get(module.state_key()),
                                            if module.active {
                                                Tone::Success
                                            } else {
                                                Tone::Neutral
                                            },
                                        );
                                        if module.active
                                            && icon_button(
                                                ui,
                                                theme,
                                                focus,
                                                if pinned { Icon::PinOff } else { Icon::Pin },
                                                texts.get(if pinned {
                                                    "app_store_unpin_desktop"
                                                } else {
                                                    "app_store_pin_desktop"
                                                }),
                                            )
                                            .activated
                                        {
                                            pin = Some(module.module);
                                        }
                                    },
                                );
                            });
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(texts.get(module.description_key))
                                    .size(FONT_SMALL)
                                    .color(theme.palette.text_muted),
                            );
                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0);
                                for key in module.tags() {
                                    badge(ui, theme, texts.get(key), Tone::Neutral);
                                }
                            });
                            ui.add_space(8.0);
                            card_hairline(ui, theme);
                            let used = ui.cursor().top() - body_top;
                            let footer_block = 4.0 + CONTROL_HEIGHT;
                            if used + footer_block < body_height {
                                ui.add_space(body_height - footer_block - used);
                            }
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                ui.label(
                                    RichText::new(texts.get(if module.active {
                                        "app_store_status_ready"
                                    } else {
                                        "app_store_status_available"
                                    }))
                                    .size(FONT_SMALL)
                                    .color(theme.palette.text_muted),
                                );
                                // The action buttons sit on the right of the footer, so the row
                                // has to reserve that side instead of appending after the status.
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let enabled = module.can_toggle();
                                        ui.add_enabled_ui(enabled, |ui| {
                                            let label = if module.active {
                                                texts.get("app_store_deactivate")
                                            } else if module.license == ModuleLicense::Locked {
                                                texts.get("app_store_locked_action")
                                            } else {
                                                texts.get("app_store_activate")
                                            };
                                            if button(
                                                ui,
                                                theme,
                                                focus,
                                                label,
                                                if module.active {
                                                    ButtonVariant::Secondary
                                                } else {
                                                    ButtonVariant::Primary
                                                },
                                            )
                                            .activated
                                            {
                                                state.toggle(store, module.module);
                                            }
                                        });
                                        if module.active
                                            && button(
                                                ui,
                                                theme,
                                                focus,
                                                texts.get("app_store_action_open"),
                                                ButtonVariant::Primary,
                                            )
                                            .activated
                                        {
                                            open = Some(module.module);
                                        }
                                    },
                                );
                            });
                        });
                    });
                }
            });
            ui.add_space(gap);
        }
        if let Some(module) = detail {
            state.detail = Some(module);
        }
        if let Some(module) = open {
            state.open_request = Some(module);
        }
        if let Some(module) = pin {
            state.pin_request = Some(module);
        }
    });
    detail_dialog(ctx, theme, texts, focus, state, store);
}

/// One-pixel divider inside a card, painted instead of `ui.separator()` so the measured height of
/// the body stays exact.
fn card_hairline(ui: &mut egui::Ui, theme: &Theme) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, egui::Rounding::same(0.0), theme.palette.border);
}

/// Height of the card body (header, description, tags, footer) for the given column width.
///
/// The reference lets its grid stretch every card of a row to the tallest one. egui rows do not
/// stretch frames, so the body height is measured here and the filler before the footer brings
/// every card of the row to the same bottom edge. The gaps match the explicit `add_space` calls of
/// the card, which sets `item_spacing.y` to zero.
fn card_body_height(ui: &egui::Ui, texts: &UiTexts, module: &StoreModule, inner: f32) -> f32 {
    let description = texts.get(module.description_key);
    let tags: Vec<String> = module
        .tags()
        .iter()
        .map(|key| texts.get(key).to_owned())
        .collect();
    let (description_height, tags_height) = ui.fonts(|fonts| {
        let font = egui::FontId::proportional(FONT_SMALL);
        let description_height = fonts
            .layout(
                description.to_owned(),
                font.clone(),
                egui::Color32::BLACK,
                inner,
            )
            .size()
            .y;
        let mut used = 0.0_f32;
        let mut rows = 1.0_f32;
        for tag in &tags {
            let width = fonts
                .layout_no_wrap(tag.clone(), font.clone(), egui::Color32::BLACK)
                .size()
                .x
                + 20.0;
            if used > 0.0 && used + width > inner {
                rows += 1.0;
                used = 0.0;
            }
            used += width + 8.0;
        }
        (description_height, rows * 22.0 + (rows - 1.0) * 6.0)
    });
    (40.0 + 6.0 + description_height + 6.0 + tags_height + 8.0 + 1.0 + 4.0 + CONTROL_HEIGHT).ceil()
}

/// Category chips of the reference (`AppStoreModule.tsx:966-1004`); the selected chip filters the
/// card grid together with the status bar and the search text.
fn category_bar(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AppStoreState,
) {
    ui.horizontal_wrapped(|ui| {
        if button(
            ui,
            theme,
            focus,
            texts.get("app_store_category_all"),
            if state.category.is_none() {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            },
        )
        .activated
        {
            state.category = None;
        }
        for category in StoreCategory::ALL {
            let selected = state.category == Some(category);
            if button(
                ui,
                theme,
                focus,
                texts.get(category.label_key()),
                if selected {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                },
            )
            .activated
            {
                state.category = Some(category);
            }
        }
    });
}

/// Small tinted panel of the detail dialog: one sentence under a bold headline.
fn notice(
    ui: &mut egui::Ui,
    theme: &Theme,
    icon: Icon,
    tone: egui::Color32,
    title: &str,
    body: &str,
) {
    egui::Frame::none()
        .fill(theme.palette.surface_muted)
        .stroke(egui::Stroke::new(1.0_f32, theme.palette.border))
        .rounding(egui::Rounding::same(12.0))
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (tile, _) =
                    ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::hover());
                icon.draw(ui.painter(), tile.shrink(3.0), tone, 1.7);
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.set_max_width((ui.available_width() - 4.0).max(60.0));
                    ui.label(RichText::new(title).size(FONT_SMALL).strong().color(tone));
                    ui.label(
                        RichText::new(body)
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                });
            });
        });
}

/// One payment tile of the detail dialog: icon, name and its state line.
fn payment_option(ui: &mut egui::Ui, theme: &Theme, icon: Icon, name: &str, state: &str) {
    egui::Frame::none()
        .fill(theme.palette.surface)
        .stroke(egui::Stroke::new(1.0_f32, theme.palette.border))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::same(8.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (tile, _) =
                    ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                icon.draw(ui.painter(), tile, theme.accent.base, 1.7);
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(name).size(FONT_SMALL).strong());
                    ui.label(RichText::new(state).size(10.0).color(theme.palette.success));
                });
            });
        });
}

/// Detail dialog of one module, the `selectedAppDetail` modal of the reference
/// (`AppStoreModule.tsx:1162-1330`): tinted header with icon, title, status and author line, the
/// description, the payment options of a financial module, the tag list, the system notice and the
/// offline notice, with the status and the actions in the footer.
fn detail_dialog(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AppStoreState,
    store: &Store,
) {
    let Some(selected) = state.detail else {
        return;
    };
    let Some(module) = state
        .modules
        .iter()
        .find(|module| module.module == selected)
        .cloned()
    else {
        state.detail = None;
        if focus.overlay_key() == Some(egui::Id::new("socdof-app-store-detail")) {
            focus.close_overlay();
        }
        return;
    };
    modal_scrim(ctx);
    // `max-w-xl` of the reference is 576 points wide; the body scrolls at 60 % of the viewport
    // height, so the footer stays visible on a short window.
    let width = (ctx.screen_rect().width() - 48.0).clamp(300.0, 576.0);
    let body_max_height = (ctx.screen_rect().height() * 0.6).clamp(200.0, 760.0);
    let mut close = false;
    let mut toggle = false;
    let mut open = false;
    let chrome = app_chrome(module.module.as_str());
    let dialog_key = egui::Id::new("socdof-app-store-detail");
    if focus.overlay_key() != Some(dialog_key) {
        let return_to = focus
            .focused()
            .unwrap_or_else(|| egui::Id::new("socdof-app-store-list"));
        focus.open_overlay_for(dialog_key, return_to);
    }
    focus.collecting(true);
    egui::Area::new(dialog_key)
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(theme.palette.surface)
                .stroke(egui::Stroke::new(1.0_f32, theme.palette.border))
                .rounding(egui::Rounding::same(crate::tokens::RADIUS_CARD))
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.set_max_width(width);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    // Tinted header band, like `bg-slate-50 … border-b` of the reference.
                    let (band, _) =
                        ui.allocate_exact_size(egui::vec2(width, 96.0), egui::Sense::hover());
                    ui.painter().rect_filled(
                        band,
                        egui::Rounding {
                            nw: crate::tokens::RADIUS_CARD,
                            sw: 0.0,
                            ne: crate::tokens::RADIUS_CARD,
                            se: 0.0,
                        },
                        theme.palette.surface_muted,
                    );
                    let mut head = ui.child_ui(
                        band.shrink2(egui::vec2(18.0, 16.0)),
                        egui::Layout::left_to_right(egui::Align::Center),
                    );
                    let (tile, _) =
                        head.allocate_exact_size(egui::vec2(56.0, 56.0), egui::Sense::hover());
                    head.painter().rect(
                        tile,
                        egui::Rounding::same(14.0),
                        tint(chrome),
                        egui::Stroke::NONE,
                    );
                    chrome.icon.draw(
                        head.painter(),
                        egui::Rect::from_center_size(tile.center(), egui::Vec2::splat(28.0)),
                        egui::Color32::WHITE,
                        1.7,
                    );
                    head.add_space(14.0);
                    let text_width = (head.available_width() - 44.0).max(120.0);
                    head.allocate_ui_with_layout(
                        egui::vec2(text_width, 56.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_max_width(text_width);
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(texts.get(module.name_key))
                                            .size(18.0)
                                            .strong(),
                                    )
                                    .truncate(true),
                                );
                                badge(
                                    ui,
                                    theme,
                                    texts.get(if module.active {
                                        "app_store_detail_active"
                                    } else {
                                        "app_store_detail_inactive"
                                    }),
                                    if module.active {
                                        Tone::Success
                                    } else {
                                        Tone::Neutral
                                    },
                                );
                            });
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!(
                                        "{} • Version {} • {}",
                                        module.author(),
                                        module.version,
                                        texts.get(module.category().label_key()).to_uppercase()
                                    ))
                                    .size(FONT_SMALL)
                                    .color(theme.palette.text_muted),
                                )
                                .truncate(true),
                            );
                        },
                    );
                    head.allocate_ui_with_layout(
                        egui::vec2(40.0, 56.0),
                        egui::Layout::right_to_left(egui::Align::Min),
                        |ui| {
                            if icon_button(
                                ui,
                                theme,
                                focus,
                                Icon::Close,
                                texts.get("app_store_detail_close"),
                            )
                            .activated
                            {
                                close = true;
                            }
                        },
                    );
                    egui::Frame::none()
                        .inner_margin(egui::Margin {
                            left: 20.0,
                            right: 20.0,
                            top: 16.0,
                            bottom: 16.0,
                        })
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let heading = |ui: &mut egui::Ui, key: &str| {
                                ui.label(
                                    RichText::new(texts.get(key))
                                        .size(11.0)
                                        .strong()
                                        .color(theme.palette.text_muted),
                                );
                            };
                            egui::ScrollArea::vertical()
                                .id_source("app-store-detail-body")
                                .max_height(body_max_height)
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    heading(ui, "app_store_detail_description");
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(texts.get(module.description_key))
                                            .size(FONT_SMALL),
                                    );
                                    if module.is_financial() {
                                        ui.add_space(12.0);
                                        egui::Frame::none()
                                            .fill(theme.palette.surface_muted)
                                            .stroke(egui::Stroke::new(
                                                1.0_f32,
                                                theme.palette.border,
                                            ))
                                            .rounding(egui::Rounding::same(12.0))
                                            .inner_margin(egui::Margin::same(12.0))
                                            .show(ui, |ui| {
                                                ui.set_width(ui.available_width());
                                                ui.horizontal_wrapped(|ui| {
                                                    let (tile, _) = ui.allocate_exact_size(
                                                        egui::vec2(20.0, 20.0),
                                                        egui::Sense::hover(),
                                                    );
                                                    Icon::CreditCard.draw(
                                                        ui.painter(),
                                                        tile.shrink(2.0),
                                                        theme.accent.base,
                                                        1.7,
                                                    );
                                                    ui.add_space(6.0);
                                                    ui.label(
                                                        RichText::new(
                                                            texts.get(
                                                                "app_store_detail_payment_title",
                                                            ),
                                                        )
                                                        .size(FONT_SMALL)
                                                        .strong(),
                                                    );
                                                    badge(
                                                        ui,
                                                        theme,
                                                        texts.get("app_store_detail_payment_badge"),
                                                        Tone::Accent,
                                                    );
                                                });
                                                ui.add_space(6.0);
                                                ui.label(
                                                    RichText::new(
                                                        texts.get("app_store_detail_payment_body"),
                                                    )
                                                    .size(FONT_SMALL)
                                                    .color(theme.palette.text_muted),
                                                );
                                                ui.add_space(10.0);
                                                ui.columns(2, |columns| {
                                                    payment_option(
                                                        &mut columns[0],
                                                        theme,
                                                        Icon::CreditCard,
                                                        texts.get("app_store_detail_card"),
                                                        texts.get("app_store_detail_card_state"),
                                                    );
                                                    payment_option(
                                                        &mut columns[1],
                                                        theme,
                                                        Icon::Bag,
                                                        texts.get("app_store_detail_cash"),
                                                        texts.get("app_store_detail_cash_state"),
                                                    );
                                                });
                                            });
                                    }
                                    ui.add_space(12.0);
                                    heading(ui, "app_store_detail_tags");
                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0);
                                        for key in module.tags() {
                                            badge(ui, theme, texts.get(key), Tone::Neutral);
                                        }
                                    });
                                    if module.required {
                                        ui.add_space(12.0);
                                        notice(
                                            ui,
                                            theme,
                                            Icon::Shield,
                                            theme.accent_text(),
                                            texts.get("app_store_detail_system_title"),
                                            texts.get("app_store_detail_system_body"),
                                        );
                                    }
                                    ui.add_space(12.0);
                                    notice(
                                        ui,
                                        theme,
                                        Icon::Shield,
                                        theme.palette.success,
                                        texts.get("app_store_detail_offline_title"),
                                        texts.get("app_store_detail_offline_body"),
                                    );
                                });
                            ui.add_space(12.0);
                            card_hairline(ui, theme);
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(texts.get("app_store_detail_status"))
                                            .size(FONT_SMALL)
                                            .color(theme.palette.text_muted),
                                    );
                                    let (label, tone) = if module.required {
                                        (
                                            texts.get("app_store_detail_system_state"),
                                            theme.palette.text_muted,
                                        )
                                    } else if module.active {
                                        (
                                            texts.get("app_store_detail_active"),
                                            theme.palette.success,
                                        )
                                    } else {
                                        (
                                            texts.get("app_store_detail_inactive"),
                                            theme.palette.text_muted,
                                        )
                                    };
                                    ui.label(
                                        RichText::new(label).size(FONT_SMALL).strong().color(tone),
                                    );
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if module.active
                                            && button(
                                                ui,
                                                theme,
                                                focus,
                                                texts.get("app_store_action_open"),
                                                ButtonVariant::Primary,
                                            )
                                            .activated
                                        {
                                            open = true;
                                        }
                                        if module.can_toggle()
                                            && button(
                                                ui,
                                                theme,
                                                focus,
                                                texts.get(if module.active {
                                                    "app_store_deactivate"
                                                } else {
                                                    "app_store_activate"
                                                }),
                                                if module.active {
                                                    ButtonVariant::Secondary
                                                } else {
                                                    ButtonVariant::Primary
                                                },
                                            )
                                            .activated
                                        {
                                            toggle = true;
                                        }
                                    },
                                );
                            });
                        });
                });
        });
    focus.collecting(false);
    if close {
        state.detail = None;
        if focus.overlay_key() == Some(dialog_key) {
            focus.close_overlay();
        }
    } else if toggle {
        state.toggle(store, selected);
    } else if open {
        state.detail = None;
        if focus.overlay_key() == Some(dialog_key) {
            focus.close_overlay();
        }
        state.open_request = Some(selected);
    }
}

/// Status filter bar of the app grid, like the segmented buttons of the reference
/// (`AppStoreModule.tsx:870-955`); every chip carries the number of cards it shows.
fn filter_bar(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AppStoreState,
    on_desktop: &[&str],
) {
    ui.horizontal_wrapped(|ui| {
        for filter in AppStoreFilter::ALL {
            let label = format!(
                "{} {}",
                texts.get(filter.label_key()),
                state.filter_count(filter, on_desktop)
            );
            let selected = state.filter == filter;
            if button(
                ui,
                theme,
                focus,
                &label,
                if selected {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                },
            )
            .activated
            {
                state.filter = filter;
            }
        }
    });
}

/// Accent colour of a bundle badge.
fn tone_for(accent: BundleAccent) -> Tone {
    match accent {
        BundleAccent::Blue | BundleAccent::Indigo => Tone::Accent,
        BundleAccent::Amber => Tone::Warning,
        BundleAccent::Teal => Tone::Success,
    }
}

/// One metric tile of the hero, like the three tiles of `AppStoreModule.tsx`.
fn metric(ui: &mut egui::Ui, label: &str, value: &str, tone: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(96.0, 58.0), egui::Sense::hover());
    ui.painter().rect_filled(
        rect,
        egui::Rounding::same(10.0),
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 18),
    );
    let mut tile = ui.child_ui(
        rect.shrink2(egui::vec2(14.0, 8.0)),
        egui::Layout::top_down(egui::Align::Min),
    );
    tile.label(
        RichText::new(label)
            .size(11.0)
            .color(egui::Color32::from_rgb(0xcb, 0xd5, 0xe1)),
    );
    tile.label(RichText::new(value).size(20.0).strong().color(tone));
}

/// Coloured header of the store: title, description and the three live counts.
fn hero(ui: &mut egui::Ui, texts: &UiTexts, state: &AppStoreState) {
    let height = 156.0;
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::hover(),
    );
    // The reference paints `from-slate-950 via-indigo-950 to-slate-900`. A gradient mesh left a
    // visible seam in the rasterizer, so the panel uses the middle tone of that ramp as one solid
    // field: the same dark indigo behind the white type, without banding.
    let panel = egui::Color32::from_rgb(0x17, 0x16, 0x3a);
    ui.painter()
        .rect_filled(rect, egui::Rounding::same(14.0), panel);

    // Two fixed columns: a right-to-left area next to a stretching vertical would give the tiles
    // no width at all, because the vertical takes every free point of the row.
    let inner = rect.shrink2(egui::vec2(22.0, 18.0));
    let metrics_width = 320.0;
    let text_width = (inner.width() - metrics_width - 24.0).max(220.0);
    let text_rect = egui::Rect::from_min_size(inner.min, egui::vec2(text_width, inner.height()));
    let mut text_ui = ui.child_ui(text_rect, egui::Layout::top_down(egui::Align::Min));
    text_ui.label(
        RichText::new(texts.get("app_store_hero_title"))
            .size(FONT_TITLE + 2.0)
            .strong()
            .color(egui::Color32::WHITE),
    );
    text_ui.add_space(6.0);
    text_ui.label(
        RichText::new(texts.get("app_store_hero_desc"))
            .size(FONT_SMALL)
            .color(egui::Color32::from_rgb(0xcb, 0xd5, 0xe1)),
    );

    let metrics_rect = egui::Rect::from_min_max(
        egui::pos2(inner.right() - metrics_width, inner.top()),
        inner.max,
    );
    let mut metrics_ui = ui.child_ui(
        metrics_rect,
        egui::Layout::right_to_left(egui::Align::Center),
    );
    metric(
        &mut metrics_ui,
        texts.get("app_store_metric_bundles"),
        &app_store::BUNDLES.len().to_string(),
        egui::Color32::from_rgb(0xc7, 0xd2, 0xfe),
    );
    metric(
        &mut metrics_ui,
        texts.get("app_store_metric_active"),
        &state.active_count().to_string(),
        egui::Color32::from_rgb(0x86, 0xef, 0xac),
    );
    metric(
        &mut metrics_ui,
        texts.get("app_store_metric_apps"),
        &state.modules.len().to_string(),
        egui::Color32::WHITE,
    );
}

/// `Alle Apps` / `App-Pakete`, with the live counts of both lists.
fn tabs(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AppStoreState,
) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (tab, key, count) in [
            (AppStoreTab::Apps, "app_store_tab_apps", state.modules.len()),
            (
                AppStoreTab::Bundles,
                "app_store_tab_bundles",
                app_store::BUNDLES.len(),
            ),
        ] {
            let label = format!("{} ({count})", texts.get(key));
            let variant = if state.tab == tab {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Ghost
            };
            if button(ui, theme, focus, &label, variant).activated {
                state.tab = tab;
            }
        }
    });
}

/// The bundle catalogue: membership comes from the core, activation from the store.
fn bundles_list(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AppStoreState,
    store: &Store,
) {
    let bundles = state.filtered_bundles(texts);
    if bundles.is_empty() {
        card(ui, theme, |ui| {
            if crate::components::empty_state_action(
                ui,
                theme,
                focus,
                texts.get("app_store_bundles_empty_title"),
                texts.get("app_store_bundles_empty_hint"),
                texts.get("empty_reset_filter"),
            )
            .activated
            {
                state.query.clear();
            }
        });
        return;
    }
    let mut install: Option<&'static StoreBundle> = None;
    let mut folder: Option<&'static str> = None;
    for bundle in bundles {
        ui.add_space(10.0);
        let active = state.bundle_active_count(bundle);
        let total = bundle.modules.len();
        card(ui, theme, |ui| {
            ui.horizontal(|ui| {
                badge(
                    ui,
                    theme,
                    texts.get(bundle.badge_key),
                    tone_for(bundle.accent),
                );
                ui.label(
                    RichText::new(texts.get(bundle.title_key))
                        .size(FONT_TITLE - 2.0)
                        .strong(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // The reference ends the card header with the folder button on the right, the
                    // install button (or the completion badge) to its left.
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("app_store_bundle_folder"),
                        ButtonVariant::Secondary,
                    )
                    .activated
                    {
                        folder = Some(bundle.id);
                    }
                    if active == total {
                        badge(
                            ui,
                            theme,
                            texts.get("app_store_bundle_complete"),
                            Tone::Success,
                        );
                    } else if button(
                        ui,
                        theme,
                        focus,
                        texts.get("app_store_bundle_install"),
                        ButtonVariant::Primary,
                    )
                    .activated
                    {
                        install = Some(bundle);
                    }
                });
            });
            ui.add_space(3.0);
            ui.label(
                RichText::new(texts.get(bundle.tagline_key))
                    .size(FONT_SMALL)
                    .strong()
                    .color(theme.palette.text_muted),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(texts.get(bundle.description_key))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for module in bundle.modules {
                    let Some(entry) = state
                        .modules
                        .iter()
                        .find(|entry| entry.module == *module)
                        .cloned()
                    else {
                        continue;
                    };
                    let label = format!(
                        "{} · {}",
                        texts.get(entry.name_key),
                        texts.get(entry.state_key())
                    );
                    badge(
                        ui,
                        theme,
                        &label,
                        if entry.active {
                            Tone::Success
                        } else {
                            Tone::Neutral
                        },
                    );
                }
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!("{active} / {total}"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
        });
    }
    if let Some(bundle) = install {
        state.install_bundle(store, bundle);
    }
    if let Some(bundle) = folder {
        state.folder_request = Some(bundle);
        state.status = Some("app_store_bundle_folder_created");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use socdof_core::domain::settings::Language;

    fn texts() -> UiTexts {
        UiTexts::embedded(Language::De).expect("catalogue")
    }

    #[test]
    fn loads_the_core_catalogue_and_filters_it() {
        let store = Store::open_in_memory().expect("store");
        let mut state = AppStoreState::new();
        state.refresh(&store).expect("catalogue");
        assert_eq!(state.modules.len(), 20);
        // The reference start set leaves out four modules until they are enabled in the store.
        assert_eq!(
            state.active_count(),
            20 - socdof_core::app_store::REFERENCE_STARTUP_DISABLED.len()
        );
        let mut texts = texts();
        state.query = "therapie".to_string();
        let filtered = state.filtered(&texts, &[]);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].module, AppModule::Therapy);
        state.query = "nicht vorhanden".to_string();
        assert!(state.filtered(&texts, &[]).is_empty());
        texts = UiTexts::embedded(Language::En).expect("catalogue");
        state.query = "point of sale".to_string();
        assert_eq!(state.filtered(&texts, &[])[0].module, AppModule::Pos);
    }

    #[test]
    fn every_filter_shows_exactly_its_cards() {
        let store = Store::open_in_memory().expect("store");
        let mut state = AppStoreState::new();
        state.refresh(&store).expect("catalogue");
        let texts = texts();
        let on_desktop = ["dashboard", "contacts"];

        let installed: Vec<AppModule> = state
            .modules
            .iter()
            .filter(|module| module.active)
            .map(|module| module.module)
            .collect();
        let available: Vec<AppModule> = state
            .modules
            .iter()
            .filter(|module| !module.active)
            .map(|module| module.module)
            .collect();
        let financial: Vec<AppModule> = state
            .modules
            .iter()
            .filter(|module| module.active && module.is_financial())
            .map(|module| module.module)
            .collect();
        let expected = [
            (AppStoreFilter::All, state.modules.len()),
            (AppStoreFilter::Installed, installed.len()),
            (AppStoreFilter::Available, available.len()),
            (AppStoreFilter::Financial, financial.len()),
            (AppStoreFilter::Desktop, on_desktop.len()),
        ];
        for (filter, count) in expected {
            state.filter = filter;
            let cards = state.filtered(&texts, &on_desktop);
            assert_eq!(cards.len(), count, "{filter:?} card count");
            assert_eq!(
                state.filter_count(filter, &on_desktop),
                count,
                "{filter:?} counter"
            );
        }

        state.filter = AppStoreFilter::Installed;
        assert_eq!(
            state
                .filtered(&texts, &on_desktop)
                .iter()
                .map(|module| module.module)
                .collect::<Vec<_>>(),
            installed
        );
        state.filter = AppStoreFilter::Available;
        assert_eq!(
            state
                .filtered(&texts, &on_desktop)
                .iter()
                .map(|module| module.module)
                .collect::<Vec<_>>(),
            available
        );
        state.filter = AppStoreFilter::Financial;
        assert_eq!(
            state
                .filtered(&texts, &on_desktop)
                .iter()
                .map(|module| module.module)
                .collect::<Vec<_>>(),
            financial
        );
        state.filter = AppStoreFilter::Desktop;
        assert_eq!(
            state
                .filtered(&texts, &on_desktop)
                .iter()
                .map(|module| module.module.as_str())
                .collect::<Vec<_>>(),
            vec!["dashboard", "contacts"]
        );
        // The search text narrows whichever filter is active.
        state.query = "kontakte".to_string();
        assert_eq!(
            state.filtered(&texts, &on_desktop)[0].module,
            AppModule::Contacts
        );
    }

    #[test]
    fn toggles_through_the_core_and_reloads() {
        let store = Store::open_in_memory().expect("store");
        let mut state = AppStoreState::new();
        state.refresh(&store).expect("catalogue");
        assert!(state.toggle(&store, AppModule::Contacts));
        assert!(state.changed);
        assert_eq!(state.status, Some("app_store_deactivated"));
        assert!(!app_store::is_active(&store, AppModule::Contacts).expect("state"));
        assert!(state.toggle(&store, AppModule::Contacts));
        assert!(app_store::is_active(&store, AppModule::Contacts).expect("state"));

        assert!(state.toggle(&store, AppModule::Restaurant));
        assert!(!app_store::is_active(&store, AppModule::Restaurant).expect("restaurant inactive"));
        assert!(state.toggle(&store, AppModule::Restaurant));
        assert!(app_store::is_active(&store, AppModule::Restaurant).expect("restaurant active"));
    }

    #[test]
    fn maps_core_errors_and_blocks_system_modules() {
        assert_eq!(
            error_key(&CoreError::NotFound("x".to_string())),
            "app_store_error_unknown"
        );
        assert_eq!(
            error_key(&CoreError::Validation(
                "app_module_not_licensed".to_string()
            )),
            "app_store_error_locked"
        );
        assert_eq!(
            error_key(&CoreError::Validation(
                "app_module_already_active".to_string()
            )),
            "app_store_error_already_active"
        );
        assert_eq!(
            error_key(&CoreError::Validation("other".to_string())),
            "app_store_error_storage"
        );
        let store = Store::open_in_memory().expect("store");
        let mut state = AppStoreState::new();
        state.refresh(&store).expect("catalogue");
        assert!(!state.toggle(&store, AppModule::Dashboard));
        assert_eq!(state.error, Some("app_store_error_required"));
        // `Calendar` starts enabled, so the toggle switches it off and back on again.
        assert!(state.toggle(&store, AppModule::Calendar));
        assert!(!app_store::is_active(&store, AppModule::Calendar).expect("state"));
        assert!(state.toggle(&store, AppModule::Calendar));
        assert!(app_store::is_active(&store, AppModule::Calendar).expect("state"));
    }

    #[test]
    fn bundles_cover_catalogue_modules_and_install_through_the_store() {
        let store = Store::open_in_memory().expect("store");
        let mut state = AppStoreState::new();
        state.refresh(&store).expect("catalogue");
        assert_eq!(app_store::BUNDLES.len(), 4);
        for bundle in &app_store::BUNDLES {
            assert!(!bundle.modules.is_empty(), "{} is empty", bundle.id);
            for module in bundle.modules {
                assert!(
                    state.modules.iter().any(|entry| entry.module == *module),
                    "{} names a module outside the catalogue",
                    bundle.id
                );
            }
        }

        // The hospitality bundle starts with modules the reference keeps in the store.
        let gastro = &app_store::BUNDLES[2];
        let before = state.bundle_active_count(gastro);
        assert!(before < gastro.modules.len());
        assert_eq!(
            app_store::bundle_active_count(&store, gastro).expect("count"),
            before
        );
        assert!(state.install_bundle(&store, gastro));
        assert_eq!(state.status, Some("app_store_bundle_installed"));
        assert!(state.changed);
        assert_eq!(state.bundle_active_count(gastro), gastro.modules.len());
        assert_eq!(
            app_store::bundle_active_count(&store, gastro).expect("count"),
            gastro.modules.len()
        );
    }

    #[test]
    fn filters_the_bundles_by_their_translated_text() {
        let store = Store::open_in_memory().expect("store");
        let mut state = AppStoreState::new();
        state.refresh(&store).expect("catalogue");
        let texts = texts();
        state.tab = AppStoreTab::Bundles;
        assert_eq!(state.filtered_bundles(&texts).len(), 4);
        state.query = "gastronomie".to_string();
        let bundles = state.filtered_bundles(&texts);
        assert_eq!(bundles.len(), 1);
        assert_eq!(bundles[0].id, "gastro_bundle");
        state.query = "nicht vorhanden".to_string();
        assert!(state.filtered_bundles(&texts).is_empty());
    }

    #[test]
    fn renders_the_catalogue_and_empty_search() {
        let store = Store::open_in_memory().expect("store");
        let mut state = AppStoreState::new();
        state.refresh(&store).expect("catalogue");
        let theme = Theme::new(crate::theme::Appearance::Light, "indigo");
        let texts = texts();
        for tab in [AppStoreTab::Apps, AppStoreTab::Bundles] {
            for query in ["", "xyz"] {
                state.tab = tab;
                state.query = query.to_string();
                let ctx = crate::theme::headless_context();
                let mut focus = FocusState::default();
                let mut output = None;
                for _ in 0..2 {
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::Vec2::new(1180.0, 1900.0),
                        )),
                        time: Some(1.0),
                        ..Default::default()
                    };
                    output = Some(ctx.run(input, |ctx| {
                        app_store(
                            ctx,
                            &theme,
                            &texts,
                            &mut focus,
                            &mut state,
                            &store,
                            &["dashboard", "contacts"],
                        );
                    }));
                }
                assert!(output.expect("frame").shapes.len() > 5);
            }
        }
    }

    #[test]
    fn toggle_loads_the_catalogue_before_first_screen_render() {
        let store = Store::open_in_memory().expect("store");
        let mut state = AppStoreState::new();

        assert!(state.toggle(&store, AppModule::Contacts));
        assert_eq!(state.status, Some("app_store_deactivated"));
        assert!(!app_store::is_active(&store, AppModule::Contacts).expect("inactive"));

        assert!(state.toggle(&store, AppModule::Contacts));
        assert_eq!(state.status, Some("app_store_activated"));
        assert!(app_store::is_active(&store, AppModule::Contacts).expect("active"));
    }

    #[test]
    fn required_modules_remain_protected_after_lazy_initialization() {
        let store = Store::open_in_memory().expect("store");
        let mut state = AppStoreState::new();

        assert!(!state.toggle(&store, AppModule::Dashboard));
        assert_eq!(state.error, Some("app_store_error_required"));
        assert!(state.loaded);
    }
    struct Harness {
        off: crate::offscreen::Offscreen,
        theme: Theme,
        texts: UiTexts,
        focus: FocusState,
        state: AppStoreState,
        store: Store,
    }

    impl Harness {
        fn new() -> Self {
            let store = Store::open_in_memory().expect("store");
            let mut state = AppStoreState::new();
            state.refresh(&store).expect("catalogue");
            let theme = Theme::new(crate::theme::Appearance::Light, "indigo");
            let off = crate::offscreen::Offscreen::new(1180, 2400);
            theme.apply(off.ctx());
            Self {
                off,
                theme,
                texts: texts(),
                focus: FocusState::default(),
                state,
                store,
            }
        }

        fn frame(&mut self, events: Vec<egui::Event>) {
            let Self {
                off,
                theme,
                texts,
                focus,
                state,
                store,
            } = self;
            off.run(events, |ctx| {
                app_store(ctx, theme, texts, focus, state, store, &["dashboard"]);
            });
        }

        fn settle(&mut self) {
            for _ in 0..4 {
                self.frame(Vec::new());
            }
        }

        fn click(&mut self, id: egui::Id) {
            let rect = self
                .off
                .ctx()
                .read_response(id)
                .unwrap_or_else(|| panic!("{id:?} was not drawn"))
                .rect;
            let pos = rect.center();
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.frame(vec![egui::Event::PointerMoved(pos)]);
            self.settle();
            self.frame(vec![egui::Event::PointerMoved(pos), button(true)]);
            self.frame(vec![button(false)]);
            self.settle();
        }

        fn press_escape(&mut self) {
            self.frame(vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }]);
            self.settle();
        }

        fn painted(&self) -> String {
            self.off.text()
        }
    }

    #[test]
    fn category_chips_split_the_catalogue_into_six_groups() {
        let store = Store::open_in_memory().expect("store");
        let mut state = AppStoreState::new();
        state.refresh(&store).expect("catalogue");
        let texts = texts();
        let mut total = 0;
        for category in StoreCategory::ALL {
            state.category = Some(category);
            let cards = state.filtered(&texts, &[]);
            assert!(!cards.is_empty(), "{category:?} shows no card");
            assert!(
                cards.iter().all(|module| module.category() == category),
                "{category:?} lists another category"
            );
            total += cards.len();
        }
        assert_eq!(total, state.modules.len());
        // The chip narrows the current status filter and search instead of replacing them.
        state.category = Some(StoreCategory::Finance);
        state.filter = AppStoreFilter::Installed;
        assert!(state
            .filtered(&texts, &[])
            .iter()
            .all(|module| module.active && module.category() == StoreCategory::Finance));
        state.category = None;
        assert_eq!(state.filtered(&texts, &[]).len(), state.active_count());
    }

    #[test]
    fn clicking_a_card_opens_the_detail_and_escape_closes_it() {
        let mut harness = Harness::new();
        harness.settle();
        assert!(harness.state.detail.is_none());
        harness.click(egui::Id::new(("app-store-card", "invoices")));
        assert_eq!(harness.state.detail, Some(AppModule::Invoices));
        assert!(
            harness.focus.is_overlay_open(),
            "the detail dialog traps the keyboard focus"
        );
        assert!(
            harness.focus.focused().is_some(),
            "the first dialog control takes the focus"
        );
        let painted = harness.painted();
        let texts = harness.texts.clone();
        for key in [
            "app_store_detail_description",
            "app_store_detail_payment_title",
            "app_store_detail_tags",
            "app_store_detail_offline_title",
        ] {
            assert!(
                painted.contains(texts.get(key)),
                "the detail dialog misses {key}"
            );
        }
        assert!(painted.contains("SOCDOF Finance"), "author line");
        // The invoice card is financial, so the payment options are part of its dialog.
        assert!(painted.contains(texts.get("app_store_detail_card")));
        harness.press_escape();
        assert_eq!(harness.state.detail, None, "Escape returns to the grid");
        assert!(
            !harness.focus.is_overlay_open(),
            "closing the dialog releases the focus trap"
        );
    }

    #[test]
    fn the_detail_of_a_required_module_shows_the_system_notice() {
        let mut harness = Harness::new();
        harness.settle();
        harness.state.detail = Some(AppModule::Dashboard);
        harness.settle();
        let painted = harness.painted();
        let texts = harness.texts.clone();
        assert!(painted.contains(texts.get("app_store_detail_system_title")));
        assert!(painted.contains(texts.get("app_store_detail_system_state")));
        assert!(painted.contains("SOCDOF Core"));
        assert!(!painted.contains(texts.get("app_store_detail_payment_title")));
    }
}
