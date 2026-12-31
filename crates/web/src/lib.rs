//! SOCDOF in the browser.
//!
//! This crate is the web (WebAssembly) host of the Rust interface. `eframe` paints the egui screens
//! into a canvas and `socdof-core` opens its SQLite store through `sqlite-wasm-rs`, so sign-in,
//! first-run setup, user management and every module run the same code as the desktop build. There
//! is no second UI implementation and no JavaScript screen: the browser only supplies the canvas,
//! the clock and the random numbers.
//!
//! The host is limited to the `wasm32-unknown-unknown` target. A native build compiles an empty
//! crate, which keeps the desktop workspace free of browser dependencies.
//!
//! Build and run it with Trunk from this directory:
//!
//! ```text
//! trunk serve --address 0.0.0.0 --port 3000
//! ```

#![cfg(target_arch = "wasm32")]
#![deny(missing_docs)]
// `wasm-bindgen` expands to code that needs a newer Rust than the declared workspace MSRV. The lint
// measures that expansion, not this crate's own source, so it is silenced here instead of lowering
// the guarantee of every other crate to a macro.
#![allow(clippy::incompatible_msrv)]

mod audio;
mod desktop_folders;
mod desktop_pins;
mod feedback_host;
mod storage;
mod upload;

use eframe::egui::{self, Context, RichText};
use socdof_core::app_store;
use socdof_core::domain::permission::{AppModule, PermissionLevel, ALL_MODULES};
use socdof_core::domain::settings::{Language, ThemeMode};
use socdof_core::settings_service::{self, Preferences};
use socdof_core::store::Store;
use socdof_core::{now_millis, CoreResult};
use socdof_ui::accounting::{accounting_window, AccountingState};
use socdof_ui::app_store::{app_store_window, AppStoreState};
use socdof_ui::appointments::{
    appointments_window, AppointmentsDetail, AppointmentsState, AppointmentsView,
};
use socdof_ui::auth::{auth, AuthState, AuthView, SetupAccountType, SetupTemplate};
use socdof_ui::auth_screens::{module_visible_for, template_apps_for};
use socdof_ui::calculator::{calculator_window, CalculatorWindow};
use socdof_ui::chrome::{app_chrome, app_title};
use socdof_ui::contacts::{contacts_window, ContactHistoryAction, ContactsState};
use socdof_ui::dashboard::{
    dashboard_window, DashboardAction, DashboardData, DashboardState, StockMoveRow,
};
use socdof_ui::desktop::{
    app_window_rect, desktop_with_content, work_area, AppId, ClockSettings, DesktopAppearance,
    DesktopFrame, IconGrid, StorageAsset, UploadTarget, Window, WindowManager,
};
use socdof_ui::documentation::{documentation_window, DocumentationState};
use socdof_ui::editor::{editor_window, EditorState};
use socdof_ui::feedback::{feedback_window, FeedbackConfig, FeedbackKind, FeedbackState};
use socdof_ui::fleet::{fleet_window, FleetState, FleetView};
use socdof_ui::focus::FocusState;
use socdof_ui::gallery::{gallery as component_gallery, GalleryState};
use socdof_ui::i18n::{load_texts, UiTexts};
use socdof_ui::invoices::{invoices_window, DocumentTab, InvoicesState, InvoicesView};
use socdof_ui::pos::{pos_window, PosState};
use socdof_ui::products::{products_window, ProductsState};
use socdof_ui::projects::{projects_window, ProjectsState, ProjectsView};
use socdof_ui::purchases::{purchases_window, PurchasesState};
use socdof_ui::quick_billing::{
    quick_billing_window, seed_quick_billing, QuickBillingState, QuickBillingView,
};
use socdof_ui::reports::{reports_window, ReportsState};
use socdof_ui::restaurant::{restaurant_window, RestaurantState};
use socdof_ui::settings::{settings_window, DataFolderRequest, MoveOutcome, SettingsState};
use socdof_ui::shell::{Onboarding, PaletteRecord, PaletteRecordKind, ShellState};
use socdof_ui::stock_moves::stock_moves_window;
use socdof_ui::studio::StudioTab;
use socdof_ui::support::{support_window, SupportState};
use socdof_ui::textwerk::{textwerk_window, TextwerkState};
use socdof_ui::theme::{Appearance, Theme};
use socdof_ui::therapie::{therapie_window, TherapieState};
use socdof_ui::tokens::FONT_SMALL;
use socdof_ui::users::{users_window, UsersState};
use socdof_ui::wallpaper::CustomWallpaper;
use socdof_ui::widgets::widgets_app;
use wasm_bindgen::JsCast;

/// Accent of the first start; the appearance settings change it later.
const DEFAULT_ACCENT: &str = "indigo";

/// Length of the fade of the sign-in gate into the desktop after a completed sign-in.
const DESKTOP_TRANSITION_MS: i64 = 260;

/// Key of the session token in `sessionStorage`.
const SESSION_TOKEN_KEY: &str = "socdof-session";

/// Browser session storage of this tab, if the browser allows it.
fn session_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.session_storage().ok().flatten()
}

/// Token of the session this tab had before the page reloaded.
fn stored_session_token() -> Option<String> {
    session_storage()?
        .get_item(SESSION_TOKEN_KEY)
        .ok()
        .flatten()
}

/// Remembers a session token for the next reload of this tab.
fn write_session_token(token: &str) {
    if let Some(storage) = session_storage() {
        let _ = storage.set_item(SESSION_TOKEN_KEY, token);
    }
}

/// Forgets the stored session token (sign out, lock or an expired token).
fn clear_session_token() {
    if let Some(storage) = session_storage() {
        let _ = storage.remove_item(SESSION_TOKEN_KEY);
    }
}

/// Whether the preview hook that keeps the close-button cooldown running is enabled.
///
/// `window.__socdofCloseCooldown = true` makes the host hold the two second cooldown the reference
/// starts after a window was closed, so the hint dialog of the X can be captured and checked without
/// racing a window close. Only the cooldown is simulated: the close button, its dialog and the quit
/// path stay the real ones, and the desktop keeps feeding closed windows into the same guard.
fn close_cooldown_hook() -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    js_sys::Reflect::get(
        &window,
        &wasm_bindgen::JsValue::from_str("__socdofCloseCooldown"),
    )
    .ok()
    .and_then(|value| value.as_bool())
    .unwrap_or(false)
}

/// Whether the browser prefers a dark colour scheme (`prefers-color-scheme`).
/// Reads the browser's `prefers-reduced-motion` preference.
fn prefers_reduced_motion() -> bool {
    web_sys::window()
        .and_then(|window| {
            window
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .map(|query| query.matches())
        .unwrap_or(false)
}

fn prefers_dark() -> bool {
    web_sys::window()
        .and_then(|window| {
            window
                .match_media("(prefers-color-scheme: dark)")
                .ok()
                .flatten()
        })
        .map(|query| query.matches())
        .unwrap_or(false)
}

/// The browser application: one store, one session and the desktop with every module.
struct WebApp {
    /// SQLite store of this browser tab.
    store: Store,
    /// Translations of the active language.
    texts: UiTexts,
    /// Light or dark appearance.
    appearance: Appearance,
    /// Chosen theme mode; `System` follows the browser preference.
    theme_mode: ThemeMode,
    /// Whether the browser currently prefers a dark colour scheme.
    system_dark: bool,
    /// Last read of the browser preference, in milliseconds.
    last_theme_check: i64,
    /// Whether the browser currently prefers reduced motion.
    system_reduced_motion: bool,
    /// Last read of the motion preference, in milliseconds.
    last_motion_check: i64,
    /// Accent preset id.
    accent_id: String,
    /// Keyboard focus of the current screen.
    focus: FocusState,
    /// Login, first-run setup and lock screen.
    auth: AuthState,
    /// Desktop icon grid.
    icons: IconGrid,
    /// Module slugs pinned to the desktop, in grid order.
    ///
    /// `None` means "nothing stored yet": the grid then starts from the per-account table. An empty
    /// list is a desktop the user emptied of tiles, which stays empty after a reload. The App Store's
    /// pin toggle appends a module and removes it without re-sorting the rest.
    desktop_pins: Option<Vec<String>>,
    /// Open windows of the desktop.
    windows: WindowManager,
    /// Taskbar, start menu, palette, tray and wallpapers.
    shell: ShellState,
    /// End of the "preparing the desktop" overlay after a completed sign-in, zero when idle.
    desktop_transition_until: i64,
    /// Whether the previous frame was already signed in, so the overlay starts once per sign-in.
    was_signed_in: bool,
    /// Module screen that is open instead of the desktop.
    open: Option<AppId>,
    /// Dashboard, loaded from the store when the screen opens.
    dashboard: Option<DashboardState>,
    /// Contacts module.
    contacts: ContactsState,
    /// Products module.
    products: ProductsState,
    /// Invoices module.
    invoices: InvoicesState,
    /// Accounting module.
    accounting: AccountingState,
    /// Purchases module.
    purchases: PurchasesState,
    /// Point of sale module.
    pos: PosState,
    /// Calendar module.
    appointments: AppointmentsState,
    /// Quick billing module.
    quick_billing: QuickBillingState,
    /// Settings module.
    settings: SettingsState,
    /// Interface click of the browser host; honours the sound preferences of the account.
    audio: audio::Audio,
    /// File picker of the upload entries of the desktop menus.
    picker: upload::FilePicker,
    /// File picker of the FatturaPA import in the invoice window.
    invoice_picker: upload::TextPicker,
    /// Session token written to `sessionStorage`, so a page reload keeps the signed-in session.
    saved_session_token: Option<String>,
    /// Whether interface sounds play; mirrored from the preferences for the per-frame checks.
    sound_enabled: bool,
    /// Master volume of the interface sounds in percent.
    sound_volume: u8,
    /// User management module.
    users: UsersState,
    /// Document editor module.
    editor: EditorState,
    /// Ribbon text editor shown in the editor window after the hand-off.
    textwerk: TextwerkState,
    /// Whether the editor window currently shows the ribbon text editor.
    editor_textwerk: bool,
    /// App Store module.
    app_store: AppStoreState,
    /// Support module.
    support: SupportState,
    /// Reports module.
    reports: ReportsState,
    /// Therapy module.
    therapie: TherapieState,
    /// Projects module.
    projects: ProjectsState,
    /// Feedback & Bugs module.
    feedback: FeedbackState,
    /// Network and storage host of the feedback module.
    feedback_host: feedback_host::FeedbackHost,
    /// Fleet module.
    fleet: FleetState,
    /// Restaurant module.
    restaurant: RestaurantState,
    /// Documentation module.
    documentation: DocumentationState,
    /// Desktop calculator utility.
    calculator: CalculatorWindow,
    /// Catalogue key of a startup failure.
    error: Option<&'static str>,
    /// IndexedDB handle that keeps the database image of this browser.
    storage: storage::Storage,
    /// Whether the stored database has been applied; the app starts on a loading screen.
    loaded: bool,
    /// Bytes of the last successful save, used to detect changes.
    last_saved: Vec<u8>,
    /// Last change check, in milliseconds.
    last_check: i64,
    /// Whether the stored image could not be applied and must not be replaced.
    protect_snapshot: bool,
    /// Whether the App Store window was open in the previous frame, so closing it can refresh the
    /// launcher grid.
    app_store_was_open: bool,
    /// The user ended the app through the X; the browser shows the shutdown screen instead of an
    /// unclosable tab.
    quit: bool,
    /// Open component gallery behind the desktop. The native shell leaves the desktop for the
    /// gallery on "Zur Galerie"; the browser host owns the same screen here, with its own demo
    /// store, and returns to the real desktop when the gallery's "Desktop öffnen" button runs.
    gallery: Option<Box<GalleryState>>,
}

impl WebApp {
    /// Builds the application for the given browser session.
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // egui applies new font definitions at the next `begin_pass`, so they have to be handed over
        // before the first frame: the first frame already styles text with the `Semibold` family, and
        // laying it out against the default definitions aborts the WebAssembly module.
        socdof_ui::theme::install_fonts(&cc.egui_ctx);
        // A panel resize must produce a frame even without a window resize event.
        observe_canvas_size(&cc.egui_ctx);
        let language = browser_language();
        let texts = UiTexts::embedded(language).expect("embedded UI catalogue");
        let store = Store::open_in_memory().expect("in-memory SQLite store");
        let now = now_millis();
        let auth = AuthState::new(&store, now).expect("authentication state");
        let active = app_store::active_modules(&store).unwrap_or_else(|_| ALL_MODULES.to_vec());
        let mut shell = ShellState::new();
        // The onboarding wizard is replayable from the component gallery; the browser host starts on
        // the desktop so the first screen is the same as in the desktop build.
        shell.onboarding = Onboarding::restore(true);
        let icons = desktop_icons(&texts, &active, auth.account_type);
        let system_dark = prefers_dark();
        let mut feedback = FeedbackState::new();
        feedback_host::load(&mut feedback);
        // The web bundle has no bot token (anything compiled into wasm is public); the browser
        // uses the webhook fallback only.
        feedback.set_bot_available(false);
        feedback.set_configured(
            feedback_host::webhook_url(FeedbackKind::Bug).is_some(),
            feedback_host::webhook_url(FeedbackKind::Feedback).is_some(),
            feedback_host::webhook_url(FeedbackKind::Idea).is_some(),
        );
        feedback.config = feedback_config();
        Self {
            store,
            texts,
            // The reference opens on `ThemeMode::System`, so the first start follows the colour
            // scheme of the browser instead of forcing the dark theme of the desktop build.
            theme_mode: ThemeMode::System,
            system_dark,
            appearance: Appearance::resolve(ThemeMode::System, system_dark),
            last_theme_check: 0,
            system_reduced_motion: false,
            last_motion_check: 0,
            accent_id: DEFAULT_ACCENT.to_string(),
            focus: FocusState::default(),
            auth,
            icons,
            desktop_pins: None,
            windows: WindowManager::default(),
            shell,
            desktop_transition_until: 0,
            was_signed_in: false,
            open: None,
            dashboard: None,
            contacts: ContactsState::new(),
            products: ProductsState::new(),
            invoices: InvoicesState::new(),
            accounting: AccountingState::new(),
            purchases: PurchasesState::new(),
            pos: PosState::new(),
            appointments: AppointmentsState::new(),
            quick_billing: QuickBillingState::new(),
            settings: SettingsState::new(),
            users: UsersState::new(),
            editor: EditorState::new(),
            textwerk: TextwerkState::default(),
            editor_textwerk: false,
            app_store: AppStoreState::new(),
            support: SupportState::new(),
            reports: ReportsState::new(),
            therapie: TherapieState::new(),
            projects: ProjectsState::new(),
            feedback,
            feedback_host: feedback_host::FeedbackHost::new(),
            fleet: FleetState::new(),
            restaurant: RestaurantState::new(),
            documentation: DocumentationState::default(),
            calculator: CalculatorWindow::new(),
            error: None,
            storage: storage::Storage::start(),
            loaded: false,
            last_saved: Vec::new(),
            last_check: 0,
            protect_snapshot: false,
            audio: audio::Audio::default(),
            picker: upload::FilePicker::new(),
            invoice_picker: upload::TextPicker::new(),
            saved_session_token: None,
            sound_enabled: false,
            sound_volume: 80,
            app_store_was_open: false,
            quit: false,
            gallery: None,
        }
    }

    /// Applies the stored database once IndexedDB answered.
    ///
    /// Returns `false` while the read is still running; the caller then shows the loading hint. A
    /// browser without storage (or with a corrupted snapshot) keeps working in memory and reports
    /// it through the error line, so the user is never silently left without persistence.
    fn load_snapshot(&mut self) -> bool {
        let result = match self.storage.take_load() {
            Some(result) => result,
            None => return false,
        };
        self.loaded = true;
        match result {
            Ok(Some(bytes)) => {
                if self.store.restore_snapshot(&bytes).is_err() {
                    self.error = Some("web_storage_error");
                    self.store = Store::open_in_memory().expect("in-memory SQLite store");
                    // The stored image is still the user's data: the empty stand-in must never be
                    // written over it, otherwise a failed read would destroy the database.
                    self.protect_snapshot = true;
                }
            }
            Ok(None) => {}
            Err(()) => {
                self.error = Some("web_storage_error");
                self.protect_snapshot = true;
            }
        }
        if !self.storage.is_writable() {
            self.error = Some("web_storage_error");
        }
        // A restored database carries other accounts, roles and settings than the empty one.
        let now = now_millis();
        if let Ok(auth) = AuthState::new(&self.store, now) {
            self.auth = auth;
        }
        if let Ok(profile) = self.store.company_profile() {
            let clock = ClockSettings::from_profile(&profile);
            self.auth.clock = clock.clone();
            self.shell.clock = clock;
        }
        if let Ok(pref) = settings_service::desktop_wallpaper(&self.store) {
            self.shell.wallpaper.apply_preference(&pref, 1);
        }
        // A page reload has no sign-in of its own: the tab keeps its session token, and the token
        // resumes the same account. Locked or signed-out tabs have no token, so they stay at login.
        if !self.signed_in() {
            if let Some(token) = stored_session_token() {
                match self.auth.resume(&self.store, &token, now) {
                    Ok(true) => self.saved_session_token = Some(token),
                    _ => {
                        self.saved_session_token = None;
                        clear_session_token();
                    }
                }
            }
        }
        if self.signed_in() {
            self.apply_user_session(now, false, None, false);
            // The stored session already had its start; the first frame must not start it again.
            self.was_signed_in = true;
            if self.saved_session_token.is_none() {
                if let Some(token) = self.auth.token() {
                    let token = token.to_owned();
                    write_session_token(&token);
                    self.saved_session_token = Some(token);
                }
            }
        } else {
            self.sync_module_navigation();
        }
        true
    }

    /// Switches the browser interface language while relabeling desktop icons and windows.
    fn set_language(&mut self, language: Language) {
        if let Ok(texts) = load_texts(language, &self.store) {
            self.icons
                .relabel(|app| app_title(&texts, app_chrome(app.as_str())));
            self.windows
                .relabel_titles(|app| app_title(&texts, app_chrome(app.as_str())));
            self.texts = texts;
        }
    }

    /// Rebuilds the active module list filtered by user permissions and reloads desktop icons.
    fn sync_module_navigation(&mut self) {
        let mut active = self.active_modules();
        if let Some(user) = self.auth.user.as_ref() {
            active.retain(|module| {
                self.store
                    .user_allows(user, *module, PermissionLevel::View)
                    .unwrap_or(false)
            });
        }
        self.icons = desktop_icons(&self.texts, &active, self.auth.account_type);
    }

    /// Loads or saves per-user preferences, wallpaper and desktop layout after authentication.
    fn apply_user_session(
        &mut self,
        now: i64,
        wizard_completed: bool,
        wizard_theme: Option<ThemeMode>,
        wallpaper_changed: bool,
    ) {
        let Some(user_id) = self.auth.user.as_ref().map(|user| user.id) else {
            return;
        };
        let mut startup_module = None;
        if wizard_completed {
            let preferences = Preferences {
                language: self.texts.language(),
                theme_mode: wizard_theme.unwrap_or(self.theme_mode),
                accent_color: self.accent_id.clone(),
                ..Preferences::default()
            };
            let _ = settings_service::save_preferences(&self.store, user_id, &preferences);
            let _ = settings_service::save_wallpaper(
                &self.store,
                Some(user_id),
                &self.shell.wallpaper.to_preference(),
            );
        } else {
            if wallpaper_changed {
                let _ = settings_service::save_wallpaper(
                    &self.store,
                    Some(user_id),
                    &self.shell.wallpaper.to_preference(),
                );
            } else if let Ok(pref) = settings_service::user_wallpaper(&self.store, user_id) {
                self.shell
                    .wallpaper
                    .apply_preference(&pref, now.max(1) as u64);
            }
            if let Ok(preferences) = settings_service::preferences(&self.store, user_id) {
                self.set_language(preferences.language);
                self.set_theme_mode(preferences.theme_mode);
                self.accent_id = preferences.accent_color;
                if !preferences.startup_module.is_empty() {
                    startup_module = Some(preferences.startup_module);
                }
            }
        }
        self.sync_module_navigation();
        // The stored layout carries the taskbar pins, the hidden desktop tiles and the files of the
        // desktop storage. The pins are restored after the module grid, so a released app stays
        // released; an empty list stays empty.
        if let Ok(layout) = settings_service::desktop_layout(&self.store, user_id) {
            // The App Store's pin toggle stores the desktop membership; without a stored list the
            // per-account start table stays in charge.
            if let Some(pins) = layout.desktop_pins.as_ref() {
                self.desktop_pins = Some(pins.clone());
                let active = self.active_modules();
                desktop_pins::apply(&mut self.icons, &self.texts, &active, pins);
            }
            if let Some(pins) = layout.taskbar_pins.as_ref() {
                self.shell.taskbar_pins = pins
                    .iter()
                    .filter_map(|slug| self.icons.app_by_slug(slug))
                    .collect();
            }
            for slug in &layout.hidden_icons {
                if let Some(app) = self.icons.app_by_slug(slug) {
                    self.icons.hide(app);
                }
            }
            let folders = layout
                .folders
                .iter()
                .map(|folder| {
                    socdof_ui::desktop::DesktopFolder::from_persisted(
                        &folder.id,
                        &folder.name,
                        &folder.modules,
                        folder.cell,
                    )
                })
                .collect::<Vec<_>>();
            self.shell.folders.restore(folders);
            self.shell
                .folders
                .restore_hidden(layout.hidden_folders.iter().cloned());
            // Cell positions follow the layout too, so a dragged or arranged tile stays where the
            // account left it.
            let positions = layout
                .icon_positions
                .iter()
                .filter_map(|(slug, cell)| self.icons.app_by_slug(slug).map(|app| (app, *cell)))
                .collect::<Vec<_>>();
            self.icons.restore_positions(&positions);
            if !layout.assets.is_empty() {
                let assets = layout.assets.iter().map(|asset| {
                    StorageAsset::from_persisted(
                        &asset.id,
                        &asset.name,
                        asset.size,
                        &asset.category,
                        &asset.location,
                        asset.folder_id.clone(),
                        asset.created_at,
                    )
                });
                self.shell.storage.restore(assets, &layout.storage_location);
            }
        }
        if let Some(slug) = startup_module {
            if let Some(app) = startup_app_id(&slug) {
                if self.icons.index_of(app).is_some() {
                    let _ = self.open_screen(app, now);
                }
            }
        }
    }

    /// Draws the hint that is shown while the stored database is read.
    fn render_loading(&self, ctx: &Context) {
        let text = self.texts.get("web_storage_loading").to_owned();
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.centered_and_justified(|ui| {
                ui.label(RichText::new(text).size(FONT_SMALL));
            });
        });
    }

    /// Writes the database image to IndexedDB when it changed.
    ///
    /// `user_acted` is set on frames that handled a press, a key or text: those are written right
    /// away, because the browser can hide or unload the tab before the debounce expires and the
    /// last change (a created account, for example) would be lost.
    fn persist(&mut self, now: i64, user_acted: bool) {
        if !self.loaded || self.protect_snapshot {
            return;
        }
        if !socdof_core::store::snapshot_due(now, self.last_check, user_acted) {
            return;
        }
        self.last_check = now;
        let Ok(bytes) = self.store.snapshot_bytes() else {
            return;
        };
        if bytes != self.last_saved {
            self.storage.save(&bytes);
            self.last_saved = bytes;
        }
    }

    /// Whether a session is signed in and therefore the desktop is shown.
    /// Applies a theme mode and remembers it, so a later switch to `System` can follow the browser.
    fn set_theme_mode(&mut self, mode: ThemeMode) {
        self.theme_mode = mode;
        self.appearance = Appearance::resolve(mode, self.system_dark);
    }

    fn signed_in(&self) -> bool {
        self.auth.view == AuthView::Unlocked && self.auth.user.is_some()
    }

    /// Loads the dashboard figures from the live store.
    fn load_dashboard(&self, now: i64) -> CoreResult<DashboardData> {
        let (company, counts, entries, low_stock) = self.store.dashboard_snapshot(now)?;
        let moves = self
            .store
            .list_stock_journal_entries()?
            .into_iter()
            .take(4)
            .map(|entry| StockMoveRow {
                product_name: entry
                    .product_name
                    .unwrap_or_else(|| format!("#{}", entry.product_id)),
                quantity: entry.quantity,
                inbound: entry.dest_location
                    == socdof_core::domain::stock::StockLocation::Warehouse,
                source: entry.source_location,
                dest: entry.dest_location,
                created_at: entry.created_at,
            })
            .collect();
        Ok(DashboardData::new(company, counts, entries, low_stock).with_moves(moves))
    }

    /// Opens a module screen and reloads its state from the store.
    fn open_screen(&mut self, app: AppId, now: i64) -> CoreResult<()> {
        match app.as_str() {
            "dashboard" => {
                let data = self.load_dashboard(now)?;
                let mut state = DashboardState::new(data);
                state.set_active_modules(self.active_modules());
                self.dashboard = Some(state);
            }
            "contacts" => self.contacts.refresh(&self.store)?,
            "products" => self.products.refresh(&self.store)?,
            "stock" => {
                self.products.stock_moves.invalidate();
            }
            "invoices" => self.invoices.refresh(&self.store)?,
            "accounting" => self.accounting.refresh(&self.store, now)?,
            "purchases" => self.purchases.refresh(&self.store)?,
            "pos" => self.pos.refresh(&self.store)?,
            "calendar" => {
                self.appointments.go_today(now);
                self.appointments.refresh(&self.store)?;
                self.appointments.screen = AppointmentsDetail::Calendar;
                self.appointments.view = AppointmentsView::Month;
            }
            "ios_billing" => self.quick_billing.reset_for_open(&self.store)?,
            "settings" => {
                self.settings.reset_for_open();
                self.settings
                    .set_active_user(self.auth.user.as_ref().map(|user| user.id));
                self.settings.refresh(&self.store)?;
            }
            "users" => self.users.refresh(&self.store)?,
            "editor" => {
                self.editor.reset_for_open(&self.store)?;
                self.editor_textwerk = false;
            }
            "app-store" => self.app_store.reset_for_open(&self.store)?,
            "support" => self.support.reset_for_open(&self.store)?,
            "feedback" => self.feedback.reset_for_open(now),
            "reports" => self.reports.reset_for_open(&self.store, now)?,
            "therapy" => self.therapie.reset_for_open(&self.store)?,
            "projects" => self.projects.reset_for_open(&self.store)?,
            "fleet" => self.fleet.reset_for_open(&self.store)?,
            "restaurant" => self.restaurant.reset_for_open(&self.store)?,
            "documentation" => self.documentation.back = false,
            "calculator" | "widgets" => {}
            _ => return Ok(()),
        }
        self.open = Some(app);
        Ok(())
    }

    /// Enabled modules of the App Store catalogue.
    fn active_modules(&self) -> Vec<AppModule> {
        app_store::active_modules(&self.store).unwrap_or_else(|_| ALL_MODULES.to_vec())
    }

    /// Adds or removes a module's desktop tile and stores the new order.
    ///
    /// The App Store's pin works like it does in the desktop build: pinning appends the module on
    /// the next free cell, unpinning removes the tile without re-sorting the rest. The list is
    /// written to [`settings_service::DesktopLayout::desktop_pins`], so the desktop looks the same
    /// after a reload.
    fn toggle_desktop_pin(&mut self, module: AppModule) {
        let pins = desktop_pins::toggled(self.desktop_pins.take(), &self.icons, module);
        let active = self.active_modules();
        desktop_pins::apply(&mut self.icons, &self.texts, &active, &pins);
        self.desktop_pins = Some(pins);
    }

    /// Leaves the module screen and closes its desktop window.
    fn leave_screen(&mut self, now: i64) {
        if let Some(app) = self.open.take() {
            self.windows.close(app, now);
            // The App Store changes which modules are enabled. The launcher grid is built once at
            // start-up, so it has to be rebuilt here — otherwise a freshly activated module keeps
            // its missing tile until the host restarts.
            if app.as_str() == "app-store" {
                self.sync_module_navigation();
            }
        }
    }

    /// Runs a quick action of the dashboard.
    /// Selects a palette record in the already loaded module state.
    fn apply_palette_record(&mut self, record: PaletteRecord) {
        match record.kind {
            PaletteRecordKind::Contact => self.contacts.select(record.id),
            PaletteRecordKind::Invoice => {
                self.invoices.document_tab = DocumentTab::Invoices;
                self.invoices.select(record.id);
            }
            PaletteRecordKind::Offer => {
                self.invoices.document_tab = DocumentTab::Offers;
                self.invoices.view = InvoicesView::List;
                self.invoices.offer_filter = None;
                self.invoices.query.clear();
                let offer = self
                    .invoices
                    .offers
                    .iter()
                    .find(|offer| offer.id == record.id)
                    .cloned();
                if let Some(offer) = offer {
                    if offer.status == socdof_core::domain::offer::OfferStatus::Converted {
                        self.invoices.open_offer_preview(&offer);
                    } else {
                        self.invoices.start_edit_offer(&offer);
                    }
                }
            }
            PaletteRecordKind::Product => self.products.select(record.id),
            PaletteRecordKind::Trip => {
                self.fleet.view = FleetView::Logbook;
                self.fleet.query.clear();
                self.fleet.selected_vehicle_filter = None;
                self.fleet.purpose_filter = "all".to_string();
                self.fleet.date_from.clear();
                self.fleet.date_to.clear();
                if self.fleet.trips.iter().any(|trip| trip.id == record.id) {
                    self.fleet.edit_trip(record.id);
                }
            }
            PaletteRecordKind::Project => {
                self.projects.view = ProjectsView::Portfolio;
                self.projects.query.clear();
                self.projects.status_filter = "all".to_string();
                self.projects.category_filter = "all".to_string();
                if self
                    .projects
                    .projects
                    .iter()
                    .any(|project| project.id == record.id)
                {
                    self.projects.selected = Some(record.id);
                }
            }
        }
    }

    fn run_dashboard_action(&mut self, action: DashboardAction, now: i64) {
        let result = match action {
            DashboardAction::NewContact => {
                let result = self.open_screen(AppId::new("contacts"), now);
                self.contacts.start_new();
                result
            }
            DashboardAction::NewProduct => {
                let result = self.open_screen(AppId::new("products"), now);
                self.products.start_new();
                result
            }
            DashboardAction::NewInvoice => {
                let result = self.open_screen(AppId::new("invoices"), now);
                self.invoices.start_new(now);
                result
            }
            DashboardAction::OpenAccounting => self.open_screen(AppId::new("accounting"), now),
            DashboardAction::OpenPurchases => self.open_screen(AppId::new("purchases"), now),
            DashboardAction::OpenStock => self.open_screen(AppId::new("stock"), now),
            DashboardAction::OpenInvoices => self.open_screen(AppId::new("invoices"), now),
            DashboardAction::OpenProducts => self.open_screen(AppId::new("products"), now),
            DashboardAction::OpenPos => self.open_screen(AppId::new("pos"), now),
            DashboardAction::OpenCalendar => self.open_screen(AppId::new("calendar"), now),
            DashboardAction::OpenSettings => self.open_screen(AppId::new("settings"), now),
            DashboardAction::ManageUsers => self.open_screen(AppId::new("users"), now),
            DashboardAction::OpenEditor => self.open_screen(AppId::new("editor"), now),
            DashboardAction::OpenAppStore => self.open_screen(AppId::new("app-store"), now),
            DashboardAction::LockSession => {
                self.auth.lock(now);
                self.leave_screen(now);
                Ok(())
            }
        };
        if result.is_err() {
            self.error = Some("auth_error_storage");
        }
    }

    /// Draws the module screen that is open instead of the desktop.
    /// Draws the desktop and every module window on it.
    ///
    /// The browser draws every module as a window of its desktop, like the native shell. A module
    /// opened from the start menu, a dashboard action or the stored start-up module has no window
    /// yet, so the desktop gets one here.
    fn render_desktop(&mut self, ctx: &Context, theme: &Theme, texts: &UiTexts, now: i64) {
        if let Ok(profile) = self.store.company_profile() {
            self.shell.clock = ClockSettings::from_profile(&profile);
        }
        if let Some(app) = self.open {
            if !self.windows.is_open(app) {
                let area = work_area(ctx.screen_rect());
                let index = self.windows.windows().len();
                self.windows.open(
                    Window::new(
                        app,
                        app_title(texts, app_chrome(app.as_str())),
                        app_window_rect(area, app, index),
                    ),
                    now,
                );
            }
        }
        // The browser keeps its database in IndexedDB: the settings window shows the folder this
        // browser really reads from, and a move is executed by the host below.
        if self.windows.is_open(AppId::new("settings")) {
            self.settings.set_active_data_folder(
                self.storage.active_folder().to_string(),
                self.storage.is_portable(),
            );
        }
        let appearance = DesktopAppearance {
            wallpaper_blur: self.settings.wallpaper_blur(),
            start_menu_blur: self.settings.start_menu_blur(),
            taskbar_tint: self.settings.taskbar_tint(),
            sound_available: true,
            sound_enabled: self.sound_enabled,
        };
        let current_user = self.auth.user.as_ref().map(|user| user.id);
        // The widgets window edits the widget layer of the shell, which the desktop frame already
        // borrows, so the layer is edited as a copy and handed back after the frame.
        let mut widget_layer = self.shell.widgets.clone();
        let mut open_feedback = false;
        let outcome = {
            let Self {
                store,
                focus,
                icons,
                windows,
                shell,
                auth,
                dashboard,
                contacts,
                products,
                invoices,
                accounting,
                purchases,
                pos,
                appointments,
                quick_billing,
                settings,
                users,
                editor,
                textwerk,
                editor_textwerk,
                app_store,
                support,
                reports,
                therapie,
                projects,
                feedback,
                fleet,
                restaurant,
                documentation,
                calculator,
                ..
            } = self;
            // Slugs of the tiles the desktop draws; the App Store's `Auf Desktop` filter counts
            // against this list.
            let on_desktop: Vec<&'static str> = icons
                .icons()
                .iter()
                .map(|icon| icon.app().as_str())
                .collect();
            desktop_with_content(
                ctx,
                DesktopFrame {
                    appearance,
                    theme,
                    texts,
                    shell,
                    store,
                    current_user,
                    quit_gate: &mut auth.quit_gate,
                },
                focus,
                icons,
                windows,
                now,
                |app, active, ui, ctx, theme, texts, focus, store, now| match app.as_str() {
                    "dashboard" => {
                        if let Some(state) = dashboard.as_mut() {
                            dashboard_window(ctx, active, ui, theme, texts, focus, state, now);
                        }
                        false
                    }
                    "contacts" => {
                        contacts_window(ctx, active, ui, theme, texts, focus, contacts, store, now);
                        std::mem::take(&mut contacts.back)
                    }
                    "products" => {
                        products_window(ctx, active, ui, theme, texts, focus, products, store, now);
                        std::mem::take(&mut products.back)
                    }
                    "stock" => stock_moves_window(
                        ctx,
                        active,
                        ui,
                        theme,
                        texts,
                        focus,
                        &mut products.stock_moves,
                        store,
                        now,
                        false,
                    ),
                    "invoices" => {
                        invoices_window(ctx, active, ui, theme, texts, focus, invoices, store, now);
                        std::mem::take(&mut invoices.back)
                    }
                    "accounting" => {
                        accounting_window(
                            ctx, active, ui, theme, texts, focus, accounting, store, now,
                        );
                        std::mem::take(&mut accounting.back)
                    }
                    "purchases" => {
                        purchases_window(
                            ctx, active, ui, theme, texts, focus, purchases, store, now,
                        );
                        std::mem::take(&mut purchases.back)
                    }
                    "pos" => {
                        pos_window(ctx, active, ui, theme, texts, focus, pos, store, now);
                        std::mem::take(&mut pos.back)
                    }
                    "calendar" => {
                        appointments_window(
                            ctx,
                            active,
                            ui,
                            theme,
                            texts,
                            focus,
                            appointments,
                            store,
                            now,
                        );
                        std::mem::take(&mut appointments.back)
                    }
                    "ios_billing" => {
                        quick_billing_window(
                            ctx,
                            active,
                            ui,
                            theme,
                            texts,
                            focus,
                            quick_billing,
                            store,
                            now,
                        );
                        std::mem::take(&mut quick_billing.back)
                    }
                    "settings" => {
                        settings_window(ctx, active, ui, theme, texts, focus, settings, store, now);
                        if settings.take_feedback_request() {
                            open_feedback = true;
                        }
                        std::mem::take(&mut settings.back)
                    }
                    "feedback" => {
                        feedback_window(
                            ctx,
                            active,
                            ui,
                            theme,
                            texts,
                            focus,
                            feedback,
                            texts.language(),
                            now,
                        );
                        std::mem::take(&mut feedback.back)
                    }
                    "users" => {
                        users_window(ctx, active, ui, theme, texts, focus, users, store, now);
                        std::mem::take(&mut users.back)
                    }
                    "editor" => {
                        if *editor_textwerk {
                            textwerk_window(
                                ctx, active, ui, theme, texts, focus, textwerk, store, now,
                            );
                        } else {
                            editor_window(ctx, active, ui, theme, texts, focus, editor, store, now);
                            if editor.open_textwerk {
                                editor.open_textwerk = false;
                                let (title, body) = editor.textwerk_payload();
                                textwerk.title = if title.is_empty() {
                                    texts.get("editor_new_document").to_string()
                                } else {
                                    title
                                };
                                textwerk.body = body;
                                textwerk.styles.clear();
                                textwerk.selection = (0, 0);
                                textwerk.notice = None;
                                textwerk.snapshot();
                                *editor_textwerk = true;
                                ctx.request_repaint();
                            }
                        }
                        false
                    }
                    "app-store" => {
                        app_store_window(
                            ctx,
                            active,
                            ui,
                            theme,
                            texts,
                            focus,
                            app_store,
                            store,
                            &on_desktop,
                        );
                        std::mem::take(&mut app_store.back)
                    }
                    "support" => {
                        support_window(ctx, active, ui, theme, texts, focus, support, store, now);
                        std::mem::take(&mut support.back)
                    }
                    "reports" => {
                        reports_window(ctx, active, ui, theme, texts, focus, reports, store, now);
                        std::mem::take(&mut reports.back)
                    }
                    "therapy" => {
                        therapie_window(ctx, active, ui, theme, texts, focus, therapie, store, now);
                        std::mem::take(&mut therapie.back)
                    }
                    "projects" => {
                        projects_window(ctx, active, ui, theme, texts, focus, projects, store, now);
                        std::mem::take(&mut projects.back)
                    }
                    "fleet" => {
                        fleet_window(ctx, active, ui, theme, texts, focus, fleet, store, now);
                        std::mem::take(&mut fleet.back)
                    }
                    "restaurant" => {
                        restaurant_window(
                            ctx, active, ui, theme, texts, focus, restaurant, store, now,
                        );
                        std::mem::take(&mut restaurant.back)
                    }
                    "documentation" => {
                        documentation_window(ctx, active, ui, theme, texts, focus, documentation);
                        false
                    }
                    "calculator" => {
                        calculator_window(ctx, active, ui, theme, texts, focus, calculator);
                        false
                    }
                    "widgets" => {
                        widgets_app(ui, theme, texts, focus, &mut widget_layer, now);
                        false
                    }
                    _ => false,
                },
            )
        };
        self.shell.widgets = widget_layer;
        if open_feedback {
            let _ = self.open_screen(AppId::new("feedback"), now);
            let area = work_area(ctx.screen_rect());
            let app = AppId::new("feedback");
            let index = self.windows.windows().len();
            self.windows.open(
                Window::new(
                    app,
                    app_title(texts, app_chrome(app.as_str())),
                    app_window_rect(area, app, index),
                ),
                now,
            );
        }
        let editor_draft = self
            .invoices
            .open_editor
            .take()
            .or_else(|| self.contacts.open_editor.take());
        if let Some((title, body)) = editor_draft {
            self.editor_textwerk = false;
            let _ = self.open_screen(AppId::new("editor"), now);
            self.editor.open_draft(&title, &body);
            let app = AppId::new("editor");
            if !self.windows.is_open(app) {
                let area = work_area(ctx.screen_rect());
                let index = self.windows.windows().len();
                self.windows.open(
                    Window::new(
                        app,
                        app_title(texts, app_chrome(app.as_str())),
                        app_window_rect(area, app, index),
                    ),
                    now,
                );
            }
            self.windows.focus(app);
        }
        if let Some(action) = self.contacts.history_action.take() {
            use socdof_core::domain::contact_history::ContactHistoryKind;
            let opened = match action {
                ContactHistoryAction::Open { kind, id } => {
                    let record = match kind {
                        ContactHistoryKind::Invoice => {
                            PaletteRecord::new(PaletteRecordKind::Invoice, id)
                        }
                        ContactHistoryKind::Offer => {
                            PaletteRecord::new(PaletteRecordKind::Offer, id)
                        }
                        ContactHistoryKind::Trip => PaletteRecord::new(PaletteRecordKind::Trip, id),
                    };
                    let result = self.open_screen(record.app(), now);
                    if result.is_ok() {
                        self.apply_palette_record(record);
                    }
                    Some(record.app())
                }
                ContactHistoryAction::ShowInList { kind, query } => match kind {
                    ContactHistoryKind::Invoice => {
                        if self.open_screen(AppId::new("invoices"), now).is_ok() {
                            self.invoices.document_tab = DocumentTab::Invoices;
                            self.invoices.view = InvoicesView::List;
                            self.invoices.status_filter = None;
                            self.invoices.offer_filter = None;
                            self.invoices.query = query;
                        }
                        Some(AppId::new("invoices"))
                    }
                    ContactHistoryKind::Offer => {
                        if self.open_screen(AppId::new("invoices"), now).is_ok() {
                            self.invoices.document_tab = DocumentTab::Offers;
                            self.invoices.view = InvoicesView::List;
                            self.invoices.offer_filter = None;
                            self.invoices.query = query;
                        }
                        Some(AppId::new("invoices"))
                    }
                    ContactHistoryKind::Trip => {
                        if self.open_screen(AppId::new("fleet"), now).is_ok() {
                            self.fleet.view = FleetView::Logbook;
                            self.fleet.selected_vehicle_filter = None;
                            self.fleet.purpose_filter = "all".to_string();
                            self.fleet.date_from.clear();
                            self.fleet.date_to.clear();
                            self.fleet.query = query;
                        }
                        Some(AppId::new("fleet"))
                    }
                },
            };
            if let Some(app) = opened {
                if !self.windows.is_open(app) {
                    let area = work_area(ctx.screen_rect());
                    let index = self.windows.windows().len();
                    self.windows.open(
                        Window::new(
                            app,
                            app_title(texts, app_chrome(app.as_str())),
                            app_window_rect(area, app, index),
                        ),
                        now,
                    );
                }
                self.windows.focus(app);
            }
        }
        // The App Store's desktop pin changes the grid; the host owns the tiles, so it runs the
        // request and stores the new order in the same frame.
        if let Some(module) = self.app_store.pin_request.take() {
            self.toggle_desktop_pin(module);
            self.save_desktop_state(false, false, false, false, false, true);
        }
        // The App Store's "Open" button asks for a module screen. The host owns the windows, so it
        // opens the module here the same way a desktop tile does. A module the account may not use
        // stays closed and reports the store error.
        if let Some(module) = self.app_store.open_request.take() {
            let app = AppId::new(module.as_str());
            if self.active_modules().contains(&module) && self.open_screen(app, now).is_ok() {
                if !self.windows.is_open(app) {
                    let area = work_area(ctx.screen_rect());
                    let index = self.windows.windows().len();
                    self.windows.open(
                        Window::new(
                            app,
                            app_title(texts, app_chrome(app.as_str())),
                            app_window_rect(area, app, index),
                        ),
                        now,
                    );
                }
                self.windows.focus(app);
                self.app_store.error = None;
            } else {
                self.app_store.error = Some("permission_denied");
            }
        }
        // The App Store's bundle button drops a folder with the bundle's apps on the next free
        // desktop cell; the host owns the grid, so it creates the folder and stores it here.
        if let Some(bundle_id) = self.app_store.folder_request.take() {
            if let Some(bundle) = desktop_folders::bundle(bundle_id) {
                let name = texts.get(bundle.folder_key).to_owned();
                if desktop_folders::create_bundle_folder(
                    &mut self.shell.folders,
                    bundle_id,
                    &name,
                    self.icons.icons().len() as u32,
                )
                .is_some()
                {
                    self.save_desktop_state(false, false, false, true, false, false);
                }
            }
        }
        // The desktop owns the windows: the active window is the module the host shows. Closing the
        // last window leaves the wallpaper.
        match self.windows.active() {
            Some(app) => self.open = Some(app),
            None if self.windows.windows().is_empty() => self.open = None,
            None => {}
        }
        if outcome.toggle_fullscreen {
            toggle_browser_fullscreen();
        }
        // The upload entries ask the host for the browser picker; the result is applied below once
        // the browser has read the files.
        if let Some(target) = outcome.upload_assets.clone() {
            self.picker.open(target);
        }
        if let Some((target, files)) = self.picker.take() {
            self.apply_upload(target, &files, now);
        }
        // The invoice window only sets the request; the browser picker reads the XML here, so a
        // cancelled dialog, an unreadable file or a rejected document ends in a visible message and
        // never in a half-built draft.
        if self.invoices.import_request {
            self.invoice_picker.open();
        }
        if let Some(picked) = self.invoice_picker.take() {
            match picked {
                Some(bytes) => match String::from_utf8(bytes) {
                    Ok(text) => self.invoices.import_document(&text, now),
                    Err(_) => self
                        .invoices
                        .import_failed("invoices_import_error_encoding", String::new()),
                },
                None => self.invoices.cancel_import(),
            }
        }
        if outcome.taskbar_pins_changed
            || outcome.hidden_icons_changed
            || outcome.storage_changed
            || outcome.folders_changed
            || outcome.icon_positions_changed
        {
            self.save_desktop_state(
                outcome.taskbar_pins_changed,
                outcome.hidden_icons_changed,
                outcome.storage_changed,
                outcome.folders_changed,
                outcome.icon_positions_changed,
                false,
            );
        }
        // "Zur Galerie" leaves the desktop for the component gallery, exactly like the native shell.
        // It runs on its own demo store; the real workspace and its windows stay untouched.
        if outcome.back && self.gallery.is_none() {
            match GalleryState::new(self.texts.language(), self.appearance, &self.accent_id) {
                Ok(state) => self.gallery = Some(Box::new(state)),
                Err(_) => self.error = Some("auth_error_storage"),
            }
        }
        if let Some(app) = outcome.open_app {
            if self.open_screen(app, now).is_err() {
                self.error = Some("auth_error_storage");
            } else if let Some(record) = outcome.open_record {
                self.apply_palette_record(record);
            }
        }
        if outcome.toggle_theme {
            let mode = if self.appearance.is_dark() {
                ThemeMode::Light
            } else {
                ThemeMode::Dark
            };
            self.set_theme_mode(mode);
            self.store_preferences(|preferences| preferences.theme_mode = mode);
        }
        if outcome.toggle_sound {
            self.sound_enabled = !self.sound_enabled;
            let enabled = self.sound_enabled;
            self.store_preferences(|preferences| preferences.sound_enabled = enabled);
            if enabled {
                self.play_click();
            }
        }
        if let Some(language) = outcome.language {
            if language != self.texts.language() {
                self.set_language(language);
            }
            self.store_preferences(|preferences| preferences.language = language);
        }
        if outcome.open_language_modal {
            self.shell.language_modal = true;
        }
        if outcome.open_studio {
            if let Some(tab) = outcome.studio_tab {
                self.shell.studio.set_tab(tab);
            }
            self.shell.studio.open(&self.store);
        }
        if let Some(action) = outcome.quick_action {
            let mut open_create = false;
            let slug = match action {
                socdof_ui::shell::PaletteQuickAction::NewInvoice => "invoices",
                socdof_ui::shell::PaletteQuickAction::NewContact => "contacts",
                socdof_ui::shell::PaletteQuickAction::NewProduct => "products",
                socdof_ui::shell::PaletteQuickAction::NewStockMove => {
                    open_create = true;
                    "stock"
                }
                socdof_ui::shell::PaletteQuickAction::NewPurchase => "purchases",
            };
            if self.open_screen(AppId::new(slug), now).is_err() {
                self.error = Some("auth_error_storage");
            } else if open_create {
                self.products.stock_moves.create_open = true;
            }
        }
        if outcome.lock {
            self.auth.lock(now);
            self.leave_screen(now);
        }
        if outcome.sign_out {
            let _ = self.auth.sign_out(&self.store, now);
            self.windows = WindowManager::new();
            self.open = None;
        }
        if let Some(username) = outcome.switch_account.clone() {
            self.auth.begin_switch(&username);
            self.windows = WindowManager::new();
            self.open = None;
        }
        self.run_module_effects(now);
        self.publish_parity_state();
    }

    /// Draws the fade of a finished sign-in.
    ///
    /// The reference fades its gate into the workspace; this paints the same short cross-fade over
    /// the first frames of the desktop, so the workspace never snaps in.
    fn render_desktop_transition(&self, ctx: &Context, theme: &Theme, now: i64) {
        let elapsed = (now - (self.desktop_transition_until - DESKTOP_TRANSITION_MS)) as f32
            / DESKTOP_TRANSITION_MS as f32;
        socdof_ui::auth::desktop_fade(ctx, theme, elapsed);
    }

    /// Draws the screen that replaces the workspace after the desktop's X ended the app.
    ///
    /// The browser cannot close a normal tab, so the host paints a shutdown screen with a restart
    /// button instead of leaving the user in an app that ignores the X.
    fn render_shutdown(&mut self, ctx: &Context, theme: &Theme) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(140.0);
                ui.label(
                    RichText::new(self.texts.get("app_closed_title"))
                        .size(20.0)
                        .color(theme.palette.text),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(self.texts.get("app_closed_hint"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.add_space(18.0);
                let restart = socdof_ui::components::button(
                    ui,
                    theme,
                    &mut self.focus,
                    self.texts.get("app_closed_restart"),
                    socdof_ui::components::ButtonVariant::Primary,
                );
                socdof_ui::parity::record("shutdown", "restart", ui.min_rect());
                if restart.activated {
                    if let Some(window) = web_sys::window() {
                        let _ = window.location().reload();
                    }
                }
            });
        });
    }

    /// Applies the display scale of the account to the frame.
    fn apply_display_effects(&mut self, ctx: &Context) {
        ctx.set_zoom_factor(self.settings.ui_scale_factor());
    }

    /// Plays the interface click if the account turned sound on.
    fn play_click(&mut self) {
        if self.sound_enabled {
            self.audio.click(self.sound_volume);
        }
    }

    /// Starts the session of a finished sign-in.
    ///
    /// Consumes the wizard choices, stores them for the account and loads preferences, wallpaper,
    /// taskbar pins and hidden tiles. Runs once per sign-in; the desktop layout is applied after the
    /// module grid was rebuilt, so a released module does not come back as a button.
    fn begin_session(&mut self, now: i64) {
        if let Some(language) = self.auth.language_choice.take() {
            if language != self.texts.language() {
                self.set_language(language);
            }
        }
        if let Some(appearance) = self.auth.appearance_choice.take() {
            self.appearance = appearance;
        }
        let wizard_theme = self.auth.theme_mode_choice;
        if let Some(mode) = wizard_theme {
            self.set_theme_mode(mode);
        }
        if let Some(accent) = self.auth.accent_choice.take() {
            self.accent_id = accent;
        }
        let mut wallpaper_changed = false;
        if let Some(wallpaper) = self.auth.wallpaper_choice.take() {
            self.shell.wallpaper.wallpaper = wallpaper;
            self.shell.wallpaper.custom = None;
            wallpaper_changed = true;
        }
        if let Some(mut custom) = self.auth.wallpaper_custom.take() {
            custom.revision = now.max(1) as u64;
            self.shell.wallpaper.custom = Some(custom);
            wallpaper_changed = true;
        }
        let wizard_completed = self.auth.take_wizard_completed();
        if wizard_completed {
            let selected = resolve_web_setup_apps(&self.auth);
            if !selected.is_empty() {
                let _ = app_store::apply_selection(&self.store, &selected);
            }
        }
        self.apply_user_session(now, wizard_completed, wizard_theme, wallpaper_changed);
    }

    /// Keeps `sessionStorage` in step with the session of this tab.
    ///
    /// A signed-in tab remembers its token and resumes it after a reload; locking or signing out
    /// forgets it, so the reload then lands on the sign-in screen again.
    fn sync_session_token(&mut self) {
        let desired = if self.auth.view == AuthView::Unlocked {
            self.auth.token().map(str::to_owned)
        } else {
            None
        };
        if desired == self.saved_session_token {
            return;
        }
        match desired.as_deref() {
            Some(token) => write_session_token(token),
            None => clear_session_token(),
        }
        self.saved_session_token = desired;
    }

    /// Applies a finished file picker.
    ///
    /// The wallpaper entry decodes the chosen image and stores it as the account wallpaper, so the
    /// background survives a reload. A cancelled picker never reaches this point — the browser fires
    /// no `change` event — so the previous background stays. A storage folder adds the picked files.
    fn apply_upload(&mut self, target: UploadTarget, files: &[upload::PickedFile], now: i64) {
        match target {
            UploadTarget::Desktop => {
                let Some(file) = files.first() else {
                    return;
                };
                // An unsupported or broken image leaves the current background untouched; the
                // picker only offered `image/*`, so that is the rare corrupt-file case.
                if let Ok((width, height, pixels)) =
                    settings_service::decode_image_rgba(&file.bytes)
                {
                    self.shell.wallpaper.custom = Some(CustomWallpaper {
                        width: width as usize,
                        height: height as usize,
                        pixels: std::sync::Arc::new(pixels),
                        revision: now.max(1) as u64,
                    });
                    if let Some(user_id) = self.auth.user.as_ref().map(|user| user.id) {
                        let _ = settings_service::save_wallpaper(
                            &self.store,
                            Some(user_id),
                            &self.shell.wallpaper.to_preference(),
                        );
                    }
                }
            }
            UploadTarget::Folder(folder) => {
                for (index, file) in files.iter().enumerate() {
                    self.shell.storage.add(StorageAsset::new(
                        format!("asset-{now}-{index}"),
                        file.name.clone(),
                        file.bytes.len() as u64,
                        String::new(),
                        Some(folder.clone()),
                        now,
                    ));
                }
                if !files.is_empty() {
                    self.save_desktop_state(false, false, true, false, false, false);
                }
            }
        }
    }

    /// Writes the taskbar pins, the desktop tiles, the hidden tiles and the desktop storage into the
    /// account layout.
    fn save_desktop_state(
        &mut self,
        pins: bool,
        hidden: bool,
        storage: bool,
        folders: bool,
        positions: bool,
        desktop: bool,
    ) {
        let Some(user_id) = self.auth.user.as_ref().map(|user| user.id) else {
            return;
        };
        let Ok(mut layout) = settings_service::desktop_layout(&self.store, user_id) else {
            return;
        };
        if pins {
            layout.taskbar_pins = Some(
                self.shell
                    .taskbar_pins
                    .iter()
                    .map(|app| app.as_str().to_owned())
                    .collect(),
            );
        }
        if desktop {
            desktop_pins::store(&mut layout, &self.icons);
        }
        if hidden {
            layout.hidden_icons = self
                .icons
                .hidden()
                .iter()
                .map(|app| app.as_str().to_owned())
                .collect();
        }
        if folders {
            layout.folders = self
                .shell
                .folders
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
            layout.hidden_folders = self.shell.folders.hidden_ids();
        }
        if positions {
            layout.icon_positions = self
                .icons
                .positions()
                .into_iter()
                .map(|(app, cell)| (app.as_str().to_owned(), cell))
                .collect();
        }
        if storage {
            layout.storage_location = self.shell.storage.location().to_owned();
            layout.assets = self
                .shell
                .storage
                .assets()
                .iter()
                .map(|asset| settings_service::StorageAssetLayout {
                    id: asset.id().to_owned(),
                    name: asset.name().to_owned(),
                    size: asset.size(),
                    category: asset.category().slug().to_owned(),
                    location: asset.location().to_owned(),
                    folder_id: asset.folder_id().map(str::to_owned),
                    created_at: asset.created_at(),
                })
                .collect();
        }
        let _ = settings_service::save_desktop_layout(&self.store, user_id, &layout);
    }

    /// Writes one preference of the signed-in account, keeping every other field.
    fn store_preferences(&mut self, update: impl FnOnce(&mut Preferences)) {
        let Some(user_id) = self.auth.user.as_ref().map(|user| user.id) else {
            return;
        };
        if let Ok(mut preferences) = settings_service::preferences(&self.store, user_id) {
            update(&mut preferences);
            let _ = settings_service::save_preferences(&self.store, user_id, &preferences);
        }
    }

    /// Runs the host-side work a module window queued in this frame.
    ///
    /// The windows queue their requests in their own state; the browser host executes them, because
    /// only it can reach the IndexedDB storage and the settings of the running app.
    fn run_module_effects(&mut self, now: i64) {
        // The App Store changes which modules are enabled. The launcher grid is built once at
        // start-up, so it has to be rebuilt when its window closes — otherwise a freshly activated
        // module keeps its missing tile until the host restarts.
        let app_store_open = self.windows.is_open(AppId::new("app-store"));
        if self.app_store_was_open && !app_store_open {
            self.sync_module_navigation();
        }
        self.app_store_was_open = app_store_open;

        if self.windows.is_open(AppId::new("settings")) {
            if let Some(request) = self.settings.take_data_folder_request() {
                match request {
                    // The browser has no folder dialog; the path field is the way in.
                    DataFolderRequest::Choose => {}
                    DataFolderRequest::Move(target) => match self.store.snapshot_bytes() {
                        Ok(bytes) => self.storage.switch_folder(&target, &bytes),
                        Err(_) => self
                            .settings
                            .finish_data_folder_move(Err("settings_folder_error_copy")),
                    },
                }
            }
            if let Some(result) = self.storage.take_switch() {
                match result {
                    Ok(_) => {
                        let bytes = self
                            .store
                            .snapshot_bytes()
                            .map(|bytes| bytes.len())
                            .unwrap_or_default();
                        let target = self.storage.active_folder().to_string();
                        self.settings.finish_data_folder_move(Ok(MoveOutcome {
                            files: 1,
                            bytes: bytes as u64,
                            target,
                        }));
                    }
                    Err(key) => self.settings.finish_data_folder_move(Err(key)),
                }
            }
            if let Some(preferences) = self.settings.take_saved_preferences() {
                self.set_language(preferences.language);
                self.set_theme_mode(preferences.theme_mode);
                self.accent_id = preferences.accent_color;
                self.sound_enabled = preferences.sound_enabled;
                self.sound_volume = preferences.sound_volume_percent;
            }
            if self.settings.take_sound_test() {
                self.play_click();
            }
            if self.settings.take_language_pack_changed() {
                self.set_language(self.texts.language());
            }
        }
        // The dashboard cards are quick actions: the window queues them and the host opens the module
        // they name.
        if let Some(action) = self
            .dashboard
            .as_mut()
            .and_then(|state| state.take_action())
        {
            self.run_dashboard_action(action, now);
        }
    }
}

/// Switches the browser tab between fullscreen and windowed.
///
/// The desktop also sends `ViewportCommand::Fullscreen`, which the native window honours and the
/// browser runner ignores. The host therefore runs the Fullscreen API itself. Browsers only allow
/// that right after a user gesture; the frame that handles the click still carries it.
fn toggle_browser_fullscreen() {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    if document.fullscreen_element().is_some() {
        document.exit_fullscreen();
    } else if let Some(root) = document.document_element() {
        let _ = root.request_fullscreen();
    }
}

impl WebApp {
    /// Hands the visible desktop state to the parity hook.
    ///
    /// /// The regions of the frame are recorded while painting (see `socdof_ui::parity`); this adds the
    /// pieces only the host knows: the open screen, its title, the language and the tile order the
    /// reference draws.
    fn publish_parity_state(&self) {
        let tiles = self
            .icons
            .icons()
            .iter()
            .map(|icon| {
                format!(
                    "{{\"slug\":\"{}\",\"title\":\"{}\"}}",
                    socdof_ui::parity::escape(icon.app().as_str()),
                    socdof_ui::parity::escape(icon.label())
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let (screen, screen_title) = match self.open.as_ref() {
            Some(app) => (
                format!("\"{}\"", socdof_ui::parity::escape(app.as_str())),
                format!(
                    "\"{}\"",
                    socdof_ui::parity::escape(&app_title(&self.texts, app_chrome(app.as_str())))
                ),
            ),
            None => ("null".to_owned(), "null".to_owned()),
        };
        // The running windows, so the parity runs can read what a taskbar menu entry did: the app,
        // whether it is minimized and which window is active.
        let windows = self
            .windows
            .windows()
            .iter()
            .map(|window| {
                format!(
                    "{{\"app\":\"{}\",\"title\":\"{}\",\"minimized\":{},\"active\":{}}}",
                    socdof_ui::parity::escape(window.app().as_str()),
                    socdof_ui::parity::escape(window.title()),
                    window.is_minimized(),
                    self.windows.active() == Some(window.app())
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let state = format!(
            "{{\"screen\":{screen},\"screenTitle\":{screen_title},\"language\":\"{}\",\
             \"theme\":\"{}\",\"signedIn\":{},\"themeMode\":\"{}\",\"tiles\":[{tiles}],\n             \"windows\":[{windows}]}}",
            self.texts.language().as_str(),
            if self.appearance.is_dark() {
                "dark"
            } else {
                "light"
            },
            self.signed_in(),
            match self.theme_mode {
                ThemeMode::Light => "light",
                ThemeMode::Dark => "dark",
                ThemeMode::System => "system",
            },
        );
        socdof_ui::parity::set_state(state);
    }
}

/// Snapshot of what the desktop drew in the last frame, for the parity run.
///
/// `scripts/gui-parity/desktop-functions.mjs` reads it to compare each click target with the reference;
/// it has no effect on the painted desktop.
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn socdof_parity() -> String {
    socdof_ui::parity::snapshot()
}

impl eframe::App for WebApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        // The browser host has no native window: the desktop X sets the flag. A script-opened tab
        // closes itself; a normal tab cannot, so the host then paints its own shutdown screen with
        // a restart button instead of leaving the user in an app that ignores the X.
        if socdof_ui::CLOSE_REQUESTED.swap(false, std::sync::atomic::Ordering::Relaxed) {
            if let Some(window) = web_sys::window() {
                let _ = window.close();
            }
            self.quit = true;
            ctx.request_repaint();
        }
        // Keeps the backing store on the CSS box, so painting and pointer positions stay on one
        // grid after the panel or the browser window changed size. `pixels_per_point` carries the
        // display scale of the settings (`set_zoom_factor`), which the backing store has to follow:
        // with the bare device ratio the app painted into a part of the canvas and pointer hits
        // landed beside their control.
        if sync_canvas_size() {
            // The box moved to a new size: ask for the frame that is laid out inside it instead of
            // waiting for the host's idle repaint (fifteen seconds in the native window).
            ctx.request_repaint();
        }
        publish_view(ctx);
        // `ThemeMode::System` follows the browser preference, exactly like the reference does while
        // the setup wizard sits on "System". Reading it once a second keeps a live OS switch cheap.
        if self.theme_mode == ThemeMode::System {
            let now = now_millis();
            if now - self.last_theme_check >= 1000 {
                self.last_theme_check = now;
                let system_dark = prefers_dark();
                if system_dark != self.system_dark {
                    self.system_dark = system_dark;
                    self.appearance = Appearance::resolve(ThemeMode::System, system_dark);
                    ctx.request_repaint();
                }
            }
        }
        let motion_now = now_millis();
        if motion_now - self.last_motion_check >= 1000 {
            self.last_motion_check = motion_now;
            let system_reduced = prefers_reduced_motion();
            if system_reduced != self.system_reduced_motion {
                self.system_reduced_motion = system_reduced;
                ctx.request_repaint();
            }
        }
        socdof_ui::motion::set_reduced(
            ctx,
            self.settings.reduce_motion() || self.system_reduced_motion,
        );
        self.focus.begin_frame(ctx);
        // The snapshot has to describe exactly the frame that is painted: with a window covering the
        // desktop, the desktop pass does not run, so the clearing belongs to the frame, not to one paint.
        socdof_ui::parity::begin_frame();
        // The browser reads the stored database asynchronously, therefore the first frames are a hint.
        if !self.loaded && !self.load_snapshot() {
            let theme = Theme::new(self.appearance, &self.accent_id);
            theme.apply(ctx);
            self.render_loading(ctx);
            self.focus.finish_frame();
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
            return;
        }
        let theme = Theme::new(self.appearance, &self.accent_id);
        theme.apply(ctx);
        if self.quit {
            self.render_shutdown(ctx, &theme);
            self.focus.finish_frame();
            return;
        }
        // The component gallery is a full screen of its own, backed by its own demo store. The
        // "Desktop öffnen" card switches its `desktop_open` flag; that hands the screen back to the
        // real, signed-in desktop of this browser tab.
        if let Some(gallery_state) = self.gallery.as_mut() {
            if gallery_state.desktop_open || gallery_state.auth_open {
                self.gallery = None;
            } else {
                component_gallery(ctx, gallery_state);
                ctx.request_repaint_after(std::time::Duration::from_millis(400));
                return;
            }
        }
        let texts = self.texts.clone();
        let now = now_millis();
        // Keep frames coming so the debounced save runs without further user input.
        ctx.request_repaint_after(std::time::Duration::from_millis(400));

        // A finished sign-in opens the desktop. The short fade carries that jump: the gate does not
        // snap into the workspace. It starts on the change into the signed-in state only: keying it
        // to "no fade running" restarted it every frame and painted over the dialogs and the tray in
        // between.
        // A started sign-in is finished before this frame picks its screen. `auth()` completes it
        // inside the sign-in branch, i.e. after the host already decided that the frame paints the
        // form: the finished login then painted the cleared password form once more and the desktop
        // only on the frame after. Completing first makes the finished sign-in paint the desktop in
        // the same frame, which is what the loading screen promises.
        if self.auth.view == AuthView::Login {
            self.auth.tick_sign_in(&self.store, now);
        }
        let signed_in = self.signed_in();
        if signed_in && !self.was_signed_in {
            // A finished sign-in starts the session: the choices of the wizard are stored and the
            // preferences, wallpaper and desktop layout of the account are read. The form completes
            // before the branch below, so this is the only place a normal login reaches.
            self.begin_session(now);
            self.desktop_transition_until = now + DESKTOP_TRANSITION_MS;
            ctx.request_repaint();
        }
        self.was_signed_in = signed_in;
        // Preview hook: the close buttons stay in their cooldown so the hint of the X can be captured
        // without racing a window close (`window.__socdofCloseCooldown`).
        if close_cooldown_hook() {
            self.auth.quit_gate.window_closed(now);
        }
        if self.signed_in() && now >= self.desktop_transition_until {
            self.apply_preview_hook(now);
        }

        if self.signed_in() {
            if ctx.input(|input| !input.events.is_empty()) {
                self.auth.note_activity(now);
            }
            self.auth.tick(now);
        }

        if !self.signed_in() {
            // A signed-in state without its account (an expired restore) must not paint the
            // account card: the sign-in form is the only screen the gate owns.
            if self.auth.view == AuthView::Unlocked {
                self.auth.show_login();
            }
            if let Ok(profile) = self.store.company_profile() {
                self.auth.clock = ClockSettings::from_profile(&profile);
            }
            auth(
                ctx,
                &theme,
                &texts,
                &mut self.focus,
                &mut self.auth,
                &self.store,
                now,
            );
            // While the wizard or the sign-in screen is on screen the choices are only previewed.
            // They stay on the auth state until the session opens, where the account creation and
            // `begin_session` read them back. Taking them earlier left the account without its
            // chosen accent (and the wallpaper out of its preferences).
            let unlocked_now = self.signed_in();
            let language_choice = if unlocked_now {
                self.auth.language_choice.take()
            } else {
                self.auth.language_choice
            };
            if let Some(language) = language_choice {
                if language != self.texts.language() {
                    self.set_language(language);
                }
            }
            let appearance_choice = if unlocked_now {
                self.auth.appearance_choice.take()
            } else {
                self.auth.appearance_choice
            };
            if let Some(appearance) = appearance_choice {
                self.appearance = appearance;
            }
            let wizard_theme = self.auth.theme_mode_choice;
            if let Some(mode) = wizard_theme {
                self.set_theme_mode(mode);
            }
            let accent_choice = if unlocked_now {
                self.auth.accent_choice.take()
            } else {
                self.auth.accent_choice.clone()
            };
            if let Some(accent) = accent_choice {
                self.accent_id = accent;
            }
            let mut wallpaper_changed = false;
            let wallpaper_choice = if unlocked_now {
                self.auth.wallpaper_choice.take()
            } else {
                self.auth.wallpaper_choice
            };
            if let Some(wallpaper) = wallpaper_choice {
                self.shell.wallpaper.wallpaper = wallpaper;
                self.shell.wallpaper.custom = None;
                wallpaper_changed = true;
            }
            let custom_choice = if unlocked_now {
                self.auth.wallpaper_custom.take()
            } else {
                self.auth.wallpaper_custom.clone()
            };
            if let Some(mut custom) = custom_choice {
                custom.revision = now.max(1) as u64;
                self.shell.wallpaper.custom = Some(custom);
                wallpaper_changed = true;
            }
            let wizard_completed = if unlocked_now {
                self.auth.take_wizard_completed()
            } else {
                false
            };
            if wizard_completed {
                let selected = resolve_web_setup_apps(&self.auth);
                if !selected.is_empty() {
                    let _ = app_store::apply_selection(&self.store, &selected);
                }
            }
            if unlocked_now {
                self.apply_user_session(now, wizard_completed, wizard_theme, wallpaper_changed);
            }
            if let Some(key) = self.error {
                egui::TopBottomPanel::bottom("socdof-web-error").show(ctx, |ui| {
                    ui.label(
                        RichText::new(texts.get(key))
                            .size(FONT_SMALL)
                            .color(theme.palette.danger),
                    );
                });
            }
        } else {
            // The desktop owns the module windows, so it paints the signed-in workspace even while
            // an app is open: its window sits on the wallpaper and the taskbar stays reachable.
            self.render_desktop(ctx, &theme, &texts, now);
        }
        if self.desktop_transition_until > now {
            self.render_desktop_transition(ctx, &theme, now);
            ctx.request_repaint();
        } else if self.desktop_transition_until != 0 {
            self.desktop_transition_until = 0;
        }
        let feedback_config = feedback_config();
        self.feedback_host
            .tick(ctx, &mut self.feedback, &feedback_config);
        self.apply_display_effects(ctx);
        self.focus.finish_frame();
        let user_acted = ctx.input(|input| {
            input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Text(_)
                        | egui::Event::Key { pressed: true, .. }
                        | egui::Event::PointerButton { .. }
                )
            })
        });
        self.persist(now, user_acted);
        self.sync_session_token();
    }
}

/// Build information the feedback embed shows.
fn feedback_config() -> FeedbackConfig {
    FeedbackConfig {
        version: env!("CARGO_PKG_VERSION").to_string(),
        os: feedback_host::browser_os(),
    }
}

/// Reads and consumes `window.__socdofPreview = { app, scene }` of the local preview hook.
fn take_preview_hook() -> Option<(String, String)> {
    let window = web_sys::window()?;
    let key = wasm_bindgen::JsValue::from_str("__socdofPreview");
    let value = js_sys::Reflect::get(&window, &key).ok()?;
    if value.is_null() || value.is_undefined() {
        return None;
    }
    let _ = js_sys::Reflect::delete_property(&window, &key);
    let field = |name: &str| {
        js_sys::Reflect::get(&value, &wasm_bindgen::JsValue::from_str(name))
            .ok()
            .and_then(|item| item.as_string())
    };
    let app = field("app")?;
    let scene = field("scene").unwrap_or_default();
    Some((app, scene))
}

impl WebApp {
    /// Opens the screen named by the preview hook, with the sample data of the scene.
    fn apply_preview_hook(&mut self, now: i64) {
        let Some((target, mut scene)) = take_preview_hook() else {
            return;
        };
        // A scene ending in `-demo` (or the scene `demo`) loads the sample data of every module
        // first, so preview scenes work in a fresh browser profile without stored demo data.
        if scene == "demo" || scene.ends_with("-demo") {
            let _ = self
                .shell
                .studio
                .load_demo_at(&self.store, &self.texts, now);
            match scene.strip_suffix("-demo") {
                Some(stripped) => scene = stripped.to_string(),
                None => scene.clear(),
            }
        }
        // Start every preview scene from a clean desktop: one window, no dialog of the last scene.
        self.windows = WindowManager::new();
        self.open = None;
        let _ = self.quick_billing.reset_for_open(&self.store);
        match target.as_str() {
            "studio" => {
                self.shell.studio.open(&self.store);
                self.shell.studio.set_tab(StudioTab::Data);
                if scene == "clean" {
                    let _ = self.shell.studio.reset(&self.store);
                }
            }
            "calendar" => {
                let _ = self.open_screen(AppId::new("calendar"), now);
                if scene == "day" {
                    let day = self.appointments.calendar.day;
                    self.appointments.open_day(day);
                    let _ = self.appointments.refresh(&self.store);
                }
            }
            "ios_billing" => self.preview_quick_billing(&scene, now),
            "feedback" => {
                let _ = self.open_screen(AppId::new("feedback"), now);
            }
            "restaurant" => {
                let _ = app_store::set_active(&self.store, "restaurant", true);
                let active = self.active_modules();
                self.icons = desktop_icons(&self.texts, &active, self.auth.account_type);
                let _ = self.open_screen(AppId::new("restaurant"), now);
                let _ = socdof_ui::restaurant::seed_restaurant(&self.store);
                let _ = self.restaurant.refresh(&self.store);
                let paid = self
                    .restaurant
                    .orders
                    .iter()
                    .find(|order| order.status == "paid")
                    .cloned();
                match scene.as_str() {
                    "receipt" => {
                        if let Some(order) = &paid {
                            self.restaurant.view = socdof_ui::restaurant::RestaurantView::History;
                            self.restaurant.receipt = Some(order.id);
                        }
                    }
                    "receipt_print" => {
                        if let Some(order) = &paid {
                            self.restaurant.view = socdof_ui::restaurant::RestaurantView::History;
                            self.restaurant.print.open_receipt(order);
                        }
                    }
                    "z_report" => self.restaurant.z_report_open = true,
                    "z_print" => self.restaurant.print.open_z_report(now),
                    _ => {}
                }
            }
            other => {
                if let Some(app) = startup_app_id(other) {
                    let _ = app_store::set_active(&self.store, other, true);
                    let active = self.active_modules();
                    self.icons = desktop_icons(&self.texts, &active, self.auth.account_type);
                    let _ = self.open_screen(app, now);
                    if other == "contacts" && scene == "detail" {
                        let _ = self.contacts.refresh(&self.store);
                        if let Some(id) = self.contacts.contacts.first().map(|contact| contact.id) {
                            self.contacts.select(id);
                        }
                    }
                }
            }
        }
    }

    /// Opens quick billing with the sample state of one preview scene.
    fn preview_quick_billing(&mut self, scene: &str, now: i64) {
        let _ = app_store::set_active(&self.store, "ios_billing", true);
        let active = self.active_modules();
        self.icons = desktop_icons(&self.texts, &active, self.auth.account_type);
        let _ = self.open_screen(AppId::new("ios_billing"), now);
        if self.quick_billing.dishes.is_empty() {
            let _ = seed_quick_billing(&self.store, &self.texts);
            let _ = self.quick_billing.refresh(&self.store);
        }
        if self.quick_billing.receipts.is_empty() {
            let dish = self
                .quick_billing
                .dishes
                .iter()
                .find(|dish| dish.enabled)
                .cloned();
            if let Some(dish) = dish {
                self.quick_billing
                    .add_line(&dish, dish.default_options(), "");
                self.quick_billing.open_payment();
                self.quick_billing.payment =
                    socdof_core::domain::quick_billing::PaymentMethod::Cash;
                self.quick_billing.tendered = "50,00".to_string();
                let _ = self.quick_billing.complete_sale(&self.store, now - 1_000);
            }
        }
        let receipt = self.quick_billing.receipts.first().cloned();
        match scene {
            "checkout" => {
                self.quick_billing.view = QuickBillingView::Checkout;
                let dishes: Vec<_> = self
                    .quick_billing
                    .dishes
                    .iter()
                    .filter(|dish| dish.enabled)
                    .cloned()
                    .collect();
                if let Some(dish) = dishes.iter().find(|dish| dish.has_image()) {
                    self.quick_billing
                        .add_line(dish, dish.default_options(), "");
                }
                if let Some(dish) = dishes
                    .iter()
                    .find(|dish| !dish.has_image() && dish.options.is_empty())
                {
                    self.quick_billing.add_line(dish, Vec::new(), "");
                }
            }
            "receipt" => {
                self.quick_billing.view = QuickBillingView::Receipts;
                if let Some(receipt) = &receipt {
                    self.quick_billing.open_receipt(receipt.id);
                }
            }
            "preview" => {
                self.quick_billing.view = QuickBillingView::Receipts;
                if let Some(receipt) = &receipt {
                    self.quick_billing.print.open_receipt(receipt);
                }
            }
            "journal" => {
                self.quick_billing.view = QuickBillingView::Receipts;
            }
            "journal_preview" => {
                self.quick_billing.view = QuickBillingView::Receipts;
                self.quick_billing.print.open_journal();
            }
            "email" => {
                self.quick_billing.view = QuickBillingView::Receipts;
                if let Some(receipt) = &receipt {
                    self.quick_billing.print.open_email(
                        receipt,
                        &self.quick_billing.settings,
                        &self.texts,
                    );
                }
            }
            _ => {}
        }
    }
}

/// Resolves setup wizard modules with required modules intact.
fn resolve_web_setup_apps(auth: &AuthState) -> Vec<String> {
    let mut apps: Vec<String> = if auth.setup_apps.is_empty() {
        template_apps_for(auth.template_choice, auth.account_type)
            .into_iter()
            .map(str::to_owned)
            .collect()
    } else {
        auth.setup_apps
            .iter()
            .filter(|slug| module_visible_for(auth.account_type, slug))
            .cloned()
            .collect()
    };
    if apps.is_empty() && auth.template_choice != SetupTemplate::All {
        return Vec::new();
    }
    if auth.template_choice == SetupTemplate::All && apps.is_empty() {
        apps = ALL_MODULES
            .iter()
            .map(|module| module.as_str().to_owned())
            .filter(|slug| module_visible_for(auth.account_type, slug))
            .collect();
    }
    for required in ["dashboard", "settings", "users"] {
        if !apps.iter().any(|slug| slug == required) {
            apps.push(required.to_owned());
        }
    }
    apps
}

/// Resolves a stored startup module slug into an `AppId`.
fn startup_app_id(slug: &str) -> Option<AppId> {
    Some(match slug {
        "dashboard" => AppId::new("dashboard"),
        "contacts" => AppId::new("contacts"),
        "products" => AppId::new("products"),
        "projects" => AppId::new("projects"),
        "fleet" => AppId::new("fleet"),
        "restaurant" => AppId::new("restaurant"),
        "invoices" => AppId::new("invoices"),
        "accounting" => AppId::new("accounting"),
        "purchases" => AppId::new("purchases"),
        "pos" => AppId::new("pos"),
        "calendar" => AppId::new("calendar"),
        "ios_billing" => AppId::new("ios_billing"),
        "support" => AppId::new("support"),
        "reports" => AppId::new("reports"),
        "therapy" => AppId::new("therapy"),
        "users" => AppId::new("users"),
        "settings" => AppId::new("settings"),
        "editor" => AppId::new("editor"),
        "documentation" => AppId::new("documentation"),
        _ => return None,
    })
}

/// Desktop and start-menu icons of the modules that are currently enabled.
fn desktop_icons(texts: &UiTexts, active: &[AppModule], account: SetupAccountType) -> IconGrid {
    // The reference desktop pins `SETUP_CORE_MODULES` followed by the modules of the chosen
    // template (`AuthGate.tsx:173-183`) and draws that list in two columns of six
    // (`DesktopWindowWorkspace.tsx:323-340`). Every other module lives in the start menu and the
    // app store.
    let slugs = socdof_ui::gallery::pinned_desktop(account);
    desktop_pins::grid_for(texts, active, &slugs)
}

/// Reference grid of the browser host; the panel is expected to be this large.
pub const CANVAS_WIDTH: u32 = 1512;
/// Height of the reference grid, in pixels.
pub const CANVAS_HEIGHT: u32 = 982;

/// Keeps the canvas backing store on the CSS box at the current display scale.
///
/// eframe converts pointers with `client position / zoom` while it paints `pixels_per_point` device
/// pixels per point, so the backing store has to be `client size × devicePixelRatio`. A pinned
/// 1512 × 982 store (the previous approach) drifted by the display scale: at a 1.25 scale the app
/// painted 1.25 pixels per point into a surface that matched the CSS box 1:1, which moved every
/// widget around and made clicks land next to the control they aimed at.
fn sync_canvas_size() -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    // The backing store covers the CSS box in device pixels: `devicePixelRatio`, not
    // `pixels_per_point`. The settings scale raises `pixels_per_point` to `dpr × zoom` while the box and
    // its device pixels stay the same, so backing the box with the scale made the app paint into a
    // smaller region of an oversized canvas. eframe already paints `points × pixels_per_point`, and
    // `points = client size / zoom`, so `client × dpr` is the exact device size.
    let scale = window.device_pixel_ratio() as f32;
    let Some(document) = window.document() else {
        return false;
    };
    let canvas = document
        .get_element_by_id("socdof-canvas")
        .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok());
    let Some(canvas) = canvas else {
        return false;
    };
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    // eframe pins the CSS box to the point size of the frame it last sized. A resize of the panel
    // does not always produce a frame of its own, so a stale inline size (the old panel size) left
    // the app painting in the top-left corner of the page. Keeping the box on the viewport makes the
    // panel edge authoritative and the backing store follows the box below.
    let style = canvas.style();
    let mut changed = false;
    if style.get_property_value("width").unwrap_or_default() != "100%" {
        let _ = style.set_property("width", "100%");
        changed = true;
    }
    if style.get_property_value("height").unwrap_or_default() != "100%" {
        let _ = style.set_property("height", "100%");
        changed = true;
    }
    let width = ((canvas.client_width().max(1) as f32 * scale).round() as u32).max(1);
    let height = ((canvas.client_height().max(1) as f32 * scale).round() as u32).max(1);
    if canvas.width() != width {
        canvas.set_width(width);
        changed = true;
    }
    if canvas.height() != height {
        canvas.set_height(height);
        changed = true;
    }
    changed
}

/// Turns every change of the canvas box into a repaint.
///
/// The canvas is a CSS box of `100% × 100%`, so the browser re-lays it out by itself when the
/// panel, a split view or a docked devtools changes the viewport — without a window resize event.
/// Nothing then asked for a frame, and the bitmap of the old size stayed stretched over the new
/// box: the icons collapsed into one stretched column and the taskbar moved out of view. The
/// observer turns every box change into a frame, and `sync_canvas_size` matches the backing store
/// to the new box before the app lays itself out in it.
fn observe_canvas_size(ctx: &Context) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let Some(canvas) = document
        .get_element_by_id("socdof-canvas")
        .and_then(|element| element.dyn_into::<web_sys::Element>().ok())
    else {
        return;
    };
    let ctx = ctx.clone();
    let callback = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
        ctx.request_repaint();
    });
    match web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
        Ok(observer) => {
            observer.observe(&canvas);
            // The observer belongs to the page for its whole lifetime, like the keyboard listener.
            callback.forget();
            std::mem::forget(observer);
        }
        Err(_) => callback.forget(),
    }
}

/// Publishes the layout numbers of the last frame on `window.socdofView`.
///
/// The canvas scaling is only measurable from inside the page: a screenshot of the preview panel is
/// scaled to the panel, so the sizes it shows are not the sizes egui paints in. This preview hook
/// carries the egui screen, its pixels per point and the CSS box together, and costs one JSON string
/// per changed frame.
fn publish_view(ctx: &Context) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let Some(canvas) = document
        .get_element_by_id("socdof-canvas")
        .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
    else {
        return;
    };
    let screen = ctx.screen_rect().size();
    let zoom = ctx.zoom_factor();
    let ppp = ctx.pixels_per_point();
    let json = format!(
        "{{\"screen\":[{:.2},{:.2}],\"pixelsPerPoint\":{:.4},\"zoom\":{:.4},\
         \"canvas\":[{},{}],\"client\":[{},{}],\"dpr\":{:.4}}}",
        screen.x,
        screen.y,
        ppp,
        zoom,
        canvas.width(),
        canvas.height(),
        canvas.client_width(),
        canvas.client_height(),
        window.device_pixel_ratio()
    );
    let key = wasm_bindgen::JsValue::from_str("socdofView");
    if js_sys::Reflect::get(&window, &key)
        .ok()
        .and_then(|value| value.as_string())
        .as_deref()
        == Some(json.as_str())
    {
        return;
    }
    let _ = js_sys::Reflect::set(&window, &key, &wasm_bindgen::JsValue::from_str(&json));
}

/// Language of the browser, German when it is not one of the four supported languages.
fn browser_language() -> Language {
    let tag = web_sys::window()
        .and_then(|window| window.navigator().language())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match tag.split(['-', '_']).next().unwrap_or("") {
        "en" => Language::En,
        "fr" => Language::Fr,
        "es" => Language::Es,
        _ => Language::De,
    }
}

/// Stops the browser from acting on keys the interface already uses.
///
/// Without this the browser moves the DOM focus off the canvas on `Tab`: the interface still paints
/// the caret in the focused field, but every following key press goes to the browser instead of the
/// form, so a user could tab into a field and type nothing.
fn keep_keyboard_focus() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let callback = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(
        move |event: web_sys::KeyboardEvent| {
            if event.key() == "Tab" {
                event.prevent_default();
            }
        },
    );
    let _ = window.add_event_listener_with_callback("keydown", callback.as_ref().unchecked_ref());
    callback.forget();
}

/// Starts the WASM application on the `socdof-canvas` element of `index.html`.
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    // The boot hint of `index.html` is only needed until the WASM module is loaded.
    if let Some(loading) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("loading"))
    {
        loading.remove();
    }
    // A panel that changes size before the app starts leaves the canvas at a stale size.
    let _ = sync_canvas_size();
    keep_keyboard_focus();
    let options = eframe::WebOptions::default();
    wasm_bindgen_futures::spawn_local(async {
        eframe::WebRunner::new()
            .start(
                "socdof-canvas",
                options,
                Box::new(|cc| Box::new(WebApp::new(cc))),
            )
            .await
            .expect("failed to start the SOCDOF web application");
    });
}
