//! Native restaurant operations backed by the shared SQLite store.
use crate::components::{
    badge, button_with_id, icon_button_with_id, toggle_pill, ButtonVariant, Tone,
};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::theme::Theme;
use crate::tokens::{FONT_SMALL, RADIUS_CONTROL, RADIUS_DIALOG};
use egui::{Context, RichText};
use socdof_core::domain::invoice::{Invoice, InvoiceLine, InvoiceStatus};
use socdof_core::domain::pos::{PaymentMethod as PosPaymentMethod, PosOrder, PosOrderLine};
use socdof_core::domain::restaurant::{self, MenuItem, RestaurantTable, TableOrder};
use socdof_core::money::Money;
use socdof_core::store::Store;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Active screen in the native restaurant module.
pub enum RestaurantView {
    #[default]
    /// Floor plan and active table orders.
    Tables,
    /// Open orders grouped for kitchen preparation.
    Kitchen,
    /// Menu search and dish management.
    Menu,
    /// Paid orders and receipt history.
    History,
}

#[derive(Debug, Clone)]
/// Mutable UI state for the native restaurant screens.
pub struct RestaurantState {
    /// Available menu items.
    pub menu: Vec<MenuItem>,
    /// Persisted table orders.
    pub orders: Vec<TableOrder>,
    /// Configured floor-plan tables.
    pub tables: Vec<RestaurantTable>,
    /// Currently selected restaurant screen.
    pub view: RestaurantView,
    /// Name of the selected table.
    pub selected_table: String,
    /// Active floor-plan area filter.
    pub area_filter: String,
    /// Menu search query.
    pub query: String,
    /// Active menu category filter.
    pub category_filter: String,
    /// Dish currently being created or edited.
    pub dish_draft: Option<MenuItem>,
    /// Whether the current dish draft is new.
    pub dish_is_new: bool,
    /// Selected checkout payment method.
    pub payment_method: String,
    /// Tip amount in cents.
    pub tip_cents: i64,
    /// Cash tendered in cents.
    pub cash_given_cents: i64,
    /// Number of payment splits.
    pub split_count: i64,
    /// Whether hospitality receipt details are enabled.
    pub hospitality: bool,
    /// Host name printed on hospitality receipts.
    pub hospitality_host: String,
    /// Business occasion printed on hospitality receipts.
    pub hospitality_occasion: String,
    /// Guest list printed on hospitality receipts.
    pub hospitality_guests: String,
    /// Most recently created receipt number.
    pub last_receipt: Option<String>,
    /// Whether the current-day Z-report is open.
    pub z_report_open: bool,
    /// Print preview of a receipt or the Z report.
    pub print: crate::restaurant_print::RestaurantPrint,
    /// Billing dialog of the selected table.
    pub bill_open: bool,
    /// Receipt of a paid order shown in the archive dialog.
    pub receipt: Option<Uuid>,
    /// Pending confirmation (dish deletion, order cancellation).
    pub confirm: Option<ConfirmAction>,
    /// Most recent user-facing error.
    pub error: Option<String>,
    /// Most recent success/status message key.
    pub status: Option<String>,
    /// Whether the shell should navigate back.
    pub back: bool,
}

impl Default for RestaurantState {
    fn default() -> Self {
        let tables = restaurant::tables();
        Self {
            menu: Vec::new(),
            orders: Vec::new(),
            selected_table: tables
                .first()
                .map(|table| table.name.clone())
                .unwrap_or_default(),
            tables,
            view: RestaurantView::Tables,
            area_filter: "all".into(),
            query: String::new(),
            category_filter: "all".into(),
            dish_draft: None,
            dish_is_new: false,
            payment_method: "cash".into(),
            tip_cents: 0,
            cash_given_cents: 0,
            split_count: 1,
            hospitality: false,
            hospitality_host: String::new(),
            hospitality_occasion: String::new(),
            hospitality_guests: String::new(),
            last_receipt: None,
            z_report_open: false,
            print: crate::restaurant_print::RestaurantPrint::default(),
            bill_open: false,
            receipt: None,
            confirm: None,
            error: None,
            status: None,
            back: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// One destructive action the reference asks about before running it.
pub enum ConfirmAction {
    /// Removes a dish from the menu.
    Dish(Uuid),
    /// Cancels the open order of a table.
    CancelOrder(Uuid),
}

#[derive(Debug, Default, PartialEq, Eq)]
/// Totals of today's paid orders for the Z report and the header counters.
pub struct DailyRestaurantReport {
    /// Number of paid receipts today.
    pub receipts: usize,
    /// Cash revenue today in cents.
    pub cash_cents: i64,
    /// Card and NFC revenue today in cents.
    pub card_cents: i64,
    /// Included VAT today in cents.
    pub tax_cents: i64,
    /// Gross revenue today in cents, without tips.
    pub gross_cents: i64,
}

/// Aggregates today's paid orders into the Z report totals.
pub fn daily_restaurant_report(orders: &[TableOrder], now: i64) -> DailyRestaurantReport {
    let today = socdof_core::date::civil_from_millis(now);
    let paid: Vec<_> = orders
        .iter()
        .filter(|order| {
            order.status == "paid"
                && order
                    .paid_at
                    .is_some_and(|paid_at| socdof_core::date::civil_from_millis(paid_at) == today)
        })
        .collect();
    DailyRestaurantReport {
        receipts: paid.len(),
        cash_cents: paid
            .iter()
            .filter(|order| order.payment_method.as_deref() == Some("cash"))
            .map(|order| order.total_cents)
            .sum(),
        card_cents: paid
            .iter()
            .filter(|order| matches!(order.payment_method.as_deref(), Some("card" | "nfc")))
            .map(|order| order.total_cents)
            .sum(),
        tax_cents: paid.iter().map(|order| order.tax_total_cents).sum(),
        gross_cents: paid.iter().map(|order| order.total_cents).sum(),
    }
}

impl RestaurantState {
    /// Creates an empty restaurant UI state.
    pub fn new() -> Self {
        Self::default()
    }
    /// Reloads menu items, orders and table selection from SQLite.
    pub fn refresh(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        self.menu = store.restaurant_menu()?;
        self.orders = store.restaurant_orders()?;
        if !self
            .tables
            .iter()
            .any(|table| table.name == self.selected_table)
        {
            self.selected_table = self
                .tables
                .first()
                .map(|table| table.name.clone())
                .unwrap_or_default();
        }
        Ok(())
    }
    /// Resets transient filters and reloads state when the app is opened.
    pub fn reset_for_open(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        self.view = RestaurantView::Tables;
        self.area_filter = "all".into();
        self.query.clear();
        self.category_filter = "all".into();
        self.dish_draft = None;
        self.receipt = None;
        self.z_report_open = false;
        self.confirm = None;
        self.bill_open = false;
        self.print = crate::restaurant_print::RestaurantPrint::default();
        self.error = None;
        self.status = None;
        self.refresh(store)
    }
    /// Floor-plan tables of the active area filter.
    pub fn filtered_tables(&self) -> Vec<RestaurantTable> {
        self.tables
            .iter()
            .filter(|table| self.area_filter == "all" || table.area == self.area_filter)
            .cloned()
            .collect()
    }

    /// Dishes of the active search and category filter.
    pub fn filtered_menu(&self) -> Vec<MenuItem> {
        let query = self.query.trim().to_lowercase();
        self.menu
            .iter()
            .filter(|dish| {
                (query.is_empty()
                    || dish.name.to_lowercase().contains(&query)
                    || dish.ingredients.to_lowercase().contains(&query))
                    && (self.category_filter == "all" || dish.category == self.category_filter)
            })
            .cloned()
            .collect()
    }

    /// Returns the unpaid order for the selected table, if any.
    pub fn active_order(&self) -> Option<&TableOrder> {
        self.orders
            .iter()
            .find(|order| order.table_number == self.selected_table && order.status != "paid")
    }
    /// Starts a new menu-item draft with legacy-compatible defaults.
    pub fn start_new_dish(&mut self, now: i64) {
        self.dish_draft = Some(MenuItem {
            id: Uuid::new_v4(),
            name: String::new(),
            category: "mains".into(),
            price_cents: 0,
            tax_rate_bp: 1_900,
            ingredients: String::new(),
            allergens: Vec::new(),
            emoji: "🍽️".into(),
            prep_time_minutes: 15,
            is_available: true,
            created_at: now,
        });
        self.dish_is_new = true;
        self.error = None;
    }
    /// Loads an existing menu item into the editor.
    pub fn edit_dish(&mut self, id: Uuid) {
        self.dish_draft = self.menu.iter().find(|dish| dish.id == id).cloned();
        self.dish_is_new = false;
        self.error = None;
    }
    /// Validates and persists the current menu-item draft.
    pub fn save_dish(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        let Some(mut dish) = self.dish_draft.clone() else {
            return Ok(());
        };
        dish.normalize();
        dish.validate()
            .map_err(socdof_core::CoreError::Validation)?;
        if self.dish_is_new {
            store.insert_restaurant_menu_item(&dish)?;
        } else {
            store.update_restaurant_menu_item(&dish)?;
        }
        self.dish_draft = None;
        self.status = Some("restaurant_dish_saved".into());
        self.refresh(store)
    }
    /// Deletes a menu item and refreshes the menu.
    pub fn delete_dish(&mut self, store: &Store, id: Uuid) -> socdof_core::CoreResult<()> {
        store.delete_restaurant_menu_item(id)?;
        self.status = Some("restaurant_dish_deleted".into());
        self.refresh(store)
    }
    /// Adds one menu item to the selected table's open order.
    pub fn add_item(&mut self, store: &Store, id: Uuid, now: i64) -> socdof_core::CoreResult<()> {
        let dish = store
            .restaurant_menu_item(id)?
            .ok_or_else(|| socdof_core::CoreError::NotFound(id.to_string()))?;
        if !dish.is_available {
            return Err(socdof_core::CoreError::Validation(
                "restaurant_dish_unavailable".into(),
            ));
        }
        let mut order = store
            .restaurant_open_order(&self.selected_table)?
            .unwrap_or_else(|| TableOrder::new(&self.selected_table, now));
        order.add_menu_item(&dish, now);
        store.save_restaurant_order(&order)?;
        self.refresh(store)
    }
    /// Changes a line quantity, removing the order if its final line is deleted.
    pub fn set_quantity(
        &mut self,
        store: &Store,
        order_id: Uuid,
        item_id: Uuid,
        qty: i64,
        now: i64,
    ) -> socdof_core::CoreResult<()> {
        let mut order = store
            .restaurant_order(order_id)?
            .ok_or_else(|| socdof_core::CoreError::NotFound(order_id.to_string()))?;
        if order.status == "paid" {
            return Err(socdof_core::CoreError::Validation(
                "restaurant_order_already_paid".into(),
            ));
        }
        if !order.set_item_qty(item_id, qty, now) {
            store.delete_restaurant_order(order_id)?;
        } else {
            store.update_restaurant_order(&order)?;
        }
        self.refresh(store)
    }
    /// Updates kitchen notes on an order line.
    pub fn set_notes(
        &mut self,
        store: &Store,
        order_id: Uuid,
        item_id: Uuid,
        notes: &str,
        now: i64,
    ) -> socdof_core::CoreResult<()> {
        let mut order = store
            .restaurant_order(order_id)?
            .ok_or_else(|| socdof_core::CoreError::NotFound(order_id.to_string()))?;
        if !order.set_item_notes(item_id, notes, now) {
            return Err(socdof_core::CoreError::NotFound(item_id.to_string()));
        }
        store.update_restaurant_order(&order)?;
        self.refresh(store)
    }
    /// Advances an unpaid order through the kitchen workflow.
    pub fn set_status(
        &mut self,
        store: &Store,
        id: Uuid,
        status: &str,
        now: i64,
    ) -> socdof_core::CoreResult<()> {
        if !restaurant::valid_status(status) || status == "paid" {
            return Err(socdof_core::CoreError::Validation(
                "restaurant_order_status_invalid".into(),
            ));
        }
        let mut order = store
            .restaurant_order(id)?
            .ok_or_else(|| socdof_core::CoreError::NotFound(id.to_string()))?;
        if order.status == "paid" {
            return Err(socdof_core::CoreError::Validation(
                "restaurant_order_already_paid".into(),
            ));
        }
        order.status = status.into();
        order.updated_at = now;
        store.update_restaurant_order(&order)?;
        self.refresh(store)
    }
    /// Assigns the serving employee to an unpaid order.
    pub fn set_server(
        &mut self,
        store: &Store,
        id: Uuid,
        name: &str,
        now: i64,
    ) -> socdof_core::CoreResult<()> {
        let mut order = store
            .restaurant_order(id)?
            .ok_or_else(|| socdof_core::CoreError::NotFound(id.to_string()))?;
        if order.status == "paid" {
            return Err(socdof_core::CoreError::Validation(
                "restaurant_order_already_paid".into(),
            ));
        }
        order.server_name = name.trim().into();
        order.updated_at = now;
        store.update_restaurant_order(&order)?;
        self.refresh(store)
    }
    /// Deletes an unpaid order.
    pub fn cancel_order(&mut self, store: &Store, id: Uuid) -> socdof_core::CoreResult<()> {
        let order = store
            .restaurant_order(id)?
            .ok_or_else(|| socdof_core::CoreError::NotFound(id.to_string()))?;
        if order.status == "paid" {
            return Err(socdof_core::CoreError::Validation(
                "restaurant_order_already_paid".into(),
            ));
        }
        store.delete_restaurant_order(id)?;
        self.status = Some("restaurant_order_deleted".into());
        self.refresh(store)
    }
    /// Posts a paid order, invoice and POS receipt atomically.
    pub fn checkout(
        &mut self,
        store: &Store,
        id: Uuid,
        now: i64,
    ) -> socdof_core::CoreResult<String> {
        if !restaurant::valid_payment_method(&self.payment_method) {
            return Err(socdof_core::CoreError::Validation(
                "restaurant_payment_method_invalid".into(),
            ));
        }
        let order = store
            .restaurant_order(id)?
            .ok_or_else(|| socdof_core::CoreError::NotFound(id.to_string()))?;
        if order.status == "paid" || order.items.is_empty() {
            return Err(socdof_core::CoreError::Validation(
                "restaurant_order_items_required".into(),
            ));
        }
        let total_with_tip = order.total_cents.saturating_add(self.tip_cents.max(0));
        let cash = if self.payment_method == "cash" {
            Some(self.cash_given_cents)
        } else {
            None
        };
        if cash.is_some_and(|given| given < total_with_tip) {
            return Err(socdof_core::CoreError::Validation(
                "restaurant_cash_too_low".into(),
            ));
        }
        let (year, _, _) = socdof_core::date::civil_from_millis(now);
        let number = store.restaurant_receipt_number(year)?;
        let company = store.company_profile()?;
        let contact = store.restaurant_walk_in_contact(now)?;
        let currency = if company.currency.trim().is_empty() {
            "€".to_string()
        } else {
            company.currency.clone()
        };
        let mut paid = order.clone();
        paid.status = "paid".into();
        paid.payment_method = Some(self.payment_method.clone());
        paid.paid_at = Some(now);
        paid.tip_cents = self.tip_cents.max(0);
        paid.cash_tendered_cents = cash;
        paid.cash_change_cents = cash.map(|given| (given - total_with_tip).max(0));
        paid.is_hospitality_receipt = self.hospitality;
        paid.hospitality_host = self.hospitality_host.trim().into();
        paid.hospitality_occasion = self.hospitality_occasion.trim().into();
        paid.hospitality_guests = self.hospitality_guests.trim().into();
        paid.receipt_number = Some(number.clone());
        paid.invoice_id = Some(Uuid::new_v4());
        paid.updated_at = now;
        paid.recalculate();
        let note = if paid.is_hospitality_receipt {
            format!("Bewirtungsbeleg: Anlass: {} • Bewirtete Personen: {} • Gastgeber: {} • Zahlart: {}",
                if paid.hospitality_occasion.is_empty() {"Geschäftsessen"} else {&paid.hospitality_occasion},
                if paid.hospitality_guests.is_empty() {"Gäste"} else {&paid.hospitality_guests},
                if paid.hospitality_host.is_empty() {&company.name} else {&paid.hospitality_host}, self.payment_method.to_uppercase())
        } else {
            format!(
                "Gastronomie Kassenbeleg • {} • Zahlart: {}",
                paid.table_number,
                self.payment_method.to_uppercase()
            )
        };
        let invoice = Invoice {
            id: paid.invoice_id.unwrap_or_else(Uuid::new_v4),
            number: number.clone(),
            contact_id: contact.id,
            status: InvoiceStatus::Paid,
            issued_at: now,
            due_at: now,
            currency_symbol: currency.clone(),
            note: Some(note.clone()),
            tax_total_override_cents: Some(paid.tax_total_cents),
            subject: None,
            sdi: Default::default(),
            channel: Default::default(),
            lines: paid
                .items
                .iter()
                .map(|item| InvoiceLine {
                    description: item.name.clone(),
                    quantity_milli: item.qty * 1_000,
                    unit_price: Money::from_cents(item.price_cents),
                    tax_rate_bp: item.tax_rate_bp,
                    discount_bp: 0,
                    product_id: None,
                })
                .collect(),
        };
        let method = match self.payment_method.as_str() {
            "cash" => PosPaymentMethod::Cash,
            "nfc" => PosPaymentMethod::Nfc,
            _ => PosPaymentMethod::Card,
        };
        let receipt = PosOrder {
            id: Uuid::new_v4(),
            receipt_number: number.clone(),
            contact_id: Some(contact.id),
            payment_method: method,
            paid_at: now,
            currency_symbol: currency,
            note: Some(note),
            tax_total_override_cents: Some(paid.tax_total_cents),
            cash_given: cash.map(Money::from_cents),
            discount_bp: 0,
            lines: paid
                .items
                .iter()
                .map(|item| PosOrderLine {
                    product_id: None,
                    description: item.name.clone(),
                    quantity_milli: item.qty * 1_000,
                    unit_price: Money::from_cents(item.price_cents),
                    tax_rate_bp: item.tax_rate_bp,
                })
                .collect(),
            legacy_id: None,
        };
        store.restaurant_checkout(&paid, &invoice, &receipt)?;
        self.last_receipt = Some(number.clone());
        self.status = Some("restaurant_checkout_saved".into());
        self.tip_cents = 0;
        self.cash_given_cents = 0;
        self.hospitality = false;
        self.refresh(store)?;
        Ok(number)
    }
}

fn money(cents: i64, currency: &str) -> String {
    Money::from_cents(cents).format_localized(currency)
}
#[allow(dead_code)]
fn status_key(status: &str) -> &'static str {
    match status {
        "preparing" => "restaurant_status_preparing",
        "ready" => "restaurant_status_ready",
        "served" => "restaurant_status_served",
        "paid" => "restaurant_status_paid",
        _ => "restaurant_status_ordered",
    }
}
fn feedback(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &RestaurantState) {
    if let Some(error) = &state.error {
        ui.label(
            RichText::new(error)
                .size(FONT_SMALL)
                .color(theme.palette.danger),
        );
    }
    if let Some(status) = &state.status {
        ui.label(
            RichText::new(texts.get(status))
                .size(FONT_SMALL)
                .color(theme.palette.success),
        );
    }
}
/// Stable id of one restaurant control, so pointer tests can press the same widget.
fn control_id(name: &str) -> egui::Id {
    egui::Id::new(("restaurant-control", name))
}

/// Stable id of one restaurant control, for pointer automation outside this crate.
pub fn restaurant_control_id(name: &str) -> egui::Id {
    control_id(name)
}

/// The reference ribbon is dark in both appearances, so the fill comes from the palette instead of
/// a literal colour.
fn ribbon_colors(theme: &Theme) -> (egui::Color32, egui::Color32, egui::Color32) {
    if theme.appearance.is_dark() {
        (
            theme.palette.surface,
            theme.palette.text,
            theme.palette.text_muted,
        )
    } else {
        (
            theme.palette.text,
            theme.palette.background,
            crate::tokens::with_alpha(theme.palette.background, 70),
        )
    }
}

/// One entry of the live counters in the header ribbon.
struct Counter<'a> {
    label: &'a str,
    value: String,
    /// `None` keeps the ribbon text color, which is what the reference uses for plain figures.
    color: Option<egui::Color32>,
}

fn restaurant_header(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    counters: &[Counter<'_>],
) -> (bool, bool) {
    let (fill, text, muted) = ribbon_colors(theme);
    let mut z_report = false;
    let mut new_dish = false;
    // Below this width the title, the two actions and the counter block do not fit in one row, and
    // the row would widen the whole page past a phone sheet.
    let narrow = ui.available_width() < 780.0;
    egui::Frame::none()
        .fill(fill)
        .rounding(egui::Rounding::same(16.0))
        .inner_margin(egui::Margin::same(20.0))
        .show(ui, |ui| {
            if narrow {
                ui.horizontal(|ui| {
                    let width = (ui.available_width() - 44.0).max(120.0);
                    ribbon_title(ui, theme, texts, text, muted, width);
                });
                ui.add_space(8.0);
                let width = ui.available_width().min(312.0);
                ui.horizontal_wrapped(|ui| {
                    let (z, dish) = ribbon_buttons(ui, theme, texts, focus);
                    z_report |= z;
                    new_dish |= dish;
                    ribbon_counters(ui, counters, width, text, muted);
                });
            } else {
                ui.horizontal_wrapped(|ui| {
                    ribbon_title(ui, theme, texts, text, muted, 420.0);
                    // Actions and counters sit at the right edge of the ribbon like the reference.
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (z, dish) = ribbon_buttons(ui, theme, texts, focus);
                        z_report |= z;
                        new_dish |= dish;
                        ribbon_counters(ui, counters, 312.0, text, muted);
                    });
                });
            }
        });
    (z_report, new_dish)
}

/// Icon tile, title, badge and subtitle of the restaurant ribbon.
fn ribbon_title(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    text: egui::Color32,
    muted: egui::Color32,
    width: f32,
) {
    let accent = theme.palette.warning;
    let (tile, _) = ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
    ui.painter().rect(
        tile,
        egui::Rounding::same(10.0),
        crate::tokens::with_alpha(accent, 25),
        egui::Stroke::new(1.0_f32, crate::tokens::with_alpha(accent, 60)),
    );
    crate::icons::Icon::Bag.draw(
        ui.painter(),
        egui::Rect::from_center_size(tile.center(), egui::vec2(18.0, 18.0)),
        accent,
        1.7,
    );
    ui.add_space(4.0);
    ui.allocate_ui_with_layout(
        egui::vec2(width, 0.0),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_max_width(width);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(texts.get("restaurant_title"))
                        .size(17.0)
                        .strong()
                        .color(text),
                );
                badge(ui, theme, texts.get("restaurant_badge"), Tone::Warning);
            });
            ui.label(
                RichText::new(texts.get("restaurant_subtitle"))
                    .size(FONT_SMALL)
                    .color(muted),
            );
        },
    );
}

/// The two global actions of the ribbon: Z report and a new dish.
fn ribbon_buttons(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
) -> (bool, bool) {
    let mut z_report = false;
    let mut new_dish = false;
    if button_with_id(
        ui,
        theme,
        focus,
        control_id("restaurant-new-dish"),
        texts.get("restaurant_new_dish"),
        ButtonVariant::Warning,
    )
    .activated
    {
        new_dish = true;
    }
    if button_with_id(
        ui,
        theme,
        focus,
        control_id("restaurant-z-report"),
        texts.get("restaurant_z_report_short"),
        ButtonVariant::Secondary,
    )
    .activated
    {
        z_report = true;
    }
    (z_report, new_dish)
}

/// The counter block of the ribbon, painted into one fixed-width rectangle.
fn ribbon_counters(
    ui: &mut egui::Ui,
    counters: &[Counter<'_>],
    width: f32,
    text: egui::Color32,
    muted: egui::Color32,
) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 50.0), egui::Sense::hover());
    // The row that holds the panel clips at the height of its buttons, which cut the lower part of
    // the figures; the panel paints with a clip that covers its own rect.
    let painter = ui.painter().with_clip_rect(ui.clip_rect().union(rect));
    painter.rect(
        rect,
        egui::Rounding::same(10.0),
        crate::tokens::with_alpha(text, 10),
        egui::Stroke::new(1.0_f32, crate::tokens::with_alpha(text, 25)),
    );
    let column = rect.width() / counters.len().max(1) as f32;
    for (index, counter) in counters.iter().enumerate() {
        let left = rect.left() + column * index as f32;
        if index > 0 {
            painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(left, rect.top() + 8.0),
                    egui::vec2(1.0, rect.height() - 16.0),
                ),
                0.0,
                crate::tokens::with_alpha(text, 25),
            );
        }
        painter.text(
            egui::pos2(left + 10.0, rect.top() + 8.0),
            egui::Align2::LEFT_TOP,
            counter.label.to_uppercase(),
            egui::FontId::proportional(8.5),
            muted,
        );
        // Bottom anchored: the row that holds this panel clips at its own baseline, and a top
        // anchored figure lost the lower part of its digits.
        painter.text(
            egui::pos2(left + 10.0, rect.bottom() - 10.0),
            egui::Align2::LEFT_BOTTOM,
            &counter.value,
            egui::FontId::proportional(13.5),
            counter.color.unwrap_or(text),
        );
    }
}

/// One pill of the view switcher, with the count badge of the reference.
#[allow(clippy::too_many_arguments)]
fn restaurant_tab(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    icon: crate::icons::Icon,
    label: &str,
    count: usize,
    active: bool,
    name: &str,
) -> bool {
    let text = if active {
        theme.palette.text
    } else {
        theme.palette.text_muted
    };
    let title_text = format!("{} {count}", label);
    let title =
        ui.painter()
            .layout_no_wrap(title_text, egui::FontId::proportional(FONT_SMALL), text);
    let width = 14.0 + 14.0 + 8.0 + title.size().x + 12.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 32.0), egui::Sense::hover());
    let hit =
        crate::components::custom_control(ui, focus, control_id(name), rect, egui::Sense::click());
    if active {
        ui.painter().rect(
            rect,
            egui::Rounding::same(12.0),
            theme.palette.surface,
            egui::Stroke::new(1.0_f32, theme.palette.border),
        );
    } else if hit.hover_t > 0.0 {
        ui.painter().rect_filled(
            rect,
            egui::Rounding::same(12.0),
            crate::motion::mix(
                egui::Color32::TRANSPARENT,
                crate::tokens::with_alpha(theme.palette.text, 8),
                hit.hover_t,
            ),
        );
    }
    if hit.focused {
        focus.ring_round(ui, theme, rect, 12.0);
    }
    icon.draw(
        ui.painter(),
        egui::Rect::from_center_size(
            egui::pos2(rect.left() + 14.0, rect.center().y),
            egui::vec2(15.0, 15.0),
        ),
        if active {
            theme.palette.warning
        } else {
            theme.palette.text_muted
        },
        1.6,
    );
    ui.painter().galley(
        egui::pos2(rect.left() + 28.0, rect.center().y - 7.0),
        title,
        text,
    );
    let _ = hit
        .response
        .clone()
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    hit.activated
}

/// Small selectable chip used by the area and category filters.
fn select_chip(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    label: &str,
    active: bool,
    name: &str,
) -> bool {
    let font = egui::FontId::proportional(FONT_SMALL);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, theme.palette.text);
    let (rect, _) =
        ui.allocate_exact_size(galley.size() + egui::vec2(24.0, 12.0), egui::Sense::hover());
    let hit =
        crate::components::custom_control(ui, focus, control_id(name), rect, egui::Sense::click());
    let fill = if active {
        theme.palette.warning
    } else {
        crate::motion::mix(
            crate::tokens::with_alpha(theme.palette.text, 7),
            crate::tokens::with_alpha(theme.palette.text, 14),
            hit.hover_t,
        )
    };
    ui.painter()
        .rect_filled(rect, egui::Rounding::same(12.0), fill);
    if hit.focused {
        focus.ring_round(ui, theme, rect, 12.0);
    }
    ui.painter().galley(
        rect.min + egui::vec2(12.0, 6.0),
        galley,
        if active {
            crate::theme::contrast_text(fill)
        } else {
            theme.palette.text_muted
        },
    );
    let _ = hit
        .response
        .clone()
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    hit.activated
}

/// One table of the floor plan: amber when occupied, ringed when selected.
#[allow(clippy::too_many_arguments)]
fn table_tile(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    table: &RestaurantTable,
    order: Option<&TableOrder>,
    selected: bool,
    currency: &str,
    width: f32,
) -> bool {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 100.0), egui::Sense::hover());
    let hit = crate::components::custom_control(
        ui,
        focus,
        control_id(&format!("restaurant-table-{}", table.name)),
        rect,
        egui::Sense::click(),
    );
    let accent = theme.palette.warning;
    let occupied = order.is_some();
    let fill = if selected {
        crate::tokens::with_alpha(accent, 18)
    } else {
        crate::motion::mix(
            theme.palette.surface,
            theme.palette.surface_muted,
            hit.hover_t,
        )
    };
    let stroke = if selected {
        egui::Stroke::new(1.6_f32, accent)
    } else if occupied {
        egui::Stroke::new(1.0_f32, crate::tokens::with_alpha(accent, 55))
    } else {
        egui::Stroke::new(
            1.0_f32,
            crate::motion::mix(theme.palette.border, theme.accent.border, hit.hover_t),
        )
    };
    ui.painter()
        .rect(rect, egui::Rounding::same(RADIUS_DIALOG), fill, stroke);
    if hit.focused {
        focus.ring_round(ui, theme, rect, RADIUS_DIALOG);
    }
    let inner = rect.shrink(12.0);
    let clipped = ui.painter().with_clip_rect(rect.shrink(2.0));
    let mut head = ui.child_ui(
        egui::Rect::from_min_size(
            inner.min,
            egui::vec2((inner.width() - 14.0).max(20.0), 16.0),
        ),
        egui::Layout::left_to_right(egui::Align::Center),
    );
    head.add(
        egui::Label::new(
            RichText::new(&table.name)
                .size(11.5)
                .color(theme.palette.text),
        )
        .truncate(true),
    );
    let seats = if table.seats > 0 {
        format!("{} {}", table.seats, texts.get("restaurant_seats"))
    } else {
        texts.get("restaurant_takeaway").to_string()
    };
    clipped.text(
        inner.min + egui::vec2(0.0, 17.0),
        egui::Align2::LEFT_TOP,
        seats,
        egui::FontId::proportional(9.5),
        theme.palette.text_muted,
    );
    if let Some(order) = order {
        clipped.text(
            egui::pos2(inner.right(), inner.top() + 17.0),
            egui::Align2::RIGHT_TOP,
            format!(
                "{} {}",
                order.item_quantity(),
                texts.get("restaurant_positions")
            ),
            egui::FontId::proportional(9.5),
            theme.palette.warning,
        );
    }
    let dot = if order.is_some_and(|order| order.status == "preparing") {
        accent
    } else if occupied {
        theme.accent.base
    } else {
        theme.palette.success
    };
    ui.painter()
        .circle_filled(egui::pos2(inner.right() - 5.0, inner.top() + 6.0), 4.5, dot);
    match order {
        Some(order) => {
            let line = egui::Rect::from_min_size(
                egui::pos2(inner.left(), rect.bottom() - 34.0),
                egui::vec2(inner.width(), 1.0),
            );
            ui.painter().rect_filled(line, 0.0, theme.palette.border);
            clipped.text(
                egui::pos2(inner.left(), rect.bottom() - 24.0),
                egui::Align2::LEFT_TOP,
                money(order.total_cents, currency),
                egui::FontId::proportional(11.5),
                theme.palette.text,
            );
        }
        None => {
            clipped.text(
                egui::pos2(inner.left(), rect.bottom() - 24.0),
                egui::Align2::LEFT_TOP,
                texts.get("restaurant_free"),
                egui::FontId::proportional(10.5),
                theme.palette.success,
            );
        }
    }
    let _ = hit
        .response
        .clone()
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    hit.activated
}

/// Lays out one line of text and cuts it with an ellipsis at `width`.
fn truncated_line(
    ui: &egui::Ui,
    text: String,
    font_id: egui::FontId,
    color: egui::Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(
        text,
        egui::TextFormat {
            font_id,
            color,
            ..Default::default()
        },
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(1.0));
    ui.painter().layout_job(job)
}

/// One dish card of the quick picker: the whole card adds the dish to the selected table.
fn dish_tile(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    dish: &MenuItem,
    currency: &str,
    width: f32,
) -> bool {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 84.0), egui::Sense::hover());
    let hit = crate::components::custom_control(
        ui,
        focus,
        control_id(&format!("restaurant-dish-{}", dish.id)),
        rect,
        egui::Sense::click(),
    );
    ui.painter().rect(
        rect,
        egui::Rounding::same(RADIUS_CONTROL),
        crate::motion::mix(
            theme.palette.surface_muted,
            crate::tokens::with_alpha(theme.palette.warning, 12),
            hit.hover_t,
        ),
        egui::Stroke::new(
            1.0_f32,
            crate::motion::mix(
                theme.palette.border,
                crate::tokens::with_alpha(theme.palette.warning, 60),
                hit.hover_t,
            ),
        ),
    );
    if hit.focused {
        focus.ring_round(ui, theme, rect, RADIUS_CONTROL);
    }
    let inner = rect.shrink(10.0);
    let clipped = ui.painter().with_clip_rect(rect.shrink(2.0));
    let mut head = ui.child_ui(
        egui::Rect::from_min_size(inner.min, egui::vec2(inner.width(), 15.0)),
        egui::Layout::left_to_right(egui::Align::Center),
    );
    head.add(
        egui::Label::new(
            RichText::new(&dish.name)
                .size(11.0)
                .color(theme.palette.text),
        )
        .truncate(true),
    );
    let ingredients = texts_fallback(dish).to_string();
    let galley = truncated_line(
        ui,
        ingredients,
        egui::FontId::proportional(9.5),
        theme.palette.text_muted,
        inner.width(),
    );
    clipped.galley(
        inner.min + egui::vec2(0.0, 15.0),
        galley,
        theme.palette.text_muted,
    );
    clipped.text(
        egui::pos2(inner.left(), rect.bottom() - 22.0),
        egui::Align2::LEFT_TOP,
        money(dish.gross().cents(), currency),
        egui::FontId::proportional(11.0),
        theme.palette.text,
    );
    let plus = egui::Rect::from_center_size(
        egui::pos2(inner.right() - 11.0, rect.bottom() - 18.0),
        egui::vec2(18.0, 18.0),
    );
    ui.painter().rect_filled(
        plus,
        egui::Rounding::same(6.0),
        if hit.hover_t > 0.0 {
            theme.palette.warning
        } else {
            theme.palette.surface
        },
    );
    ui.painter().text(
        plus.center(),
        egui::Align2::CENTER_CENTER,
        "+",
        egui::FontId::proportional(12.0),
        if hit.hover_t > 0.0 {
            crate::theme::contrast_text(theme.palette.warning)
        } else {
            theme.palette.text_muted
        },
    );
    let _ = hit
        .response
        .clone()
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    hit.activated
}

/// Monogram of a dish, used where the bundled font has no emoji glyph.
fn monogram(name: &str) -> String {
    name.chars()
        .next()
        .map(|first| first.to_uppercase().to_string())
        .unwrap_or_else(|| "•".to_string())
}

fn texts_fallback(dish: &MenuItem) -> &str {
    if dish.ingredients.is_empty() {
        "—"
    } else {
        dish.ingredients.as_str()
    }
}

/// Modal card of the restaurant module, painted above the desktop window layer.
///
/// Module windows live in `egui::Order::Foreground`; an `egui::Window` in `Order::Middle` ends up
/// behind the window that opened it, so its buttons are never visible.
fn dialog_foreground(
    ctx: &Context,
    theme: &Theme,
    title: &str,
    width: f32,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let screen = ctx.screen_rect();
    let width = width.min((screen.width() - 48.0).max(240.0));
    egui::Area::new(egui::Id::new(("restaurant-dialog", title)))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(theme.palette.surface)
                .stroke(egui::Stroke::new(1.0_f32, theme.palette.border))
                .rounding(egui::Rounding::same(crate::tokens::RADIUS_DIALOG))
                .inner_margin(egui::Margin::same(crate::tokens::CARD_PADDING))
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.set_max_width(width);
                    ui.label(
                        RichText::new(title)
                            .size(14.0)
                            .family(crate::theme::semibold())
                            .color(theme.palette.text),
                    );
                    ui.add_space(10.0);
                    add_contents(ui);
                });
        });
}

/// Renders the native restaurant module and processes its UI actions.
/// Renders restaurant in the full application work area.
pub fn restaurant(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut RestaurantState,
    store: &Store,
    now: i64,
) {
    egui::CentralPanel::default()
        .frame(
            egui::Frame::none()
                .fill(theme.palette.background)
                .inner_margin(egui::Margin::same(24.0)),
        )
        .show(ctx, |ui| {
            restaurant_window(ctx, true, ui, theme, texts, focus, state, store, now);
        });
}
/// Renders restaurant inside one native desktop child window.
#[allow(clippy::too_many_arguments)]
pub fn restaurant_window(
    ctx: &Context,
    active: bool,
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut RestaurantState,
    store: &Store,
    now: i64,
) {
    if active && ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        if state.print.kind.is_some() {
            state.print.kind = None;
        } else if state.confirm.is_some() {
            state.confirm = None;
        } else if state.dish_draft.is_some() {
            state.dish_draft = None;
        } else if state.bill_open {
            state.bill_open = false;
        } else if state.receipt.is_some() {
            state.receipt = None;
        } else if state.z_report_open {
            state.z_report_open = false;
        } else {
            state.back = true;
        }
    }
    if let Err(error) = state.refresh(store) {
        state.error = Some(error.to_string());
    }
    let company = store.company_profile().unwrap_or_default();
    let currency = if company.currency.trim().is_empty() {
        "€".to_string()
    } else {
        company.currency.clone()
    };

    let mut open_z = false;
    let mut new_dish = false;
    let mut save_dish = false;
    let mut cancel_dish = false;
    let mut select_table: Option<String> = None;
    let mut add_to_order: Option<Uuid> = None;
    let mut quantity: Option<(Uuid, Uuid, i64)> = None;
    let mut notes: Option<(Uuid, Uuid, String)> = None;
    let mut send_kitchen: Option<Uuid> = None;
    let mut cancel_order: Option<Uuid> = None;
    let mut open_bill: Option<Uuid> = None;
    let mut finalize: Option<Uuid> = None;
    let mut close_bill = false;
    let mut edit_dish: Option<Uuid> = None;
    let mut request_delete: Option<Uuid> = None;
    let mut confirm_yes = false;
    let mut confirm_no = false;
    let mut open_receipt: Option<Uuid> = None;
    let mut close_receipt = false;
    let mut print_receipt = false;
    let mut close_z = false;
    let mut print_z = false;
    let mut toggle_available: Option<Uuid> = None;
    let mut area: Option<String> = None;
    let mut category: Option<String> = None;
    let mut status_change: Option<(Uuid, &'static str)> = None;

    let open_orders = state.orders.iter().filter(|o| o.status != "paid").count();
    let kitchen_orders = state
        .orders
        .iter()
        .filter(|o| o.status == "ordered" || o.status == "preparing")
        .count();
    let daily = daily_restaurant_report(&state.orders, now);

    egui::ScrollArea::vertical()
        .auto_shrink([false, true])
        .show(ui, |ui| {
            // The reference commands ribbon: live counters and the two global actions.
            let (z, dish) = restaurant_header(
                ui,
                theme,
                texts,
                focus,
                &[
                    Counter {
                        label: texts.get("restaurant_kpi_open"),
                        value: open_orders.to_string(),
                        color: Some(theme.palette.warning),
                    },
                    Counter {
                        label: texts.get("restaurant_kpi_kitchen"),
                        value: kitchen_orders.to_string(),
                        color: Some(theme.palette.success),
                    },
                    Counter {
                        label: texts.get("restaurant_kpi_revenue"),
                        value: money(daily.gross_cents, &currency),
                        // The ribbon is dark in both appearances, so `palette.background` was a
                        // dark figure on a dark ribbon in light mode.
                        color: None,
                    },
                ],
            );
            open_z |= z;
            new_dish |= dish;
            ui.add_space(10.0);

            egui::Frame::none()
                .fill(theme.palette.surface_muted)
                .rounding(egui::Rounding::same(12.0))
                .inner_margin(egui::Margin::same(4.0))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for (view, key, icon, count, name) in [
                            (
                                RestaurantView::Tables,
                                "restaurant_tab_tables",
                                crate::icons::Icon::Bag,
                                open_orders,
                                "restaurant-tab-tables",
                            ),
                            (
                                RestaurantView::Kitchen,
                                "restaurant_tab_kitchen",
                                crate::icons::Icon::Clock,
                                kitchen_orders,
                                "restaurant-tab-kitchen",
                            ),
                            (
                                RestaurantView::Menu,
                                "restaurant_tab_menu",
                                crate::icons::Icon::BookOpen,
                                state.menu.len(),
                                "restaurant-tab-menu",
                            ),
                            (
                                RestaurantView::History,
                                "restaurant_tab_history",
                                crate::icons::Icon::Receipt,
                                state.orders.iter().filter(|o| o.status == "paid").count(),
                                "restaurant-tab-history",
                            ),
                        ] {
                            if restaurant_tab(
                                ui,
                                theme,
                                focus,
                                icon,
                                texts.get(key),
                                count,
                                state.view == view,
                                name,
                            ) {
                                state.view = view;
                            }
                        }
                    });
                });
            feedback(ui, theme, texts, state);
            ui.add_space(6.0);

            match state.view {
                RestaurantView::Tables => {
                    let wide = ui.available_width() >= crate::components::FORM_STACK_WIDTH * 1.6;
                    let total = ui.available_width();
                    if wide {
                        ui.horizontal_top(|ui| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(total * 0.61, 0.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    floor_and_menu(
                                        ui,
                                        theme,
                                        texts,
                                        focus,
                                        state,
                                        &currency,
                                        false,
                                        &mut select_table,
                                        &mut area,
                                        &mut category,
                                        &mut add_to_order,
                                    );
                                },
                            );
                            ui.add_space(14.0);
                            ui.allocate_ui_with_layout(
                                egui::vec2(total * 0.35, 0.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    order_panel(
                                        ui,
                                        theme,
                                        texts,
                                        focus,
                                        state,
                                        &currency,
                                        &mut quantity,
                                        &mut notes,
                                        &mut send_kitchen,
                                        &mut cancel_order,
                                        &mut open_bill,
                                    );
                                },
                            );
                        });
                        // The quick picker spans the whole page under the floor plan and the bill, as
                        // in `RestaurantModule.tsx`; inside the left column it left a hole under the
                        // shorter bill panel.
                        ui.add_space(12.0);
                        quick_menu(
                            ui,
                            theme,
                            texts,
                            focus,
                            state,
                            &currency,
                            &mut category,
                            &mut add_to_order,
                        );
                    } else {
                        floor_and_menu(
                            ui,
                            theme,
                            texts,
                            focus,
                            state,
                            &currency,
                            true,
                            &mut select_table,
                            &mut area,
                            &mut category,
                            &mut add_to_order,
                        );
                        ui.add_space(12.0);
                        order_panel(
                            ui,
                            theme,
                            texts,
                            focus,
                            state,
                            &currency,
                            &mut quantity,
                            &mut notes,
                            &mut send_kitchen,
                            &mut cancel_order,
                            &mut open_bill,
                        );
                    }
                }
                RestaurantView::Kitchen => {
                    crate::components::card(ui, theme, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(
                            RichText::new(texts.get("restaurant_kitchen_title"))
                                .strong()
                                .color(theme.palette.text),
                        );
                        ui.label(
                            RichText::new(texts.get("restaurant_kitchen_subtitle"))
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                        );
                    });
                    ui.add_space(10.0);
                    let orders: Vec<TableOrder> = state
                        .orders
                        .iter()
                        .filter(|o| o.status == "ordered" || o.status == "preparing")
                        .cloned()
                        .collect();
                    let columns = if ui.available_width() < crate::components::FORM_STACK_WIDTH {
                        1
                    } else if ui.available_width() < 1100.0 {
                        2
                    } else {
                        3
                    };
                    // Equal columns: the cards size themselves to the column, and no row can drift
                    // into its neighbour.
                    for chunk in orders.chunks(columns) {
                        ui.columns(columns, |cols| {
                            for (order, col) in chunk.iter().zip(cols.iter_mut()) {
                                kitchen_card(
                                    col,
                                    theme,
                                    texts,
                                    focus,
                                    order,
                                    time_of(order.opened_at),
                                    &mut status_change,
                                );
                            }
                        });
                        ui.add_space(10.0);
                    }
                    if orders.is_empty() {
                        crate::components::card(ui, theme, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new(texts.get("restaurant_kitchen_empty"))
                                        .strong()
                                        .color(theme.palette.text),
                                );
                                ui.label(
                                    RichText::new(texts.get("restaurant_kitchen_empty_hint"))
                                        .size(FONT_SMALL)
                                        .color(theme.palette.text_muted),
                                );
                            });
                        });
                    }
                }
                RestaurantView::Menu => {
                    crate::components::card(ui, theme, |ui| {
                        // The subtitle is long; inside a horizontal row a plain `vertical` would
                        // never wrap and would widen the whole page past a phone sheet.
                        let head_width = (ui.available_width() - 210.0).max(140.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(head_width, 0.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.set_max_width(head_width);
                                    ui.label(
                                        RichText::new(format!(
                                            "{} ({})",
                                            texts.get("restaurant_menu_title"),
                                            state.menu.len()
                                        ))
                                        .strong()
                                        .color(theme.palette.text),
                                    );
                                    ui.label(
                                        RichText::new(texts.get("restaurant_menu_subtitle"))
                                            .size(FONT_SMALL)
                                            .color(theme.palette.text_muted),
                                    );
                                },
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if button_with_id(
                                        ui,
                                        theme,
                                        focus,
                                        control_id("restaurant-add-dish"),
                                        texts.get("restaurant_add_dish"),
                                        ButtonVariant::Warning,
                                    )
                                    .activated
                                    {
                                        new_dish = true;
                                    }
                                },
                            );
                        });
                        ui.add_space(8.0);
                        menu_filter_row(ui, theme, texts, focus, state, &mut category);
                        ui.add_space(8.0);
                        let dishes = state.filtered_menu();
                        if dishes.is_empty() {
                            crate::components::empty_state(
                                ui,
                                theme,
                                texts.get("restaurant_menu_empty"),
                                texts.get("restaurant_menu_empty_hint"),
                            );
                        }
                        for dish in dishes {
                            let line = ui.allocate_exact_size(
                                egui::vec2(ui.available_width(), 1.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().rect_filled(line.0, 0.0, theme.palette.border);
                            // On a phone sheet the name, the badge, the price and three
                            // actions do not fit next to each other, so the row stacks.
                            let narrow = ui.available_width() < 560.0;
                            // A `vertical` inside a horizontal row sees infinite width, so its
                            // labels never wrap and the row grows past the panel. The text block
                            // gets an explicit width instead.
                            // Price and actions keep fixed columns on a wide row, so the price
                            // sits next to the buttons instead of floating in the middle.
                            let actions_width = if narrow { 0.0 } else { 236.0 };
                            let price_width = if narrow { 0.0 } else { 112.0 };
                            // Tile, text, price and actions share the row with three gaps; the
                            // tile is 38 px. The row used to overflow the card by ~20 px and
                            // clipped the delete button at the right edge.
                            let gap = ui.spacing().item_spacing.x;
                            let text_width = (ui.available_width()
                                - 38.0
                                - gap * 3.0
                                - actions_width
                                - price_width)
                                .max(120.0);
                            ui.horizontal(|ui| {
                                let (tile, _) = ui.allocate_exact_size(
                                    egui::vec2(38.0, 38.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().rect_filled(
                                    tile,
                                    egui::Rounding::same(10.0),
                                    theme.palette.surface_muted,
                                );
                                ui.painter().text(
                                    tile.center(),
                                    egui::Align2::CENTER_CENTER,
                                    monogram(&dish.name),
                                    egui::FontId::proportional(15.0),
                                    theme.palette.text,
                                );
                                ui.allocate_ui_with_layout(
                                    egui::vec2(text_width, 0.0),
                                    egui::Layout::top_down(egui::Align::Min),
                                    |ui| {
                                        ui.set_min_width(text_width);
                                        ui.set_max_width(text_width);
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(
                                                RichText::new(&dish.name)
                                                    .strong()
                                                    .color(theme.palette.text),
                                            );
                                            badge(
                                                ui,
                                                theme,
                                                texts.get(category_key(&dish.category)),
                                                Tone::Neutral,
                                            );
                                        });
                                        ui.label(
                                            RichText::new(&dish.ingredients)
                                                .size(FONT_SMALL)
                                                .color(theme.palette.text_muted),
                                        );
                                        if narrow {
                                            ui.horizontal_wrapped(|ui| {
                                                dish_price(ui, theme, texts, &dish, &currency);
                                                dish_row_actions(
                                                    ui,
                                                    theme,
                                                    texts,
                                                    focus,
                                                    &dish,
                                                    &mut request_delete,
                                                    &mut edit_dish,
                                                    &mut toggle_available,
                                                );
                                            });
                                        }
                                    },
                                );
                                if !narrow {
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(price_width, 0.0),
                                        egui::Layout::top_down(egui::Align::Max),
                                        |ui| {
                                            ui.set_min_width(price_width);
                                            ui.set_max_width(price_width);
                                            dish_price(ui, theme, texts, &dish, &currency);
                                        },
                                    );
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(actions_width, 0.0),
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.set_min_width(actions_width);
                                            dish_row_actions(
                                                ui,
                                                theme,
                                                texts,
                                                focus,
                                                &dish,
                                                &mut request_delete,
                                                &mut edit_dish,
                                                &mut toggle_available,
                                            );
                                        },
                                    );
                                }
                            });
                            ui.add_space(6.0);
                        }
                    });
                }
                RestaurantView::History => {
                    crate::components::card(ui, theme, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(
                            RichText::new(texts.get("restaurant_history_title"))
                                .strong()
                                .color(theme.palette.text),
                        );
                        ui.label(
                            RichText::new(texts.get("restaurant_history_subtitle"))
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                        );
                        ui.add_space(8.0);
                        let mut paid: Vec<TableOrder> = state
                            .orders
                            .iter()
                            .filter(|o| o.status == "paid")
                            .cloned()
                            .collect();
                        paid.sort_by_key(|o| std::cmp::Reverse(o.paid_at.unwrap_or(o.opened_at)));
                        if paid.is_empty() {
                            crate::components::empty_state(
                                ui,
                                theme,
                                texts.get("restaurant_history_empty"),
                                texts.get("restaurant_history_empty_hint"),
                            );
                        }
                        for order in paid {
                            let line = ui.allocate_exact_size(
                                egui::vec2(ui.available_width(), 1.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().rect_filled(line.0, 0.0, theme.palette.border);
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(&order.table_number)
                                                .strong()
                                                .color(theme.palette.text),
                                        );
                                        badge(
                                            ui,
                                            theme,
                                            &format!(
                                                "{} ({})",
                                                texts.get("restaurant_paid"),
                                                texts.get(payment_key(
                                                    order.payment_method.as_deref()
                                                ))
                                            ),
                                            Tone::Success,
                                        );
                                    });
                                    ui.label(
                                        RichText::new(format!(
                                            "{} · {} {}",
                                            order
                                                .paid_at
                                                .map(socdof_core::date::format_iso8601)
                                                .unwrap_or_default(),
                                            order.items.len(),
                                            texts.get("restaurant_positions")
                                        ))
                                        .size(FONT_SMALL)
                                        .color(theme.palette.text_muted),
                                    );
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if icon_button_with_id(
                                            ui,
                                            theme,
                                            focus,
                                            control_id(&format!("restaurant-receipt-{}", order.id)),
                                            crate::icons::Icon::Receipt,
                                            texts.get("restaurant_view_receipt"),
                                        )
                                        .activated
                                        {
                                            open_receipt = Some(order.id);
                                        }
                                        ui.label(
                                            RichText::new(money(
                                                order.total_cents + order.tip_cents,
                                                &currency,
                                            ))
                                            .strong()
                                            .color(theme.palette.text),
                                        );
                                    },
                                );
                            });
                            ui.add_space(6.0);
                        }
                    });
                }
            }
        });

    // ---- dialogs -----------------------------------------------------------
    // Every restaurant dialog dims the page behind it; the bill dialog used to sit on top of the
    // cart card with the card's text showing through its edge.
    if state.dish_draft.is_some()
        || state.bill_open
        || state.receipt.is_some()
        || state.z_report_open
        || state.confirm.is_some()
    {
        crate::components::modal_scrim(ctx);
    }
    // The panel, not the free space: in a narrow phone sheet `available_width` can report the whole
    // desktop and the dialog then grows past the right edge.
    let dialog_width = (ui.max_rect().width() - 32.0).clamp(240.0, 460.0);
    if let Some(dish) = state.dish_draft.as_mut() {
        dialog_foreground(
            ctx,
            theme,
            if state.dish_is_new {
                texts.get("restaurant_new_dish")
            } else {
                texts.get("restaurant_dish_editor")
            },
            dialog_width,
            |ui| {
                ui.set_max_width(dialog_width);
                // The label column and the grid spacing take about 150 px; the rest belongs to the
                // fields, so they stop inside the window padding instead of running past the border.
                ui.spacing_mut().text_edit_width = (ui.available_width() - 158.0).max(80.0);
                ui.label(
                    RichText::new(texts.get("restaurant_dish_hint"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.add_space(6.0);
                egui::Grid::new("restaurant-dish-form")
                    .num_columns(2)
                    .spacing([10.0, 8.0])
                    .show(ui, |ui| {
                        ui.label(texts.get("restaurant_name"));
                        ui.text_edit_singleline(&mut dish.name);
                        ui.end_row();
                        ui.label(texts.get("restaurant_category"));
                        egui::ComboBox::from_id_source("restaurant-dish-cat")
                            .selected_text(texts.get(category_key(&dish.category)))
                            .show_ui(ui, |ui| {
                                for cat in restaurant::CATEGORIES {
                                    ui.selectable_value(
                                        &mut dish.category,
                                        cat.to_string(),
                                        texts.get(category_key(cat)),
                                    );
                                }
                            });
                        ui.end_row();
                        ui.label(texts.get("restaurant_price_cents"));
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::DragValue::new(&mut dish.price_cents)
                                    .clamp_range(0..=100_000_000),
                            );
                            ui.label(
                                RichText::new(money(dish.price_cents, &currency))
                                    .size(FONT_SMALL)
                                    .color(theme.palette.text_muted),
                            );
                        });
                        ui.end_row();
                        ui.label(texts.get("restaurant_tax_bp"));
                        egui::ComboBox::from_id_source("restaurant-dish-tax")
                            .selected_text(format!("{:.0} %", dish.tax_rate_bp as f64 / 100.0))
                            .show_ui(ui, |ui| {
                                for rate in [700_i64, 1_900] {
                                    ui.selectable_value(
                                        &mut dish.tax_rate_bp,
                                        rate,
                                        format!("{:.0} %", rate as f64 / 100.0),
                                    );
                                }
                            });
                        ui.end_row();
                        ui.label(texts.get("restaurant_ingredients"));
                        ui.text_edit_singleline(&mut dish.ingredients);
                        ui.end_row();
                        ui.label(texts.get("restaurant_allergens"));
                        let mut allergens = dish.allergens.join(", ");
                        if ui.text_edit_singleline(&mut allergens).changed() {
                            dish.allergens = allergens
                                .split(',')
                                .map(|value| value.trim().to_string())
                                .filter(|value| !value.is_empty())
                                .collect();
                        }
                        ui.end_row();
                        ui.label(texts.get("restaurant_prep"));
                        ui.add(
                            egui::DragValue::new(&mut dish.prep_time_minutes).clamp_range(0..=600),
                        );
                        ui.end_row();
                        ui.label(texts.get("restaurant_available"));
                        ui.checkbox(&mut dish.is_available, "");
                        ui.end_row();
                    });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if button_with_id(
                        ui,
                        theme,
                        focus,
                        control_id("restaurant-dish-save"),
                        texts.get("restaurant_save"),
                        ButtonVariant::Warning,
                    )
                    .activated
                    {
                        save_dish = true;
                    }
                    if button_with_id(
                        ui,
                        theme,
                        focus,
                        control_id("restaurant-dish-cancel"),
                        texts.get("restaurant_cancel"),
                        ButtonVariant::Ghost,
                    )
                    .activated
                    {
                        cancel_dish = true;
                    }
                });
            },
        );
    }

    if state.bill_open {
        if let Some(order) = state.active_order().cloned() {
            dialog_foreground(
                ctx,
                theme,
                texts.get("restaurant_checkout"),
                dialog_width.min(400.0),
                |ui| {
                    ui.set_max_width(dialog_width.min(400.0));
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} {}",
                                texts.get("restaurant_bill_for"),
                                order.table_number
                            ))
                            .strong()
                            .color(theme.palette.text),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(money(order.total_cents, &currency))
                                    .strong()
                                    .color(theme.palette.warning),
                            );
                        });
                    });
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(texts.get("restaurant_payment"))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                    ui.horizontal(|ui| {
                        for method in ["cash", "card", "nfc"] {
                            if select_chip(
                                ui,
                                theme,
                                focus,
                                texts.get(payment_key(Some(method))),
                                state.payment_method == method,
                                &format!("restaurant-pay-{method}"),
                            ) {
                                state.payment_method = method.to_string();
                            }
                        }
                    });
                    ui.add_space(6.0);
                    egui::Grid::new("restaurant-bill-grid")
                        .num_columns(2)
                        .spacing([10.0, 8.0])
                        .show(ui, |ui| {
                            ui.label(texts.get("restaurant_tip_cents"));
                            ui.add(
                                egui::DragValue::new(&mut state.tip_cents)
                                    .clamp_range(0..=10_000_000),
                            );
                            ui.end_row();
                            ui.label(texts.get("restaurant_split_count"));
                            ui.add(
                                egui::DragValue::new(&mut state.split_count).clamp_range(1..=50),
                            );
                            ui.end_row();
                            if state.payment_method == "cash" {
                                ui.label(texts.get("restaurant_cash_given"));
                                ui.add(
                                    egui::DragValue::new(&mut state.cash_given_cents)
                                        .clamp_range(0..=100_000_000),
                                );
                                ui.end_row();
                            }
                            ui.label(texts.get("restaurant_per_person"));
                            ui.label(money(
                                (order.total_cents + state.tip_cents.max(0))
                                    / state.split_count.max(1),
                                &currency,
                            ));
                            ui.end_row();
                            ui.label(texts.get("restaurant_change"));
                            ui.label(money(
                                (state.cash_given_cents
                                    - order.total_cents
                                    - state.tip_cents.max(0))
                                .max(0),
                                &currency,
                            ));
                            ui.end_row();
                        });
                    ui.checkbox(&mut state.hospitality, texts.get("restaurant_hospitality"));
                    if state.hospitality {
                        egui::Grid::new("restaurant-hospitality")
                            .num_columns(2)
                            .spacing([10.0, 8.0])
                            .show(ui, |ui| {
                                ui.label(texts.get("restaurant_host"));
                                ui.text_edit_singleline(&mut state.hospitality_host);
                                ui.end_row();
                                ui.label(texts.get("restaurant_occasion"));
                                ui.text_edit_singleline(&mut state.hospitality_occasion);
                                ui.end_row();
                                ui.label(texts.get("restaurant_guests"));
                                ui.text_edit_singleline(&mut state.hospitality_guests);
                                ui.end_row();
                            });
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if button_with_id(
                            ui,
                            theme,
                            focus,
                            control_id("restaurant-bill-finalize"),
                            texts.get("restaurant_checkout"),
                            ButtonVariant::Warning,
                        )
                        .activated
                        {
                            finalize = Some(order.id);
                        }
                        if button_with_id(
                            ui,
                            theme,
                            focus,
                            control_id("restaurant-bill-cancel"),
                            texts.get("restaurant_cancel"),
                            ButtonVariant::Ghost,
                        )
                        .activated
                        {
                            close_bill = true;
                        }
                    });
                },
            );
        }
    }
    if let Some(id) = state.receipt {
        if let Some(order) = state.orders.iter().find(|order| order.id == id).cloned() {
            dialog_foreground(
                ctx,
                theme,
                texts.get("restaurant_view_receipt"),
                340.0,
                |ui| {
                    ui.set_max_width(340.0);
                    ui.label(
                        RichText::new(format!(
                            "{} · {}",
                            order.table_number,
                            order.receipt_number.as_deref().unwrap_or("—")
                        ))
                        .strong()
                        .color(theme.palette.text),
                    );
                    for item in &order.items {
                        ui.horizontal(|ui| {
                            ui.label(format!("{} × {}", item.qty, item.name));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(money(item.gross().cents(), &currency));
                                },
                            );
                        });
                    }
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(texts.get("restaurant_total"));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(money(
                                    order.total_cents + order.tip_cents,
                                    &currency,
                                ))
                                .strong()
                                .color(theme.palette.text),
                            );
                        });
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if button_with_id(
                            ui,
                            theme,
                            focus,
                            control_id("restaurant-receipt-print"),
                            texts.get("restaurant_receipt_print"),
                            ButtonVariant::Primary,
                        )
                        .activated
                        {
                            print_receipt = true;
                        }
                        if button_with_id(
                            ui,
                            theme,
                            focus,
                            control_id("restaurant-receipt-close"),
                            texts.get("restaurant_cancel"),
                            ButtonVariant::Secondary,
                        )
                        .activated
                        {
                            close_receipt = true;
                        }
                    });
                },
            );
        }
    }

    if let Some(confirm) = state.confirm {
        let (title, message) = match confirm {
            ConfirmAction::Dish(_) => (
                texts.get("restaurant_delete"),
                texts.get("restaurant_dish_delete_confirm"),
            ),
            ConfirmAction::CancelOrder(_) => (
                texts.get("restaurant_cancel_order"),
                texts.get("restaurant_cancel_confirm"),
            ),
        };
        dialog_foreground(ctx, theme, title, 320.0, |ui| {
            ui.set_max_width(320.0);
            ui.label(message);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if button_with_id(
                    ui,
                    theme,
                    focus,
                    control_id("restaurant-confirm-yes"),
                    texts.get("restaurant_delete"),
                    ButtonVariant::Danger,
                )
                .activated
                {
                    confirm_yes = true;
                }
                if button_with_id(
                    ui,
                    theme,
                    focus,
                    control_id("restaurant-confirm-no"),
                    texts.get("restaurant_cancel"),
                    ButtonVariant::Ghost,
                )
                .activated
                {
                    confirm_no = true;
                }
            });
        });
    }

    if state.z_report_open {
        dialog_foreground(ctx, theme, texts.get("restaurant_z_report"), 340.0, |ui| {
            ui.set_max_width(340.0);
            for (key, value) in [
                ("restaurant_kpi_today_orders", daily.receipts.to_string()),
                ("restaurant_kpi_cash", money(daily.cash_cents, &currency)),
                ("restaurant_kpi_card", money(daily.card_cents, &currency)),
                ("restaurant_kpi_tax", money(daily.tax_cents, &currency)),
                (
                    "restaurant_kpi_revenue",
                    money(daily.gross_cents, &currency),
                ),
            ] {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(texts.get(key))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(value).strong());
                    });
                });
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if button_with_id(
                    ui,
                    theme,
                    focus,
                    control_id("restaurant-z-print"),
                    texts.get("restaurant_z_print"),
                    ButtonVariant::Primary,
                )
                .activated
                {
                    print_z = true;
                }
                if button_with_id(
                    ui,
                    theme,
                    focus,
                    control_id("restaurant-z-close"),
                    texts.get("restaurant_cancel"),
                    ButtonVariant::Secondary,
                )
                .activated
                {
                    close_z = true;
                }
            });
        });
    }

    if print_receipt {
        if let Some(id) = state.receipt {
            if let Some(order) = state.orders.iter().find(|order| order.id == id).cloned() {
                state.print.open_receipt(&order);
            }
        }
    }
    if print_z {
        state.print.open_z_report(now);
    }
    crate::restaurant_print::dialogs(
        ctx,
        theme,
        texts,
        focus,
        &mut state.print,
        &state.orders,
        &company,
        &currency,
        now,
    );

    // ---- apply -------------------------------------------------------------
    if open_z {
        state.z_report_open = true;
    }
    if close_z {
        state.z_report_open = false;
    }
    if new_dish {
        state.start_new_dish(now);
    }
    if let Some(name) = select_table {
        state.selected_table = name;
    }
    if let Some(area) = area {
        state.area_filter = area;
    }
    if let Some(category) = category {
        state.category_filter = category;
    }
    if let Some(id) = add_to_order {
        if let Err(error) = state.add_item(store, id, now) {
            state.error = Some(error.to_string());
        }
    }
    if let Some((order, item, qty)) = quantity {
        if let Err(error) = state.set_quantity(store, order, item, qty, now) {
            state.error = Some(error.to_string());
        }
    }
    if let Some((order, item, note)) = notes {
        if let Err(error) = state.set_notes(store, order, item, &note, now) {
            state.error = Some(error.to_string());
        }
    }
    if let Some(id) = send_kitchen {
        if let Err(error) = state.set_status(store, id, "preparing", now) {
            state.error = Some(error.to_string());
        }
    }
    if let Some(id) = cancel_order {
        state.confirm = Some(ConfirmAction::CancelOrder(id));
    }
    if let Some(id) = open_bill {
        if let Ok(Some(order)) = store.restaurant_order(id) {
            state.split_count = state.split_count.max(1);
            state.cash_given_cents = state.cash_given_cents.max(order.total_cents);
        }
        state.bill_open = true;
    }
    if close_bill {
        state.bill_open = false;
    }
    if let Some(id) = finalize {
        match state.checkout(store, id, now) {
            Ok(_) => state.bill_open = false,
            Err(error) => state.error = Some(error.to_string()),
        }
    }
    if let Some(id) = edit_dish {
        state.edit_dish(id);
    }
    if let Some(id) = toggle_available {
        if let Ok(Some(mut dish)) = store.restaurant_menu_item(id) {
            dish.is_available = !dish.is_available;
            if let Err(error) = store.update_restaurant_menu_item(&dish) {
                state.error = Some(error.to_string());
            }
        }
    }
    if let Some(id) = request_delete {
        state.confirm = Some(ConfirmAction::Dish(id));
    }
    if confirm_no {
        state.confirm = None;
    }
    if confirm_yes {
        match state.confirm {
            Some(ConfirmAction::Dish(id)) => {
                if let Err(error) = state.delete_dish(store, id) {
                    state.error = Some(error.to_string());
                }
            }
            Some(ConfirmAction::CancelOrder(id)) => {
                if let Err(error) = state.cancel_order(store, id) {
                    state.error = Some(error.to_string());
                }
            }
            None => {}
        }
        state.confirm = None;
    }
    if save_dish {
        match state.save_dish(store) {
            Ok(()) => {}
            Err(error) => state.error = Some(error.to_string()),
        }
    }
    if cancel_dish {
        state.dish_draft = None;
    }
    if let Some(id) = open_receipt {
        state.receipt = Some(id);
    }
    if close_receipt {
        state.receipt = None;
    }
    if let Some((id, status)) = status_change {
        if let Err(error) = state.set_status(store, id, status, now) {
            state.error = Some(error.to_string());
        }
    }
}

fn payment_key(method: Option<&str>) -> &'static str {
    match method {
        Some("card") => "restaurant_pay_card",
        Some("nfc") => "restaurant_pay_nfc",
        _ => "restaurant_pay_cash",
    }
}

fn category_key(category: &str) -> &'static str {
    match category {
        "starters" => "restaurant_cat_starters",
        "pizza" => "restaurant_cat_pizza",
        "burgers" => "restaurant_cat_burgers",
        "desserts" => "restaurant_cat_desserts",
        "drinks" => "restaurant_cat_drinks",
        _ => "restaurant_cat_mains",
    }
}

fn time_of(millis: i64) -> String {
    // `HH:MM` out of the local millisecond clock, like `toLocaleTimeString` in the reference.
    let minutes = millis.rem_euclid(86_400_000) / 60_000;
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// Floor plan and the quick menu of the tables tab.
#[allow(clippy::too_many_arguments)]
fn floor_and_menu(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut RestaurantState,
    currency: &str,
    with_menu: bool,
    select_table: &mut Option<String>,
    area: &mut Option<String>,
    category: &mut Option<String>,
    add_to_order: &mut Option<Uuid>,
) {
    ui.horizontal_wrapped(|ui| {
        for (value, key) in [
            ("all", "restaurant_area_all"),
            ("indoor", "restaurant_area_indoor"),
            ("terrace", "restaurant_area_terrace"),
            ("bar", "restaurant_area_bar"),
            ("togo", "restaurant_area_togo"),
        ] {
            if select_chip(
                ui,
                theme,
                focus,
                texts.get(key),
                state.area_filter == value,
                &format!("restaurant-area-{value}"),
            ) {
                *area = Some(value.to_string());
            }
        }
    });
    ui.add_space(8.0);
    let tables = state.filtered_tables();
    let columns = if ui.available_width() < 420.0 {
        2
    } else if ui.available_width() < 760.0 {
        3
    } else {
        4
    };
    // The width must come from the section, not from the grid cell: inside a `Grid` the cell
    // reports only the rest of its own row.
    let spacing = 10.0;
    let tile_width =
        ((ui.available_width() - spacing * (columns - 1) as f32) / columns as f32).max(90.0);
    egui::Grid::new("restaurant-floor")
        .num_columns(columns)
        .spacing([spacing, spacing])
        .show(ui, |ui| {
            for (index, table) in tables.iter().enumerate() {
                let order = state
                    .orders
                    .iter()
                    .find(|o| o.table_number == table.name && o.status != "paid");
                if table_tile(
                    ui,
                    theme,
                    texts,
                    focus,
                    table,
                    order,
                    state.selected_table == table.name,
                    currency,
                    tile_width,
                ) {
                    *select_table = Some(table.name.clone());
                }
                if index % columns == columns - 1 {
                    ui.end_row();
                }
            }
        });
    if with_menu {
        ui.add_space(12.0);
        quick_menu(
            ui,
            theme,
            texts,
            focus,
            state,
            currency,
            category,
            add_to_order,
        );
    }
}

/// Quick picker under the floor plan: search, category chips and the dish tiles.
#[allow(clippy::too_many_arguments)]
fn quick_menu(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut RestaurantState,
    currency: &str,
    category: &mut Option<String>,
    add_to_order: &mut Option<Uuid>,
) {
    crate::components::card(ui, theme, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!(
                    "{} {}",
                    texts.get("restaurant_quick_menu"),
                    state.selected_table
                ))
                .strong()
                .color(theme.palette.text),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let width = ui.available_width().clamp(140.0, 240.0);
                ui.add(
                    egui::TextEdit::singleline(&mut state.query)
                        .id(control_id("restaurant-search"))
                        .desired_width(width)
                        .hint_text(texts.get("restaurant_search_hint")),
                );
            });
        });
        ui.add_space(6.0);
        menu_filter_row(ui, theme, texts, focus, state, category);
        ui.add_space(8.0);
        let dishes = state.filtered_menu();
        let columns = if ui.available_width() < 480.0 {
            1
        } else if ui.available_width() < 820.0 {
            2
        } else {
            3
        };
        let tile_width =
            ((ui.available_width() - 8.0 * (columns - 1) as f32) / columns as f32).max(110.0);
        egui::Grid::new("restaurant-quick-grid")
            .num_columns(columns)
            .spacing([8.0, 8.0])
            .show(ui, |ui| {
                for (index, dish) in dishes.iter().enumerate() {
                    if dish_tile(ui, theme, focus, dish, currency, tile_width) {
                        *add_to_order = Some(dish.id);
                    }
                    if index % columns == columns - 1 {
                        ui.end_row();
                    }
                }
            });
        if dishes.is_empty() {
            crate::components::empty_state(
                ui,
                theme,
                texts.get("restaurant_menu_empty"),
                texts.get("restaurant_menu_empty_hint"),
            );
        }
    });
}

/// Search field plus category chips, shared by the quick picker and the menu tab.
fn menu_filter_row(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &RestaurantState,
    category: &mut Option<String>,
) {
    ui.horizontal_wrapped(|ui| {
        if select_chip(
            ui,
            theme,
            focus,
            texts.get("restaurant_all"),
            state.category_filter == "all",
            "restaurant-cat-all",
        ) {
            *category = Some("all".to_string());
        }
        for cat in restaurant::CATEGORIES {
            if select_chip(
                ui,
                theme,
                focus,
                texts.get(category_key(cat)),
                state.category_filter == cat,
                &format!("restaurant-cat-{cat}"),
            ) {
                *category = Some(cat.to_string());
            }
        }
    });
}

/// The receipt panel of the selected table.
#[allow(clippy::too_many_arguments)]
fn order_panel(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &RestaurantState,
    currency: &str,
    quantity: &mut Option<(Uuid, Uuid, i64)>,
    notes: &mut Option<(Uuid, Uuid, String)>,
    send_kitchen: &mut Option<Uuid>,
    cancel_order: &mut Option<Uuid>,
    open_bill: &mut Option<Uuid>,
) {
    crate::components::card(ui, theme, |ui| {
        let order = state.active_order().cloned();
        ui.horizontal_wrapped(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{} {}",
                        texts.get("restaurant_bill_for"),
                        state.selected_table
                    ))
                    .strong()
                    .color(theme.palette.text),
                );
                ui.label(
                    RichText::new(match order.as_ref().map(|o| o.status.as_str()) {
                        Some("preparing") => texts.get("restaurant_status_preparing"),
                        Some(_) => texts.get("restaurant_status_open"),
                        None => texts.get("restaurant_free"),
                    })
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
                );
            });
            if let Some(order) = &order {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if icon_button_with_id(
                        ui,
                        theme,
                        focus,
                        control_id("restaurant-cancel-order"),
                        crate::icons::Icon::Trash,
                        texts.get("restaurant_cancel_order"),
                    )
                    .activated
                    {
                        *cancel_order = Some(order.id);
                    }
                });
            }
        });
        ui.add_space(6.0);
        let line =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
        ui.painter().rect_filled(line.0, 0.0, theme.palette.border);
        ui.add_space(6.0);
        match &order {
            Some(order) if !order.items.is_empty() => {
                for item in &order.items {
                    egui::Frame::none()
                        .fill(theme.palette.surface_muted)
                        .stroke(egui::Stroke::new(1.0_f32, theme.palette.border))
                        .rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::same(8.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(&item.name)
                                            .size(11.5)
                                            .strong()
                                            .color(theme.palette.text),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "{} · {} {:.0} %",
                                            money(item.gross().cents(), currency),
                                            texts.get("restaurant_tax_short"),
                                            item.tax_rate_bp as f64 / 100.0
                                        ))
                                        .size(9.5)
                                        .color(theme.palette.text_muted),
                                    );
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            RichText::new(money(
                                                item.gross().cents() * item.qty,
                                                currency,
                                            ))
                                            .size(11.5)
                                            .strong()
                                            .color(theme.palette.text),
                                        );
                                        if button_with_id(
                                            ui,
                                            theme,
                                            focus,
                                            control_id(&format!("restaurant-qty-plus-{}", item.id)),
                                            "+",
                                            ButtonVariant::Secondary,
                                        )
                                        .activated
                                        {
                                            *quantity = Some((order.id, item.id, item.qty + 1));
                                        }
                                        ui.label(
                                            RichText::new(item.qty.to_string())
                                                .size(12.0)
                                                .strong()
                                                .color(theme.palette.text),
                                        );
                                        if button_with_id(
                                            ui,
                                            theme,
                                            focus,
                                            control_id(&format!(
                                                "restaurant-qty-minus-{}",
                                                item.id
                                            )),
                                            "−",
                                            ButtonVariant::Secondary,
                                        )
                                        .activated
                                        {
                                            *quantity = Some((order.id, item.id, item.qty - 1));
                                        }
                                    },
                                );
                            });
                            let mut note = item.notes.clone();
                            let response = ui.add(
                                egui::TextEdit::singleline(&mut note)
                                    .id(control_id(&format!("restaurant-note-{}", item.id)))
                                    .desired_width(ui.available_width())
                                    .hint_text(texts.get("restaurant_note_hint")),
                            );
                            if response.changed() {
                                *notes = Some((order.id, item.id, note.clone()));
                            }
                        });
                    ui.add_space(4.0);
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(texts.get("restaurant_total"))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(money(order.total_cents, currency))
                                .size(16.0)
                                .strong()
                                .color(theme.palette.warning),
                        );
                    });
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if button_with_id(
                        ui,
                        theme,
                        focus,
                        control_id("restaurant-send-kitchen"),
                        texts.get("restaurant_send_kitchen"),
                        ButtonVariant::Secondary,
                    )
                    .activated
                    {
                        *send_kitchen = Some(order.id);
                    }
                    if button_with_id(
                        ui,
                        theme,
                        focus,
                        control_id("restaurant-bill"),
                        texts.get("restaurant_checkout"),
                        ButtonVariant::Warning,
                    )
                    .activated
                    {
                        *open_bill = Some(order.id);
                    }
                });
            }
            _ => {
                ui.vertical_centered(|ui| {
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new(texts.get("restaurant_no_order"))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                    ui.label(
                        RichText::new(texts.get("restaurant_order_hint"))
                            .size(10.0)
                            .color(theme.palette.text_muted),
                    );
                    ui.add_space(16.0);
                });
            }
        }
    });
}

/// Gross price and tax rate of one menu row.
fn dish_price(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, dish: &MenuItem, currency: &str) {
    ui.label(
        RichText::new(money(dish.gross().cents(), currency))
            .strong()
            .color(theme.palette.text),
    );
    ui.label(
        RichText::new(format!(
            "{} {:.0} %",
            texts.get("restaurant_tax_short"),
            dish.tax_rate_bp as f64 / 100.0
        ))
        .size(10.0)
        .color(theme.palette.text_muted),
    );
}

/// Availability toggle, edit and delete of one menu row.
#[allow(clippy::too_many_arguments)]
fn dish_row_actions(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    dish: &MenuItem,
    request_delete: &mut Option<Uuid>,
    edit_dish: &mut Option<Uuid>,
    toggle_available: &mut Option<Uuid>,
) {
    if icon_button_with_id(
        ui,
        theme,
        focus,
        control_id(&format!("restaurant-delete-dish-{}", dish.id)),
        crate::icons::Icon::Trash,
        texts.get("restaurant_delete"),
    )
    .activated
    {
        *request_delete = Some(dish.id);
    }
    if icon_button_with_id(
        ui,
        theme,
        focus,
        control_id(&format!("restaurant-edit-dish-{}", dish.id)),
        crate::icons::Icon::Edit,
        texts.get("restaurant_edit"),
    )
    .activated
    {
        *edit_dish = Some(dish.id);
    }
    if toggle_pill(
        ui,
        theme,
        focus,
        control_id(&format!("restaurant-toggle-dish-{}", dish.id)),
        if dish.is_available {
            texts.get("restaurant_available")
        } else {
            texts.get("restaurant_unavailable")
        },
        dish.is_available,
    )
    .activated
    {
        *toggle_available = Some(dish.id);
    }
}

/// One kitchen order card with its status actions.
fn kitchen_card(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    order: &TableOrder,
    time: String,
    status_change: &mut Option<(Uuid, &'static str)>,
) {
    crate::components::card(ui, theme, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(&order.table_number)
                        .strong()
                        .color(theme.palette.text),
                );
                // A table without a server used to leave a dangling separator.
                let subtitle = if order.server_name.trim().is_empty() {
                    time.clone()
                } else {
                    format!("{} · {}", time, order.server_name)
                };
                ui.label(
                    RichText::new(subtitle)
                        .size(10.0)
                        .color(theme.palette.text_muted),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                badge(
                    ui,
                    theme,
                    texts.get(if order.status == "preparing" {
                        "restaurant_status_preparing"
                    } else {
                        "restaurant_status_ordered"
                    }),
                    Tone::Warning,
                );
            });
        });
        ui.add_space(6.0);
        for item in &order.items {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!("{}×", item.qty))
                        .size(11.0)
                        .strong()
                        .color(theme.palette.warning),
                );
                ui.label(RichText::new(&item.name).size(11.5));
            });
            if !item.notes.is_empty() {
                ui.add_space(2.0);
                badge(ui, theme, &item.notes, Tone::Danger);
            }
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            egui::Frame::none()
                .fill(theme.palette.surface_muted)
                .stroke(egui::Stroke::new(1.0_f32, theme.palette.border))
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(egui::Margin::symmetric(12.0, 5.0))
                .show(ui, |ui| {
                    let response = ui.add(
                        egui::Label::new(
                            RichText::new(texts.get("restaurant_kitchen_back"))
                                .size(11.0)
                                .color(theme.palette.text),
                        )
                        .sense(egui::Sense::click()),
                    );
                    let rect = response.rect;
                    let hit = crate::components::custom_control(
                        ui,
                        focus,
                        control_id(&format!("restaurant-kitchen-back-{}", order.id)),
                        rect,
                        egui::Sense::click(),
                    );
                    if hit.hover_t > 0.0 {
                        ui.painter().rect(
                            rect,
                            egui::Rounding::same(RADIUS_CONTROL),
                            crate::motion::mix(
                                egui::Color32::TRANSPARENT,
                                theme.accent.light,
                                hit.hover_t,
                            ),
                            egui::Stroke::NONE,
                        );
                    }
                    if hit.focused {
                        focus.ring(ui, theme, rect);
                    }
                    if hit.activated {
                        *status_change = Some((order.id, "ordered"));
                    }
                });
            egui::Frame::none()
                .fill(theme.palette.success)
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(egui::Margin::symmetric(16.0, 5.0))
                .show(ui, |ui| {
                    let response = ui.add(
                        egui::Label::new(
                            RichText::new(texts.get("restaurant_kitchen_ready"))
                                .size(11.0)
                                .strong()
                                .color(crate::theme::contrast_text(theme.palette.success)),
                        )
                        .sense(egui::Sense::click()),
                    );
                    let rect = response.rect;
                    let hit = crate::components::custom_control(
                        ui,
                        focus,
                        control_id(&format!("restaurant-kitchen-ready-{}", order.id)),
                        rect,
                        egui::Sense::click(),
                    );
                    if hit.hover_t > 0.0 {
                        ui.painter().rect(
                            rect,
                            egui::Rounding::same(RADIUS_CONTROL),
                            crate::motion::mix(
                                egui::Color32::TRANSPARENT,
                                theme.accent.light,
                                hit.hover_t,
                            ),
                            egui::Stroke::NONE,
                        );
                    }
                    if hit.focused {
                        focus.ring(ui, theme, rect);
                    }
                    if hit.activated {
                        *status_change = Some((order.id, "ready"));
                    }
                });
        });
    });
}
/// Seeds the reference menu and one service day for the preview scenes.
///
/// The reference ships eleven default dishes and a floor plan with open orders; the shipped app keeps
/// demo orders out of the product, so the seeding lives here and only the preview calls it.
pub fn seed_restaurant(store: &Store) -> socdof_core::CoreResult<()> {
    if store.restaurant_menu()?.is_empty() {
        for dish in restaurant::default_menu() {
            store.insert_restaurant_menu_item(&dish)?;
        }
    }
    if !store.restaurant_orders()?.is_empty() {
        return Ok(());
    }
    for (table, server, status, minutes, dishes) in [
        (
            "Tisch 1 (Fenster)",
            "Anna Berger",
            "preparing",
            34_i64,
            &["Pizza Diavola", "Aperol Spritz"][..],
        ),
        (
            "Tisch 3 (Ecke)",
            "Markus Weber",
            "ordered",
            12,
            &["Bruschetta Classico", "Tagliolini al Tartufo"][..],
        ),
        (
            "Tisch 7 (Terrasse)",
            "Sara Conti",
            "ordered",
            6,
            &["Dry-Aged Angus Burger"][..],
        ),
    ] {
        seeded_order(store, table, server, status, minutes, dishes)?;
    }
    let now = socdof_core::now_millis();
    let paid = seeded_order(
        store,
        "Tisch 2",
        "Anna Berger",
        "paid",
        96,
        &["Pizza Margherita", "San Pellegrino"],
    )?;
    if let Some(mut order) = store.restaurant_order(paid)? {
        let year = socdof_core::date::civil_from_millis(now).0;
        order.payment_method = Some("cash".into());
        order.paid_at = Some(now - 78 * 60_000);
        order.tip_cents = 250;
        order.cash_tendered_cents = Some(order.total_cents + 750);
        order.cash_change_cents = Some(500);
        order.receipt_number = Some(format!("GASTRO/{year}/0001"));
        order.updated_at = now;
        store.update_restaurant_order(&order)?;
    }
    let paid = seeded_order(
        store,
        "Bar Platz 1",
        "Sara Conti",
        "paid",
        150,
        &["Espresso Barista"],
    )?;
    if let Some(mut order) = store.restaurant_order(paid)? {
        let year = socdof_core::date::civil_from_millis(now).0;
        order.payment_method = Some("card".into());
        order.paid_at = Some(now - 132 * 60_000);
        order.receipt_number = Some(format!("GASTRO/{year}/0002"));
        order.updated_at = now;
        store.update_restaurant_order(&order)?;
    }
    Ok(())
}

fn seeded_order(
    store: &Store,
    table: &str,
    server: &str,
    status: &str,
    minutes_ago: i64,
    dishes: &[&str],
) -> socdof_core::CoreResult<Uuid> {
    let menu = store.restaurant_menu()?;
    let opened = socdof_core::now_millis() - minutes_ago * 60_000;
    let mut order = TableOrder::new(table, opened);
    order.server_name = server.to_string();
    for needle in dishes {
        if let Some(item) = menu.iter().find(|item| item.name.contains(needle)) {
            order.add_menu_item(item, opened);
        }
    }
    order.status = status.to_string();
    order.recalculate();
    store.insert_restaurant_order(&order)?;
    Ok(order.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daily_z_report_counts_paid_orders_and_groups_only_cash_and_card_tenders() {
        let now = 1_800_000_000_000;
        let mut cash = TableOrder::new("T-1", now);
        cash.status = "paid".into();
        cash.paid_at = Some(now);
        cash.payment_method = Some("cash".into());
        cash.total_cents = 1_000;
        cash.tax_total_cents = 190;

        let mut nfc = TableOrder::new("T-2", now);
        nfc.status = "paid".into();
        nfc.paid_at = Some(now);
        nfc.payment_method = Some("nfc".into());
        nfc.total_cents = 2_000;
        nfc.tax_total_cents = 380;

        let mut transfer = TableOrder::new("T-3", now);
        transfer.status = "paid".into();
        transfer.paid_at = Some(now);
        transfer.payment_method = Some("transfer".into());
        transfer.total_cents = 3_000;

        let mut yesterday = TableOrder::new("T-4", now);
        yesterday.status = "paid".into();
        yesterday.paid_at = Some(now - 86_400_000);
        yesterday.payment_method = Some("cash".into());
        yesterday.total_cents = 4_000;

        let report = daily_restaurant_report(&[cash, nfc, transfer, yesterday], now);
        assert_eq!(
            report,
            DailyRestaurantReport {
                receipts: 3,
                cash_cents: 1_000,
                card_cents: 2_000,
                tax_cents: 570,
                gross_cents: 6_000,
            }
        );
    }

    #[test]
    fn restaurant_menu_orders_and_checkout_persist_atomically() {
        let store = Store::open_in_memory().expect("store");
        let mut state = RestaurantState::new();
        state.refresh(&store).expect("refresh");
        let dish = state
            .menu
            .iter()
            .find(|d| d.is_available)
            .expect("menu dish")
            .id;
        state
            .add_item(&store, dish, 1_800_000_000_000)
            .expect("add");
        let order = state.active_order().expect("order").clone();
        state
            .set_status(&store, order.id, "preparing", 1_800_000_000_001)
            .expect("kitchen");
        state.payment_method = "card".into();
        let number = state
            .checkout(&store, order.id, 1_800_000_000_002)
            .expect("checkout");
        assert!(!number.is_empty());
        assert_eq!(
            store.restaurant_order(order.id).unwrap().unwrap().status,
            "paid"
        );
        assert_eq!(store.pos_order_count().unwrap(), 1);
        assert_eq!(store.list_invoices().unwrap().len(), 1);
    }
    #[test]
    fn order_notes_server_status_and_cash_checkout_are_preserved() {
        let store = Store::open_in_memory().expect("store");
        let mut state = RestaurantState::new();
        state.refresh(&store).expect("refresh");
        let dish = state.menu.iter().find(|d| d.is_available).unwrap().id;
        state
            .add_item(&store, dish, 1_800_000_000_000)
            .expect("add");
        let order = state.active_order().unwrap().clone();
        let item = order.items[0].id;
        state
            .set_quantity(&store, order.id, item, 2, 1_800_000_000_001)
            .expect("quantity");
        state
            .set_notes(&store, order.id, item, " ohne Zwiebeln ", 1_800_000_000_002)
            .expect("notes");
        state
            .set_server(&store, order.id, " Service ", 1_800_000_000_003)
            .expect("server");
        state
            .set_status(&store, order.id, "preparing", 1_800_000_000_004)
            .expect("status");
        let stored = store.restaurant_order(order.id).unwrap().unwrap();
        assert_eq!(stored.items[0].qty, 2);
        assert_eq!(stored.items[0].notes, "ohne Zwiebeln");
        assert_eq!(stored.server_name, "Service");
        assert_eq!(stored.status, "preparing");
        state.payment_method = "cash".into();
        state.cash_given_cents = 0;
        assert!(state.checkout(&store, order.id, 1_800_000_000_005).is_err());
        state.cash_given_cents = stored.total_cents + 200;
        state.tip_cents = 100;
        state.hospitality = true;
        state.hospitality_host = "SOCDOF".into();
        state.hospitality_occasion = "Geschäftsessen".into();
        state.hospitality_guests = "2 Personen".into();
        state
            .checkout(&store, order.id, 1_800_000_000_006)
            .expect("cash checkout");
        let paid = store.restaurant_order(order.id).unwrap().unwrap();
        assert_eq!(paid.status, "paid");
        assert_eq!(paid.tip_cents, 100);
        assert!(
            state.cancel_order(&store, order.id).is_err(),
            "paid receipts must remain in the archive"
        );
        assert!(store.restaurant_order(order.id).unwrap().is_some());
        assert!(paid.is_hospitality_receipt);
        assert_eq!(paid.hospitality_host, "SOCDOF");
        assert!(paid.cash_change_cents.unwrap() >= 0);
    }

    #[test]
    fn nfc_checkout_preserves_mobile_wallet_payment_in_pos_ledger() {
        let store = Store::open_in_memory().expect("store");
        let mut state = RestaurantState::new();
        state.refresh(&store).expect("refresh");
        let dish = state
            .menu
            .iter()
            .find(|item| item.is_available)
            .expect("available dish")
            .id;
        state
            .add_item(&store, dish, 1_800_000_000_000)
            .expect("add dish");
        let order = state.active_order().expect("open order").clone();
        state.payment_method = "nfc".to_string();
        state
            .checkout(&store, order.id, 1_800_000_000_001)
            .expect("NFC checkout");

        let receipts = store.list_pos_orders().expect("POS receipts");
        assert_eq!(receipts.len(), 1);
        assert_eq!(receipts[0].payment_method, PosPaymentMethod::Nfc);
        assert_eq!(
            store
                .restaurant_order(order.id)
                .expect("restaurant order")
                .unwrap()
                .payment_method
                .as_deref(),
            Some("nfc")
        );
    }

    #[test]
    fn invalid_menu_dish_is_not_saved() {
        let store = Store::open_in_memory().expect("store");
        let mut state = RestaurantState::new();
        state.refresh(&store).expect("refresh");
        let before = state.menu.len();
        state.start_new_dish(1_800_000_000_000);
        state.dish_draft.as_mut().unwrap().name.clear();
        assert!(state.save_dish(&store).is_err());
        assert_eq!(store.restaurant_menu().unwrap().len(), before);
    }
    #[test]
    fn removing_last_order_line_removes_open_order() {
        let store = Store::open_in_memory().expect("store");
        let mut state = RestaurantState::new();
        state.refresh(&store).expect("refresh");
        state
            .add_item(&store, state.menu[0].id, 1_800_000_000_000)
            .expect("add");
        let order = state.active_order().unwrap().clone();
        state
            .set_quantity(&store, order.id, order.items[0].id, 0, 1_800_000_000_001)
            .expect("remove");
        assert!(state.active_order().is_none());
    }

    /// Drives the rendered module with real pointer and keyboard events.
    struct RestaurantHarness {
        ctx: egui::Context,
        theme: Theme,
        texts: UiTexts,
        focus: FocusState,
        state: RestaurantState,
        store: Store,
        now: i64,
        time: f64,
    }

    impl RestaurantHarness {
        fn new(appearance: crate::theme::Appearance) -> Self {
            let store = Store::open_in_memory().expect("store");
            let texts = UiTexts::embedded(socdof_core::domain::settings::Language::De).expect("de");
            seed_restaurant(&store).expect("seed");
            let mut state = RestaurantState::new();
            state.refresh(&store).expect("refresh");
            state.reset_for_open(&store).expect("reset");
            let mut harness = Self {
                ctx: crate::theme::headless_context(),
                theme: Theme::new(appearance, "indigo"),
                texts,
                focus: FocusState::default(),
                state,
                store,
                now: 1_800_000_000_000,
                time: 1.0,
            };
            harness.settle();
            harness
        }

        fn frame(&mut self, events: Vec<egui::Event>) {
            self.time += 1.0 / 60.0;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 900.0),
                )),
                events,
                time: Some(self.time),
                ..Default::default()
            };
            let Self {
                ctx,
                theme,
                texts,
                focus,
                state,
                store,
                now,
                ..
            } = self;
            let _ = ctx.run(input, |ctx| {
                restaurant(ctx, theme, texts, focus, state, store, *now);
            });
        }

        fn settle(&mut self) {
            for _ in 0..4 {
                self.frame(Vec::new());
            }
        }

        fn rect(&self, name: &str) -> egui::Rect {
            self.ctx
                .read_response(control_id(name))
                .unwrap_or_else(|| panic!("control {name} was not drawn"))
                .rect
        }

        fn click(&mut self, name: &str) {
            let pos = self.rect(name).center();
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

        fn type_text(&mut self, text: &str) {
            self.frame(vec![egui::Event::Text(text.to_string())]);
            self.settle();
        }

        fn press_backspace(&mut self, times: usize) {
            for _ in 0..times {
                self.frame(vec![egui::Event::Key {
                    key: egui::Key::Backspace,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }]);
            }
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

        fn set_draft(&mut self, edit: impl FnOnce(&mut MenuItem)) {
            let mut draft = self.state.dish_draft.clone().expect("open dish form");
            edit(&mut draft);
            self.state.dish_draft = Some(draft);
            self.settle();
        }
    }

    #[test]
    fn pointer_flow_switches_tabs_filters_and_edits_record() {
        let mut harness = RestaurantHarness::new(crate::theme::Appearance::Light);

        // Area chips filter the floor plan and the tabs switch the view.
        harness.click("restaurant-area-terrace");
        assert_eq!(harness.state.area_filter, "terrace");
        assert!(harness
            .state
            .filtered_tables()
            .iter()
            .all(|table| table.area == "terrace"));
        harness.click("restaurant-tab-kitchen");
        assert_eq!(harness.state.view, RestaurantView::Kitchen);
        harness.click("restaurant-tab-history");
        assert_eq!(harness.state.view, RestaurantView::History);
        harness.click("restaurant-tab-tables");
        assert_eq!(harness.state.view, RestaurantView::Tables);

        // Selecting a table drives the real order through the kitchen and back.
        harness.click("restaurant-table-Tisch 7 (Terrasse)");
        assert_eq!(harness.state.selected_table, "Tisch 7 (Terrasse)");
        let order_id = harness.state.active_order().expect("open order").id;
        harness.click("restaurant-send-kitchen");
        assert_eq!(
            harness
                .store
                .restaurant_order(order_id)
                .expect("read order")
                .expect("order")
                .status,
            "preparing"
        );

        // Both header ribbon actions open their dialogs and Escape closes them.
        harness.click("restaurant-z-report");
        assert!(harness.state.z_report_open);
        harness.click("restaurant-z-print");
        assert_eq!(
            harness.state.print.kind,
            Some(crate::restaurant_print::RestaurantPrintKind::ZReport)
        );
        harness.state.print = Default::default();
        harness.click("restaurant-z-close");
        assert!(!harness.state.z_report_open);
        harness.click("restaurant-new-dish");
        assert!(harness.state.dish_draft.is_some());
        harness.press_escape();
        assert!(harness.state.dish_draft.is_none());

        // Billing dialog opens and finalises the order as a paid receipt.
        harness.click("restaurant-bill");
        assert!(harness.state.bill_open);
        harness.click("restaurant-bill-cancel");
        assert!(!harness.state.bill_open);
        harness.click("restaurant-bill");
        harness.click("restaurant-bill-finalize");
        let paid = harness
            .store
            .restaurant_order(order_id)
            .expect("read order")
            .expect("order");
        assert_eq!(paid.status, "paid");
        assert!(paid.receipt_number.is_some());
        assert!(paid.payment_method.is_some());

        // Cancelling another order asks first and then removes it from the store.
        harness.click("restaurant-area-all");
        harness.click("restaurant-table-Tisch 3 (Ecke)");
        let cancel_id = harness.state.active_order().expect("open order").id;
        harness.click("restaurant-cancel-order");
        assert_eq!(
            harness.state.confirm,
            Some(ConfirmAction::CancelOrder(cancel_id))
        );
        harness.click("restaurant-confirm-no");
        assert!(harness.state.confirm.is_none());
        assert!(harness
            .store
            .restaurant_order(cancel_id)
            .expect("read")
            .is_some());
        harness.click("restaurant-cancel-order");
        harness.click("restaurant-confirm-yes");
        assert!(harness
            .store
            .restaurant_order(cancel_id)
            .expect("read")
            .is_none());

        // Search and category chips filter the quick menu.
        harness.click("restaurant-search");
        harness.type_text("Pizza");
        assert_eq!(harness.state.query, "Pizza");
        assert!(harness
            .state
            .filtered_menu()
            .iter()
            .all(|dish| dish.name.to_lowercase().contains("pizza")));
        harness.press_backspace(5);
        assert!(harness.state.query.is_empty());
        harness.click("restaurant-cat-drinks");
        assert_eq!(harness.state.category_filter, "drinks");
        assert!(harness
            .state
            .filtered_menu()
            .iter()
            .all(|dish| dish.category == "drinks"));
        harness.click("restaurant-cat-all");
        assert_eq!(harness.state.category_filter, "all");

        // Dish create, edit and delete keep the store in sync.
        harness.click("restaurant-tab-menu");
        let before = harness.state.menu.len();
        harness.click("restaurant-add-dish");
        assert!(harness.state.dish_draft.is_some());
        harness.set_draft(|dish| {
            dish.name = "Pizza Test".to_string();
            dish.category = "pizza".to_string();
            dish.price_cents = 1_230;
            dish.tax_rate_bp = 700;
        });
        harness.click("restaurant-dish-save");
        assert_eq!(harness.state.menu.len(), before + 1);
        let created = harness
            .store
            .restaurant_menu()
            .expect("menu")
            .into_iter()
            .find(|dish| dish.name == "Pizza Test")
            .expect("stored dish");
        assert_eq!(created.price_cents, 1_230);

        harness.click(&format!("restaurant-edit-dish-{}", created.id));
        harness.set_draft(|dish| dish.price_cents = 1_390);
        harness.click("restaurant-dish-save");
        assert_eq!(
            harness
                .store
                .restaurant_menu_item(created.id)
                .expect("read")
                .expect("dish")
                .price_cents,
            1_390
        );

        harness.click(&format!("restaurant-delete-dish-{}", created.id));
        assert_eq!(harness.state.confirm, Some(ConfirmAction::Dish(created.id)));
        harness.click("restaurant-confirm-yes");
        assert!(harness
            .store
            .restaurant_menu_item(created.id)
            .expect("read")
            .is_none());
        assert_eq!(harness.state.menu.len(), before);

        // Paid receipt: view dialog opens the print preview of that order.
        harness.click("restaurant-tab-history");
        harness.click(&format!("restaurant-receipt-{}", paid.id));
        assert_eq!(harness.state.receipt, Some(paid.id));
        harness.click("restaurant-receipt-print");
        assert_eq!(
            harness.state.print.kind,
            Some(crate::restaurant_print::RestaurantPrintKind::Receipt(
                paid.id
            ))
        );
        harness.state.print = Default::default();
        harness.click("restaurant-receipt-close");
        assert!(harness.state.receipt.is_none());
    }
}
