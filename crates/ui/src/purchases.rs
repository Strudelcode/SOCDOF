//! Purchases module screen: suppliers, purchase orders and the goods receipt.
//!
//! The screen works on the core store: the list and search through [`Store::list_purchase_orders`]
//! and [`Store::search_purchase_orders`], writes through [`Store::insert_purchase_order`],
//! [`Store::update_purchase_order`] and [`Store::delete_purchase_order`], the lifecycle through
//! [`Store::set_purchase_order_status`] and the receipt through [`Store::receive_purchase_order`].
//! Validation and the stock movements stay in the domain
//! ([`socdof_core::domain::purchase::PurchaseOrder`]); the screen only maps snake_case codes to
//! catalogue keys, so invalid input never reaches the database.
//!
//! Views are list, detail and form. Every control registers in the shared [`FocusState`], every
//! visible string comes from the catalogue and all painting uses the design tokens.

use egui::{Align, Align2, Context, Layout, Rect, RichText, Rounding, Sense, Stroke, Vec2};
use socdof_core::date;
use socdof_core::domain::contact::{Contact, ContactKind};
use socdof_core::domain::product::Product;
use socdof_core::domain::purchase::{PurchaseOrder, PurchaseOrderLine, PurchaseOrderStatus};
use socdof_core::domain::recurring_invoice::RecurringInterval;
use socdof_core::domain::recurring_purchase::RecurringPurchase;
use socdof_core::money::Money;
use socdof_core::store::Store;
use uuid::Uuid;

use crate::components::{
    badge, button, card, form_columns, icon_button, modal, modal_foreground, search_field_reserved,
    table_cell, table_columns, ButtonVariant, Tone, FORM_STACK_WIDTH,
};
use crate::controls::{select, text_field, PopupState};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::icons::Icon;
use crate::purchase_sheet::{self, PurchaseActions, PurchaseSheet, SheetData};
use crate::theme::Theme;
use crate::tokens::{with_alpha, CARD_PADDING, FONT_SMALL, FONT_TITLE};

/// Fixed timestamp of the sample orders, shared with the other module fixtures.
pub const SAMPLE_NOW_MS: i64 = crate::dashboard::SAMPLE_NOW_MS;

/// Length of one day in milliseconds.
const DAY_MS: i64 = 24 * 60 * 60 * 1_000;

/// Delivery window suggested for a new order.
const DELIVERY_DAYS: i64 = 7;

/// View currently shown by the purchases screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PurchasesView {
    /// Searchable list of all purchase orders.
    #[default]
    List,
    /// Detail of the selected order with positions and status actions.
    Detail,
    /// Create or edit form with the positions.
    Form,
    /// Recurring purchase order schedules.
    Recurring,
}

impl PurchasesView {
    /// Catalogue key of the view title.
    pub fn title_key(self) -> &'static str {
        match self {
            PurchasesView::List => "purchases_title",
            PurchasesView::Detail => "purchases_detail_title",
            PurchasesView::Form => "purchases_form_title",
            PurchasesView::Recurring => "recurring_purchases_title",
        }
    }
}

/// Editable values of one order position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchaseLineDraft {
    /// Linked catalogue product, `None` for a free-text position.
    pub product: Option<Uuid>,
    /// Description shown on the order and the goods receipt.
    pub description: String,
    /// Quantity in whole units or decimals, as entered.
    pub quantity: String,
    /// Net unit cost as entered.
    pub unit_cost: String,
    /// Tax rate in percent as entered.
    pub tax_rate: String,
}

impl Default for PurchaseLineDraft {
    fn default() -> Self {
        Self {
            product: None,
            description: String::new(),
            quantity: "1".to_string(),
            unit_cost: String::new(),
            tax_rate: "19".to_string(),
        }
    }
}

impl PurchaseLineDraft {
    /// Fills the draft from a stored position.
    pub fn from_line(line: &PurchaseOrderLine) -> Self {
        Self {
            product: line.product_id,
            description: line.description.clone(),
            quantity: milli_text(line.quantity_milli),
            unit_cost: line.unit_cost.to_decimal_string(),
            tax_rate: percent_text(line.tax_rate_bp),
        }
    }

    fn to_line(&self) -> Result<PurchaseOrderLine, &'static str> {
        if self.description.trim().is_empty() {
            return Err("purchases_error_line_description");
        }
        let quantity_milli = parse_quantity(&self.quantity).ok_or("purchases_error_quantity")?;
        let unit_cost = Money::parse(&self.unit_cost).ok_or("purchases_error_price")?;
        if unit_cost.cents() < 0 {
            return Err("purchases_error_price");
        }
        let tax_rate_bp = parse_percent_bp(&self.tax_rate).ok_or("purchases_error_tax")?;

        Ok(PurchaseOrderLine {
            product_id: self.product,
            description: self.description.trim().to_string(),
            quantity_milli,
            unit_cost,
            tax_rate_bp,
        })
    }
}

/// Editable values of one purchase order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchaseDraft {
    /// Human readable order number, unique per company.
    pub number: String,
    /// Index into the loaded vendors.
    pub vendor: usize,
    /// Optional note.
    pub note: String,
    /// Ordered positions.
    pub lines: Vec<PurchaseLineDraft>,
}

impl Default for PurchaseDraft {
    fn default() -> Self {
        Self {
            number: String::new(),
            vendor: 0,
            note: String::new(),
            lines: vec![PurchaseLineDraft::default()],
        }
    }
}

impl PurchaseDraft {
    /// Fills the draft from a stored order.
    pub fn from_order(order: &PurchaseOrder, vendors: &[Contact]) -> Self {
        Self {
            number: order.number.clone(),
            vendor: vendors
                .iter()
                .position(|contact| contact.id == order.vendor_id)
                .unwrap_or(0),
            note: order.note.clone().unwrap_or_default(),
            lines: order
                .lines
                .iter()
                .map(PurchaseLineDraft::from_line)
                .collect(),
        }
    }

    /// Builds the order to store; `base` keeps id, dates, currency and status when editing.
    pub fn to_order(
        &self,
        base: Option<&PurchaseOrder>,
        vendors: &[Contact],
        now: i64,
    ) -> Result<PurchaseOrder, &'static str> {
        let vendor = vendors.get(self.vendor).ok_or("purchases_error_vendor")?;
        if self.number.trim().is_empty() {
            return Err("purchases_error_number");
        }
        if self.lines.is_empty() {
            return Err("purchases_error_lines");
        }

        let mut lines = Vec::with_capacity(self.lines.len());
        for line in &self.lines {
            lines.push(line.to_line()?);
        }

        let mut order = match base {
            Some(order) => order.clone(),
            None => PurchaseOrder {
                id: Uuid::new_v4(),
                number: String::new(),
                vendor_id: vendor.id,
                status: PurchaseOrderStatus::Draft,
                order_date: now,
                expected_at: Some(now + DELIVERY_DAYS * DAY_MS),
                currency_symbol: "€".to_string(),
                note: None,
                lines: Vec::new(),
                legacy_id: None,
                created_at: now,
                updated_at: now,
            },
        };

        order.number = self.number.trim().to_string();
        order.vendor_id = vendor.id;
        order.note = non_empty(&self.note);
        order.lines = lines;
        order.updated_at = now;

        Ok(order)
    }
}

fn non_empty(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn parse_quantity(input: &str) -> Option<i64> {
    let quantity = Money::parse_scaled_decimal(input, 3)?;
    (quantity > 0).then_some(quantity)
}

fn parse_percent_bp(input: &str) -> Option<i64> {
    let basis_points = Money::parse_scaled_decimal(input, 2)?;
    (0..=10_000).contains(&basis_points).then_some(basis_points)
}

fn milli_text(milli: i64) -> String {
    if milli % 1_000 == 0 {
        (milli / 1_000).to_string()
    } else {
        let mut text = format!("{:.3}", milli as f64 / 1_000.0);
        while text.ends_with('0') {
            text.pop();
        }
        text.replace('.', ",")
    }
}

fn percent_text(bp: i64) -> String {
    format!("{}", bp as f64 / 100.0)
}

fn format_date(ms: i64) -> String {
    let (year, month, day) = date::civil_from_millis(ms);
    format!("{day:02}.{month:02}.{year}")
}

fn money(symbol: &str, amount: Money) -> String {
    amount.format_localized(symbol)
}

fn contact_label(contact: &Contact) -> String {
    contact
        .name
        .clone()
        .or_else(|| contact.company_name.clone())
        .or_else(|| contact.email.clone())
        .or_else(|| contact.phone.clone())
        .unwrap_or_default()
}

fn contact_name(contacts: &[Contact], id: Uuid) -> String {
    contacts
        .iter()
        .find(|contact| contact.id == id)
        .map(contact_label)
        .unwrap_or_default()
}

fn status_key(status: PurchaseOrderStatus) -> &'static str {
    match status {
        PurchaseOrderStatus::Draft => "purchases_status_draft",
        PurchaseOrderStatus::Ordered => "purchases_status_ordered",
        PurchaseOrderStatus::PartiallyReceived => "purchases_status_partially_received",
        PurchaseOrderStatus::Received => "purchases_status_received",
        PurchaseOrderStatus::Cancelled => "purchases_status_cancelled",
    }
}

fn status_tone(status: PurchaseOrderStatus) -> Tone {
    match status {
        PurchaseOrderStatus::Draft => Tone::Neutral,
        PurchaseOrderStatus::Ordered => Tone::Accent,
        PurchaseOrderStatus::PartiallyReceived => Tone::Warning,
        PurchaseOrderStatus::Received => Tone::Success,
        PurchaseOrderStatus::Cancelled => Tone::Danger,
    }
}

fn suggest_number(orders: &[PurchaseOrder], now: i64) -> String {
    let (year, _, _) = date::civil_from_millis(now);
    let prefix = format!("BE-{year}-");
    let highest = orders
        .iter()
        .filter_map(|order| order.number.strip_prefix(&prefix))
        .filter_map(|suffix| suffix.parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    format!("{prefix}{:04}", highest + 1)
}

fn draft_totals(draft: &PurchaseDraft) -> (Money, Money, Money) {
    let mut net = Money::ZERO;
    let mut tax = Money::ZERO;
    for line in &draft.lines {
        if let Ok(line) = line.to_line() {
            net = net + line.net();
            tax = tax + line.tax();
        }
    }
    (net, tax, net + tax)
}

/// Headline numbers of the list view: the four cards of the reference.
///
/// The reference builds them from the unfiltered order list, so a search or a supplier filter never
/// changes the cards; only the table below narrows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PurchasesKpi {
    /// Gross value of every order that is not a draft.
    pub volume: Money,
    /// Orders that are ordered but not completely received.
    pub open: usize,
    /// Fully received orders.
    pub received: usize,
    /// Orders still in the draft state.
    pub draft: usize,
    /// Suppliers known to the store.
    pub suppliers: usize,
}

impl PurchasesKpi {
    /// Counts the cards from the full order list and the supplier count.
    fn from_orders(orders: &[PurchaseOrder], suppliers: usize) -> Self {
        let mut volume = Money::ZERO;
        let mut open = 0;
        let mut received = 0;
        let mut draft = 0;
        for order in orders {
            // `po.status !== 'draft'` of the reference: cancelled orders still count towards the
            // procurement volume, drafts never do.
            if order.status != PurchaseOrderStatus::Draft {
                volume = volume + order.total_gross();
            }
            match order.status {
                PurchaseOrderStatus::Ordered => open += 1,
                PurchaseOrderStatus::Received => received += 1,
                PurchaseOrderStatus::Draft => draft += 1,
                _ => {}
            }
        }
        Self {
            volume,
            open,
            received,
            draft,
            suppliers,
        }
    }
}

/// Editable values of the recurring purchase order dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecurringPurchaseEditor {
    /// Template order the schedule is copied from.
    pub template_order: Option<Uuid>,
    /// Display name of the series.
    pub name: String,
    /// Next order date as `TT.MM.JJJJ`.
    pub next_run: String,
    /// Cadence of the series.
    pub interval: RecurringInterval,
    /// Catalogue key of the dialog error.
    pub error: Option<&'static str>,
}

/// State of the purchases screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchasesState {
    /// Search text; empty lists every order.
    pub query: String,
    /// Orders matching the last loaded query and the vendor filter.
    pub orders: Vec<PurchaseOrder>,
    /// Headline numbers of the list view.
    pub kpi: PurchasesKpi,
    /// Suppliers selectable in the form and the filter.
    pub vendors: Vec<Contact>,
    /// Catalogue products selectable per position.
    pub products: Vec<Product>,
    /// Selected supplier filter; `None` shows every supplier.
    pub vendor_filter: Option<Uuid>,
    /// Selected status filter; `None` shows every status.
    pub status_filter: Option<PurchaseOrderStatus>,
    /// Index into the filter list, `0` meaning every supplier.
    pub vendor_choice: usize,
    /// Selected order, shown by the detail view.
    pub selected: Option<Uuid>,
    /// Current view.
    pub view: PurchasesView,
    /// Editable values of the form.
    pub draft: PurchaseDraft,
    /// Dropdown state of the vendor select.
    pub vendor_popup: PopupState,
    /// Dropdown state of the product select of every form position.
    pub line_popups: Vec<PopupState>,
    /// Dropdown state of the vendor filter.
    pub vendor_filter_popup: PopupState,
    /// Whether the delete confirmation is open.
    pub confirm_delete: bool,
    /// Sheet preview and mail draft of the detail view.
    pub actions: PurchaseActions,
    /// Loaded recurring purchase order schedules.
    pub recurring: Vec<RecurringPurchase>,
    /// Open editor of a new recurring purchase order schedule.
    pub recurring_editor: Option<RecurringPurchaseEditor>,
    /// Schedule waiting for the delete confirmation.
    pub recurring_delete: Option<Uuid>,
    /// Catalogue key of the validation or storage error.
    pub error: Option<&'static str>,
    /// Catalogue key of the last success message.
    pub status: Option<&'static str>,
    /// Set when the back button was activated.
    pub back: bool,
    loaded_query: String,
    loaded_vendor: Option<Uuid>,
    loaded_status: Option<PurchaseOrderStatus>,
    reload: bool,
}

impl Default for PurchasesState {
    fn default() -> Self {
        Self {
            query: String::new(),
            orders: Vec::new(),
            kpi: PurchasesKpi::default(),
            vendors: Vec::new(),
            products: Vec::new(),
            vendor_filter: None,
            status_filter: None,
            vendor_choice: 0,
            selected: None,
            view: PurchasesView::List,
            draft: PurchaseDraft::default(),
            vendor_popup: PopupState::default(),
            line_popups: Vec::new(),
            vendor_filter_popup: PopupState::default(),
            confirm_delete: false,
            actions: PurchaseActions::default(),
            recurring: Vec::new(),
            recurring_editor: None,
            recurring_delete: None,
            error: None,
            status: None,
            back: false,
            loaded_query: String::new(),
            loaded_vendor: None,
            loaded_status: None,
            reload: true,
        }
    }
}

impl PurchasesState {
    /// Creates an empty screen; the first [`PurchasesState::refresh`] loads the list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reloads the list when the query or the supplier filter changed, or a write invalidated it.
    pub fn refresh(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        if !self.reload
            && self.loaded_query == self.query
            && self.loaded_vendor == self.vendor_filter
            && self.loaded_status == self.status_filter
        {
            return Ok(());
        }

        // The cards count the unfiltered list, the table only the matches of the search.
        let every = store.list_purchase_orders()?;
        let all = if self.query.trim().is_empty() {
            every.clone()
        } else {
            store.search_purchase_orders(&self.query)?
        };
        self.vendors = store.list_contacts()?;
        self.products = store.list_products()?;
        self.recurring = store.recurring_purchases()?;
        self.kpi = PurchasesKpi::from_orders(&every, self.vendors.len());
        self.orders = all
            .into_iter()
            .filter(|order| {
                self.vendor_filter
                    .map(|vendor| order.vendor_id == vendor)
                    .unwrap_or(true)
            })
            .filter(|order| {
                self.status_filter
                    .map(|status| order.status == status)
                    .unwrap_or(true)
            })
            .collect();
        self.loaded_query = self.query.clone();
        self.loaded_vendor = self.vendor_filter;
        self.loaded_status = self.status_filter;
        self.reload = false;
        Ok(())
    }

    /// Selected order, if it is still part of the loaded list.
    pub fn current(&self) -> Option<&PurchaseOrder> {
        self.selected
            .and_then(|id| self.orders.iter().find(|order| order.id == id))
    }

    /// Opens the detail view of an order.
    pub fn select(&mut self, id: Uuid) {
        self.selected = Some(id);
        self.view = PurchasesView::Detail;
    }

    /// Restricts the list to one supplier; `None` shows every supplier.
    pub fn filter_vendor(&mut self, vendor: Option<Uuid>) {
        self.vendor_filter = vendor;
        self.vendor_choice = vendor
            .and_then(|id| self.vendors.iter().position(|contact| contact.id == id))
            .map(|index| index + 1)
            .unwrap_or(0);
        self.reload = true;
    }

    /// Restricts the list to one status; `None` shows every status.
    pub fn filter_status(&mut self, status: Option<PurchaseOrderStatus>) {
        self.status_filter = status;
        self.reload = true;
    }

    /// Opens an empty form with the next number and the first supplier.
    pub fn start_new(&mut self, now: i64) {
        self.selected = None;
        self.draft = PurchaseDraft {
            number: suggest_number(&self.orders, now),
            vendor: 0,
            note: String::new(),
            lines: vec![PurchaseLineDraft::default()],
        };
        self.line_popups = vec![PopupState::default()];
        self.error = None;
        self.status = None;
        self.view = PurchasesView::Form;
    }

    /// Opens the form with the selected order.
    pub fn start_edit(&mut self) {
        let Some(order) = self.current() else {
            return;
        };
        self.draft = PurchaseDraft::from_order(order, &self.vendors);
        self.line_popups = vec![PopupState::default(); self.draft.lines.len()];
        self.error = None;
        self.status = None;
        self.view = PurchasesView::Form;
    }

    /// Opens the form with a copy of the order: same supplier, note and positions, but the next
    /// free number and the dates of a new order.
    ///
    /// The reference's duplicate opens its create dialog prefilled instead of storing a copy, so
    /// nothing is written until the form is saved.
    pub fn duplicate(&mut self, order: &PurchaseOrder, now: i64) {
        self.draft = PurchaseDraft::from_order(order, &self.vendors);
        self.draft.number = suggest_number(&self.orders, now);
        self.line_popups = vec![PopupState::default(); self.draft.lines.len()];
        self.selected = None;
        self.error = None;
        self.status = Some("purchases_duplicated");
        self.view = PurchasesView::Form;
    }

    /// Links a catalogue product to a form position and prefills its values.
    ///
    /// The link is what makes the later goods receipt book stock: the domain turns the line into a
    /// stock movement only when `product_id` is set.
    pub fn link_product(&mut self, position: usize, product: Option<Uuid>) {
        let Some(line) = self.draft.lines.get_mut(position) else {
            return;
        };
        line.product = product;
        if let Some(product) =
            product.and_then(|id| self.products.iter().find(|item| item.id == id))
        {
            line.description = product.name.clone();
            line.unit_cost = product.cost_price.to_decimal_string();
            line.tax_rate = format!("{}", product.tax_rate_bp as f64 / 100.0);
        }
    }

    /// Supplier label of a recurring schedule from the loaded contacts.
    pub fn recurring_vendor_label(&self, schedule: &RecurringPurchase) -> String {
        contact_name(&self.vendors, schedule.vendor_id)
    }

    /// Opens the dialog for a new recurring purchase order schedule.
    pub fn open_recurring_purchase_editor(&mut self, now: i64) {
        let template = self.orders.first();
        let (template_id, name) = match template {
            Some(order) => (
                Some(order.id),
                order
                    .note
                    .clone()
                    .filter(|text| !text.trim().is_empty())
                    .unwrap_or_else(|| format!("Serie {}", order.number)),
            ),
            None => (None, String::new()),
        };
        self.recurring_editor = Some(RecurringPurchaseEditor {
            template_order: template_id,
            name,
            next_run: format_date(now),
            interval: RecurringInterval::Monthly,
            error: None,
        });
        self.error = None;
        self.status = None;
    }

    fn set_recurring_error(&mut self, key: &'static str) {
        if let Some(editor) = self.recurring_editor.as_mut() {
            editor.error = Some(key);
        }
    }

    /// Saves the open recurring purchase order dialog.
    pub fn save_recurring_purchase_editor(&mut self, store: &Store, now: i64) -> bool {
        let Some(editor) = self.recurring_editor.clone() else {
            return false;
        };
        let Some(template_id) = editor.template_order else {
            self.set_recurring_error("recurring_purchases_error_template");
            return false;
        };
        let Some(template) = self
            .orders
            .iter()
            .find(|order| order.id == template_id)
            .cloned()
        else {
            self.set_recurring_error("recurring_purchases_error_template");
            return false;
        };
        if template.lines.is_empty() {
            self.set_recurring_error("recurring_purchases_error_template_empty");
            return false;
        }
        if editor.name.trim().is_empty() {
            self.set_recurring_error("recurring_purchases_error_name");
            return false;
        }
        let Some(next_run_at) = parse_purchase_day(&editor.next_run) else {
            self.set_recurring_error("recurring_purchases_error_date");
            return false;
        };
        let schedule = RecurringPurchase {
            id: Uuid::new_v4(),
            name: editor.name.trim().to_string(),
            template_order_id: Some(template.id),
            vendor_id: template.vendor_id,
            currency_symbol: template.currency_symbol.clone(),
            note: template.note.clone(),
            lines: template.lines.clone(),
            interval: editor.interval,
            next_run_at,
            active: true,
            last_run_at: None,
            last_order_id: None,
            last_order_number: None,
            created_at: now,
        };
        match store.insert_recurring_purchase(&schedule) {
            Ok(()) => {
                self.recurring_editor = None;
                self.status = Some("recurring_purchases_created");
                self.error = None;
                self.reload = true;
                if self.refresh(store).is_err() {
                    self.error = Some("recurring_purchases_error_load");
                }
                true
            }
            Err(_) => {
                self.set_recurring_error("recurring_purchases_error_load");
                false
            }
        }
    }

    /// Creates every purchase order that is due across all active schedules.
    pub fn run_recurring_purchases_due(&mut self, store: &Store, now: i64) {
        match store.run_recurring_purchases_due(now) {
            Ok(created) => {
                self.status = Some(if created.is_empty() {
                    "recurring_purchases_ran_none"
                } else {
                    "recurring_purchases_ran"
                });
                self.error = None;
            }
            Err(_) => {
                self.status = None;
                self.error = Some("recurring_purchases_error_load");
            }
        }
        self.reload = true;
        let _ = self.refresh(store);
    }

    /// Creates one purchase order from a schedule right now.
    pub fn run_recurring_purchase_now(&mut self, store: &Store, now: i64, id: Uuid) {
        match store.run_recurring_purchase_now(id, now) {
            Ok(_) => {
                self.status = Some("recurring_purchases_ran");
                self.error = None;
            }
            Err(_) => {
                self.status = None;
                self.error = Some("recurring_purchases_error_load");
            }
        }
        self.reload = true;
        let _ = self.refresh(store);
    }

    /// Pauses or resumes a recurring purchase order schedule.
    pub fn toggle_recurring_purchase(&mut self, store: &Store, id: Uuid) {
        if let Some(mut schedule) = self.recurring.iter().find(|item| item.id == id).cloned() {
            schedule.active = !schedule.active;
            if store.update_recurring_purchase(&schedule).is_ok() {
                self.status = Some("recurring_purchases_saved");
                self.error = None;
            }
            self.reload = true;
            let _ = self.refresh(store);
        }
    }

    /// Deletes a recurring purchase order schedule. Generated orders stay.
    pub fn delete_recurring_purchase(&mut self, store: &Store, id: Uuid) {
        if store.delete_recurring_purchase(id).is_ok() {
            self.status = Some("recurring_purchases_deleted");
            self.error = None;
        }
        self.recurring_delete = None;
        self.reload = true;
        let _ = self.refresh(store);
    }

    /// Leaves the form without writing.
    pub fn cancel_edit(&mut self) {
        self.error = None;
        self.view = if self.selected.is_some() {
            PurchasesView::Detail
        } else {
            PurchasesView::List
        };
    }

    /// Validates and stores the draft.
    ///
    /// Validation failures set [`PurchasesState::error`] and return `Ok(())`; storage errors are
    /// returned so the caller can report them.
    pub fn save(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let base = self.current().cloned();
        let order = match self.draft.to_order(base.as_ref(), &self.vendors, now) {
            Ok(order) => order,
            Err(key) => {
                self.error = Some(key);
                self.status = None;
                return Ok(());
            }
        };

        if let Err(code) = order.validate() {
            self.error = Some(validation_key(&code));
            self.status = None;
            return Ok(());
        }

        if base.is_some() {
            store.update_purchase_order(&order)?;
        } else {
            store.insert_purchase_order(&order)?;
        }

        self.selected = Some(order.id);
        self.view = PurchasesView::Detail;
        self.error = None;
        self.status = Some("purchases_saved");
        self.reload = true;
        self.refresh(store)?;
        Ok(())
    }

    /// Deletes the selected order after the caller confirmed it.
    pub fn delete_selected(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        let Some(id) = self.selected else {
            return Ok(());
        };

        store.delete_purchase_order(id)?;
        self.selected = None;
        self.view = PurchasesView::List;
        self.confirm_delete = false;
        self.error = None;
        self.status = Some("purchases_deleted");
        self.reload = true;
        self.refresh(store)?;
        Ok(())
    }

    /// Moves the selected order to the given lifecycle state.
    pub fn set_status(
        &mut self,
        store: &Store,
        status: PurchaseOrderStatus,
    ) -> socdof_core::CoreResult<()> {
        let Some(id) = self.selected else {
            return Ok(());
        };

        store.set_purchase_order_status(id, status, now_millis())?;
        self.error = None;
        self.status = Some("purchases_status_saved");
        self.reload = true;
        self.refresh(store)?;
        Ok(())
    }

    /// Books the whole order in, applying the domain stock movements.
    pub fn receive(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let Some(order) = self.current().cloned() else {
            return Ok(());
        };

        let movements = order.stock_moves(now);
        store.receive_purchase_order(order.id, &movements, now)?;
        self.error = None;
        self.status = Some("purchases_received");
        self.reload = true;
        self.refresh(store)?;
        Ok(())
    }
}

fn now_millis() -> i64 {
    socdof_core::now_millis()
}

fn validation_key(code: &str) -> &'static str {
    match code {
        "number_required" => "purchases_error_number",
        "lines_required" => "purchases_error_lines",
        "line_description_required" => "purchases_error_line_description",
        "line_quantity_invalid" => "purchases_error_quantity",
        "line_price_negative" => "purchases_error_price",
        "line_tax_rate_out_of_range" => "purchases_error_tax",
        "line_total_overflow" => "purchases_error_line_total_overflow",
        "order_total_overflow" => "purchases_error_order_total_overflow",
        "order_not_receivable" | "order_receive_requires_goods_receipt" => {
            "purchases_error_receive"
        }
        _ => "purchases_error_save",
    }
}

fn sample_line(
    description: String,
    quantity_milli: i64,
    unit_cost_cents: i64,
    tax_rate_bp: i64,
) -> PurchaseOrderLine {
    PurchaseOrderLine {
        product_id: None,
        description,
        quantity_milli,
        unit_cost: Money::from_cents(unit_cost_cents),
        tax_rate_bp,
    }
}

fn sample_order(
    vendor_id: Uuid,
    number: &str,
    status: PurchaseOrderStatus,
    order_date: i64,
    lines: Vec<PurchaseOrderLine>,
    note: Option<String>,
) -> PurchaseOrder {
    PurchaseOrder {
        id: Uuid::new_v4(),
        number: number.to_string(),
        vendor_id,
        status,
        order_date,
        expected_at: Some(order_date + DELIVERY_DAYS * DAY_MS),
        currency_symbol: "€".to_string(),
        note,
        lines,
        legacy_id: None,
        created_at: order_date,
        updated_at: order_date,
    }
}

/// Seeds three deterministic purchase orders for the gallery and the golden snapshots.
///
/// The sample uses a dedicated supplier and is a no-op when the store already has orders, so it
/// never overwrites data.
pub fn seed_purchases(store: &Store, texts: &UiTexts) -> socdof_core::CoreResult<()> {
    if store.purchase_order_count()? > 0 {
        return Ok(());
    }

    let vendor_name = texts.get("purchases_sample_vendor").to_string();
    let vendor = match store
        .list_contacts()?
        .into_iter()
        .find(|contact| contact_label(contact) == vendor_name)
    {
        Some(contact) => contact,
        None => {
            let mut contact = Contact::new(ContactKind::Company, SAMPLE_NOW_MS);
            contact.name = Some(vendor_name.clone());
            contact.company_name = Some(vendor_name);
            store.insert_contact(&contact)?;
            contact
        }
    };

    let coffee = texts.get("purchases_sample_coffee").to_string();
    let shipping = texts.get("purchases_sample_shipping").to_string();
    let cups = texts.get("purchases_sample_cups").to_string();
    let cleaning = texts.get("purchases_sample_cleaning").to_string();

    store.insert_purchase_order(&sample_order(
        vendor.id,
        "BE-2026-0001",
        PurchaseOrderStatus::Ordered,
        SAMPLE_NOW_MS - 3 * DAY_MS,
        vec![
            sample_line(coffee, 10_000, 650, 700),
            sample_line(shipping, 1_000, 490, 1900),
        ],
        Some(texts.get("purchases_sample_note").to_string()),
    ))?;

    store.insert_purchase_order(&sample_order(
        vendor.id,
        "BE-2026-0002",
        PurchaseOrderStatus::Received,
        SAMPLE_NOW_MS - 12 * DAY_MS,
        vec![sample_line(cups, 20_000, 200, 1900)],
        None,
    ))?;

    store.insert_purchase_order(&sample_order(
        vendor.id,
        "BE-2026-0003",
        PurchaseOrderStatus::Draft,
        SAMPLE_NOW_MS - DAY_MS,
        vec![sample_line(cleaning, 1_000, 12_000, 1900)],
        None,
    ))?;

    Ok(())
}

fn screen_header(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut PurchasesState,
    title: &str,
    subtitle: &str,
) {
    crate::chrome::module_header(
        ui,
        theme,
        texts,
        focus,
        crate::chrome::ModuleHeader {
            app: crate::chrome::app_chrome("purchases"),
            title,
            subtitle,
            status: None,
        },
        &mut state.back,
    );
}

fn messages(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &PurchasesState) {
    if let Some(key) = state.status {
        badge(ui, theme, texts.get(key), Tone::Success);
    }
    if let Some(key) = state.error {
        badge(ui, theme, texts.get(key), Tone::Danger);
    }
}
/// Renders the purchases screen into the context.
/// Renders purchases in the full application work area.
pub fn purchases(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut PurchasesState,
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
            purchases_window(ctx, true, ui, theme, texts, focus, state, store, now);
        });
}
/// Renders purchases inside one native desktop child window.
#[allow(clippy::too_many_arguments)]
pub fn purchases_window(
    ctx: &Context,
    active: bool,
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut PurchasesState,
    store: &Store,
    now: i64,
) {
    if active
        && !state.confirm_delete
        && state.recurring_editor.is_none()
        && state.recurring_delete.is_none()
        && ctx.input(|input| input.key_pressed(egui::Key::Escape))
    {
        match state.view {
            PurchasesView::List => state.back = true,
            PurchasesView::Detail => state.view = PurchasesView::List,
            PurchasesView::Form => state.cancel_edit(),
            PurchasesView::Recurring => state.view = PurchasesView::List,
        }
    }

    if state.refresh(store).is_err() {
        state.error = Some("purchases_error_load");
    }

    egui::ScrollArea::vertical().show(ui, |ui| match state.view {
        PurchasesView::List => list_view(ui, theme, texts, focus, state, now),
        PurchasesView::Detail => detail_view(ui, theme, texts, focus, state, store),
        PurchasesView::Form => form_view(ui, theme, texts, focus, state, store, now),
        PurchasesView::Recurring => {
            recurring_purchases_view(ui, theme, texts, focus, state, store, now)
        }
    });
    recurring_purchase_editor_dialog(ctx, theme, texts, focus, state, store, now);
    recurring_purchase_delete_dialog(ctx, theme, texts, focus, state, store);

    let mut open = state.confirm_delete;
    let mut confirm = false;
    {
        let focus = &mut *focus;
        modal(
            ctx,
            theme,
            &mut open,
            texts.get("purchases_delete_title"),
            |ui| {
                ui.label(texts.get("purchases_delete_body"));
                ui.add_space(12.0);
                let mut close = false;
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("purchases_delete_confirm"),
                        ButtonVariant::Danger,
                    )
                    .activated
                    {
                        confirm = true;
                        close = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("purchases_delete_cancel"),
                        ButtonVariant::Secondary,
                    )
                    .activated
                    {
                        close = true;
                    }
                });
                close
            },
        );
    }
    state.confirm_delete = open;

    if confirm && state.delete_selected(store).is_err() {
        state.error = Some("purchases_error_delete");
    }

    if state.actions.action.is_some() {
        if let Some(order) = state.current().cloned() {
            let company = store.company_profile().unwrap_or_default();
            let vendor = state
                .vendors
                .iter()
                .find(|contact| contact.id == order.vendor_id)
                .cloned();
            let data = SheetData {
                order: &order,
                vendor: vendor.as_ref(),
                products: &state.products,
                company: &company,
                texts,
                now,
            };
            purchase_sheet::dialogs(ctx, theme, focus, &mut state.actions, &data, texts);
        }
    }
}

fn list_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut PurchasesState,
    now: i64,
) {
    let mut create = false;
    let mut reorder = false;
    hero(ui, theme, texts, focus, &mut create, &mut reorder);
    let mut open_recurring = false;
    ui.horizontal(|ui| {
        if button(
            ui,
            theme,
            focus,
            texts.get("recurring_purchases_open"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            open_recurring = true;
        }
    });
    if open_recurring {
        state.view = PurchasesView::Recurring;
        state.error = None;
        state.status = None;
        return;
    }
    if create {
        state.start_new(now);
        return;
    }
    if reorder {
        state.status = Some("purchases_reorder_unavailable");
    }
    ui.add_space(10.0);
    messages(ui, theme, texts, state);
    ui.add_space(8.0);

    kpi_grid(ui, theme, texts, state.kpi);
    ui.add_space(4.0);

    let mut filter = state.status_filter;
    let mut filtered = false;
    let labels = [
        texts.get("purchases_filter_all").to_string(),
        format!(
            "{} ({})",
            texts.get("purchases_status_draft"),
            state.kpi.draft
        ),
        format!(
            "{} ({})",
            texts.get("purchases_status_ordered"),
            state.kpi.open
        ),
        format!(
            "{} ({})",
            texts.get("purchases_status_received"),
            state.kpi.received
        ),
    ];
    let values = [
        None,
        Some(PurchaseOrderStatus::Draft),
        Some(PurchaseOrderStatus::Ordered),
        Some(PurchaseOrderStatus::Received),
    ];
    let mut reserve = 0.0;
    for label in &labels {
        reserve += ui
            .painter()
            .layout_no_wrap(
                label.clone(),
                egui::FontId::proportional(FONT_SMALL),
                theme.palette.text,
            )
            .size()
            .x
            + 28.0
            + ui.spacing().item_spacing.x;
    }
    crate::chrome::compact_toolbar(ui, theme, |ui| {
        // The reference stacks the search above the status chips on phone widths; side by side the
        // chips would squeeze the input until its placeholder is cut.
        let stacked = ui.available_width() < crate::components::TOOLBAR_STACK_WIDTH;
        if stacked {
            search_field_reserved(
                ui,
                theme,
                focus,
                &mut state.query,
                texts.get("purchases_search"),
                0.0,
            );
            ui.add_space(6.0);
        }
        ui.horizontal_wrapped(|ui| {
            if !stacked {
                search_field_reserved(
                    ui,
                    theme,
                    focus,
                    &mut state.query,
                    texts.get("purchases_search"),
                    reserve,
                );
            }
            for (index, label) in labels.iter().enumerate() {
                if filter_chip(
                    ui,
                    theme,
                    focus,
                    FILTER_IDS[index],
                    label,
                    filter == values[index],
                ) && filter != values[index]
                {
                    filter = values[index];
                    filtered = true;
                }
            }
        });
    });
    if filtered {
        state.filter_status(filter);
    }

    ui.add_space(12.0);
    let mut chosen = None;
    let mut edit = None;
    let mut delete = None;
    card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        let narrow = ui.available_width() < 700.0;
        let widths = table_columns(
            ui.available_width(),
            &[0.17, 0.21, 0.12, 0.12, 0.13, 0.14, 0.11],
            12.0,
        );
        if !narrow {
            ui.horizontal(|ui| {
                for (index, key) in [
                    "purchases_col_number",
                    "purchases_col_vendor",
                    "purchases_col_date",
                    "purchases_col_expected",
                    "purchases_col_total",
                    "purchases_col_status",
                    "purchases_col_actions",
                ]
                .iter()
                .enumerate()
                {
                    table_cell(ui, widths[index], |ui| {
                        ui.label(
                            RichText::new(texts.get(key).to_uppercase())
                                .size(FONT_SMALL)
                                .strong()
                                .color(theme.palette.text_muted),
                        );
                    });
                }
            });
            ui.separator();
        }
        if state.orders.is_empty() {
            // Same empty state as the other modules: glyph, title and hint from the shared helper,
            // with a direct action: create the first order or clear the active filter.
            let reset = !(state.query.trim().is_empty() && state.status_filter.is_none());
            let (title, hint) = if reset {
                ("purchases_empty_filter", "")
            } else {
                ("purchases_empty_title", "purchases_empty_hint")
            };
            let action = if reset {
                texts.get("empty_reset_filter")
            } else {
                texts.get("purchases_new")
            };
            if crate::components::empty_state_action(
                ui,
                theme,
                focus,
                texts.get(title),
                if hint.is_empty() { "" } else { texts.get(hint) },
                action,
            )
            .activated
            {
                if reset {
                    state.query.clear();
                    state.status_filter = None;
                } else {
                    state.start_new(now);
                }
            }
        } else if narrow {
            for order in &state.orders {
                egui::Frame::none()
                    .fill(theme.palette.surface_muted)
                    .stroke(Stroke::new(1.0_f32, theme.palette.border))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(egui::Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            if button(ui, theme, focus, &order.number, ButtonVariant::Ghost)
                                .activated
                            {
                                chosen = Some(order.id);
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    badge(
                                        ui,
                                        theme,
                                        texts.get(status_key(order.status)),
                                        status_tone(order.status),
                                    );
                                },
                            );
                        });
                        ui.label(
                            RichText::new(contact_name(&state.vendors, order.vendor_id))
                                .size(FONT_SMALL)
                                .family(crate::theme::semibold())
                                .color(theme.palette.text),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{} · {}",
                                    format_date(order.order_date),
                                    order
                                        .expected_at
                                        .map(format_date)
                                        .unwrap_or_else(|| "—".to_string())
                                ))
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if icon_button(
                                        ui,
                                        theme,
                                        focus,
                                        Icon::Trash,
                                        texts.get("purchases_delete"),
                                    )
                                    .activated
                                    {
                                        delete = Some(order.id);
                                    }
                                    if icon_button(
                                        ui,
                                        theme,
                                        focus,
                                        Icon::Edit,
                                        texts.get("purchases_edit"),
                                    )
                                    .activated
                                    {
                                        edit = Some(order.id);
                                    }
                                    ui.label(
                                        RichText::new(money(
                                            &order.currency_symbol,
                                            order.total_gross(),
                                        ))
                                        .size(FONT_SMALL)
                                        .strong(),
                                    );
                                },
                            );
                        });
                    });
                ui.add_space(8.0);
            }
        } else {
            for order in &state.orders {
                ui.horizontal(|ui| {
                    table_cell(ui, widths[0], |ui| {
                        if button(ui, theme, focus, &order.number, ButtonVariant::Ghost).activated {
                            chosen = Some(order.id);
                        }
                    });
                    table_cell(ui, widths[1], |ui| {
                        ui.label(contact_name(&state.vendors, order.vendor_id));
                    });
                    table_cell(ui, widths[2], |ui| {
                        ui.label(format_date(order.order_date));
                    });
                    table_cell(ui, widths[3], |ui| {
                        ui.label(
                            order
                                .expected_at
                                .map(format_date)
                                .unwrap_or_else(|| "—".to_string()),
                        );
                    });
                    table_cell(ui, widths[4], |ui| {
                        ui.label(
                            RichText::new(money(&order.currency_symbol, order.total_gross()))
                                .strong(),
                        );
                    });
                    table_cell(ui, widths[5], |ui| {
                        badge(
                            ui,
                            theme,
                            texts.get(status_key(order.status)),
                            status_tone(order.status),
                        );
                    });
                    table_cell(ui, widths[6], |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            if icon_button(
                                ui,
                                theme,
                                focus,
                                Icon::Edit,
                                texts.get("purchases_edit"),
                            )
                            .activated
                            {
                                edit = Some(order.id);
                            }
                            if icon_button(
                                ui,
                                theme,
                                focus,
                                Icon::Trash,
                                texts.get("purchases_delete"),
                            )
                            .activated
                            {
                                delete = Some(order.id);
                            }
                        });
                    });
                });
            }
        }
    });
    if let Some(id) = chosen {
        state.select(id);
    } else if let Some(id) = edit {
        state.selected = Some(id);
        state.start_edit();
    } else if let Some(id) = delete {
        state.selected = Some(id);
        state.confirm_delete = true;
    }
}

fn hero(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    create: &mut bool,
    reorder: &mut bool,
) {
    let app = crate::chrome::app_chrome("purchases");
    crate::parity::record(
        "header",
        &format!("{}|{}", app.slug, texts.get("purchases_title")),
        ui.available_rect_before_wrap(),
    );
    let reorder_label = texts.get("purchases_reorder").to_string();
    let create_label = format!("+ {}", texts.get("purchases_new"));
    // The reference hero is not a card: title and subtitle sit on the page, the two actions
    // stack on the right (`PurchasesModule.tsx`).
    {
        ui.set_min_width(ui.available_width());
        if ui.available_width() < crate::components::TOOLBAR_STACK_WIDTH {
            hero_text(ui, theme, texts, app);
            ui.add_space(10.0);
            ui.vertical(|ui| {
                if button(ui, theme, focus, &reorder_label, ButtonVariant::Warning).activated {
                    *reorder = true;
                }
                ui.add_space(6.0);
                if button(ui, theme, focus, &create_label, ButtonVariant::Primary).activated {
                    *create = true;
                }
            });
            ui.add_space(14.0);
            return;
        }
        let reserve = ui
            .painter()
            .layout_no_wrap(
                create_label.clone(),
                egui::FontId::proportional(crate::tokens::FONT_BODY),
                theme.palette.text,
            )
            .size()
            .x
            .max(
                ui.painter()
                    .layout_no_wrap(
                        reorder_label.clone(),
                        egui::FontId::proportional(crate::tokens::FONT_BODY),
                        theme.palette.text,
                    )
                    .size()
                    .x,
            )
            + 28.0
            + 8.0;
        ui.horizontal_top(|ui| {
            // A vertical block keeps the title above its subtitle; a bare call placed the subtitle
            // next to the title inside the row.
            ui.vertical(|ui| hero_text(ui, theme, texts, app));
            // The text block shrinks to its content, so the button block needs the free space in
            // front of it; without this the actions sat in the middle of the header.
            let space = (ui.available_width() - reserve).max(0.0);
            ui.add_space(space);
            // An explicitly sized block aligned to its right edge: a `right_to_left` layout
            // inside the row put both buttons over the title.
            ui.allocate_ui_with_layout(
                Vec2::new(reserve, 0.0),
                Layout::top_down(Align::Max),
                |ui| {
                    if button(ui, theme, focus, &reorder_label, ButtonVariant::Warning).activated {
                        *reorder = true;
                    }
                    ui.add_space(6.0);
                    if button(ui, theme, focus, &create_label, ButtonVariant::Primary).activated {
                        *create = true;
                    }
                },
            );
        });
        ui.add_space(14.0);
    }
}

fn hero_text(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, app: crate::chrome::AppChrome) {
    ui.horizontal(|ui| {
        let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
        app.icon
            .draw(ui.painter(), icon_rect, theme.accent_text(), 1.7);
        ui.add_space(6.0);
        ui.add(
            egui::Label::new(
                RichText::new(texts.get("purchases_title"))
                    .size(20.0)
                    .family(crate::theme::semibold())
                    .color(theme.palette.text),
            )
            .wrap(true),
        );
    });
    ui.add_space(4.0);
    ui.add(
        egui::Label::new(
            RichText::new(texts.get("purchases_subtitle"))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        )
        .wrap(true),
    );
}

fn kpi_grid(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, kpi: PurchasesKpi) {
    let orders_unit = texts.get("purchases_orders_unit");
    let vendors_unit = texts.get("purchases_vendors_unit");
    let stats = [
        (
            texts.get("purchases_kpi_volume").to_string(),
            money("€", kpi.volume),
            theme.palette.text,
            Icon::Chart,
            theme.accent.base,
        ),
        (
            texts.get("purchases_kpi_ordered").to_string(),
            format!("{}\u{2002}{orders_unit}", kpi.open),
            theme.accent_text(),
            Icon::Package,
            theme.accent.base,
        ),
        (
            texts.get("purchases_kpi_received").to_string(),
            format!("{}\u{2002}{orders_unit}", kpi.received),
            theme.palette.success,
            Icon::Check,
            theme.palette.success,
        ),
        (
            texts.get("purchases_kpi_suppliers").to_string(),
            format!("{}\u{2002}{vendors_unit}", kpi.suppliers),
            theme.palette.warning,
            Icon::Building,
            theme.palette.warning,
        ),
    ];
    if ui.available_width() < FORM_STACK_WIDTH {
        for stat in &stats {
            stat_card(ui, theme, stat);
            ui.add_space(8.0);
        }
        return;
    }
    for row in stats.chunks(if ui.available_width() >= 900.0 { 4 } else { 2 }) {
        ui.columns(row.len(), |columns| {
            for (index, stat) in row.iter().enumerate() {
                stat_card(&mut columns[index], theme, stat);
            }
        });
        ui.add_space(10.0);
    }
}

fn stat_card(
    ui: &mut egui::Ui,
    theme: &Theme,
    stat: &(String, String, egui::Color32, Icon, egui::Color32),
) {
    let (label, value, color, icon, icon_color) = stat;
    card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(label.to_uppercase())
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.add_space(2.0);
                ui.label(RichText::new(value).size(18.0).strong().color(*color));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                ui.painter().rect(
                    rect,
                    egui::Rounding::same(12.0),
                    with_alpha(*icon_color, 14),
                    egui::Stroke::NONE,
                );
                icon.draw(
                    ui.painter(),
                    Rect::from_center_size(rect.center(), Vec2::splat(17.0)),
                    *icon_color,
                    1.7,
                );
            });
        });
    });
}

/// Stable parity ids of the four status chips, in the order they are drawn.
const FILTER_IDS: [&str; 4] = ["all", "draft", "ordered", "received"];

fn filter_chip(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    key: &str,
    label: &str,
    selected: bool,
) -> bool {
    let id = ui.next_auto_id();
    let focused = focus.register(id);
    let font = egui::FontId::proportional(FONT_SMALL);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), theme.palette.text);
    let size = Vec2::new(galley.size().x + 28.0, 32.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let activated = response.clicked() || focus.activate(id);
    let color = if selected {
        theme.palette.accent_on
    } else {
        theme.palette.text
    };
    let fill = if selected {
        theme.accent.base
    } else if response.hovered() || focused {
        theme.accent.light
    } else {
        theme.palette.surface_muted
    };
    ui.painter()
        .rect(rect, egui::Rounding::same(16.0), fill, egui::Stroke::NONE);
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, label, font, color);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, label));
    crate::parity::record("purchase-filter", key, rect);
    activated
}

fn detail_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut PurchasesState,
    store: &Store,
) {
    let Some(order) = state.current().cloned() else {
        state.view = PurchasesView::List;
        return;
    };

    screen_header(
        ui,
        theme,
        texts,
        focus,
        state,
        texts.get("purchases_detail_title"),
        &order.number,
    );
    ui.add_space(8.0);
    messages(ui, theme, texts, state);
    ui.add_space(6.0);

    // The reference has no detail page, so the cards follow the other detail views and fill the
    // window instead of shrinking to the width of their text.
    let detail_width = ui.available_width();
    card(ui, theme, |ui| {
        ui.set_min_width(detail_width - 2.0 * CARD_PADDING);
        ui.horizontal(|ui| {
            ui.label(RichText::new(&order.number).size(FONT_TITLE).strong());
            badge(
                ui,
                theme,
                texts.get(status_key(order.status)),
                status_tone(order.status),
            );
        });
        ui.add_space(8.0);
        for (label, value) in [
            (
                "purchases_vendor",
                contact_name(&state.vendors, order.vendor_id),
            ),
            ("purchases_ordered_on", format_date(order.order_date)),
            (
                "purchases_expected_on",
                order
                    .expected_at
                    .map(format_date)
                    .unwrap_or_else(|| "—".to_string()),
            ),
        ] {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(texts.get(label))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.label(value);
            });
        }
        if let Some(note) = &order.note {
            ui.add_space(6.0);
            ui.label(RichText::new(note).size(FONT_SMALL));
        }
    });

    ui.add_space(12.0);
    card(ui, theme, |ui| {
        ui.set_min_width(detail_width - 2.0 * CARD_PADDING);
        ui.label(RichText::new(texts.get("purchases_lines_title")).strong());
        ui.add_space(6.0);
        if ui.available_width() < FORM_STACK_WIDTH {
            for line in &order.lines {
                ui.label(RichText::new(&line.description).strong());
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!(
                        "{} × {}",
                        milli_text(line.quantity_milli),
                        money(&order.currency_symbol, line.unit_cost)
                    ));
                    ui.label(RichText::new(money(&order.currency_symbol, line.gross())).strong());
                    ui.label(
                        RichText::new(format!(
                            "{} {} · {} {}",
                            texts.get("purchases_total_net"),
                            money(&order.currency_symbol, line.net()),
                            texts.get("purchases_total_tax"),
                            money(&order.currency_symbol, line.tax())
                        ))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                    );
                });
                ui.add_space(6.0);
            }
        } else {
            egui::Grid::new("socdof-purchase-lines")
                .num_columns(6)
                .spacing(egui::vec2(14.0, 6.0))
                .show(ui, |ui| {
                    for key in [
                        "purchases_line_description",
                        "purchases_line_quantity",
                        "purchases_line_price",
                        "purchases_total_net",
                        "purchases_total_tax",
                        "purchases_total_gross",
                    ] {
                        ui.label(
                            RichText::new(texts.get(key))
                                .size(FONT_SMALL)
                                .strong()
                                .color(theme.palette.text_muted),
                        );
                    }
                    ui.end_row();
                    for line in &order.lines {
                        ui.label(&line.description);
                        ui.label(milli_text(line.quantity_milli));
                        ui.label(money(&order.currency_symbol, line.unit_cost));
                        ui.label(money(&order.currency_symbol, line.net()));
                        ui.label(money(&order.currency_symbol, line.tax()));
                        ui.label(money(&order.currency_symbol, line.gross()));
                        ui.end_row();
                    }
                });
        }
        ui.add_space(8.0);
        for (label, amount) in [
            ("purchases_total_net", order.total_net()),
            ("purchases_total_tax", order.total_tax()),
            ("purchases_total_gross", order.total_gross()),
        ] {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(texts.get(label))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.label(RichText::new(money(&order.currency_symbol, amount)).strong());
            });
        }
    });

    ui.add_space(12.0);
    let mut mark = None;
    let mut receive = false;
    let mut edit = false;
    let mut duplicate = false;
    let mut print = false;
    let mut mail = false;
    let mut delete = false;
    ui.horizontal_wrapped(|ui| {
        if order.status == PurchaseOrderStatus::Draft {
            let activated = button(
                ui,
                theme,
                focus,
                texts.get("purchases_mark_ordered"),
                ButtonVariant::Secondary,
            )
            .activated;
            if activated {
                mark = Some(PurchaseOrderStatus::Ordered);
            }
        }
        if order.status.accepts_goods() {
            let activated = button(
                ui,
                theme,
                focus,
                texts.get("purchases_receive"),
                ButtonVariant::Primary,
            )
            .activated;
            if activated {
                receive = true;
            }
        }
        if order.status == PurchaseOrderStatus::Cancelled {
            let activated = button(
                ui,
                theme,
                focus,
                texts.get("purchases_reopen"),
                ButtonVariant::Secondary,
            )
            .activated;
            if activated {
                mark = Some(PurchaseOrderStatus::Draft);
            }
        } else {
            let activated = button(
                ui,
                theme,
                focus,
                texts.get("purchases_cancel_order"),
                ButtonVariant::Danger,
            )
            .activated;
            if activated {
                mark = Some(PurchaseOrderStatus::Cancelled);
            }
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("purchases_edit"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            edit = true;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("purchases_duplicate"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            duplicate = true;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("purchases_print"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            print = true;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("purchases_mail"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            mail = true;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("purchases_delete"),
            ButtonVariant::Ghost,
        )
        .activated
        {
            delete = true;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("purchases_back"),
            ButtonVariant::Ghost,
        )
        .activated
        {
            state.view = PurchasesView::List;
        }
    });

    if let Some(status) = mark {
        if state.set_status(store, status).is_err() {
            state.error = Some("purchases_error_status");
        }
    }
    if receive && state.receive(store, SAMPLE_NOW_MS).is_err() {
        state.error = Some("purchases_error_receive");
    }
    if edit {
        state.start_edit();
    }
    if duplicate {
        state.duplicate(&order, SAMPLE_NOW_MS);
    }
    if print {
        let number = order.number.clone();
        state.actions.open_print(&number);
    }
    if mail {
        let company = store.company_profile().unwrap_or_default();
        let vendor = state
            .vendors
            .iter()
            .find(|contact| contact.id == order.vendor_id)
            .cloned();
        let sheet = PurchaseSheet::new(&SheetData {
            order: &order,
            vendor: vendor.as_ref(),
            products: &state.products,
            company: &company,
            texts,
            now: SAMPLE_NOW_MS,
        });
        state.actions.open_email(&sheet);
    }
    if delete {
        state.confirm_delete = true;
    }
}

fn form_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut PurchasesState,
    store: &Store,
    now: i64,
) {
    let editing = state.selected.is_some();
    let title = if editing {
        texts.get("purchases_edit_title")
    } else {
        texts.get("purchases_new_title")
    };
    let subtitle = texts.get("purchases_subtitle").to_string();
    screen_header(ui, theme, texts, focus, state, title, &subtitle);
    ui.add_space(8.0);
    messages(ui, theme, texts, state);
    ui.add_space(6.0);

    let mut save = false;
    let mut cancel = false;
    card(ui, theme, |ui| {
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.number,
            texts.get("purchases_number"),
            texts.get("purchases_number_hint"),
            None,
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(texts.get("purchases_vendor"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            let names: Vec<String> = state.vendors.iter().map(contact_label).collect();
            let labels: Vec<&str> = names.iter().map(String::as_str).collect();
            select(
                ui,
                theme,
                focus,
                &mut state.vendor_popup,
                "purchase-vendor",
                &mut state.draft.vendor,
                &labels,
            );
        });
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.note,
            texts.get("purchases_note"),
            texts.get("purchases_note_hint"),
            None,
        );
    });

    ui.add_space(12.0);
    let mut add_line = false;
    let mut remove_line = None;
    card(ui, theme, |ui| {
        ui.label(RichText::new(texts.get("purchases_lines_title")).strong());
        ui.add_space(6.0);
        if state.draft.lines.is_empty() {
            ui.label(
                RichText::new(texts.get("purchases_lines_empty"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
        }
        if state.line_popups.len() < state.draft.lines.len() {
            state
                .line_popups
                .resize(state.draft.lines.len(), PopupState::default());
        }
        let mut linked: Option<(usize, Option<Uuid>)> = None;
        for (index, line) in state.draft.lines.iter_mut().enumerate() {
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "{} {}",
                    index + 1,
                    texts.get("purchases_line_description")
                ))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
            );
            // A linked catalogue product is what turns the later goods receipt into a stock
            // movement, so the selector sits above the free-text description.
            let mut choice = line
                .product
                .and_then(|id| state.products.iter().position(|item| item.id == id))
                .map(|position| position + 1)
                .unwrap_or(0);
            let mut names: Vec<&str> = vec![texts.get("purchases_line_product_none")];
            names.extend(state.products.iter().map(|item| item.name.as_str()));
            let changed = select(
                ui,
                theme,
                focus,
                &mut state.line_popups[index],
                &format!("purchase-line-product-{index}"),
                &mut choice,
                &names,
            );
            if changed {
                linked = Some((
                    index,
                    choice
                        .checked_sub(1)
                        .and_then(|position| state.products.get(position))
                        .map(|item| item.id),
                ));
            }
            text_field(
                ui,
                theme,
                focus,
                &mut line.description,
                texts.get("purchases_line_description"),
                texts.get("purchases_line_description_hint"),
                None,
            );
            ui.add_space(4.0);
            // Quantity, unit cost, tax and the remove button share one row only while all four have
            // room; on the phone each field takes its own row so the cost keeps a usable width.
            if ui.available_width() < FORM_STACK_WIDTH {
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut line.quantity,
                    texts.get("purchases_line_quantity"),
                    texts.get("purchases_line_quantity_hint"),
                    None,
                );
                ui.add_space(4.0);
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut line.unit_cost,
                    texts.get("purchases_line_price"),
                    texts.get("purchases_line_price_hint"),
                    None,
                );
                ui.add_space(4.0);
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut line.tax_rate,
                    texts.get("purchases_line_tax"),
                    texts.get("purchases_line_tax_hint"),
                    None,
                );
                ui.add_space(6.0);
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("purchases_line_remove"),
                    ButtonVariant::Ghost,
                )
                .activated
                {
                    remove_line = Some(index);
                }
            } else {
                // A labelled text field fills the width it is given, so the four cells of this row
                // need explicit widths; otherwise the first field takes the whole row and the cost
                // and tax columns collapse into a letter-per-line sliver.
                let widths = form_columns(ui, 3, 110.0);
                // `horizontal_top` keeps the three labels on one baseline; the centred row shifted
                // every cell a little further down and stacked the fields like stairs.
                ui.horizontal_top(|ui| {
                    for (slot, width) in widths.iter().enumerate() {
                        let (value, label, hint) = match slot {
                            0 => (
                                &mut line.quantity,
                                texts.get("purchases_line_quantity"),
                                texts.get("purchases_line_quantity_hint"),
                            ),
                            1 => (
                                &mut line.unit_cost,
                                texts.get("purchases_line_price"),
                                texts.get("purchases_line_price_hint"),
                            ),
                            _ => (
                                &mut line.tax_rate,
                                texts.get("purchases_line_tax"),
                                texts.get("purchases_line_tax_hint"),
                            ),
                        };
                        ui.allocate_ui_with_layout(
                            Vec2::new(*width, 0.0),
                            Layout::top_down(Align::Min),
                            |ui| text_field(ui, theme, focus, value, label, hint, None),
                        );
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("purchases_line_remove"),
                        ButtonVariant::Ghost,
                    )
                    .activated
                    {
                        remove_line = Some(index);
                    }
                });
            }
        }
        if let Some((index, product)) = linked {
            state.link_product(index, product);
        }
        ui.add_space(8.0);
        if button(
            ui,
            theme,
            focus,
            texts.get("purchases_line_add"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            add_line = true;
        }
    });

    ui.add_space(12.0);
    card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        let (net, tax, gross) = draft_totals(&state.draft);
        for (label, amount) in [
            ("purchases_total_net", net),
            ("purchases_total_tax", tax),
            ("purchases_total_gross", gross),
        ] {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(texts.get(label))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.label(RichText::new(money("€", amount)).strong());
            });
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("purchases_save"),
                ButtonVariant::Primary,
            )
            .activated
            {
                save = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("purchases_cancel"),
                ButtonVariant::Ghost,
            )
            .activated
            {
                cancel = true;
            }
        });
    });

    if add_line {
        state.draft.lines.push(PurchaseLineDraft::default());
        state.line_popups.push(PopupState::default());
    }
    if let Some(index) = remove_line {
        state.draft.lines.remove(index);
        if index < state.line_popups.len() {
            state.line_popups.remove(index);
        }
    }
    if save && state.save(store, now).is_err() {
        state.error = Some("purchases_error_save");
    }
    if cancel {
        state.cancel_edit();
    }
}

fn parse_purchase_day(text: &str) -> Option<i64> {
    let text = text.trim();
    if let Some(millis) = date::parse_iso8601(text) {
        return Some(millis);
    }
    let mut parts = text.split('.');
    let day: u32 = parts.next()?.parse().ok()?;
    let month: u32 = parts.next()?.parse().ok()?;
    let year: i64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    let millis = date::days_from_civil(year, month, day) * 86_400_000;
    (date::civil_from_millis(millis) == (year, month, day)).then_some(millis)
}

/// Lists recurring purchase order schedules and their actions.
fn recurring_purchases_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut PurchasesState,
    store: &Store,
    now: i64,
) {
    messages(ui, theme, texts, state);
    ui.add_space(8.0);
    let mut create = false;
    let mut back = false;
    let mut run_due = false;
    let mut run_now: Option<Uuid> = None;
    let mut toggle: Option<Uuid> = None;
    let mut delete: Option<Uuid> = None;
    crate::chrome::compact_toolbar(ui, theme, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(texts.get("recurring_purchases_title"))
                    .size(FONT_TITLE)
                    .family(crate::theme::semibold())
                    .color(theme.palette.text),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("recurring_purchases_new"),
                    ButtonVariant::Primary,
                )
                .activated
                {
                    create = true;
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("recurring_purchases_run_due"),
                    ButtonVariant::Secondary,
                )
                .activated
                {
                    run_due = true;
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("recurring_purchases_back"),
                    ButtonVariant::Secondary,
                )
                .activated
                {
                    back = true;
                }
            });
        });
    });
    if back {
        state.view = PurchasesView::List;
        return;
    }
    if create {
        state.open_recurring_purchase_editor(now);
        return;
    }
    if run_due {
        state.run_recurring_purchases_due(store, now);
    }
    ui.add_space(8.0);
    ui.label(
        RichText::new(texts.get("recurring_purchases_hint"))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
    );
    ui.add_space(10.0);
    let schedules = state.recurring.clone();
    if schedules.is_empty() {
        card(ui, theme, |ui| {
            if crate::components::empty_state_action(
                ui,
                theme,
                focus,
                texts.get("recurring_purchases_empty_title"),
                texts.get("recurring_purchases_empty_hint"),
                texts.get("recurring_empty_action"),
            )
            .activated
            {
                create = true;
            }
        });
        if create {
            state.open_recurring_purchase_editor(now);
        }
        return;
    }
    for schedule in &schedules {
        card(ui, theme, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(&schedule.name)
                            .size(crate::tokens::FONT_BODY)
                            .family(crate::theme::semibold())
                            .color(theme.palette.text),
                    );
                    ui.label(
                        RichText::new(state.recurring_vendor_label(schedule))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if schedule.active {
                        badge(ui, theme, texts.get("recurring_active"), Tone::Success);
                    } else {
                        badge(ui, theme, texts.get("recurring_paused"), Tone::Neutral);
                    }
                    ui.label(
                        RichText::new(money(&schedule.currency_symbol, schedule.total_gross()))
                            .size(crate::tokens::FONT_BODY)
                            .family(crate::theme::semibold())
                            .color(theme.palette.text),
                    );
                });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let interval = format!(
                    "{}: {}",
                    texts.get("recurring_purchases_interval"),
                    texts.get(schedule.interval.label_key())
                );
                ui.label(
                    RichText::new(interval)
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.label(
                    RichText::new(format!(
                        "{}: {}",
                        texts.get("recurring_purchases_next_run"),
                        format_date(schedule.next_run_at)
                    ))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
                );
                if let Some(number) = &schedule.last_order_number {
                    ui.label(
                        RichText::new(format!(
                            "{}: {number}",
                            texts.get("recurring_purchases_last_order")
                        ))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                    );
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("recurring_purchases_run_now"),
                    ButtonVariant::Primary,
                )
                .activated
                {
                    run_now = Some(schedule.id);
                }
                let toggle_label = if schedule.active {
                    texts.get("recurring_purchases_pause")
                } else {
                    texts.get("recurring_purchases_resume")
                };
                if button(ui, theme, focus, toggle_label, ButtonVariant::Secondary).activated {
                    toggle = Some(schedule.id);
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("recurring_purchases_delete"),
                    ButtonVariant::Ghost,
                )
                .activated
                {
                    delete = Some(schedule.id);
                }
            });
        });
        ui.add_space(8.0);
    }
    if let Some(id) = run_now {
        state.run_recurring_purchase_now(store, now, id);
    }
    if let Some(id) = toggle {
        state.toggle_recurring_purchase(store, id);
    }
    if let Some(id) = delete {
        state.recurring_delete = Some(id);
    }
}

fn recurring_purchase_editor_dialog(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut PurchasesState,
    store: &Store,
    now: i64,
) {
    if state.recurring_editor.is_none() {
        return;
    }
    let orders = state.orders.clone();
    let labels: Vec<String> = orders
        .iter()
        .map(|order| {
            format!(
                "{} · {} · {}",
                order.number,
                contact_name(&state.vendors, order.vendor_id),
                money(&order.currency_symbol, order.total_gross())
            )
        })
        .collect();
    let title = texts.get("recurring_purchases_new");
    if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        crate::motion::begin_dialog_close(ctx, title);
    }
    let mut open = true;
    let mut save = false;
    let mut cancel = false;
    let still_open = modal_foreground(ctx, theme, &mut open, title, 720.0, |ui| {
        let Some(editor) = state.recurring_editor.as_mut() else {
            return false;
        };
        ui.label(
            RichText::new(texts.get("recurring_purchases_template"))
                .size(FONT_SMALL)
                .family(crate::theme::semibold())
                .color(theme.palette.text_muted),
        );
        ui.add_space(4.0);
        if orders.is_empty() {
            ui.label(
                RichText::new(texts.get("recurring_purchases_error_template"))
                    .size(FONT_SMALL)
                    .color(theme.palette.danger),
            );
        } else {
            egui::ScrollArea::vertical()
                .id_source("recurring-purchase-templates")
                .max_height(150.0)
                .show(ui, |ui| {
                    for (order, label) in orders.iter().zip(labels.iter()) {
                        let selected = editor.template_order == Some(order.id);
                        let variant = if selected {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        };
                        if button(ui, theme, focus, label, variant).activated {
                            editor.template_order = Some(order.id);
                            if editor.name.trim().is_empty() {
                                editor.name = order
                                    .note
                                    .clone()
                                    .filter(|text| !text.trim().is_empty())
                                    .unwrap_or_else(|| format!("Serie {}", order.number));
                            }
                        }
                    }
                });
        }
        ui.add_space(8.0);
        text_field(
            ui,
            theme,
            focus,
            &mut editor.name,
            texts.get("recurring_purchases_name"),
            texts.get("recurring_purchases_name_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut editor.next_run,
            texts.get("recurring_purchases_next_run"),
            "TT.MM.JJJJ",
            None,
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(texts.get("recurring_purchases_interval"))
                .size(FONT_SMALL)
                .family(crate::theme::semibold())
                .color(theme.palette.text_muted),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            for interval in RecurringInterval::all() {
                let variant = if editor.interval == interval {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                };
                if button(ui, theme, focus, texts.get(interval.label_key()), variant).activated {
                    editor.interval = interval;
                }
            }
        });
        if let Some(key) = editor.error {
            ui.add_space(6.0);
            ui.label(
                RichText::new(texts.get(key))
                    .size(FONT_SMALL)
                    .color(theme.palette.danger),
            );
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("recurring_empty_action"),
                ButtonVariant::Primary,
            )
            .activated
            {
                save = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("purchases_delete_cancel"),
                ButtonVariant::Ghost,
            )
            .activated
            {
                cancel = true;
            }
        });
        false
    });
    if save && state.save_recurring_purchase_editor(store, now) {
        return;
    }
    if cancel {
        crate::motion::begin_dialog_close(ctx, title);
    }
    if !still_open || !open {
        state.recurring_editor = None;
    }
}

fn recurring_purchase_delete_dialog(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut PurchasesState,
    store: &Store,
) {
    let Some(id) = state.recurring_delete else {
        return;
    };
    if !state.recurring.iter().any(|schedule| schedule.id == id) {
        state.recurring_delete = None;
        return;
    }
    let title = texts.get("recurring_purchases_delete_title");
    if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        state.recurring_delete = None;
        return;
    }
    let mut open = true;
    let mut delete = false;
    let mut cancel = false;
    let still_open = modal_foreground(ctx, theme, &mut open, title, 480.0, |ui| {
        ui.label(texts.get("recurring_purchases_delete_body"));
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("invoices_delete_confirm"),
                ButtonVariant::Danger,
            )
            .activated
            {
                delete = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("purchases_delete_cancel"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                cancel = true;
            }
        });
        false
    });
    if delete {
        state.delete_recurring_purchase(store, id);
    } else if !still_open || !open || cancel {
        state.recurring_delete = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Appearance;
    use socdof_core::domain::product::Product;
    use socdof_core::domain::purchase::summarize;
    use socdof_core::domain::settings::Language;

    fn vendor(store: &Store, name: &str) -> Contact {
        let mut contact = Contact::new(ContactKind::Company, SAMPLE_NOW_MS);
        contact.name = Some(name.to_string());
        contact.company_name = contact.name.clone();
        store.insert_contact(&contact).expect("contact");
        contact
    }

    fn seeded() -> (Store, PurchasesState, UiTexts) {
        let store = Store::open_in_memory().expect("store");
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        seed_purchases(&store, &texts).expect("seed");
        let mut state = PurchasesState::new();
        state.refresh(&store).expect("refresh");
        (store, state, texts)
    }

    fn render(state: &mut PurchasesState, store: &Store) -> String {
        let ctx = crate::theme::headless_context();
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        let theme = Theme::new(Appearance::Light, "indigo");
        let mut focus = FocusState::default();
        let mut output = None;
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::Vec2::new(1000.0, 2400.0),
                )),
                ..Default::default()
            };
            output = Some(ctx.run(input, |ctx| {
                purchases(ctx, &theme, &texts, &mut focus, state, store, SAMPLE_NOW_MS);
            }));
        }
        crate::snapshot::signature(&output.expect("purchase frame")).join("\n")
    }

    #[test]
    fn creates_edits_and_deletes_an_order() {
        let store = Store::open_in_memory().expect("store");
        vendor(&store, "Nordroast GmbH");
        let mut state = PurchasesState::new();
        state.refresh(&store).expect("refresh");
        state.start_new(SAMPLE_NOW_MS);
        assert_eq!(state.draft.number, "BE-2026-0001");

        state.draft.lines[0].description = "Kaffeebohnen".to_string();
        state.draft.lines[0].quantity = "10".to_string();
        state.draft.lines[0].unit_cost = "6,50".to_string();
        state.draft.lines[0].tax_rate = "7".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("insert");

        assert!(state.error.is_none());
        assert_eq!(state.view, PurchasesView::Detail);
        let stored = store.list_purchase_orders().expect("list")[0].clone();
        assert_eq!(stored.total_net(), Money::from_cents(6_500));
        assert_eq!(stored.total_tax(), Money::from_cents(455));
        assert_eq!(stored.total_gross(), Money::from_cents(6_955));

        state.start_edit();
        state.draft.lines[0].quantity = "20".to_string();
        state.save(&store, SAMPLE_NOW_MS + 1).expect("update");
        assert_eq!(
            store
                .find_purchase_order(stored.id)
                .expect("find")
                .unwrap()
                .total_net(),
            Money::from_cents(13_000)
        );

        state.delete_selected(&store).expect("delete");
        assert_eq!(store.purchase_order_count().expect("count"), 0);
        assert_eq!(state.view, PurchasesView::List);
    }

    #[test]
    fn moves_through_the_lifecycle_and_receives_goods() {
        let store = Store::open_in_memory().expect("store");
        let supplier = vendor(&store, "Nordroast GmbH");
        let mut product = Product::new("Kaffee", SAMPLE_NOW_MS);
        product.price = Money::from_cents(900);
        store.insert_product(&product).expect("product");

        let order = sample_order(
            supplier.id,
            "BE-2026-0010",
            PurchaseOrderStatus::Draft,
            SAMPLE_NOW_MS,
            vec![PurchaseOrderLine {
                product_id: Some(product.id),
                description: "Kaffee".to_string(),
                quantity_milli: 2_000,
                unit_cost: Money::from_cents(500),
                tax_rate_bp: 700,
            }],
            None,
        );
        store.insert_purchase_order(&order).expect("insert");

        let mut state = PurchasesState::new();
        state.refresh(&store).expect("refresh");
        state.select(order.id);
        state
            .set_status(&store, PurchaseOrderStatus::Ordered)
            .expect("status");
        assert_eq!(
            store.find_purchase_order(order.id).unwrap().unwrap().status,
            PurchaseOrderStatus::Ordered
        );
        assert!(store
            .set_purchase_order_status(order.id, PurchaseOrderStatus::Received, SAMPLE_NOW_MS)
            .is_err());
        assert_eq!(
            store.find_purchase_order(order.id).unwrap().unwrap().status,
            PurchaseOrderStatus::Ordered,
            "received status must not bypass the stock receipt transaction"
        );

        state.receive(&store, SAMPLE_NOW_MS).expect("receive");
        assert_eq!(
            store.find_purchase_order(order.id).unwrap().unwrap().status,
            PurchaseOrderStatus::Received
        );
        assert_eq!(store.find_product(product.id).unwrap().unwrap().stock, 2);
        assert_eq!(state.status, Some("purchases_received"));

        state
            .set_status(&store, PurchaseOrderStatus::Cancelled)
            .expect("cancel");
        assert_eq!(
            store.find_purchase_order(order.id).unwrap().unwrap().status,
            PurchaseOrderStatus::Cancelled
        );
    }

    #[test]
    fn links_a_catalogue_product_to_a_position_and_books_its_stock() {
        let store = Store::open_in_memory().expect("store");
        vendor(&store, "Nordroast GmbH");
        let mut product = Product::new("Kaffee", SAMPLE_NOW_MS);
        product.cost_price = Money::from_cents(450);
        product.tax_rate_bp = 700;
        store.insert_product(&product).expect("product");

        let mut state = PurchasesState::new();
        state.refresh(&store).expect("refresh");
        state.start_new(SAMPLE_NOW_MS);
        state.link_product(0, Some(product.id));
        assert_eq!(state.draft.lines[0].description, "Kaffee");
        assert_eq!(
            Money::parse(&state.draft.lines[0].unit_cost),
            Some(Money::from_cents(450))
        );
        assert_eq!(state.draft.lines[0].tax_rate, "7");
        assert_eq!(state.draft.lines[0].product, Some(product.id));

        state.draft.lines[0].quantity = "3".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("save");
        assert!(state.error.is_none(), "unexpected error {:?}", state.error);
        let order = state.current().cloned().expect("stored order");
        assert_eq!(order.lines[0].product_id, Some(product.id));

        state
            .set_status(&store, PurchaseOrderStatus::Ordered)
            .expect("order");
        state.receive(&store, SAMPLE_NOW_MS).expect("receive");
        assert_eq!(
            store.find_product(product.id).unwrap().unwrap().stock,
            3,
            "a linked position must book the received quantity into the product stock"
        );
    }

    #[test]
    fn rejects_invalid_orders_and_positions() {
        let store = Store::open_in_memory().expect("store");
        let mut state = PurchasesState::new();
        state.refresh(&store).expect("refresh");
        state.start_new(SAMPLE_NOW_MS);
        state.draft.lines[0].description = "Kaffee".to_string();
        state.draft.lines[0].unit_cost = "5".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("validation ok");
        assert_eq!(state.error, Some("purchases_error_vendor"));

        vendor(&store, "Nordroast GmbH");
        state.reload = true;
        state.refresh(&store).expect("reload vendors");
        state.draft.lines[0].quantity = "0".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("validation ok");
        assert_eq!(state.error, Some("purchases_error_quantity"));

        state.draft.lines[0].quantity = "1".to_string();
        state.draft.lines[0].description.clear();
        state.save(&store, SAMPLE_NOW_MS).expect("validation ok");
        assert_eq!(state.error, Some("purchases_error_line_description"));
    }

    #[test]
    fn failed_goods_receipt_rolls_back_every_stock_change_and_status() {
        let store = Store::open_in_memory().expect("store");
        let supplier = vendor(&store, "Nordroast GmbH");
        let mut existing = Product::new("Vorhandenes Produkt", SAMPLE_NOW_MS);
        existing.stock = 4;
        store.insert_product(&existing).expect("product");

        let order = sample_order(
            supplier.id,
            "BE-2026-0011",
            PurchaseOrderStatus::Ordered,
            SAMPLE_NOW_MS,
            vec![PurchaseOrderLine {
                product_id: Some(existing.id),
                description: "Vorhandenes Produkt".to_string(),
                quantity_milli: 2_000,
                unit_cost: Money::from_cents(500),
                tax_rate_bp: 700,
            }],
            None,
        );
        store.insert_purchase_order(&order).expect("insert");

        let movements = vec![
            socdof_core::domain::stock::StockMove {
                id: Uuid::new_v4(),
                product_id: existing.id,
                kind: socdof_core::domain::stock::StockMoveKind::In,
                quantity: 2,
                reason: Some(order.number.clone()),
                created_at: SAMPLE_NOW_MS + 1,
            },
            socdof_core::domain::stock::StockMove {
                id: Uuid::new_v4(),
                product_id: Uuid::new_v4(),
                kind: socdof_core::domain::stock::StockMoveKind::In,
                quantity: 1,
                reason: Some(order.number.clone()),
                created_at: SAMPLE_NOW_MS + 1,
            },
        ];
        let error = store
            .receive_purchase_order(order.id, &movements, SAMPLE_NOW_MS + 1)
            .expect_err("unknown product must abort the receipt");
        assert!(matches!(error, socdof_core::CoreError::NotFound(_)));
        assert_eq!(
            store.find_product(existing.id).unwrap().unwrap().stock,
            4,
            "the earlier valid movement must be rolled back"
        );
        assert_eq!(
            store.find_purchase_order(order.id).unwrap().unwrap().status,
            PurchaseOrderStatus::Ordered,
            "failed stock booking must not mark the order received"
        );
    }

    #[test]
    fn searches_and_filters_through_the_store() {
        let (store, mut state, _texts) = seeded();
        assert_eq!(state.orders.len(), 3);

        state.query = "0002".to_string();
        state.refresh(&store).expect("search");
        assert_eq!(state.orders.len(), 1);
        assert_eq!(state.orders[0].number, "BE-2026-0002");

        state.query.clear();
        state.reload = true;
        state.refresh(&store).expect("reload");
        let first = state.vendors[0].id;
        state.filter_vendor(Some(first));
        state.refresh(&store).expect("filter");
        assert_eq!(state.orders.len(), 3);
        assert_eq!(state.status, None);
    }

    #[test]
    fn summarises_open_orders() {
        let (_store, state, _texts) = seeded();
        let summary = summarize(&state.orders);
        assert_eq!(summary.open_orders, 1);
        assert_eq!(summary.open_net, Money::from_cents(6_990));
        assert_eq!(summary.open_gross, Money::from_cents(7_538));
        assert_eq!(summary.draft, 1);
        assert_eq!(summary.received, 1);
    }

    #[test]
    fn renders_the_list_the_detail_and_the_form() {
        let (store, mut state, texts) = seeded();

        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("purchases_title")));
        assert!(painted.contains("BE-2026-0001"));
        assert!(painted.contains(texts.get("purchases_status_ordered")));
        assert!(painted.contains(texts.get("purchases_new")));

        let id = state.orders[0].id;
        state.select(id);
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("purchases_lines_title")));
        assert!(painted.contains(texts.get("purchases_total_gross")));

        state.start_edit();
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("purchases_save")));
        assert!(painted.contains(texts.get("purchases_line_add")));
    }

    #[test]
    fn seeding_is_idempotent_and_uses_the_store() {
        let (store, _state, texts) = seeded();
        seed_purchases(&store, &texts).expect("second seed");
        assert_eq!(store.purchase_order_count().expect("count"), 3);
        let statuses: Vec<PurchaseOrderStatus> = store
            .list_purchase_orders()
            .expect("list")
            .iter()
            .map(|order| order.status)
            .collect();
        assert!(statuses.contains(&PurchaseOrderStatus::Ordered));
        assert!(statuses.contains(&PurchaseOrderStatus::Received));
        assert!(statuses.contains(&PurchaseOrderStatus::Draft));
    }

    #[test]
    fn rejects_values_with_more_precision_than_the_store_can_keep() {
        assert_eq!(parse_quantity("1,125"), Some(1_125));
        assert_eq!(parse_quantity("1.125"), Some(1_125));
        assert_eq!(parse_quantity("1.1259"), None);
        assert_eq!(parse_quantity("0"), None);
        assert_eq!(parse_percent_bp("19,00"), Some(1_900));
        assert_eq!(parse_percent_bp("19.001"), None);
        assert_eq!(parse_percent_bp("101"), None);
    }

    #[test]
    fn duplicates_an_order_into_a_prefilled_form() {
        let (store, mut state, _texts) = seeded();
        let original = state.orders[0].clone();
        state.select(original.id);
        let before = store.list_purchase_orders().expect("list").len();

        state.duplicate(&original, SAMPLE_NOW_MS);

        assert_eq!(state.view, PurchasesView::Form);
        assert_eq!(state.selected, None);
        assert_eq!(state.status, Some("purchases_duplicated"));
        assert_ne!(state.draft.number, original.number);
        assert!(state.draft.number.starts_with("BE-"));
        assert_eq!(state.draft.lines.len(), original.lines.len());
        assert_eq!(state.draft.note, original.note.clone().unwrap_or_default());

        // Saving the prefilled form writes a second order and keeps the original untouched.
        state.save(&store, SAMPLE_NOW_MS).expect("save");
        let after = store.list_purchase_orders().expect("list");
        assert_eq!(after.len(), before + 1);
        assert!(after.iter().any(|order| order.id == original.id));
    }

    #[test]
    fn kpi_cards_count_the_unfiltered_orders() {
        let (store, mut state, _texts) = seeded();
        let kpi = state.kpi;
        assert_eq!(kpi.suppliers, state.vendors.len());
        assert_ne!(kpi.volume, Money::ZERO);
        assert!(kpi.received > 0);

        // A search that matches nothing narrows the table but leaves the cards alone.
        state.query = "zzz-no-hit".to_string();
        state.refresh(&store).expect("refresh");
        assert!(state.orders.is_empty());
        assert_eq!(state.kpi, kpi);
    }

    #[test]
    fn filters_the_list_by_status_and_shows_the_empty_hint() {
        let (store, mut state, texts) = seeded();
        state.filter_status(Some(PurchaseOrderStatus::Cancelled));
        state.refresh(&store).expect("filter");
        assert!(state.orders.is_empty());
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("purchases_empty_filter")));

        state.filter_status(None);
        state.refresh(&store).expect("clear");
        assert_eq!(state.orders.len(), 3);
    }

    #[test]
    fn prints_and_mails_the_sheet_of_the_reference() {
        let (store, state, texts) = seeded();
        let order = state.orders[0].clone();
        let vendor = state
            .vendors
            .iter()
            .find(|contact| contact.id == order.vendor_id)
            .cloned();
        let company = store.company_profile().unwrap_or_default();
        let sheet = PurchaseSheet::new(&SheetData {
            order: &order,
            vendor: vendor.as_ref(),
            products: &state.products,
            company: &company,
            texts: &texts,
            now: SAMPLE_NOW_MS,
        });

        // Every field of the reference sheet is present, in catalogue text.
        let lines = sheet.lines().join("\n");
        for expected in [
            order.number.clone(),
            texts.get("purchases_document_label").to_string(),
            texts.get("purchases_col_date").to_string(),
            texts.get("purchases_vendor_recipient").to_string(),
            texts.get("purchases_delivery_terms").to_string(),
            texts.get("purchases_delivery_loc").to_string(),
            texts.get("purchases_delivery_notes").to_string(),
            texts.get("purchases_total_net").to_string(),
            texts.get("purchases_total_gross").to_string(),
            texts.get("purchases_sign_purchaser").to_string(),
            texts.get("purchases_sign_vendor").to_string(),
            sheet.expected.clone(),
            sheet.gross.clone(),
        ] {
            assert!(lines.contains(&expected), "missing {expected} in {lines}");
        }
        assert_eq!(sheet.rows.len(), order.lines.len());
        for (index, row) in sheet.rows.iter().enumerate() {
            assert_eq!(row.position, index + 1);
            assert_eq!(row.name, order.lines[index].description);
            assert!(lines.contains(&row.total));
        }

        // The PDF carries the same sheet, not just an empty page.
        let pdf = sheet.pdf(texts.get("purchases_print_title"));
        assert!(pdf.starts_with(b"%PDF"));
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains(&order.number), "order number in PDF");
        // The currency glyph is escaped in the PDF text stream, the amount itself is literal.
        let gross_plain = sheet.gross.replace('€', "");
        assert!(
            text.contains(gross_plain.trim()),
            "gross total in PDF: {gross_plain}"
        );
        assert!(text.contains(&sheet.expected), "delivery date in PDF");

        // Print and mail presets of the detail view.
        let mut actions = PurchaseActions::default();
        actions.open_print(&order.number);
        assert_eq!(actions.action, Some(purchase_sheet::PurchaseAction::Print));
        assert_eq!(actions.path, format!("Bestellung-{}.pdf", order.number));
        actions.open_email(&sheet);
        assert_eq!(actions.action, Some(purchase_sheet::PurchaseAction::Email));
        assert!(actions.subject.contains(&order.number));
        assert!(actions.body.contains(&sheet.gross));
        assert_eq!(actions.recipient, sheet.vendor_email);
    }
}

#[cfg(test)]
mod recurring_purchase_tests {
    use super::*;

    #[test]
    fn recurring_purchase_schedules_create_orders_pause_resume_and_delete() {
        let store = Store::open_in_memory().expect("store");
        let mut vendor = Contact::new(ContactKind::Company, SAMPLE_NOW_MS);
        vendor.name = Some("Nordroast GmbH".to_string());
        store.insert_contact(&vendor).expect("vendor");
        let mut state = PurchasesState::new();
        state.refresh(&store).expect("refresh");
        state.start_new(SAMPLE_NOW_MS);
        state.draft.lines[0].description = "Kopierpapier".to_string();
        state.draft.lines[0].quantity = "10".to_string();
        state.draft.lines[0].unit_cost = "5".to_string();
        state.draft.lines[0].tax_rate = "19".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("order");
        assert_eq!(store.purchase_order_count().expect("count"), 1);

        state.view = PurchasesView::List;
        state.open_recurring_purchase_editor(SAMPLE_NOW_MS);
        assert!(state.recurring_editor.is_some());
        state.recurring_editor.as_mut().expect("editor").name = "Bürobedarf".to_string();
        state.recurring_editor.as_mut().expect("editor").next_run = "15.01.2026".to_string();
        state.recurring_editor.as_mut().expect("editor").interval = RecurringInterval::Monthly;
        assert!(state.save_recurring_purchase_editor(&store, SAMPLE_NOW_MS));
        assert_eq!(state.status, Some("recurring_purchases_created"));
        assert_eq!(state.recurring.len(), 1);
        assert_eq!(state.recurring[0].total_gross(), Money::from_cents(5_950));

        let due = date::days_from_civil(2026, 3, 20) * 86_400_000;
        state.run_recurring_purchases_due(&store, due);
        assert_eq!(state.status, Some("recurring_purchases_ran"));
        assert_eq!(store.purchase_order_count().expect("count"), 4);
        assert_eq!(
            date::civil_from_millis(state.recurring[0].next_run_at),
            (2026, 4, 15)
        );
        let last = state.recurring[0]
            .last_order_number
            .clone()
            .expect("number");
        assert!(store
            .list_purchase_orders()
            .expect("orders")
            .iter()
            .any(|order| order.number == last));
        assert!(state.recurring[0].active);

        let id = state.recurring[0].id;
        state.toggle_recurring_purchase(&store, id);
        assert!(!state.recurring[0].active);
        assert_eq!(state.status, Some("recurring_purchases_saved"));
        state.toggle_recurring_purchase(&store, id);
        assert!(state.recurring[0].active);

        state.delete_recurring_purchase(&store, id);
        assert!(state.recurring.is_empty());
        assert_eq!(state.status, Some("recurring_purchases_deleted"));
        assert_eq!(store.purchase_order_count().expect("count"), 4);
    }
}
