//! Dashboard screen: the overview module of Phase 6.
//!
//! The screen is data driven. The host loads [`DashboardData`] from the core aggregates
//! (`socdof_core::store::dashboard`) and the screen only formats it; period totals are computed with
//! [`summarize`], the same function the store uses, so the CLI, the window commands and the screen
//! always agree. Every label comes from the catalogue, every control registers in the shared
//! [`FocusState`].

use egui::{
    Align, Context, FontId, Layout, Pos2, Rect, RichText, Rounding, Sense, Stroke, Vec2,
    WidgetInfo, WidgetType,
};
use socdof_core::date;
use socdof_core::domain::invoice::InvoiceStatus;
use socdof_core::domain::permission::{AppModule, ALL_MODULES};
use socdof_core::domain::stock::StockLocation;
use socdof_core::money::Money;
use socdof_core::store::dashboard::{
    summarize, DashboardCounts, DashboardSummary, InvoiceOverview, LowStockRow,
};

use crate::components::{badge, button, card_padded, empty_state, ButtonVariant, Tone};
use crate::controls::{date_field, DateFieldLabels, DateFieldState};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::icons::Icon;
use crate::theme::Theme;
use crate::tokens::{
    with_alpha, FONT_BODY, FONT_SMALL, FONT_TITLE, RADIUS_CARD, RADIUS_CONTROL,
    SETTINGS_CARD_PADDING, SETTINGS_FIELD_STACK, SETTINGS_GROUP_GAP, SETTINGS_ROW_GAP,
    SETTINGS_SECTION_GAP,
};

/// Fixed timestamp of the sample data, so the gallery and the golden snapshots stay deterministic.
pub const SAMPLE_NOW_MS: i64 = 1_794_052_800_000; // 2026-11-07 12:00 UTC

/// Simulated one day for the sample invoice dates.
const SAMPLE_DAY_MS: i64 = 24 * 60 * 60 * 1_000;

/// Period of the key figures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Period {
    /// Every stored document.
    #[default]
    All,
    /// The current calendar day.
    Today,
    /// Current calendar month.
    Month,
    /// Current calendar quarter.
    Quarter,
    /// Current calendar year.
    Year,
    /// Free range chosen with the two date fields.
    Custom,
}

impl Period {
    /// Every period in display order.
    pub const ALL: [Period; 6] = [
        Period::All,
        Period::Today,
        Period::Month,
        Period::Quarter,
        Period::Year,
        Period::Custom,
    ];

    /// Position in the tab bar.
    pub fn index(self) -> usize {
        match self {
            Period::All => 0,
            Period::Today => 1,
            Period::Month => 2,
            Period::Quarter => 3,
            Period::Year => 4,
            Period::Custom => 5,
        }
    }

    /// Period from a tab position, falling back to `All`.
    pub fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or(Period::All)
    }

    /// Catalogue key of the tab label.
    pub fn label_key(self) -> &'static str {
        match self {
            Period::All => "dashboard_period_all",
            Period::Today => "dashboard_period_today",
            Period::Month => "dashboard_period_month",
            Period::Quarter => "dashboard_period_quarter",
            Period::Year => "dashboard_period_year",
            Period::Custom => "dashboard_period_custom",
        }
    }

    /// Half-open issue-date range (`from <= issued_at < to`) of the period around `now`.
    pub fn range(self, now: i64) -> (i64, i64) {
        let (year, month, _) = date::civil_from_millis(now);
        match self {
            // The free range is resolved by `DashboardState::summary` from its two fields.
            Period::All | Period::Custom => (i64::MIN, i64::MAX),
            Period::Today => {
                let (year, month, day) = date::civil_from_millis(now);
                let start = date::start_of_month_ms(year, month) + (day as i64 - 1) * 86_400_000;
                (start, start + 86_400_000)
            }
            Period::Month => {
                let (next_year, next_month) = if month == 12 {
                    (year + 1, 1)
                } else {
                    (year, month + 1)
                };
                (
                    date::start_of_month_ms(year, month),
                    date::start_of_month_ms(next_year, next_month),
                )
            }
            Period::Quarter => {
                let first = (month - 1) / 3 * 3 + 1;
                if first == 10 {
                    (
                        date::start_of_month_ms(year, first),
                        date::start_of_month_ms(year + 1, 1),
                    )
                } else {
                    (
                        date::start_of_month_ms(year, first),
                        date::start_of_month_ms(year, first + 3),
                    )
                }
            }
            Period::Year => (
                date::start_of_month_ms(year, 1),
                date::start_of_month_ms(year + 1, 1),
            ),
        }
    }
}

/// Quick action offered by the dashboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DashboardAction {
    /// Open the contact editor for a new contact.
    NewContact,
    /// Open the product editor for a new product.
    NewProduct,
    /// Start a new invoice.
    NewInvoice,
    /// Open the accounting journal.
    OpenAccounting,
    /// Open the purchase orders.
    OpenPurchases,
    /// Open the stock journal with the goods-receipt booking.
    OpenStock,
    /// Open the point of sale.
    OpenPos,
    /// Open the calendar.
    OpenCalendar,
    /// Open the invoice list.
    OpenInvoices,
    /// Open the product list.
    OpenProducts,
    /// Open the settings screen.
    OpenSettings,
    /// Open the user management screen.
    ManageUsers,
    /// Open the text editor.
    OpenEditor,
    /// Open the App Store.
    OpenAppStore,
    /// Lock the current session and show the lock screen.
    LockSession,
}

impl DashboardAction {
    /// Every action in display order.
    pub const ALL: [DashboardAction; 13] = [
        DashboardAction::NewContact,
        DashboardAction::NewProduct,
        DashboardAction::NewInvoice,
        DashboardAction::OpenAccounting,
        DashboardAction::OpenPurchases,
        DashboardAction::OpenStock,
        DashboardAction::OpenPos,
        DashboardAction::OpenCalendar,
        DashboardAction::OpenSettings,
        DashboardAction::ManageUsers,
        DashboardAction::OpenEditor,
        DashboardAction::OpenAppStore,
        DashboardAction::LockSession,
    ];

    /// Module whose activation controls the action, if any.
    pub fn module(self) -> Option<AppModule> {
        match self {
            DashboardAction::NewContact => Some(AppModule::Contacts),
            DashboardAction::NewProduct => Some(AppModule::Products),
            DashboardAction::NewInvoice => Some(AppModule::Invoices),
            DashboardAction::OpenAccounting => Some(AppModule::Accounting),
            DashboardAction::OpenPurchases => Some(AppModule::Purchases),
            DashboardAction::OpenStock => Some(AppModule::Products),
            DashboardAction::OpenPos => Some(AppModule::Pos),
            DashboardAction::OpenCalendar => Some(AppModule::Calendar),
            DashboardAction::OpenInvoices => Some(AppModule::Invoices),
            DashboardAction::OpenProducts => Some(AppModule::Products),
            DashboardAction::OpenSettings => Some(AppModule::Settings),
            DashboardAction::ManageUsers => Some(AppModule::Users),
            DashboardAction::OpenEditor => Some(AppModule::Editor),
            DashboardAction::OpenAppStore | DashboardAction::LockSession => None,
        }
    }

    /// Catalogue key of the button label.
    pub fn label_key(self) -> &'static str {
        match self {
            DashboardAction::NewContact => "dashboard_action_contact",
            DashboardAction::NewProduct => "dashboard_action_product",
            DashboardAction::NewInvoice => "dashboard_action_invoice",
            DashboardAction::OpenAccounting => "dashboard_action_accounting",
            DashboardAction::OpenPurchases => "dashboard_action_purchases",
            DashboardAction::OpenStock => "dashboard_action_stock",
            DashboardAction::OpenPos => "dashboard_action_pos",
            DashboardAction::OpenCalendar => "dashboard_action_calendar",
            DashboardAction::OpenInvoices => "dashboard_action_invoices",
            DashboardAction::OpenProducts => "dashboard_action_products",
            DashboardAction::OpenSettings => "dashboard_action_settings",
            DashboardAction::ManageUsers => "dashboard_action_users",
            DashboardAction::OpenEditor => "dashboard_action_editor",
            DashboardAction::OpenAppStore => "dashboard_action_app_store",
            DashboardAction::LockSession => "dashboard_action_lock",
        }
    }
}

/// One row of the "Recent stock moves" card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StockMoveRow {
    /// Product name joined by the store, `#<id>` when the product is gone.
    pub product_name: String,
    /// Booked quantity, always positive.
    pub quantity: i64,
    /// Whether the goods arrived in the warehouse (the reference only counts those as inbound).
    pub inbound: bool,
    /// Origin location.
    pub source: StockLocation,
    /// Destination location.
    pub dest: StockLocation,
    /// Booking time in milliseconds since the Unix epoch.
    pub created_at: i64,
}

/// Everything the screen shows, loaded by the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DashboardData {
    /// Company name shown in the subtitle.
    pub company: String,
    /// Counts that do not depend on the period.
    pub counts: DashboardCounts,
    /// All invoices, newest first, with contact names.
    pub invoices: Vec<InvoiceOverview>,
    /// Products at or below their reorder level.
    pub low_stock: Vec<LowStockRow>,
    /// Newest stock journal rows, newest first.
    pub recent_moves: Vec<StockMoveRow>,
}

impl DashboardData {
    /// Builds the screen data from the core aggregates.
    pub fn new(
        company: impl Into<String>,
        counts: DashboardCounts,
        invoices: Vec<InvoiceOverview>,
        low_stock: Vec<LowStockRow>,
    ) -> Self {
        Self {
            company: company.into(),
            counts,
            invoices,
            low_stock,
            recent_moves: Vec::new(),
        }
    }

    /// Attaches the newest stock journal rows for the second card of the dual grid.
    pub fn with_moves(mut self, moves: Vec<StockMoveRow>) -> Self {
        self.recent_moves = moves;
        self
    }

    /// The newest stock moves, at most `limit`.
    pub fn moves(&self, limit: usize) -> impl Iterator<Item = &StockMoveRow> {
        self.recent_moves.iter().take(limit)
    }

    /// Key figures of an explicit half-open range, used by the free period.
    pub fn summary_between(&self, from: i64, to: i64, _now: i64) -> DashboardSummary {
        summarize(&self.invoices, &self.counts, from, to)
    }

    /// Key figures for a period.
    pub fn summary(&self, period: Period, now: i64) -> DashboardSummary {
        let (from, to) = period.range(now);
        summarize(&self.invoices, &self.counts, from, to)
    }

    /// The newest invoices, at most `limit`.
    pub fn recent(&self, limit: usize) -> impl Iterator<Item = &InvoiceOverview> {
        self.invoices.iter().take(limit)
    }

    /// Currency symbol of the stored invoices, `€` when there is none.
    pub fn currency(&self) -> &str {
        self.invoices
            .first()
            .map(|invoice| invoice.currency_symbol.as_str())
            .unwrap_or("€")
    }

    /// Whether the database has no contacts, products or invoices at all.
    pub fn is_empty(&self) -> bool {
        self.counts.contacts == 0 && self.counts.products == 0 && self.invoices.is_empty()
    }

    /// Deterministic sample for the gallery and the golden snapshots.
    ///
    /// The sample mirrors a small company with five invoices across three periods. Real screens
    /// always receive data through [`DashboardData::new`] from the core aggregates.
    pub fn sample(texts: &UiTexts) -> Self {
        let contact_a = texts.get("dashboard_sample_contact_a").to_string();
        let contact_b = texts.get("dashboard_sample_contact_b").to_string();
        let product_a = texts.get("dashboard_sample_product_a").to_string();
        let product_b = texts.get("dashboard_sample_product_b").to_string();

        let invoices = vec![
            sample_invoice("2026-0005", &contact_a, InvoiceStatus::Sent, 2, 178_500),
            sample_invoice("2026-0004", &contact_b, InvoiceStatus::Paid, 5, 89_250),
            sample_invoice("2026-0003", &contact_a, InvoiceStatus::Overdue, 12, 238_000),
            sample_invoice("2026-0002", &contact_b, InvoiceStatus::Draft, 20, 47_600),
            sample_invoice("2026-0001", &contact_a, InvoiceStatus::Paid, 40, 357_000),
        ];

        let low_stock = vec![
            LowStockRow {
                name: product_a.clone(),
                sku: "A-100".to_string(),
                stock: 2,
                reorder_level: 10,
                unit: "Stk".to_string(),
            },
            LowStockRow {
                name: product_b.clone(),
                sku: "B-204".to_string(),
                stock: 0,
                reorder_level: 5,
                unit: "Stk".to_string(),
            },
        ];

        Self {
            company: texts.get("dashboard_sample_company").to_string(),
            counts: DashboardCounts {
                contacts: 12,
                products: 34,
                low_stock: low_stock.len() as i64,
                inventory_cost: Money::from_cents(128_400),
                inventory_retail: Money::from_cents(246_900),
                upcoming_appointments: 3,
                pos_sales: Money::from_cents(98_400),
                pos_count: 4,
            },
            invoices,
            low_stock,
            // Two bookings of the double-entry journal, newest first, like the reference card.
            recent_moves: vec![
                StockMoveRow {
                    product_name: product_a,
                    quantity: 12,
                    inbound: true,
                    source: StockLocation::Vendors,
                    dest: StockLocation::Warehouse,
                    created_at: SAMPLE_NOW_MS - SAMPLE_DAY_MS,
                },
                StockMoveRow {
                    product_name: product_b,
                    quantity: 3,
                    inbound: false,
                    source: StockLocation::Warehouse,
                    dest: StockLocation::Customers,
                    created_at: SAMPLE_NOW_MS - 2 * SAMPLE_DAY_MS,
                },
            ],
        }
    }
}

fn sample_invoice(
    number: &str,
    contact: &str,
    status: InvoiceStatus,
    offset_days: i64,
    gross_cents: i64,
) -> InvoiceOverview {
    InvoiceOverview {
        number: number.to_string(),
        contact: contact.to_string(),
        status,
        issued_at: SAMPLE_NOW_MS - offset_days * SAMPLE_DAY_MS,
        gross: Money::from_cents(gross_cents),
        currency_symbol: "€".to_string(),
    }
}

/// State of the dashboard screen.
#[derive(Debug, Clone)]
pub struct DashboardState {
    /// Selected period of the key figures.
    pub period: Period,
    /// Start of the free range, `TT.MM.JJJJ`; empty means open.
    pub custom_from: String,
    /// End of the free range, `TT.MM.JJJJ`; empty means open.
    pub custom_to: String,
    /// Calendar popup of the start field.
    pub from_date: DateFieldState,
    /// Calendar popup of the end field.
    pub to_date: DateFieldState,
    /// Loaded data.
    pub data: DashboardData,
    /// Modules enabled in the App Store; controls which quick actions are shown.
    active_modules: Vec<AppModule>,
    /// Quick action the host has to handle, consumed by [`DashboardState::take_action`].
    action: Option<DashboardAction>,
    /// Set when the back button was activated.
    pub back: bool,
}

impl DashboardState {
    /// Creates the screen for the given data.
    pub fn new(data: DashboardData) -> Self {
        Self {
            period: Period::default(),
            custom_from: String::new(),
            custom_to: String::new(),
            from_date: DateFieldState::default(),
            to_date: DateFieldState::default(),
            data,
            active_modules: ALL_MODULES.to_vec(),
            action: None,
            back: false,
        }
    }

    /// Key figures of the selected period.
    pub fn summary(&self, now: i64) -> DashboardSummary {
        if self.period == Period::Custom {
            let from = parse_custom_day(&self.custom_from).unwrap_or(i64::MIN);
            let to = parse_custom_day(&self.custom_to)
                .map(|day| day + 86_400_000)
                .unwrap_or(i64::MAX);
            return self.data.summary_between(from, to, now);
        }
        self.data.summary(self.period, now)
    }

    /// Selects a period; the host may reload the data for it.
    pub fn set_period(&mut self, period: Period) {
        self.period = period;
    }

    /// Replaces the enabled modules, for example after an App Store change.
    pub fn set_active_modules(&mut self, modules: Vec<AppModule>) {
        self.active_modules = modules;
    }

    /// Whether a module is enabled.
    pub fn module_active(&self, module: AppModule) -> bool {
        self.active_modules.contains(&module)
    }

    /// Whether the action is offered with the current module selection.
    pub fn action_available(&self, action: DashboardAction) -> bool {
        match action.module() {
            Some(module) => self.module_active(module),
            None => true,
        }
    }

    /// Queues a quick action, used by the host and by the tests.
    pub fn queue_action(&mut self, action: DashboardAction) {
        self.action = Some(action);
    }

    /// Returns the pending quick action once.
    pub fn take_action(&mut self) -> Option<DashboardAction> {
        self.action.take()
    }
}

/// Reads a free-range day written `TT.MM.JJJJ` into Unix milliseconds.
fn parse_custom_day(text: &str) -> Option<i64> {
    let mut parts = text.trim().split('.');
    let day: u32 = parts.next()?.parse().ok()?;
    let month: u32 = parts.next()?.parse().ok()?;
    let year: i64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    let millis = date::days_from_civil(year, month, day) * 86_400_000;
    (date::civil_from_millis(millis) == (year, month, day)).then_some(millis)
}

/// Translated labels of the dashboard date pickers.
fn date_labels(texts: &UiTexts) -> DateFieldLabels<'_> {
    DateFieldLabels {
        weekdays: texts.weekday_names(),
        months: texts.month_names(),
        previous: texts.get("calendar_previous"),
        next: texts.get("calendar_next"),
    }
}

/// Catalogue key of an invoice status.
fn status_key(status: InvoiceStatus) -> &'static str {
    match status {
        InvoiceStatus::Draft => "dashboard_status_draft",
        InvoiceStatus::Sent => "dashboard_status_sent",
        InvoiceStatus::Paid => "dashboard_status_paid",
        InvoiceStatus::Overdue => "dashboard_status_overdue",
        InvoiceStatus::Cancelled => "dashboard_status_cancelled",
    }
}

/// Badge tone of an invoice status.
fn status_tone(status: InvoiceStatus) -> Tone {
    match status {
        InvoiceStatus::Draft | InvoiceStatus::Cancelled => Tone::Neutral,
        InvoiceStatus::Sent => Tone::Accent,
        InvoiceStatus::Paid => Tone::Success,
        InvoiceStatus::Overdue => Tone::Danger,
    }
}

/// Inner padding of a dashboard card: the reference uses `p-4 sm:p-5` for tiles and `p-6` for the
/// two list cards, so the compact panel stays at 16 and every wider tile at 20.
fn tile_padding(ui: &egui::Ui) -> f32 {
    if ui.available_width() < crate::components::FORM_STACK_WIDTH {
        16.0
    } else {
        20.0
    }
}

/// Paints the tinted icon tile the reference puts beside a card title.
fn icon_chip(ui: &mut egui::Ui, icon: Icon, size: f32, glyph: f32, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter().rect_filled(
        rect,
        egui::Rounding::same(size * 0.3),
        with_alpha(color, 26),
    );
    icon.draw(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(glyph)),
        color,
        1.7,
    );
}

/// Short date of an invoice row (`03.12.2026`), the format the reference prints under the number.
fn short_date(millis: i64) -> String {
    let (year, month, day) = date::civil_from_millis(millis);
    format!("{day:02}.{month:02}.{year}")
}

/// Diagonal arrow at the end of a KPI card, like the reference's `ArrowUpRight`.
const ARROW: &str = "\u{2197}";

/// One period chip of the segmented control. Returns true when it was activated.
fn period_chip(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    texts: &UiTexts,
    period: Period,
    selected: bool,
) -> bool {
    let id = egui::Id::new(("dashboard-period", period.index()));
    let focused = focus.register(id);
    let color = if selected {
        theme.accent.base
    } else {
        theme.palette.text_muted
    };
    let galley = ui.painter().layout_no_wrap(
        texts.get(period.label_key()).to_owned(),
        FontId::new(12.0, crate::theme::semibold()),
        color,
    );
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(galley.size().x + 20.0, 28.0), Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    if selected {
        ui.painter().rect(
            rect,
            egui::Rounding::same(8.0),
            theme.palette.surface,
            egui::Stroke::new(1.0_f32, theme.palette.border),
        );
    } else if response.hovered() || focused {
        ui.painter().rect_filled(
            rect,
            egui::Rounding::same(8.0),
            with_alpha(theme.palette.text, 8),
        );
    }
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, color);
    if focused {
        focus.ring(ui, theme, rect);
    }
    crate::parity::record("dashboard-period", &period.index().to_string(), rect);
    let activated = response.clicked() || focus.activate(id);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, texts.get(period.label_key())));
    response.on_hover_text(texts.get(period.label_key()));
    activated
}

/// Width the period chips occupy, so the desktop header can push them to the right edge without
/// reversing their order the way a right-to-left layout would.
fn period_chips_width(ui: &egui::Ui, texts: &UiTexts) -> f32 {
    let font = FontId::new(12.0, crate::theme::semibold());
    let mut width = 8.0;
    for period in Period::ALL {
        let galley = ui.painter().layout_no_wrap(
            texts.get(period.label_key()).to_owned(),
            font.clone(),
            ui.visuals().text_color(),
        );
        width += galley.size().x + 20.0 + 2.0;
    }
    width
}

/// The segmented period control of the reference (`bg-slate-100 p-1 rounded-xl`).
fn period_chips(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    texts: &UiTexts,
    selected: Period,
) -> Option<Period> {
    let mut chosen = None;
    egui::Frame::none()
        .fill(theme.palette.surface_muted)
        .rounding(egui::Rounding::same(12.0))
        .inner_margin(egui::Margin::same(4.0))
        .show(ui, |ui| {
            // One row like the reference, which scrolls instead of wrapping on phone widths.
            egui::ScrollArea::horizontal()
                .id_source("dashboard-period-scroll")
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for period in Period::ALL {
                            if period_chip(ui, theme, focus, texts, period, period == selected) {
                                chosen = Some(period);
                            }
                        }
                    });
                });
        });
    chosen
}

/// Title block of the reference dashboard: heading, subtitle and the period control on one row,
/// separated from the cards by a hairline.
fn page_header(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut DashboardState,
) -> Option<Period> {
    let mut chosen = None;
    let wide = ui.available_width() >= crate::components::FORM_STACK_WIDTH;
    let subtitle = texts.get("dashboard_subtitle").to_string();
    if wide {
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 320.0).max(200.0);
            ui.vertical(|ui| {
                ui.set_max_width(width);
                heading(ui, theme, texts, &subtitle, true);
            });
            let chips = period_chips_width(ui, texts);
            ui.add_space((ui.available_width() - chips).max(0.0));
            if let Some(period) = period_chips(ui, theme, focus, texts, state.period) {
                chosen = Some(period);
            }
        });
    } else {
        ui.vertical(|ui| {
            ui.set_max_width(ui.available_width());
            heading(ui, theme, texts, &subtitle, false);
            ui.add_space(SETTINGS_ROW_GAP);
            if let Some(period) = period_chips(ui, theme, focus, texts, state.period) {
                chosen = Some(period);
            }
        });
    }
    if state.period == Period::Custom {
        ui.add_space(SETTINGS_ROW_GAP);
        custom_dates(ui, theme, focus, texts, state);
    }
    ui.add_space(SETTINGS_ROW_GAP);
    let (rule, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .rect_filled(rule, egui::Rounding::same(0.0), theme.palette.border);
    chosen
}

/// The two custom-period date fields, stacked on phone widths like the reference.
#[allow(clippy::too_many_arguments)]
fn custom_dates(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    texts: &UiTexts,
    state: &mut DashboardState,
) {
    let labels = date_labels(texts);
    let from_label = texts.get("dashboard_date_start").to_string();
    let to_label = texts.get("dashboard_date_end").to_string();
    if ui.available_width() < 560.0 {
        let width = ui.available_width();
        ui.allocate_ui_with_layout(Vec2::new(width, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(width);
            date_field(
                ui,
                theme,
                focus,
                &mut state.from_date,
                &mut state.custom_from,
                &from_label,
                "TT.MM.JJJJ",
                &labels,
            );
        });
        ui.add_space(SETTINGS_ROW_GAP);
        ui.allocate_ui_with_layout(Vec2::new(width, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(width);
            date_field(
                ui,
                theme,
                focus,
                &mut state.to_date,
                &mut state.custom_to,
                &to_label,
                "TT.MM.JJJJ",
                &labels,
            );
        });
        return;
    }
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(Vec2::new(170.0, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(170.0);
            date_field(
                ui,
                theme,
                focus,
                &mut state.from_date,
                &mut state.custom_from,
                &from_label,
                "TT.MM.JJJJ",
                &labels,
            );
        });
        ui.add_space(8.0);
        ui.label(
            RichText::new(texts.get("dashboard_date_to"))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
        ui.add_space(8.0);
        ui.allocate_ui_with_layout(Vec2::new(170.0, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(170.0);
            date_field(
                ui,
                theme,
                focus,
                &mut state.to_date,
                &mut state.custom_to,
                &to_label,
                "TT.MM.JJJJ",
                &labels,
            );
        });
    });
}

/// Heading and subtitle of the page header.
fn heading(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, subtitle: &str, truncate: bool) {
    // The reference title wraps on a narrow page; the one-line ellipsis is only for the desktop row
    // that shares its width with the period control.
    ui.add(
        egui::Label::new(
            RichText::new(texts.get("dashboard_title"))
                .size(20.0)
                .family(crate::theme::semibold())
                .color(theme.palette.text),
        )
        .truncate(truncate),
    );
    ui.add(
        egui::Label::new(
            RichText::new(subtitle)
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        )
        .truncate(truncate),
    );
}

/// Small status mark in front of a KPI hint, matching the reference footers: the checked circle of
/// "paid", the receipt of "POS orders" and the pulsing dot of "below minimum".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HintMark {
    /// `CheckCircle2` of the reference: the good case of a card.
    Checked,
    /// `Receipt` of the reference: the POS order count.
    Receipt,
    /// Rose dot of the reference's low-stock footer; it pulses like `animate-ping`.
    Alert,
}

/// Static description of one KPI card.
struct KpiCard<'a> {
    id: &'static str,
    label: &'a str,
    value: String,
    /// Small unit printed after the value (`aktive Artikel`).
    suffix: Option<&'a str>,
    hint: String,
    /// Colour of the value; `None` keeps the strong text colour like the reference, which only
    /// paints the receivables amber.
    value_tone: Option<Tone>,
    hint_tone: Tone,
    /// Small status mark in front of the hint (`CheckCircle2`/`Receipt`/dot of the reference).
    mark: Option<HintMark>,
    /// Colour of the icon tile; the reference tints the cash and stock tiles amber.
    icon_tone: Tone,
    icon: Icon,
    action: DashboardAction,
}

/// Paints the small status mark in front of a KPI hint and returns its rect, so the tests can
/// check presence and alignment.
fn hint_mark(ui: &mut egui::Ui, mark: HintMark, color: egui::Color32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
    let center = rect.center();
    match mark {
        HintMark::Checked => {
            ui.painter()
                .circle_stroke(center, 5.5, egui::Stroke::new(1.2_f32, color));
            Icon::Check.draw(
                ui.painter(),
                Rect::from_center_size(center, Vec2::splat(7.0)),
                color,
                1.7,
            );
        }
        HintMark::Receipt => Icon::Receipt.draw(
            ui.painter(),
            Rect::from_center_size(center, Vec2::splat(11.0)),
            color,
            1.6,
        ),
        HintMark::Alert => {
            // `animate-ping` of the reference: the solid rose dot stays and a ring grows out of it
            // while it fades, one cycle per second. The phase follows the frame clock and the
            // frame asks for a follow-up paint so the ring moves even while nothing else happens.
            ui.painter().circle_filled(center, 3.6, color);
            let time = ui.ctx().input(|input| input.time);
            let phase = (time - time.floor()) as f32;
            let radius = 5.6 + phase * 3.2;
            let alpha = (90.0 * (1.0 - phase)).round() as u8;
            ui.painter().circle_stroke(
                center,
                radius,
                egui::Stroke::new(1.0_f32, with_alpha(color, alpha)),
            );
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(40));
        }
    }
    rect
}

/// One clickable KPI card: label and icon tile, value, hint. The whole card is the target, like the
/// reference's `onClick` cards, and it says so with the pointer and a focus ring.
fn kpi_card(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    kpi: &KpiCard<'_>,
    action: &mut Option<DashboardAction>,
) {
    let padding = tile_padding(ui);
    let inner = card_padded(ui, theme, padding, |ui| {
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 40.0).max(40.0);
            ui.allocate_ui_with_layout(
                Vec2::new(width, 32.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    // A long KPI name ("POS revenue (Cash register)", "Gesamtumsatz
                    // (Abrechnungen)") wraps inside the 32 point label slot instead of ending in
                    // an ellipsis at five cards per row. The slot height keeps every card equal.
                    ui.add(
                        egui::Label::new(
                            RichText::new(kpi.label)
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                        )
                        .wrap(true),
                    );
                },
            );
            ui.add_space((ui.available_width() - 32.0).max(0.0));
            icon_chip(ui, kpi.icon, 32.0, 16.0, kpi.icon_tone.color(theme));
        });
        // `mt-2.5` between the label row and the value, `mt-2` between value and hint.
        ui.add_space(10.0);
        let shown_value = crate::motion::count_text(
            ui.ctx(),
            egui::Id::new(("dashboard-kpi-count", kpi.id)),
            kpi.value.as_str(),
            crate::motion::COUNT_SECONDS,
        );
        ui.horizontal(|ui| {
            ui.add(
                egui::Label::new(
                    // Proportional bold, not the monospace face: the mono digits of a currency
                    // amount spread so wide that "9.103,50 €" read as separate characters.
                    RichText::new(shown_value).size(FONT_TITLE).strong().color(
                        kpi.value_tone
                            .map_or(theme.palette.text, |tone| tone.color(theme)),
                    ),
                )
                .truncate(true),
            );
            if let Some(suffix) = kpi.suffix {
                ui.add(
                    egui::Label::new(
                        RichText::new(suffix)
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    )
                    .truncate(true),
                );
            }
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let hint_color = kpi.hint_tone.color(theme);
            let mark_width = if kpi.mark.is_some() { 18.0 } else { 0.0 };
            let arrow_width = 14.0;
            let width = (ui.available_width() - arrow_width - mark_width).max(40.0);
            ui.allocate_ui_with_layout(
                Vec2::new(width, 16.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    if let Some(mark) = kpi.mark {
                        let rect = hint_mark(ui, mark, hint_color);
                        crate::parity::record("dashboard-kpi-mark", kpi.id, rect);
                        ui.add_space(4.0);
                    }
                    let label = ui.add(
                        egui::Label::new(
                            RichText::new(kpi.hint.as_str())
                                .size(FONT_SMALL)
                                .color(hint_color),
                        )
                        .truncate(true),
                    );
                    crate::parity::record("dashboard-kpi-hint", kpi.id, label.rect);
                },
            );
            ui.add_space((ui.available_width() - arrow_width).max(0.0));
            ui.add(
                egui::Label::new(
                    RichText::new(ARROW)
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                )
                .truncate(true),
            );
        });
    });
    let rect = inner.response.rect;
    let id = egui::Id::new(("dashboard-kpi", kpi.id));
    let focused = focus.register(id);
    let response = ui.interact(rect, id, Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    if response.hovered() || focused {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        ui.painter().rect_stroke(
            rect.shrink(0.5),
            egui::Rounding::same(RADIUS_CARD),
            egui::Stroke::new(1.0_f32, theme.accent.border),
        );
    }
    if focused {
        focus.ring(ui, theme, rect);
    }
    crate::parity::record("dashboard-kpi", kpi.id, rect);
    let activated = response.clicked() || focus.activate(id);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, kpi.label));
    response.on_hover_text(kpi.hint.clone());
    if activated {
        *action = Some(kpi.action);
    }
}

/// Small text link in a card header (`Alle Rechnungen ›`), reported when activated.
fn card_link(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    id: &'static str,
    label: &str,
    color: egui::Color32,
) -> bool {
    let widget_id = egui::Id::new(("dashboard-link", id));
    let focused = focus.register(widget_id);
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::new(FONT_SMALL, crate::theme::semibold()),
        color,
    );
    let arrow_galley = ui.painter().layout_no_wrap(
        "›".to_owned(),
        FontId::new(11.0, crate::theme::semibold()),
        color,
    );
    let width = galley.size().x + 4.0 + arrow_galley.size().x + 16.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::click());
    if response.clicked() {
        focus.set_focus(Some(widget_id));
    }
    let text_pos = Pos2::new(rect.left() + 4.0, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(text_pos, galley, color);
    ui.painter().galley(
        Pos2::new(
            text_pos.x + width - arrow_galley.size().x - 8.0,
            rect.center().y - arrow_galley.size().y / 2.0,
        ),
        arrow_galley,
        color,
    );
    if response.hovered() || focused {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        let underline = Rect::from_min_size(
            Pos2::new(text_pos.x, rect.bottom() - 6.0),
            Vec2::new(width - 22.0, 1.0),
        );
        ui.painter()
            .rect_filled(underline, egui::Rounding::same(0.5), color);
    }
    if focused {
        focus.ring(ui, theme, rect);
    }
    crate::parity::record("dashboard-link", id, rect);
    let activated = response.clicked() || focus.activate(widget_id);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, label));
    response.on_hover_text(label);
    activated
}

/// Header of a list card: icon tile, title and subtitle, an optional link on the right, hairline.
fn list_header(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    icon: Icon,
    title: &str,
    subtitle: &str,
    link: Option<(&'static str, &str, egui::Color32)>,
) -> bool {
    let mut activated = false;
    let link_width = link
        .as_ref()
        .map(|(_, label, _)| label.chars().count() as f32 * 6.5 + 30.0)
        .unwrap_or(0.0);
    ui.horizontal(|ui| {
        icon_chip(ui, icon, 36.0, 18.0, theme.accent.base);
        ui.add_space(SETTINGS_ROW_GAP);
        let width = (ui.available_width() - link_width).max(100.0);
        ui.allocate_ui_with_layout(
            Vec2::new(width, 36.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(title)
                            .size(FONT_BODY)
                            .family(crate::theme::semibold())
                            .color(theme.palette.text),
                    )
                    .truncate(true),
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(subtitle)
                            .size(11.0)
                            .color(theme.palette.text_muted),
                    )
                    .truncate(true),
                );
            },
        );
        if let Some((id, label, color)) = link {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                activated = card_link(ui, theme, focus, id, label, color);
            });
        }
    });
    ui.add_space(SETTINGS_ROW_GAP);
    let (rule, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .rect_filled(rule, egui::Rounding::same(0.0), theme.palette.border);
    ui.add_space(SETTINGS_ROW_GAP);
    activated
}

/// Full width footer action of a list card (`w-full py-2.5 rounded-xl`).
fn footer_button(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    id: &'static str,
    label: &str,
) -> bool {
    let widget_id = egui::Id::new(("dashboard-footer", id));
    let focused = focus.register(widget_id);
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::click());
    if response.clicked() {
        focus.set_focus(Some(widget_id));
    }
    let hot = response.hovered() || focused;
    ui.painter().rect(
        rect,
        egui::Rounding::same(RADIUS_CONTROL),
        if hot {
            theme.accent.light
        } else {
            theme.palette.surface_muted
        },
        egui::Stroke::new(1.0_f32, theme.palette.border),
    );
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::new(FONT_SMALL, crate::theme::semibold()),
        theme.palette.text,
    );
    ui.painter().galley(
        rect.center() - galley.size() / 2.0,
        galley,
        theme.palette.text,
    );
    if hot {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if focused {
        focus.ring(ui, theme, rect);
    }
    crate::parity::record("dashboard-footer", id, rect);
    let activated = response.clicked() || focus.activate(widget_id);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, label));
    response.on_hover_text(label);
    activated
}

/// One launchpad card of the reference: icon tile, title, description and a chevron.
#[allow(clippy::too_many_arguments)]
fn launch_card(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    id: &'static str,
    icon: Icon,
    title: &str,
    desc: &str,
    action: DashboardAction,
    target: &mut Option<DashboardAction>,
) {
    let inner = card_padded(ui, theme, 16.0, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            // `p-2` around a 16 px glyph: a 32 px tile, like the KPI cards.
            icon_chip(ui, icon, 32.0, 16.0, theme.accent.base);
            ui.add_space(12.0);
            // Room for a two-line description: "Wareneingang oder Umbuchung" needs it, and
            // the fixed height keeps all four cards of the row the same size.
            let width = (ui.available_width() - 22.0).max(60.0);
            ui.allocate_ui_with_layout(
                Vec2::new(width, 56.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(title)
                                .size(FONT_SMALL)
                                .family(crate::theme::semibold())
                                .color(theme.palette.text),
                        )
                        .truncate(true),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(desc)
                                .size(11.0)
                                .color(theme.palette.text_muted),
                        )
                        .wrap(true),
                    );
                },
            );
            // `ArrowRight` of the reference, in the accent with the muted rest opacity.
            ui.painter().text(
                Pos2::new(ui.max_rect().right() - 10.0, ui.max_rect().center().y),
                egui::Align2::CENTER_CENTER,
                "\u{2192}",
                FontId::new(14.0, crate::theme::semibold()),
                with_alpha(theme.accent.base, 140),
            );
        });
    });
    let rect = inner.response.rect;
    let widget_id = egui::Id::new(("dashboard-launch", id));
    let focused = focus.register(widget_id);
    let response = ui.interact(rect, widget_id, Sense::click());
    if response.clicked() {
        focus.set_focus(Some(widget_id));
    }
    if response.hovered() || focused {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        ui.painter().rect_stroke(
            rect.shrink(0.5),
            egui::Rounding::same(RADIUS_CARD),
            egui::Stroke::new(1.0_f32, theme.accent.border),
        );
    }
    if focused {
        focus.ring(ui, theme, rect);
    }
    crate::parity::record("dashboard-launch", id, rect);
    let activated = response.clicked() || focus.activate(widget_id);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, title));
    response.on_hover_text(format!("{title} · {desc}"));
    if activated {
        *target = Some(action);
    }
}

/// Draws the compact empty state of a list card.
fn card_empty(ui: &mut egui::Ui, theme: &Theme, icon: Icon, title: &str, hint: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(12.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
        icon.draw(
            ui.painter(),
            Rect::from_center_size(rect.center(), Vec2::splat(24.0)),
            with_alpha(theme.palette.text_muted, 130),
            1.6,
        );
        ui.add_space(6.0);
        ui.add(
            egui::Label::new(
                RichText::new(title)
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            )
            .truncate(true),
        );
        ui.add(
            egui::Label::new(
                RichText::new(hint)
                    .size(11.0)
                    .color(with_alpha(theme.palette.text_muted, 180)),
            )
            .truncate(true),
        );
        ui.add_space(8.0);
    });
}

/// Recent invoices card of the reference dual grid.
fn invoices_card(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    data: &DashboardData,
    list_height: Option<f32>,
) -> Option<DashboardAction> {
    let mut action = None;
    card_padded(ui, theme, SETTINGS_CARD_PADDING, |ui| {
        if list_header(
            ui,
            theme,
            focus,
            Icon::Receipt,
            texts.get("dashboard_recent_invoices"),
            texts.get("dashboard_recent_sub"),
            Some((
                "all-invoices",
                texts.get("dashboard_recent_all"),
                theme.accent.base,
            )),
        ) {
            action = Some(DashboardAction::OpenInvoices);
        }
        let list_top = ui.cursor().top();
        let rows: Vec<&InvoiceOverview> = data.recent(4).collect();
        if rows.is_empty() {
            card_empty(
                ui,
                theme,
                Icon::Receipt,
                texts.get("dashboard_no_invoices"),
                texts.get("dashboard_no_invoices_hint"),
            );
        } else {
            for (index, invoice) in rows.iter().enumerate() {
                if index > 0 {
                    let (rule, _) = ui
                        .allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
                    ui.painter().rect_filled(
                        rule,
                        egui::Rounding::same(0.0),
                        with_alpha(theme.palette.border, 160),
                    );
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let width = (ui.available_width() - 96.0).max(80.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(width, 44.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&invoice.number)
                                            .size(FONT_SMALL)
                                            .family(crate::theme::semibold())
                                            .color(theme.palette.text),
                                    )
                                    .truncate(true),
                                );
                                badge(
                                    ui,
                                    theme,
                                    texts.get(status_key(invoice.status)),
                                    status_tone(invoice.status),
                                );
                            });
                            let contact = if invoice.contact.is_empty() {
                                texts.get("dashboard_col_customer")
                            } else {
                                invoice.contact.as_str()
                            };
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!(
                                        "{} · {}",
                                        contact,
                                        short_date(invoice.issued_at)
                                    ))
                                    .size(11.0)
                                    .color(theme.palette.text_muted),
                                )
                                .truncate(true),
                            );
                        },
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(
                                    invoice.gross.format_localized(&invoice.currency_symbol),
                                )
                                .size(FONT_SMALL)
                                .family(crate::theme::mono_bold())
                                .color(theme.palette.text),
                            )
                            .truncate(true),
                        );
                    });
                });
            }
        }
        // Both cards of the desktop dual grid share one list height, so their footers line up even
        // when one list is empty and the other has rows.
        if let Some(height) = list_height {
            let used = ui.cursor().top() - list_top;
            ui.add_space((height - used).max(0.0));
        }
        ui.add_space(SETTINGS_ROW_GAP);
        if footer_button(
            ui,
            theme,
            focus,
            "new-invoice",
            texts.get("dashboard_new_invoice_btn"),
        ) {
            action = Some(DashboardAction::NewInvoice);
        }
    });
    action
}

/// Short label key of a stock location, matching the journal screen.
fn location_key(location: StockLocation) -> &'static str {
    match location {
        StockLocation::Vendors => "stock_journal_location_vendors",
        StockLocation::Warehouse => "stock_journal_location_warehouse",
        StockLocation::Customers => "stock_journal_location_customers",
        StockLocation::InventoryLoss => "stock_journal_location_loss",
        StockLocation::Scrap => "stock_journal_location_scrap",
    }
}

/// "Recent stock moves" card of the reference dual grid (`Dashboard.tsx`, card 2).
///
/// Until this card existed the invoice card spanned the row and the dashboard ended there, which
/// the reference does not do: it pairs the invoices with the newest double-entry bookings.
fn stock_moves_card(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    data: &DashboardData,
    list_height: Option<f32>,
) -> Option<DashboardAction> {
    let mut action = None;
    card_padded(ui, theme, SETTINGS_CARD_PADDING, |ui| {
        if list_header(
            ui,
            theme,
            focus,
            Icon::Layers,
            texts.get("dashboard_recent_moves"),
            texts.get("dashboard_recent_moves_sub"),
            Some((
                "stock-journal",
                texts.get("dashboard_recent_moves_all"),
                theme.accent.base,
            )),
        ) {
            action = Some(DashboardAction::OpenStock);
        }
        let list_top = ui.cursor().top();
        let rows: Vec<&StockMoveRow> = data.moves(4).collect();
        if rows.is_empty() {
            card_empty(
                ui,
                theme,
                Icon::Layers,
                texts.get("dashboard_empty_moves"),
                texts.get("dashboard_empty_moves_hint"),
            );
            if button(
                ui,
                theme,
                focus,
                texts.get("dashboard_empty_moves_cta"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                action = Some(DashboardAction::OpenStock);
            }
        } else {
            for (index, row) in rows.iter().enumerate() {
                if index > 0 {
                    let (rule, _) = ui
                        .allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
                    ui.painter().rect_filled(
                        rule,
                        egui::Rounding::same(0.0),
                        with_alpha(theme.palette.border, 160),
                    );
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let width = (ui.available_width() - 100.0).max(80.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(width, 40.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&row.product_name)
                                        .size(FONT_SMALL)
                                        .family(crate::theme::semibold())
                                        .color(theme.palette.text),
                                )
                                .truncate(true),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!(
                                        "{} → {}",
                                        texts.get(location_key(row.source)),
                                        texts.get(location_key(row.dest))
                                    ))
                                    .size(11.0)
                                    .color(theme.palette.text_muted),
                                )
                                .truncate(true),
                            );
                        },
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.vertical(|ui| {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let sign = if row.inbound { "+" } else { "−" };
                                    let tone = if row.inbound {
                                        theme.accent.base
                                    } else {
                                        theme.palette.warning
                                    };
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(format!(
                                                "{sign}{} {}",
                                                row.quantity,
                                                texts.get("dashboard_unit_pieces")
                                            ))
                                            .size(FONT_SMALL)
                                            .family(crate::theme::mono_bold())
                                            .color(tone),
                                        )
                                        .truncate(true),
                                    );
                                },
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(short_date(row.created_at))
                                            .size(10.0)
                                            .color(theme.palette.text_muted),
                                    );
                                },
                            );
                        });
                    });
                });
            }
        }
        if let Some(height) = list_height {
            let used = ui.cursor().top() - list_top;
            ui.add_space((height - used).max(0.0));
        }
        ui.add_space(SETTINGS_ROW_GAP);
        if footer_button(
            ui,
            theme,
            focus,
            "book-stock",
            texts.get("dashboard_booking_btn"),
        ) {
            action = Some(DashboardAction::OpenStock);
        }
    });
    action
}

/// Amber warn centre of the reference: a header with icon tile and a catalogue link, then one
/// card per product below its reorder level.
fn warn_center(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    data: &DashboardData,
) -> Option<DashboardAction> {
    let mut action = None;
    egui::Frame::none()
        .fill(with_alpha(theme.palette.warning, 16))
        .stroke(Stroke::new(1.0_f32, with_alpha(theme.palette.warning, 80)))
        .rounding(Rounding::same(RADIUS_CARD))
        .inner_margin(egui::Margin::same(SETTINGS_CARD_PADDING))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (tile, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                ui.painter().rect(
                    tile,
                    Rounding::same(10.0),
                    theme.palette.warning,
                    Stroke::NONE,
                );
                Icon::Warning.draw(
                    ui.painter(),
                    Rect::from_center_size(tile.center(), Vec2::splat(19.0)),
                    crate::theme::contrast_text(theme.palette.warning),
                    1.8,
                );
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} ({})",
                            texts.get("dashboard_reorder_title"),
                            data.low_stock.len()
                        ))
                        .size(FONT_BODY)
                        .family(crate::theme::semibold())
                        .color(theme.palette.text),
                    );
                    ui.label(
                        RichText::new(texts.get("dashboard_reorder_sub"))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("dashboard_reorder_all"),
                        ButtonVariant::Ghost,
                    )
                    .activated
                    {
                        action = Some(DashboardAction::OpenProducts);
                    }
                });
            });
            ui.add_space(12.0);
            let available = ui.available_width();
            let per_row = if available < 480.0 {
                1
            } else if available < 760.0 {
                2
            } else {
                3
            };
            let mut index = 0;
            while index < data.low_stock.len() {
                let count = per_row.min(data.low_stock.len() - index);
                ui.columns(count, |columns| {
                    for (slot, row) in data.low_stock[index..index + count].iter().enumerate() {
                        egui::Frame::none()
                            .fill(theme.palette.surface)
                            .stroke(Stroke::new(1.0_f32, with_alpha(theme.palette.warning, 70)))
                            .rounding(Rounding::same(10.0))
                            .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                            .show(&mut columns[slot], |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let width = (ui.available_width() - 118.0).max(60.0);
                                    ui.allocate_ui_with_layout(
                                        Vec2::new(width, 36.0),
                                        egui::Layout::top_down(egui::Align::Min),
                                        |ui| {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(&row.name)
                                                        .size(FONT_SMALL)
                                                        .family(crate::theme::semibold())
                                                        .color(theme.palette.text),
                                                )
                                                .truncate(true),
                                            );
                                            ui.label(
                                                RichText::new(format!("SKU: {}", row.sku))
                                                    .size(10.0)
                                                    .color(theme.palette.text_muted),
                                            );
                                        },
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(Align::Center),
                                        |ui| {
                                            if crate::components::icon_button(
                                                ui,
                                                theme,
                                                focus,
                                                Icon::Package,
                                                texts.get("dashboard_reorder_book"),
                                            )
                                            .activated
                                            {
                                                action = Some(DashboardAction::OpenProducts);
                                            }
                                            ui.vertical(|ui| {
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        badge(
                                                            ui,
                                                            theme,
                                                            &format!("{} {}", row.stock, row.unit),
                                                            Tone::Danger,
                                                        );
                                                    },
                                                );
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "Min.: {}",
                                                                row.reorder_level
                                                            ))
                                                            .size(10.0)
                                                            .color(theme.palette.text_muted),
                                                        );
                                                    },
                                                );
                                            });
                                        },
                                    );
                                });
                            });
                    }
                });
                ui.add_space(8.0);
                index += count;
            }
        });
    action
}

/// Renders dashboard in the full application work area.
pub fn dashboard(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut DashboardState,
    now: i64,
) {
    egui::CentralPanel::default()
        .frame(
            egui::Frame::none()
                .fill(theme.palette.background)
                .inner_margin(egui::Margin::same(24.0)),
        )
        .show(ctx, |ui| {
            dashboard_window(ctx, true, ui, theme, texts, focus, state, now);
        });
}

/// Renders dashboard inside one native desktop child window.
#[allow(clippy::too_many_arguments)]
pub fn dashboard_window(
    ctx: &Context,
    active: bool,
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut DashboardState,
    now: i64,
) {
    let _ = active;
    let summary = state.summary(now);
    let symbol = state.data.currency().to_string();
    let narrow = ui.available_width() < crate::components::FORM_STACK_WIDTH;
    let page_padding = if narrow { 16.0 } else { 24.0 };
    egui::ScrollArea::vertical().show(ui, |ui| {
        // The scroll content reports more width than the padded page; without this the last KPI
        // card and the invoice amounts were cut at the window edge.
        ui.set_width(ui.available_width() - page_padding);
        // The reference page has no second title bar: the window chrome already names the app, so
        // the content starts with the heading and the period control.
        ui.add_space(page_padding * 0.5);
        let mut pending: Option<DashboardAction> = None;
        if let Some(period) = page_header(ui, theme, texts, focus, state) {
            state.set_period(period);
            ctx.request_repaint();
        }

        ui.add_space(SETTINGS_SECTION_GAP);
        if state.data.is_empty() {
            card_padded(ui, theme, SETTINGS_CARD_PADDING, |ui| {
                empty_state(
                    ui,
                    theme,
                    texts.get("dashboard_empty_title"),
                    texts.get("dashboard_empty_hint"),
                );
            });
            ui.add_space(SETTINGS_SECTION_GAP);
        }

        let paid_hint = format!(
            "{} {}",
            summary.paid.format_localized(&symbol),
            texts.get("dashboard_revenue_paid")
        );
        let open_hint = format!(
            "{} {}",
            summary.open_invoices,
            texts.get("dashboard_open_count")
        );
        let pos_sales = state.data.counts.pos_sales.format_localized(&symbol);
        let pos_hint = format!(
            "{} {}",
            state.data.counts.pos_count,
            texts.get("dashboard_pos_orders")
        );
        let retail_hint = format!(
            "{} {}",
            texts.get("dashboard_inventory_retail_short"),
            state.data.counts.inventory_retail.format_localized(&symbol)
        );
        let low_stock = state.data.counts.low_stock;
        let catalog_hint = if low_stock > 0 {
            format!("{} {}", low_stock, texts.get("dashboard_low_stock_count"))
        } else {
            texts.get("dashboard_stock_ok").to_string()
        };
        let kpis = [
            KpiCard {
                id: "revenue",
                label: texts.get("dashboard_revenue"),
                value: summary.gross.format_localized(&symbol),
                suffix: None,
                hint: paid_hint,
                value_tone: None,
                hint_tone: Tone::Success,
                mark: Some(HintMark::Checked),
                icon: Icon::TrendingUp,
                icon_tone: Tone::Accent,
                action: DashboardAction::OpenAccounting,
            },
            KpiCard {
                id: "open",
                label: texts.get("dashboard_open_amount"),
                value: summary.open.format_localized(&symbol),
                suffix: None,
                hint: open_hint,
                value_tone: Some(Tone::Warning),
                hint_tone: Tone::Neutral,
                mark: None,
                icon: Icon::Receipt,
                icon_tone: Tone::Accent,
                action: DashboardAction::OpenInvoices,
            },
            KpiCard {
                id: "pos",
                label: texts.get("dashboard_pos_revenue"),
                value: pos_sales,
                suffix: None,
                hint: pos_hint,
                value_tone: None,
                hint_tone: Tone::Accent,
                mark: Some(HintMark::Receipt),
                icon: Icon::Bag,
                icon_tone: Tone::Warning,
                action: DashboardAction::OpenPos,
            },
            KpiCard {
                id: "inventory",
                label: texts.get("dashboard_inventory"),
                value: summary.inventory_cost.format_localized(&symbol),
                suffix: None,
                hint: retail_hint,
                value_tone: None,
                hint_tone: Tone::Neutral,
                mark: None,
                icon: Icon::Layers,
                icon_tone: Tone::Warning,
                action: DashboardAction::OpenProducts,
            },
            KpiCard {
                id: "products",
                label: texts.get("dashboard_products"),
                value: summary.products.to_string(),
                suffix: Some(texts.get("dashboard_products_active")),
                hint: catalog_hint,
                value_tone: None,
                hint_tone: if low_stock > 0 {
                    Tone::Danger
                } else {
                    Tone::Success
                },
                mark: Some(if low_stock > 0 {
                    HintMark::Alert
                } else {
                    HintMark::Checked
                }),
                icon: Icon::Package,
                icon_tone: if low_stock > 0 {
                    Tone::Danger
                } else {
                    Tone::Warning
                },
                action: DashboardAction::OpenProducts,
            },
        ];
        // `repeat(auto-fit, minmax(200px, 1fr))`: as many cards as fit; the last row shares its
        // width between the remaining cards instead of leaving holes. At 210 the five metrics
        // missed the fifth column by four points and the last card sat alone on its own row.
        let available = ui.available_width();
        let per_row = if available < 424.0 {
            1
        } else {
            (((available + SETTINGS_GROUP_GAP) / (200.0 + SETTINGS_GROUP_GAP)).floor() as usize)
                .clamp(1, 5)
        };
        let mut action: Option<DashboardAction> = None;
        let mut index = 0;
        while index < kpis.len() {
            let count = per_row.min(kpis.len() - index);
            // Keep every row on the same column grid: the last two cards do not stretch to half
            // the page while the first row has three columns (`repeat(auto-fit, ...)`).
            ui.columns(per_row, |columns| {
                for (slot, kpi) in kpis[index..index + count].iter().enumerate() {
                    kpi_card(&mut columns[slot], theme, focus, kpi, &mut action);
                }
            });
            index += count;
            ui.add_space(SETTINGS_GROUP_GAP);
        }
        if action.is_some() {
            pending = action;
        }

        ui.add_space(SETTINGS_SECTION_GAP - SETTINGS_GROUP_GAP);
        ui.add(
            egui::Label::new(
                RichText::new(texts.get("dashboard_quick_actions"))
                    .size(FONT_BODY)
                    .family(crate::theme::semibold())
                    .color(theme.palette.text),
            )
            .truncate(true),
        );
        ui.add(
            egui::Label::new(
                RichText::new(texts.get("dashboard_launch_hint"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            )
            .truncate(true),
        );
        ui.add_space(12.0);
        let launch = [
            (
                "invoice",
                Icon::FileText,
                texts.get("dashboard_action_invoice"),
                texts.get("dashboard_launch_invoice_desc"),
                DashboardAction::NewInvoice,
            ),
            (
                "pos",
                Icon::Bag,
                texts.get("dashboard_action_pos"),
                texts.get("dashboard_launch_pos_desc"),
                DashboardAction::OpenPos,
            ),
            (
                "contact",
                Icon::User,
                texts.get("dashboard_action_contact"),
                texts.get("dashboard_launch_contact_desc"),
                DashboardAction::NewContact,
            ),
            (
                "stock",
                Icon::Layers,
                texts.get("dashboard_action_stock"),
                texts.get("dashboard_launch_stock_desc"),
                DashboardAction::OpenStock,
            ),
        ];
        let launch_columns = if available < SETTINGS_FIELD_STACK {
            1
        } else if available < 1000.0 {
            2
        } else {
            4
        };
        let mut launch_action: Option<DashboardAction> = None;
        for chunk in launch.chunks(launch_columns) {
            ui.columns(chunk.len(), |columns| {
                for (slot, (id, icon, title, desc, action)) in chunk.iter().enumerate() {
                    launch_card(
                        &mut columns[slot],
                        theme,
                        focus,
                        id,
                        *icon,
                        title,
                        desc,
                        *action,
                        &mut launch_action,
                    );
                }
            });
            ui.add_space(SETTINGS_GROUP_GAP);
        }
        if launch_action.is_some() {
            pending = launch_action;
        }

        ui.add_space(SETTINGS_SECTION_GAP - SETTINGS_GROUP_GAP);
        // Warn-Center of the reference: an amber panel above the journal cards.
        if !state.data.low_stock.is_empty() {
            if let Some(action) = warn_center(ui, theme, texts, focus, &state.data) {
                pending = Some(action);
            }
            ui.add_space(SETTINGS_SECTION_GAP);
        }
        // The reference pairs the invoice card with the stock-move card in one row
        // (`md:grid-cols-2`); narrow windows stack the two cards like the reference does below
        // the medium breakpoint. Both cards share the list height so their footers line up.
        let dual_row = ui.available_width() >= 760.0;
        // Both cards pad their list to the height of the longer one, so the footers line up even
        // when one list is empty (measured: an invoice row is 86 points, a move row 48).
        let longer = state
            .data
            .recent(4)
            .count()
            .max(state.data.moves(4).count());
        let list_height = dual_row.then_some(longer as f32 * 86.0);
        if dual_row {
            let mut list_action = None;
            ui.columns(2, |columns| {
                list_action = invoices_card(
                    &mut columns[0],
                    theme,
                    texts,
                    focus,
                    &state.data,
                    list_height,
                );
                if let Some(action) = stock_moves_card(
                    &mut columns[1],
                    theme,
                    texts,
                    focus,
                    &state.data,
                    list_height,
                ) {
                    list_action = Some(action);
                }
            });
            if list_action.is_some() {
                pending = list_action;
            }
        } else {
            if let Some(action) = invoices_card(ui, theme, texts, focus, &state.data, None) {
                pending = Some(action);
            }
            ui.add_space(SETTINGS_GROUP_GAP);
            if let Some(action) = stock_moves_card(ui, theme, texts, focus, &state.data, None) {
                pending = Some(action);
            }
        }
        ui.add_space(page_padding);
        if let Some(action) = pending {
            state.queue_action(action);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_state() -> DashboardState {
        let texts =
            UiTexts::embedded(socdof_core::domain::settings::Language::De).expect("catalogue");
        DashboardState::new(DashboardData::sample(&texts))
    }

    /// Regions of one frame that carry `kind`, in paint order.
    fn recorded_regions(kind: &str) -> Vec<(String, egui::Rect)> {
        let snapshot: serde_json::Value =
            serde_json::from_str(&crate::parity::snapshot()).expect("parity snapshot");
        snapshot["regions"]
            .as_array()
            .expect("regions")
            .iter()
            .filter(|region| region["kind"] == kind)
            .map(|region| {
                let rect = region["rect"].as_array().expect("rect");
                let value = |index: usize| rect[index].as_f64().expect("number") as f32;
                (
                    region["id"].as_str().expect("id").to_string(),
                    egui::Rect::from_min_size(
                        egui::pos2(value(0), value(1)),
                        egui::vec2(value(2), value(3)),
                    ),
                )
            })
            .collect()
    }

    fn render(state: &mut DashboardState) -> egui::FullOutput {
        crate::parity::begin_frame();
        let ctx = crate::theme::headless_context();
        let texts =
            UiTexts::embedded(socdof_core::domain::settings::Language::De).expect("catalogue");
        let theme = Theme::new(crate::theme::Appearance::Light, "indigo");
        let mut focus = FocusState::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(900.0, 1400.0),
            )),
            ..Default::default()
        };
        ctx.run(input, |ctx| {
            dashboard(ctx, &theme, &texts, &mut focus, state, SAMPLE_NOW_MS);
        })
    }

    #[test]
    fn the_low_stock_dot_pulses_with_the_frame_clock() {
        let ctx = crate::theme::headless_context();
        let color = egui::Color32::from_rgb(244, 63, 94);
        let paint_at = |time: f64| -> String {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::Vec2::new(200.0, 80.0),
                )),
                time: Some(time),
                ..Default::default()
            };
            let output = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    hint_mark(ui, HintMark::Alert, color);
                });
            });
            crate::snapshot::signature(&output).join("\n")
        };
        // The cycle starts at a whole second, so the captured snapshot at time 1 keeps the ring.
        let start = paint_at(1.0);
        let middle = paint_at(1.5);
        let end = paint_at(1.98);
        assert!(start.contains("circle"), "the dot is not painted: {start}");
        assert_ne!(
            start, middle,
            "the ring does not move between 1.0 s and 1.5 s"
        );
        assert_ne!(
            middle, end,
            "the ring does not fade towards the end of the cycle"
        );
        // The solid dot stays in every frame; only the ring changes.
        for frame in [&start, &middle, &end] {
            assert!(
                frame.contains("circle(15.00,15.00,3.60)"),
                "the solid dot is missing in {frame}"
            );
        }
    }

    #[test]
    fn period_ranges_follow_the_calendar() {
        let now = date::start_of_month_ms(2026, 11) + 5 * SAMPLE_DAY_MS;

        assert_eq!(
            Period::Month.range(now),
            (
                date::start_of_month_ms(2026, 11),
                date::start_of_month_ms(2026, 12)
            )
        );
        assert_eq!(
            Period::Quarter.range(now),
            (
                date::start_of_month_ms(2026, 10),
                date::start_of_month_ms(2027, 1)
            )
        );
        assert_eq!(
            Period::Year.range(now),
            (
                date::start_of_month_ms(2026, 1),
                date::start_of_month_ms(2027, 1)
            )
        );
        assert_eq!(Period::All.range(now), (i64::MIN, i64::MAX));
    }

    #[test]
    fn period_ranges_wrap_at_the_year_end() {
        let december = date::start_of_month_ms(2026, 12);
        assert_eq!(
            Period::Month.range(december),
            (
                date::start_of_month_ms(2026, 12),
                date::start_of_month_ms(2027, 1)
            )
        );

        let january = date::start_of_month_ms(2027, 1);
        assert_eq!(
            Period::Month.range(january),
            (
                date::start_of_month_ms(2027, 1),
                date::start_of_month_ms(2027, 2)
            )
        );
    }

    #[test]
    fn sample_summary_changes_with_the_period() {
        let state = sample_state();

        let all = state.data.summary(Period::All, SAMPLE_NOW_MS);
        assert_eq!(all.invoices, 5);
        assert_eq!(all.gross, Money::from_cents(910_350));

        let month = state.data.summary(Period::Month, SAMPLE_NOW_MS);
        assert_eq!(month.invoices, 2);
        assert_eq!(month.gross, Money::from_cents(267_750));

        let quarter = state.data.summary(Period::Quarter, SAMPLE_NOW_MS);
        assert_eq!(quarter.invoices, 4);

        let year = state.data.summary(Period::Year, SAMPLE_NOW_MS);
        assert_eq!(year.invoices, 5);
    }

    #[test]
    fn sample_counts_are_consistent_with_the_lists() {
        let state = sample_state();
        assert_eq!(
            state.data.counts.low_stock as usize,
            state.data.low_stock.len()
        );
        assert_eq!(state.data.recent(5).count(), 5);
        assert!(!state.data.is_empty());
        assert_eq!(state.data.currency(), "€");
    }

    #[test]
    fn renders_kpis_tables_and_the_empty_state() {
        let mut state = sample_state();
        let output = render(&mut state);
        let painted = crate::snapshot::signature(&output).join("\n");
        assert!(
            painted.contains("Echtzeit-Aggregation"),
            "reference subtitle missing"
        );
        assert!(painted.contains("Unternehmensüberblick"), "title missing");
        assert!(painted.contains("Kassenumsatz"), "POS card missing");
        assert!(
            painted.contains("Letzte Rechnungen"),
            "invoice list missing"
        );

        let mut empty = DashboardState::new(DashboardData::new(
            "Leer",
            DashboardCounts::default(),
            Vec::new(),
            Vec::new(),
        ));
        let output = render(&mut empty);
        let painted = crate::snapshot::signature(&output).join("\n");
        assert!(painted.contains("Noch keine Daten"), "empty state missing");
    }

    #[test]
    fn the_kpi_footers_show_their_status_marks() {
        let mut state = sample_state();
        render(&mut state);
        let marks: Vec<String> = recorded_regions("dashboard-kpi-mark")
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        // Checked circle on "paid", receipt on the POS orders, alert dot on the low stock. The
        // reference has no mark on the receivables and the inventory card. The dot disappeared in
        // Runde 131; this test fails if a mark goes missing again.
        assert_eq!(marks, vec!["revenue", "pos", "products"]);

        // With stock above the minimum the products card switches to the checked circle.
        state.data.low_stock.clear();
        state.data.counts.low_stock = 0;
        let output = render(&mut state);
        let painted = crate::snapshot::signature(&output).join("\n");
        let texts =
            UiTexts::embedded(socdof_core::domain::settings::Language::De).expect("catalogue");
        assert!(
            painted.contains(texts.get("dashboard_stock_ok")),
            "ok hint missing"
        );
        let marks: Vec<String> = recorded_regions("dashboard-kpi-mark")
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        assert_eq!(marks, vec!["revenue", "pos", "products"]);
    }

    #[test]
    fn the_kpi_footer_marks_are_aligned_and_keep_the_row_single_line() {
        let mut state = sample_state();
        render(&mut state);
        let marks = recorded_regions("dashboard-kpi-mark");
        let hints = recorded_regions("dashboard-kpi-hint");
        assert_eq!(marks.len(), 3);
        assert_eq!(hints.len(), 5);
        let mut gaps = Vec::new();
        for (id, mark) in &marks {
            let (_, hint) = hints.iter().find(|(other, _)| other == id).expect("hint");
            assert!(
                (mark.center().y - hint.center().y).abs() <= 1.0,
                "{id}: mark and hint are not centred ({:?} vs {:?})",
                mark.center(),
                hint.center()
            );
            // 4 points of explicit space plus the label's own inner margin: the mark sits directly
            // in front of the hint with the same gap on every card.
            let gap = hint.left() - mark.right();
            assert!(
                (4.0..=13.0).contains(&gap),
                "{id}: mark does not sit directly in front of the hint ({mark:?} vs {hint:?})"
            );
            gaps.push(gap);
            assert!(
                (mark.height() - 14.0).abs() < 0.1 && hint.height() <= 20.0,
                "{id}: footer mark or text changed the row height"
            );
        }
        let spread = gaps.iter().cloned().fold(0.0_f32, f32::max)
            - gaps.iter().cloned().fold(f32::MAX, f32::min);
        assert!(spread <= 0.5, "the footer gaps differ by {spread}");
        // The five cards sit in two rows at this width; all footers of one row share one line and
        // no hint wraps to a second row.
        let mut lines: Vec<f32> = Vec::new();
        for (id, hint) in &hints {
            assert!(hint.height() <= 20.0, "{id}: footer hint wrapped");
            match lines
                .iter_mut()
                .find(|line| (**line - hint.center().y).abs() <= 1.0)
            {
                Some(line) => *line = hint.center().y,
                None => lines.push(hint.center().y),
            }
        }
        assert_eq!(lines.len(), 2, "footers left their row lines: {lines:?}");
    }

    #[test]
    fn stock_moves_card_lists_the_latest_bookings() {
        let mut state = sample_state();
        let output = render(&mut state);
        let painted = crate::snapshot::signature(&output).join("\n");
        assert!(
            painted.contains("Letzte Lagerbuchungen"),
            "stock card title missing"
        );
        assert!(
            painted.contains("Doppelte Buchführung"),
            "stock card subtitle missing"
        );
        assert!(painted.contains("+12 Stk."), "inbound quantity missing");
        assert!(painted.contains("−3 Stk."), "outbound quantity missing");
        assert!(
            painted.contains("Lieferanten → Physisches Lager"),
            "move route missing"
        );
        assert!(painted.contains("Buchungsjournal"), "journal link missing");
        assert!(
            painted.contains("Wareneingang buchen"),
            "booking button missing"
        );
    }

    #[test]
    fn stock_moves_card_shows_its_empty_state() {
        let mut state = sample_state();
        state.data.recent_moves.clear();
        let output = render(&mut state);
        let painted = crate::snapshot::signature(&output).join("\n");
        assert!(
            painted.contains("Noch keine Lagerbuchungen"),
            "empty state missing"
        );
        assert!(
            painted.contains("Erste Buchung anlegen"),
            "empty state call to action missing"
        );
    }

    #[test]
    fn moves_are_limited_to_the_newest_rows() {
        let moves: Vec<StockMoveRow> = (0..5)
            .map(|index| StockMoveRow {
                product_name: format!("Produkt {index}"),
                quantity: index + 1,
                inbound: index % 2 == 0,
                source: StockLocation::Vendors,
                dest: StockLocation::Warehouse,
                created_at: SAMPLE_NOW_MS - index * SAMPLE_DAY_MS,
            })
            .collect();
        let data = DashboardData::sample(
            &UiTexts::embedded(socdof_core::domain::settings::Language::De).expect("catalogue"),
        )
        .with_moves(moves);
        assert_eq!(data.moves(4).count(), 4);
        assert_eq!(
            data.moves(4).next().map(|row| row.product_name.as_str()),
            Some("Produkt 0")
        );
    }

    #[test]
    fn quick_actions_are_reported_once() {
        let mut state = sample_state();
        state.action = Some(DashboardAction::NewInvoice);
        assert_eq!(state.take_action(), Some(DashboardAction::NewInvoice));
        assert_eq!(state.take_action(), None);
    }

    #[test]
    fn period_tabs_map_to_their_labels() {
        for (index, period) in Period::ALL.iter().enumerate() {
            assert_eq!(period.index(), index);
            assert_eq!(Period::from_index(index), *period);
            assert!(period.label_key().starts_with("dashboard_period_"));
        }
        assert_eq!(Period::from_index(99), Period::All);
    }
}
