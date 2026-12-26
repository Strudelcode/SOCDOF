//! Rust UI layer for the SOCDOF rewrite.
//!
//! Phase 4 replaced the framework decision gate with a decision: the desktop interface is drawn by
//! **egui**, a pure Rust immediate-mode library. There is no JavaScript runtime, no WASM bundle and
//! no browser engine in the UI path, which is what the migration asks for. The reasoning is
//! recorded in [`docs/ui-decision.md`](../../../docs/ui-decision.md).
//!
//! The legacy `crates/app/ui` Vite/TypeScript app is the temporary frontend of the Tauri shell. It
//! stays only until the Rust UI offers the same screens, then it is deleted together with the npm
//! steps in CI. Nothing in this crate depends on it.
//!
//! This crate contains the foundation of that interface: design tokens ported from the legacy
//! stylesheet, the appearance/theme engine, the Rust-drawn icon set, the component kit with the
//! input controls, keyboard focus with token focus rings, a small form framework, the
//! four-language UI catalogue and the component gallery that renders every state. With the `window`
//! feature the component gallery runs as `socdof-ui-gallery` and the persistent application runs as
//! `socdof-ui-desktop`; the default build stays window free so tests need no desktop libraries.
//!
//! The primitives are pinned by deterministic snapshots ([`snapshot::capture`]): paint commands are
//! reduced to stable text and compared with golden files, so a geometry, color or text change is
//! caught without a display.

#![deny(missing_docs)]

pub mod accounting;
pub mod app_store;
pub mod appointments;
pub mod appointments_print;
pub mod auth;
pub mod auth_kit;
pub mod auth_screens;
pub mod calculator;
pub mod calendar;
pub mod chrome;
pub mod components;
pub mod contacts;
pub mod controls;
pub mod dashboard;
pub mod desktop;
pub mod display;
pub mod documentation;
mod documentation_content;
mod documentation_releases;
pub mod editor;
pub mod feedback;
#[cfg(not(target_arch = "wasm32"))]
pub mod feedback_native;
/// Browser placeholder of the native feedback host so shared screen code compiles on wasm.
#[cfg(target_arch = "wasm32")]
pub mod feedback_native {
    use crate::feedback::FeedbackState;

    /// Placeholder host; the browser host in `socdof-web` performs the real work.
    #[derive(Default)]
    pub struct NativeFeedback;

    impl NativeFeedback {
        /// Creates the placeholder host.
        pub fn new() -> Self {
            Self
        }
    }

    /// Loads nothing; the browser host keeps its own local storage.
    pub fn load(_state: &mut FeedbackState) {}

    /// Applies nothing; the browser host configures the state itself.
    pub fn configure(_state: &mut FeedbackState) {}

    /// Does nothing; the browser host drives the state.
    pub fn tick(_ctx: &egui::Context, _state: &mut FeedbackState, _host: &mut NativeFeedback) {}
}
pub mod file_pick;
pub mod file_save;
pub mod fleet;
pub mod focus;
pub mod form;
pub mod gallery;
pub mod i18n;
pub mod icons;
pub mod invoice_actions;
pub mod invoice_templates;
mod invoice_tokens;
pub mod invoices;
pub mod link;
pub mod migration;
pub mod motion;
pub mod offer_print;
pub mod offscreen;
pub mod parity;
pub mod pos;
pub mod products;
pub mod projects;
pub mod purchase_sheet;
pub mod purchases;
pub mod quick_billing;
pub mod quick_billing_print;
pub mod reports;
pub mod restaurant;
pub mod restaurant_print;
pub mod richtext;
pub mod settings;
pub mod shell;
pub mod snapshot;
pub mod stock_moves;
pub mod studio;
pub mod support;
pub mod table;
pub mod tax_ledger_print;
pub mod textwerk;
pub mod textwerk_io;
pub mod theme;
pub mod therapie;
pub mod tokens;
pub mod users;
pub mod wallpaper;
pub mod widgets;

#[cfg(test)]
mod phone_sweep;

pub use accounting::{
    accounting, accounting_window, seed_accounting, AccountingDraft, AccountingState,
    AccountingTab, AccountingView,
};
pub use app_store::{app_store, AppStoreState};
pub use appointments::{
    appointments, seed_appointments, AppointmentDraft, AppointmentsDetail, AppointmentsState,
    AppointmentsView,
};
pub use auth::{auth, AuthState, AuthView, DEFAULT_IDLE_TIMEOUT_MS};
pub use calculator::{calculator_window, CalcMode, CalculatorWindow, HistoryEntry};
pub use calendar::CalendarState;
pub use chrome::{
    app_chrome, app_frame, app_title_bar, app_window, module_header, AppChrome, WindowAction, APPS,
};
pub use components::{
    badge, button, card, empty_state, icon_button, modal, search_field, sort_header, tabs,
    Activated, ButtonVariant, SortState, Toast, Toasts, Tone,
};
pub use contacts::{
    contacts, contacts_content, contacts_window, seed_sample, ContactDraft, ContactsState,
    ContactsView,
};
pub use controls::{
    calendar, checkbox, drawer, drop_zone, menu, password_field, select, switch, text_field,
    CalendarLabels, DrawerLabels, PopupState,
};
pub use dashboard::{
    dashboard, DashboardAction, DashboardData, DashboardState, Period, SAMPLE_NOW_MS,
};
pub use desktop::{
    app_window_rect, default_window_rect, desktop, desktop_with_content, format_clock,
    format_clock_12h, format_clock_seconds, work_area, AppId, DesktopFrame, DesktopIcon,
    DesktopOutcome, IconGrid, OpenOutcome, SnapEdge, Window, WindowManager,
};
pub use editor::{
    editor, seed_documents, DocumentDraft, EditorState, SAMPLE_NOW_MS as EDITOR_SAMPLE_NOW_MS,
};
pub use feedback::{
    feedback_window, FeedbackConfig, FeedbackEntry, FeedbackKind, FeedbackRequest, FeedbackState,
    FeedbackStatus, SendOutcome, ThreadMessage,
};
pub use fleet::{fleet, FleetState, FleetView};
pub use focus::{focus_ring, FocusState};

/// Set when the desktop X asked to end the application.
///
/// The browser host has no native window, so it watches this flag and closes the tab itself.
pub static CLOSE_REQUESTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
pub use form::{CloseDecision, Field, FormState, UnsavedGuard};
pub use gallery::{gallery, GalleryState};
pub use i18n::{UiTexts, UI_KEYS};
pub use icons::{Icon, ALL_ICONS};
pub use invoice_templates::{templates_modal, InvoiceTemplatesState};
pub use invoices::{
    invoices, invoices_content, invoices_window, seed_invoices, InvoiceDraft, InvoiceLineDraft,
    InvoicesState, InvoicesView,
};
pub use pos::{pos, pos_window, seed_pos, PosDraft, PosLineDraft, PosState, PosView};
pub use products::{products, seed_products, ProductDraft, ProductsState, ProductsView};
pub use projects::{projects, ProjectsState, ProjectsView};
pub use purchases::{
    purchases, seed_purchases, PurchaseDraft, PurchaseLineDraft, PurchasesState, PurchasesView,
};
pub use reports::{reports, ReportsState};
pub use restaurant::{restaurant, RestaurantState, RestaurantView};
pub use settings::{
    seed_settings, settings, settings_content, settings_window, SettingsState, SettingsTab,
    SAMPLE_NOW_MS as SETTINGS_SAMPLE_NOW_MS,
};
pub use shell::{
    command_palette, onboarding, start_menu, tray_flyout, Command, CommandPalette, Onboarding,
    PaletteQuickAction, ShellAction, ShellState, StartMenu, Tray, TrayAction, COMMANDS,
};
pub use snapshot::{capture, PrimitiveState, SnapshotVariant};
pub use studio::{studio_drawer, StudioCounts, StudioDraft, StudioState, StudioTab};
pub use support::{seed_sample as seed_support, support, SupportState, SupportView, TicketDraft};
pub use theme::{Appearance, Palette, Theme};
pub use therapie::{
    seed_sample as seed_therapie, therapie, therapie_window, ClientDraft, TherapieState,
    TherapieView,
};
pub use tokens::{AccentPreset, CompanionColor};
pub use users::{seed_users, users, UserDraft, UsersState, UsersView};
pub use wallpaper::{Wallpaper, WallpaperFit, WallpaperState};
pub use widgets::{widgets, Connection, WidgetLayer};
