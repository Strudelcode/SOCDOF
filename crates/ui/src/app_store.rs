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
use socdof_core::app_store::{self, BundleAccent, ModuleLicense, StoreBundle, StoreModule};
use socdof_core::domain::permission::AppModule;
use socdof_core::error::CoreError;
use socdof_core::store::Store;

use crate::components::{badge, button, card, empty_state, search_field, ButtonVariant, Tone};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::theme::Theme;
use crate::tokens::{FONT_SMALL, FONT_TITLE};

/// Main switch of the store, like the `apps`/`bundles` tab of the reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppStoreTab {
    /// The module catalogue.
    #[default]
    Apps,
    /// The installable app bundles.
    Bundles,
}

/// State of the App Store screen.
#[derive(Debug, Clone, Default)]
pub struct AppStoreState {
    /// Selected main tab.
    pub tab: AppStoreTab,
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
    pub fn filtered(&self, texts: &UiTexts) -> Vec<&StoreModule> {
        let needle = self.query.trim().to_lowercase();
        self.modules
            .iter()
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
    if let Some(key) = state.error {
        ui.label(
            RichText::new(texts.get(key))
                .size(FONT_SMALL)
                .color(theme.palette.danger),
        );
    }
    if let Some(key) = state.status {
        ui.label(
            RichText::new(texts.get(key))
                .size(FONT_SMALL)
                .color(theme.palette.success),
        );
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
) {
    egui::CentralPanel::default()
        .frame(
            egui::Frame::none()
                .fill(theme.palette.background)
                .inner_margin(egui::Margin::same(24.0)),
        )
        .show(ctx, |ui| {
            app_store_window(ctx, true, ui, theme, texts, focus, state, store);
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
) {
    if active && ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        state.back = true;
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
        messages(ui, theme, texts, state);
        ui.add_space(6.0);
        if state.tab == AppStoreTab::Bundles {
            bundles_list(ui, theme, texts, focus, state, store);
            return;
        }

        let ids: Vec<AppModule> = state
            .filtered(texts)
            .into_iter()
            .map(|module| module.module)
            .collect();
        if ids.is_empty() {
            card(ui, theme, |ui| {
                empty_state(
                    ui,
                    theme,
                    texts.get("app_store_empty_title"),
                    texts.get("app_store_empty_hint"),
                );
            });
            return;
        }

        for id in ids {
            let Some(module) = state
                .modules
                .iter()
                .find(|module| module.module == id)
                .cloned()
            else {
                continue;
            };
            ui.add_space(10.0);
            card(ui, theme, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(texts.get(module.name_key)).strong());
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
                    badge(
                        ui,
                        theme,
                        texts.get(module.license_key()),
                        match module.license {
                            ModuleLicense::Included => Tone::Accent,
                            ModuleLicense::Trial => Tone::Warning,
                            ModuleLicense::Locked => Tone::Danger,
                        },
                    );
                });
                ui.add_space(3.0);
                ui.label(
                    RichText::new(texts.get(module.description_key))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} {}",
                            texts.get("app_store_version"),
                            module.version
                        ))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                    );
                    if module.required {
                        badge(ui, theme, texts.get("app_store_required"), Tone::Neutral);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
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
                    });
                });
            });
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
    ui.horizontal(|ui| {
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
                ButtonVariant::Secondary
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
            empty_state(
                ui,
                theme,
                texts.get("app_store_bundles_empty_title"),
                texts.get("app_store_bundles_empty_hint"),
            );
        });
        return;
    }
    let mut install: Option<&'static StoreBundle> = None;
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
        let filtered = state.filtered(&texts);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].module, AppModule::Therapy);
        state.query = "nicht vorhanden".to_string();
        assert!(state.filtered(&texts).is_empty());
        texts = UiTexts::embedded(Language::En).expect("catalogue");
        state.query = "point of sale".to_string();
        assert_eq!(state.filtered(&texts)[0].module, AppModule::Pos);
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
                        app_store(ctx, &theme, &texts, &mut focus, &mut state, &store);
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
}
