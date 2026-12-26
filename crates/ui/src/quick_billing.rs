//! Quick billing screen: dish tiles, cart, payment, receipt journal and daily statistics.
//!
//! Ported from `SOCDOF - TS/src/components/sales/IOSBillingModule.tsx`. Every control works on the
//! core store: dishes through [`Store::insert_quick_dish`] and friends, sales through
//! [`Store::insert_quick_receipt`] (which books the stock in the same transaction) and cancellations
//! through [`Store::cancel_quick_receipt`], which writes a linked storno booking instead of deleting
//! a receipt. The statistics are computed from the stored receipts, never from UI counters.
//!
//! Views are checkout, menu, receipts, statistics and settings; the option sheet, the payment sheet,
//! the dish form, the receipt detail and the storno confirmation are dialogs.

use egui::{Align, Context, Layout, RichText, Vec2};
use socdof_core::domain::quick_billing::{
    self, dish_sales, next_storno_number, option_sales, summarize, DaySummary, DishOption,
    DishSales, PaymentMethod, QuickDish, QuickReceipt, ReceiptLine, ReceiptStatus,
};
use socdof_core::money::Money;
use socdof_core::store::quick_billing::QuickBillingSettings;
use socdof_core::store::Store;
use uuid::Uuid;

use crate::components::{
    badge, button, card, empty_state, kpi_cards_columns, modal_foreground, search_field_reserved,
    tile_glyph, ButtonVariant, Tone, FORM_STACK_WIDTH,
};
use crate::controls::{select, switch, text_field, PopupState};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::theme::Theme;
use crate::tokens::{
    CARD_PADDING, DIALOG_WIDTH_CONFIRM, DIALOG_WIDTH_FORM, FONT_SMALL, FONT_TITLE,
};

/// Fixed timestamp of the sample dishes and receipts, shared with the other fixtures.
pub const SAMPLE_NOW_MS: i64 = crate::dashboard::SAMPLE_NOW_MS;

/// Currency of the register; SOCDOF bills in euro.
pub const CURRENCY: &str = "€";

/// Tax rates offered in the dish form.
const TAX_RATES: [&str; 2] = ["7", "19"];

/// Tabs of the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum QuickBillingView {
    /// Dish tiles with the cart and the payment action.
    #[default]
    Checkout,
    /// Dish management (create, edit, delete, enable).
    Menu,
    /// Stored receipts with detail and cancellation.
    Receipts,
    /// Daily and total figures from the stored receipts.
    Stats,
    /// Register name and receipt footer.
    Settings,
}

impl QuickBillingView {
    /// The five tabs in bar order.
    pub const ALL: [QuickBillingView; 5] = [
        QuickBillingView::Checkout,
        QuickBillingView::Menu,
        QuickBillingView::Receipts,
        QuickBillingView::Stats,
        QuickBillingView::Settings,
    ];

    /// Catalogue key of the tab label.
    pub fn label_key(self) -> &'static str {
        match self {
            QuickBillingView::Checkout => "quick_billing_tab_checkout",
            QuickBillingView::Menu => "quick_billing_tab_menu",
            QuickBillingView::Receipts => "quick_billing_tab_receipts",
            QuickBillingView::Stats => "quick_billing_tab_stats",
            QuickBillingView::Settings => "quick_billing_tab_settings",
        }
    }
}

/// Editable row of the dish form's option list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DishOptionDraft {
    /// Group, for example `Beilage`.
    pub group: String,
    /// Option name.
    pub name: String,
    /// Surcharge as entered.
    pub extra: String,
    /// Whether the option is preselected.
    pub default: bool,
}

impl DishOptionDraft {
    fn from_option(option: &DishOption) -> Self {
        Self {
            group: option.group.clone(),
            name: option.name.clone(),
            extra: option.extra_price.to_decimal_string(),
            default: option.default,
        }
    }

    fn to_option(&self) -> Option<DishOption> {
        let name = self.name.trim();
        if name.is_empty() {
            return None;
        }
        Some(DishOption {
            group: if self.group.trim().is_empty() {
                "Beilage".to_string()
            } else {
                self.group.trim().to_string()
            },
            name: name.to_string(),
            extra_price: Money::parse(self.extra.trim()).unwrap_or(Money::ZERO),
            default: self.default,
        })
    }
}

/// Editable values of the dish form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DishDraft {
    /// Dish name.
    pub name: String,
    /// Menu category.
    pub category: String,
    /// Gross price as entered.
    pub price: String,
    /// Tax rate in percent as entered.
    pub tax_rate: String,
    /// Description shown under the tile.
    pub description: String,
    /// Emoji of the tile.
    pub emoji: String,
    /// Uploaded dish photo as an image data URL; empty uses the emoji tile.
    pub image_url: String,
    /// Article number.
    pub sku: String,
    /// Tracked stock as entered; `0` means untracked.
    pub stock: String,
    /// Whether the dish can be sold.
    pub enabled: bool,
    /// Sides and extras.
    pub options: Vec<DishOptionDraft>,
}

impl Default for DishDraft {
    fn default() -> Self {
        Self {
            name: String::new(),
            category: String::new(),
            price: String::new(),
            tax_rate: "7".to_string(),
            description: String::new(),
            emoji: "🍽️".to_string(),
            image_url: String::new(),
            sku: String::new(),
            stock: "0".to_string(),
            enabled: true,
            options: Vec::new(),
        }
    }
}

impl DishDraft {
    /// Fills the draft from a stored dish.
    pub fn from_dish(dish: &QuickDish) -> Self {
        Self {
            name: dish.name.clone(),
            category: dish.category.clone(),
            price: dish.price.to_decimal_string(),
            tax_rate: format!("{}", dish.tax_rate_bp as f64 / 100.0),
            description: dish.description.clone(),
            emoji: dish.emoji.clone(),
            image_url: dish.image_url.clone().unwrap_or_default(),
            sku: dish.sku.clone(),
            stock: dish.stock.to_string(),
            enabled: dish.enabled,
            options: dish
                .options
                .iter()
                .map(DishOptionDraft::from_option)
                .collect(),
        }
    }

    /// Builds the dish to store; `base` keeps id and creation time when editing.
    pub fn to_dish(&self, base: Option<&QuickDish>, now: i64) -> Result<QuickDish, &'static str> {
        if self.name.trim().is_empty() {
            return Err("quick_billing_error_dish_name");
        }
        let price = Money::parse(self.price.trim()).ok_or("quick_billing_error_dish_price")?;
        if price.cents() < 0 {
            return Err("quick_billing_error_dish_price");
        }
        let tax_rate_bp = Money::parse_scaled_decimal(self.tax_rate.trim(), 2)
            .filter(|value| (0..=10_000).contains(value))
            .ok_or("quick_billing_error_dish_tax")?;
        let stock = self
            .stock
            .trim()
            .parse::<i64>()
            .ok()
            .filter(|value| *value >= 0)
            .ok_or("quick_billing_error_dish_stock")?;

        let mut dish = match base {
            Some(dish) => dish.clone(),
            None => QuickDish::new(self.name.trim(), now),
        };
        dish.name = self.name.trim().to_string();
        dish.category = self.category.trim().to_string();
        dish.price = price;
        dish.tax_rate_bp = tax_rate_bp;
        dish.description = self.description.trim().to_string();
        dish.emoji = if self.emoji.trim().is_empty() {
            "🍽️".to_string()
        } else {
            self.emoji.trim().to_string()
        };
        let picture = self.image_url.trim();
        dish.image_url = if picture.is_empty() {
            None
        } else {
            Some(picture.to_string())
        };
        dish.sku = self.sku.trim().to_string();
        dish.stock = stock;
        dish.enabled = self.enabled;
        dish.options = self
            .options
            .iter()
            .filter_map(DishOptionDraft::to_option)
            .collect();
        dish.updated_at = now;
        Ok(dish)
    }
}

/// State of the quick billing screen.
#[derive(Debug, Clone)]
pub struct QuickBillingState {
    /// Active tab.
    pub view: QuickBillingView,
    /// Search text of the checkout tiles.
    pub query: String,
    /// Selected category, `None` shows every category.
    pub category: Option<String>,
    /// All stored dishes.
    pub dishes: Vec<QuickDish>,
    /// All stored receipts, newest first.
    pub receipts: Vec<QuickReceipt>,
    /// Cart positions; a line is a receipt line until the sale is completed.
    pub cart: Vec<ReceiptLine>,
    /// Open option sheet with the dish and the preselected options.
    pub option_dish: Option<Uuid>,
    /// Chosen options of the open sheet.
    pub option_choices: Vec<DishOption>,
    /// Kitchen note of the open sheet.
    pub option_note: String,
    /// Open dish form.
    pub dish_form: Option<DishDraft>,
    /// Dish the form edits, `None` for a new dish.
    pub editing: Option<Uuid>,
    /// Whether the payment sheet is open.
    pub payment_open: bool,
    /// Selected payment method.
    pub payment: PaymentMethod,
    /// Cash tendered as entered.
    pub tendered: String,
    /// Receipt shown by the detail dialog.
    pub receipt_open: Option<Uuid>,
    /// Whether the storno confirmation is open.
    pub confirm_storno: bool,
    /// Whether the dish deletion confirmation is open.
    pub confirm_delete: bool,
    /// Open receipt, journal or mail dialog.
    pub print: crate::quick_billing_print::QuickBillingPrint,
    /// Register name and receipt footer.
    pub settings: QuickBillingSettings,
    /// Popup state of the category filter.
    pub category_popup: PopupState,
    /// Catalogue key of the last error.
    pub error: Option<&'static str>,
    /// Catalogue key of the last success message.
    pub status: Option<&'static str>,
    /// Set when the back button was activated.
    pub back: bool,
    loaded: bool,
    reload: bool,
}

impl Default for QuickBillingState {
    fn default() -> Self {
        Self {
            view: QuickBillingView::Checkout,
            query: String::new(),
            category: None,
            dishes: Vec::new(),
            receipts: Vec::new(),
            cart: Vec::new(),
            option_dish: None,
            option_choices: Vec::new(),
            option_note: String::new(),
            dish_form: None,
            editing: None,
            payment_open: false,
            payment: PaymentMethod::Cash,
            tendered: String::new(),
            receipt_open: None,
            confirm_storno: false,
            confirm_delete: false,
            print: crate::quick_billing_print::QuickBillingPrint::default(),
            settings: QuickBillingSettings::default(),
            category_popup: PopupState::default(),
            error: None,
            status: None,
            back: false,
            loaded: false,
            reload: true,
        }
    }
}

impl QuickBillingState {
    /// Creates an empty screen; the first [`QuickBillingState::refresh`] loads the register.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reloads dishes, receipts and settings when a write invalidated them.
    pub fn refresh(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        if self.loaded && !self.reload {
            return Ok(());
        }
        self.dishes = store.list_quick_dishes()?;
        self.receipts = store.list_quick_receipts()?;
        self.settings = store.quick_billing_settings()?;
        self.loaded = true;
        self.reload = false;
        Ok(())
    }

    /// Reloads the module state before it is shown, as the desktop does when an app is launched.
    pub fn reset_for_open(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        self.view = QuickBillingView::Checkout;
        self.cart.clear();
        self.back = false;
        self.print.kind = None;
        self.receipt_open = None;
        self.option_dish = None;
        self.payment_open = false;
        self.dish_form = None;
        self.confirm_storno = false;
        self.confirm_delete = false;
        self.error = None;
        self.status = None;
        self.loaded = false;
        self.reload = true;
        self.refresh(store)
    }

    /// Every category of the menu, sorted and without duplicates.
    pub fn categories(&self) -> Vec<String> {
        let mut categories: Vec<String> = Vec::new();
        for dish in &self.dishes {
            let category = dish.category.trim();
            if !category.is_empty() && !categories.iter().any(|known| known == category) {
                categories.push(category.to_string());
            }
        }
        categories.sort();
        categories
    }

    /// Dishes matching the category filter and the search text.
    pub fn filtered_dishes(&self) -> Vec<&QuickDish> {
        let needle = self.query.trim().to_lowercase();
        self.dishes
            .iter()
            .filter(|dish| {
                self.category
                    .as_deref()
                    .map(|category| dish.category == category)
                    .unwrap_or(true)
            })
            .filter(|dish| {
                if needle.is_empty() {
                    return true;
                }
                dish.name.to_lowercase().contains(&needle)
                    || dish.category.to_lowercase().contains(&needle)
                    || dish.description.to_lowercase().contains(&needle)
                    || dish.sku.to_lowercase().contains(&needle)
            })
            .collect()
    }

    /// Dish of an id, if it still exists.
    pub fn dish(&self, id: Uuid) -> Option<&QuickDish> {
        self.dishes.iter().find(|dish| dish.id == id)
    }

    /// Receipt of an id, if it still exists.
    pub fn receipt(&self, id: Uuid) -> Option<&QuickReceipt> {
        self.receipts.iter().find(|receipt| receipt.id == id)
    }

    /// Cart gross total.
    pub fn cart_gross(&self) -> Money {
        self.cart
            .iter()
            .fold(Money::ZERO, |total, line| total + line.gross())
    }

    /// Cart net total.
    pub fn cart_net(&self) -> Money {
        self.cart
            .iter()
            .fold(Money::ZERO, |total, line| total + line.net())
    }

    /// Cart tax split by rate: `(7 %, 19 %)`.
    pub fn cart_tax_split(&self) -> (Money, Money) {
        let mut reduced = Money::ZERO;
        let mut standard = Money::ZERO;
        for line in &self.cart {
            if line.tax_rate_bp <= 700 {
                reduced = reduced + line.tax();
            } else {
                standard = standard + line.tax();
            }
        }
        (reduced, standard)
    }

    /// Opens the option sheet of a dish, or adds it directly when it has no options.
    pub fn tap_dish(&mut self, id: Uuid) {
        let Some(dish) = self.dish(id) else {
            return;
        };
        if !dish.enabled {
            self.error = Some("quick_billing_error_disabled");
            return;
        }
        if dish.options.is_empty() {
            let dish = dish.clone();
            self.add_line(&dish, Vec::new(), "");
            return;
        }
        self.option_choices = dish.default_options();
        self.option_note.clear();
        self.option_dish = Some(id);
        self.error = None;
    }

    /// Adds a dish with the chosen options and note to the cart, merging equal lines.
    pub fn add_line(&mut self, dish: &QuickDish, options: Vec<DishOption>, note: &str) {
        let labels: Vec<String> = options.iter().map(DishOption::label).collect();
        let note = note.trim();
        let note_value = if note.is_empty() {
            None
        } else {
            Some(note.to_string())
        };
        let unit_price = dish.price_with(&options);

        if let Some(line) = self.cart.iter_mut().find(|line| {
            line.dish_id == Some(dish.id)
                && line.options == labels
                && line.note == note_value
                && line.unit_price == unit_price
        }) {
            line.quantity += 1;
        } else {
            self.cart.push(ReceiptLine {
                dish_id: Some(dish.id),
                name: dish.name.clone(),
                category: dish.category.clone(),
                emoji: dish.emoji.clone(),
                quantity: 1,
                unit_price,
                tax_rate_bp: dish.tax_rate_bp,
                options: labels,
                note: note_value,
            });
        }
        self.error = None;
        self.status = None;
    }

    /// Adds the chosen dish with its options to the cart, keeping the option sheet state until
    /// the closing animation has finished. Returns whether the dish was found.
    pub fn confirm_options_in_dialog(&mut self) -> bool {
        let Some(id) = self.option_dish else {
            return false;
        };
        let Some(dish) = self.dish(id).cloned() else {
            return false;
        };
        let choices = self.option_choices.clone();
        let note = self.option_note.clone();
        self.add_line(&dish, choices, &note);
        true
    }

    /// Confirms the option sheet.
    pub fn confirm_options(&mut self) {
        let _ = self.confirm_options_in_dialog();
        self.option_dish = None;
    }

    /// Selects or deselects an option; one option per group.
    pub fn toggle_option(&mut self, option: &DishOption) {
        if let Some(index) = self
            .option_choices
            .iter()
            .position(|chosen| chosen.group == option.group && chosen.name == option.name)
        {
            self.option_choices.remove(index);
            return;
        }
        self.option_choices
            .retain(|chosen| chosen.group != option.group);
        self.option_choices.push(option.clone());
        let order: Vec<String> = self
            .option_dish
            .and_then(|id| self.dish(id))
            .map(|dish| dish.options.iter().map(|item| item.name.clone()).collect())
            .unwrap_or_default();
        self.option_choices.sort_by_key(|chosen| {
            order
                .iter()
                .position(|name| *name == chosen.name)
                .unwrap_or(usize::MAX)
        });
    }

    /// Changes the quantity of a cart line; zero removes it.
    pub fn change_quantity(&mut self, index: usize, delta: i64) {
        if let Some(line) = self.cart.get_mut(index) {
            line.quantity += delta;
            if line.quantity <= 0 {
                self.cart.remove(index);
            }
        }
    }

    /// Removes a cart line.
    pub fn remove_line(&mut self, index: usize) {
        if index < self.cart.len() {
            self.cart.remove(index);
        }
    }

    /// Empties the cart.
    pub fn clear_cart(&mut self) {
        self.cart.clear();
        self.error = None;
    }

    /// Opens the payment sheet with the total as the tendered cash amount.
    pub fn open_payment(&mut self) {
        if self.cart.is_empty() {
            self.error = Some("quick_billing_error_empty");
            return;
        }
        self.payment = PaymentMethod::Cash;
        self.tendered = self.cart_gross().to_decimal_string();
        self.error = None;
        self.payment_open = true;
    }

    /// Change due for the entered cash amount.
    pub fn change_due(&self) -> Money {
        let tendered = Money::parse(self.tendered.trim()).unwrap_or(Money::ZERO);
        Money::from_cents((tendered.cents() - self.cart_gross().cents()).max(0))
    }

    /// Receipt described by the open payment sheet.
    pub fn pending_receipt(&self, number: String, now: i64) -> Result<QuickReceipt, &'static str> {
        if self.cart.is_empty() {
            return Err("quick_billing_error_empty");
        }
        let total = self.cart_gross();
        let (tendered, change) = match self.payment {
            PaymentMethod::Cash => {
                let tendered =
                    Money::parse(self.tendered.trim()).ok_or("quick_billing_error_tender")?;
                if tendered.cents() < total.cents() {
                    return Err("quick_billing_error_tender");
                }
                (tendered, tendered - total)
            }
            PaymentMethod::Card | PaymentMethod::Nfc => (total, Money::ZERO),
        };
        Ok(QuickReceipt {
            id: Uuid::new_v4(),
            number,
            status: ReceiptStatus::Completed,
            created_at: now,
            cancelled_at: None,
            storno_of: None,
            payment: self.payment,
            tendered,
            change,
            tse_signature: quick_billing::tse_signature(now),
            lines: self.cart.clone(),
        })
    }

    /// Completes the sale and stores it with its stock effect.
    pub fn complete_sale(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let saved = self.complete_sale_in_dialog(store, now)?;
        if saved {
            self.cart.clear();
            self.payment_open = false;
        }
        Ok(())
    }

    /// Stores the sale but keeps cart and payment sheet until the closing fade has finished.
    /// Returns whether a receipt was written; validation errors keep the sheet open.
    pub fn complete_sale_in_dialog(
        &mut self,
        store: &Store,
        now: i64,
    ) -> socdof_core::CoreResult<bool> {
        let number = match store.next_quick_receipt_number(now) {
            Ok(number) => number,
            Err(error) => {
                self.error = Some("quick_billing_error_save");
                return Err(error);
            }
        };
        let receipt = match self.pending_receipt(number, now) {
            Ok(receipt) => receipt,
            Err(key) => {
                self.error = Some(key);
                return Ok(false);
            }
        };
        if let Err(error) = store.insert_quick_receipt(&receipt) {
            self.error = Some("quick_billing_error_save");
            return Err(error);
        }
        self.error = None;
        self.status = Some("quick_billing_sale_saved");
        self.reload = true;
        self.refresh(store)?;
        Ok(true)
    }

    /// Opens the receipt detail.
    pub fn open_receipt(&mut self, id: Uuid) {
        self.receipt_open = Some(id);
        self.confirm_storno = false;
        self.error = None;
    }

    /// Cancels the receipt shown in the detail dialog.
    pub fn cancel_receipt(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let Some(id) = self.receipt_open else {
            return Ok(());
        };
        match store.cancel_quick_receipt(id, now) {
            Ok(_) => {
                self.confirm_storno = false;
                self.receipt_open = None;
                self.error = None;
                self.status = Some("quick_billing_storno_saved");
                self.reload = true;
                self.refresh(store)
            }
            Err(error) => {
                self.error = Some("quick_billing_error_storno");
                self.confirm_storno = false;
                Err(error)
            }
        }
    }

    /// Stores picked image bytes as the dish photo after the checks of the reference upload.
    pub fn set_dish_image_bytes(&mut self, bytes: &[u8]) -> bool {
        if bytes.len() > socdof_core::domain::product::MAX_IMAGE_BYTES {
            self.error = Some("products_image_too_large");
            return false;
        }
        match socdof_core::settings_service::encode_image_data_url(bytes) {
            Ok(data_url) => {
                if let Some(draft) = self.dish_form.as_mut() {
                    draft.image_url = data_url;
                }
                self.error = None;
                true
            }
            Err(_) => {
                self.error = Some("products_image_invalid");
                false
            }
        }
    }

    /// Removes the draft photo so the tile falls back to the emoji.
    pub fn clear_dish_image(&mut self) {
        if let Some(draft) = self.dish_form.as_mut() {
            draft.image_url.clear();
        }
        if matches!(
            self.error,
            Some("products_image_too_large" | "products_image_invalid")
        ) {
            self.error = None;
        }
    }

    /// Opens an empty dish form.
    pub fn start_new_dish(&mut self) {
        let category = self
            .categories()
            .into_iter()
            .next()
            .unwrap_or_else(|| "Hauptgerichte".to_string());
        self.dish_form = Some(DishDraft {
            category,
            ..DishDraft::default()
        });
        self.editing = None;
        self.error = None;
    }

    /// Opens the dish form with the selected dish.
    pub fn start_edit_dish(&mut self, id: Uuid) {
        let Some(dish) = self.dish(id) else {
            return;
        };
        self.dish_form = Some(DishDraft::from_dish(dish));
        self.editing = Some(id);
        self.error = None;
    }

    /// Validates and stores the dish form.
    pub fn save_dish(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        if self.save_dish_in_dialog(store, now)? {
            self.dish_form = None;
            self.editing = None;
        }
        Ok(())
    }

    /// Validates and stores the dish form, keeping the form open until the closing fade has
    /// finished. Returns whether the dish was stored; validation errors keep the form open.
    pub fn save_dish_in_dialog(
        &mut self,
        store: &Store,
        now: i64,
    ) -> socdof_core::CoreResult<bool> {
        let Some(draft) = self.dish_form.clone() else {
            return Ok(false);
        };
        let base = self.editing.and_then(|id| self.dish(id).cloned());
        let dish = match draft.to_dish(base.as_ref(), now) {
            Ok(dish) => dish,
            Err(key) => {
                self.error = Some(key);
                return Ok(false);
            }
        };
        if base.is_some() {
            store.update_quick_dish(&dish)?;
        } else {
            store.insert_quick_dish(&dish)?;
        }
        self.error = None;
        self.status = Some("quick_billing_dish_saved");
        self.reload = true;
        self.refresh(store)?;
        Ok(true)
    }

    /// Deletes the dish the form edits.
    pub fn delete_dish(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        let Some(id) = self.editing else {
            return Ok(());
        };
        store.delete_quick_dish(id)?;
        self.confirm_delete = false;
        self.dish_form = None;
        self.editing = None;
        self.error = None;
        self.status = Some("quick_billing_dish_deleted");
        self.reload = true;
        self.refresh(store)
    }

    /// Stores the register settings.
    pub fn save_settings(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        if let Err(error) = store.save_quick_billing_settings(&self.settings) {
            self.error = Some("quick_billing_error_save");
            return Err(error);
        }
        self.error = None;
        self.status = Some("quick_billing_settings_saved");
        Ok(())
    }

    /// Receipts of the day of `now`.
    pub fn day_receipts(&self, now: i64) -> Vec<QuickReceipt> {
        let (year, month, day) = socdof_core::date::civil_from_millis(now);
        self.receipts
            .iter()
            .filter(|receipt| {
                socdof_core::date::civil_from_millis(receipt.created_at) == (year, month, day)
            })
            .cloned()
            .collect()
    }

    /// Summary of the receipts of the day of `now`.
    pub fn day_summary(&self, now: i64) -> DaySummary {
        summarize(&self.day_receipts(now))
    }

    /// Summary of every stored receipt.
    pub fn total_summary(&self) -> DaySummary {
        summarize(&self.receipts)
    }

    /// Sold dishes of the day of `now`, best seller first.
    pub fn day_dish_sales(&self, now: i64) -> Vec<DishSales> {
        dish_sales(&self.day_receipts(now))
    }

    /// Sold options of the day of `now`, most ordered first.
    pub fn day_option_sales(&self, now: i64) -> Vec<(String, i64)> {
        option_sales(&self.day_receipts(now))
    }

    /// Next storno number, shown in the confirmation for transparency.
    pub fn next_storno(&self, now: i64) -> String {
        next_storno_number(&self.receipts, now)
    }
}

/// Seeds the five demo dishes of the reference when the register is still empty.
pub fn seed_quick_billing(store: &Store, texts: &UiTexts) -> socdof_core::CoreResult<()> {
    if store.quick_dish_count()? > 0 {
        return Ok(());
    }
    let mut schnitzel = QuickDish::new(texts.get("quick_billing_sample_schnitzel"), SAMPLE_NOW_MS);
    schnitzel.category = texts.get("quick_billing_sample_main").to_string();
    schnitzel.price = Money::from_cents(1_850);
    schnitzel.tax_rate_bp = 700;
    schnitzel.emoji = "🥩".to_string();
    schnitzel.stock = 35;
    schnitzel.sku = "DISH-SCHNITZEL".to_string();
    schnitzel.image_url = socdof_core::settings_service::encode_image_data_url(include_bytes!(
        "../assets/dish-schnitzel.jpg"
    ))
    .ok();
    schnitzel.options = vec![
        DishOption {
            group: texts.get("quick_billing_sample_side").to_string(),
            name: texts.get("quick_billing_sample_potato_salad").to_string(),
            extra_price: Money::ZERO,
            default: true,
        },
        DishOption {
            group: texts.get("quick_billing_sample_side").to_string(),
            name: texts.get("quick_billing_sample_fries").to_string(),
            extra_price: Money::from_cents(150),
            default: false,
        },
    ];
    store.insert_quick_dish(&schnitzel)?;

    let mut burger = QuickDish::new(texts.get("quick_billing_sample_burger"), SAMPLE_NOW_MS);
    burger.category = schnitzel.category.clone();
    burger.price = Money::from_cents(1_590);
    burger.tax_rate_bp = 700;
    burger.emoji = "🍔".to_string();
    burger.stock = 25;
    burger.sku = "DISH-BURGER".to_string();
    store.insert_quick_dish(&burger)?;

    let mut salad = QuickDish::new(texts.get("quick_billing_sample_salad"), SAMPLE_NOW_MS);
    salad.category = texts.get("quick_billing_sample_starter").to_string();
    salad.price = Money::from_cents(980);
    salad.tax_rate_bp = 700;
    salad.emoji = "🥗".to_string();
    salad.stock = 40;
    salad.sku = "DISH-SALAD".to_string();
    store.insert_quick_dish(&salad)?;

    let mut lemonade = QuickDish::new(texts.get("quick_billing_sample_lemonade"), SAMPLE_NOW_MS);
    lemonade.category = texts.get("quick_billing_sample_drinks").to_string();
    lemonade.price = Money::from_cents(450);
    lemonade.tax_rate_bp = 1_900;
    lemonade.emoji = "🍋".to_string();
    lemonade.stock = 50;
    lemonade.sku = "DRINK-LIMO".to_string();
    store.insert_quick_dish(&lemonade)?;

    let mut espresso = QuickDish::new(texts.get("quick_billing_sample_espresso"), SAMPLE_NOW_MS);
    espresso.category = lemonade.category;
    espresso.price = Money::from_cents(270);
    espresso.tax_rate_bp = 1_900;
    espresso.emoji = "☕".to_string();
    espresso.stock = 100;
    espresso.sku = "DRINK-ESPRESSO".to_string();
    store.insert_quick_dish(&espresso)?;
    Ok(())
}

/// Seeds a few completed demo sales into an empty register journal.
///
/// The receipts are dated around `now`, so the Studio demo loader shows entries in the current
/// Bon-Journal without touching an existing journal.
pub fn seed_quick_billing_journal(
    store: &Store,
    _texts: &UiTexts,
    now: i64,
) -> socdof_core::CoreResult<()> {
    if store.quick_receipt_count()? > 0 {
        return Ok(());
    }
    let mut state = QuickBillingState::new();
    state.refresh(store)?;
    let enabled: Vec<QuickDish> = state
        .dishes
        .iter()
        .filter(|dish| dish.enabled)
        .cloned()
        .collect();
    if enabled.is_empty() {
        return Ok(());
    }
    let pick = |predicate: &dyn Fn(&QuickDish) -> bool| {
        enabled.iter().find(|dish| predicate(dish)).cloned()
    };
    let schnitzel =
        pick(&|dish: &QuickDish| !dish.options.is_empty()).or_else(|| enabled.first().cloned());
    let burger = pick(&|dish: &QuickDish| dish.options.is_empty() && dish.tax_rate_bp == 700);
    let espresso = pick(&|dish: &QuickDish| dish.sku == "DRINK-ESPRESSO")
        .or_else(|| pick(&|dish: &QuickDish| dish.tax_rate_bp == 1900));
    let sell = |state: &mut QuickBillingState,
                dishes: &[QuickDish],
                payment: PaymentMethod,
                at: i64|
     -> socdof_core::CoreResult<()> {
        for dish in dishes {
            state.add_line(dish, dish.default_options(), "");
        }
        if state.cart.is_empty() {
            return Ok(());
        }
        state.open_payment();
        state.payment = payment;
        let total = state.cart_gross();
        state.tendered = match payment {
            PaymentMethod::Cash => Money::from_cents(total.cents() + 500).to_decimal_string(),
            PaymentMethod::Card | PaymentMethod::Nfc => total.to_decimal_string(),
        };
        state.complete_sale(store, at)
    };
    if let Some(dish) = schnitzel {
        sell(&mut state, &[dish], PaymentMethod::Cash, now - 75 * 60_000)?;
    }
    let mut card_dishes = Vec::new();
    if let Some(dish) = burger {
        card_dishes.push(dish);
    }
    if let Some(dish) = espresso {
        card_dishes.push(dish);
    }
    if !card_dishes.is_empty() {
        sell(
            &mut state,
            &card_dishes,
            PaymentMethod::Card,
            now - 40 * 60_000,
        )?;
    }
    if let Some(dish) = pick(&|dish: &QuickDish| dish.tax_rate_bp == 1900) {
        sell(&mut state, &[dish], PaymentMethod::Cash, now - 10 * 60_000)?;
    }
    Ok(())
}

pub(crate) fn money(amount: Money) -> String {
    amount.format_localized(CURRENCY)
}

pub(crate) fn format_time(millis: i64) -> String {
    let day_ms = millis.rem_euclid(86_400_000);
    format!(
        "{:02}:{:02}",
        day_ms / 3_600_000,
        (day_ms % 3_600_000) / 60_000
    )
}

pub(crate) fn payment_key(method: PaymentMethod) -> &'static str {
    match method {
        PaymentMethod::Cash => "quick_billing_payment_cash",
        PaymentMethod::Card => "quick_billing_payment_card",
        PaymentMethod::Nfc => "quick_billing_payment_nfc",
    }
}

pub(crate) fn status_key(status: ReceiptStatus) -> &'static str {
    match status {
        ReceiptStatus::Completed => "quick_billing_status_completed",
        ReceiptStatus::Cancelled => "quick_billing_status_cancelled",
        ReceiptStatus::Storno => "quick_billing_status_storno",
    }
}

fn status_tone(status: ReceiptStatus) -> Tone {
    match status {
        ReceiptStatus::Completed => Tone::Success,
        ReceiptStatus::Cancelled => Tone::Danger,
        ReceiptStatus::Storno => Tone::Warning,
    }
}

fn messages(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &QuickBillingState) {
    if let Some(key) = state.status {
        badge(ui, theme, texts.get(key), Tone::Success);
    }
    if let Some(key) = state.error {
        badge(ui, theme, texts.get(key), Tone::Danger);
    }
}

fn tabs(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut QuickBillingState,
) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for view in QuickBillingView::ALL {
            let variant = if view == state.view {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Ghost
            };
            if button(ui, theme, focus, texts.get(view.label_key()), variant).activated {
                state.view = view;
                state.error = None;
            }
        }
    });
}

/// Renders the quick billing screen into the context.
pub fn quick_billing(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut QuickBillingState,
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
            quick_billing_window(ctx, true, ui, theme, texts, focus, state, store, now);
        });
}

/// Renders the register and its dialogs inside a native desktop window.
#[allow(clippy::too_many_arguments)]
pub fn quick_billing_window(
    ctx: &Context,
    active: bool,
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut QuickBillingState,
    store: &Store,
    now: i64,
) {
    if active
        && state.dish_form.is_none()
        && state.option_dish.is_none()
        && !state.payment_open
        && state.receipt_open.is_none()
        && ctx.input(|input| input.key_pressed(egui::Key::Escape))
    {
        match state.view {
            QuickBillingView::Checkout => state.back = true,
            _ => state.view = QuickBillingView::Checkout,
        }
    }

    if state.refresh(store).is_err() {
        state.error = Some("quick_billing_error_load");
    }

    let subtitle = format!(
        "{} · {}",
        state.settings.store_name,
        texts.get("quick_billing_subtitle")
    );
    crate::chrome::module_header(
        ui,
        theme,
        texts,
        focus,
        crate::chrome::ModuleHeader {
            app: crate::chrome::app_chrome("ios_billing"),
            title: texts.get("quick_billing_title"),
            subtitle: &subtitle,
            status: None,
        },
        &mut state.back,
    );
    // The header stays outside the scroll area: the reference toolbar is fixed, and a
    // header that scrolls with the content ends up under the window title bar, out of reach.
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(8.0);
        messages(ui, theme, texts, state);
        ui.add_space(6.0);
        tabs(ui, theme, texts, focus, state);
        ui.add_space(12.0);
        match state.view {
            QuickBillingView::Checkout => checkout(ui, theme, texts, focus, state),
            QuickBillingView::Menu => menu(ui, theme, texts, focus, state, store),
            QuickBillingView::Receipts => receipts(ui, theme, texts, focus, state),
            QuickBillingView::Stats => stats(ui, theme, texts, state, now),
            QuickBillingView::Settings => settings(ui, theme, texts, focus, state, store),
        }
    });

    option_sheet(ctx, theme, texts, focus, state);
    payment_sheet(ctx, theme, texts, focus, state, store, now);
    dish_form_dialog(ctx, theme, texts, focus, state, store, now);
    receipt_dialog(ctx, theme, texts, focus, state, store, now);
    let company = store.company_profile().unwrap_or_default();
    let settings = state.settings.clone();
    let receipts = state.receipts.clone();
    crate::quick_billing_print::dialogs(
        ctx,
        theme,
        texts,
        focus,
        &mut state.print,
        &settings,
        &company,
        &receipts,
        now,
    );
}

fn checkout(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut QuickBillingState,
) {
    let mut chosen_category: Option<Option<String>> = None;
    let categories = state.categories();
    ui.horizontal_wrapped(|ui| {
        let all = texts.get("quick_billing_all_categories");
        let variant = if state.category.is_none() {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        };
        if button(ui, theme, focus, all, variant).activated {
            chosen_category = Some(None);
        }
        for category in &categories {
            let active = state.category.as_deref() == Some(category.as_str());
            let variant = if active {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            };
            if button(ui, theme, focus, category, variant).activated {
                chosen_category = Some(Some(category.clone()));
            }
        }
    });
    if let Some(category) = chosen_category {
        state.category = category;
    }

    ui.add_space(6.0);
    search_field_reserved(
        ui,
        theme,
        focus,
        &mut state.query,
        texts.get("quick_billing_search"),
        0.0,
    );
    ui.add_space(8.0);

    let mut tapped = None;
    card(ui, theme, |ui| {
        // The dish tiles only need ~900 pt, so the card shrank to their width and stood narrower
        // than the cart below it. Filling the page keeps both cards on one edge.
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(texts.get("quick_billing_menu_title"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.add_space(6.0);
        let filtered: Vec<QuickDish> = state.filtered_dishes().into_iter().cloned().collect();
        if filtered.is_empty() {
            let reset_filter = !state.dishes.is_empty();
            let action = if reset_filter {
                texts.get("empty_reset_filter")
            } else {
                texts.get("quick_billing_menu_new")
            };
            if crate::components::empty_state_action(
                ui,
                theme,
                focus,
                texts.get("quick_billing_menu_no_dishes"),
                texts.get("quick_billing_menu_no_dishes_hint"),
                action,
            )
            .activated
            {
                if reset_filter {
                    state.query.clear();
                    state.category = None;
                } else {
                    state.start_new_dish();
                }
            }
            return;
        }
        let tile = if ui.available_width() < FORM_STACK_WIDTH {
            (ui.available_width() - 8.0).max(120.0)
        } else {
            168.0
        };
        let with_photos = filtered.iter().any(QuickDish::has_image);
        ui.horizontal_wrapped(|ui| {
            for dish in &filtered {
                // The bundled font has no emoji face: an emoji prefix drew a tofu box in front of
                // the name, and the letter fallback read as "EEspresso".
                let label = truncate(&dish.name, 20);
                let photo = if dish.has_image() {
                    dish.image_url
                        .as_deref()
                        .and_then(|url| crate::products::product_image_texture(ui.ctx(), url))
                } else {
                    None
                };
                ui.allocate_ui_with_layout(
                    Vec2::new(tile, if with_photos { 112.0 } else { 74.0 }),
                    Layout::top_down(Align::Center),
                    |ui| {
                        if let Some(texture) = &photo {
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(44.0), egui::Sense::hover());
                            crate::products::paint_product_image(
                                ui.painter(),
                                rect,
                                texture,
                                true,
                                10.0,
                                theme.palette.surface_muted,
                            );
                            ui.add_space(2.0);
                        } else if with_photos {
                            // Keep the name and price on one line across the row while one dish has
                            // a photo and the others still fall back to their emoji.
                            ui.allocate_exact_size(Vec2::splat(44.0), egui::Sense::hover());
                            ui.add_space(2.0);
                        }
                        if button(ui, theme, focus, &label, ButtonVariant::Secondary).activated {
                            tapped = Some(dish.id);
                        }
                        ui.label(RichText::new(money(dish.price)).strong());
                        if !dish.enabled {
                            badge(
                                ui,
                                theme,
                                texts.get("quick_billing_dish_disabled"),
                                Tone::Neutral,
                            );
                        }
                    },
                );
            }
        });
    });
    if let Some(id) = tapped {
        state.tap_dish(id);
    }

    ui.add_space(12.0);
    let mut pay = false;
    let mut clear = false;
    let mut change: Option<(usize, i64)> = None;
    let mut remove = None;
    card(ui, theme, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(texts.get("quick_billing_cart_title"))
                    .size(FONT_TITLE)
                    .strong(),
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new(format!(
                    "{} {}",
                    state.cart.len(),
                    texts.get("quick_billing_receipt_items")
                ))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
            );
        });
        ui.add_space(6.0);
        if state.cart.is_empty() {
            empty_state(
                ui,
                theme,
                texts.get("quick_billing_cart_empty"),
                texts.get("quick_billing_cart_empty_hint"),
            );
        }
        for (index, line) in state.cart.iter().enumerate() {
            // Quantity buttons, price and remove sit at the right edge of the row, so every cart
            // line lines up instead of stacking the controls after a name of any length.
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{}× {}", line.quantity, line.name)).strong());
                if !line.options.is_empty() {
                    ui.label(
                        RichText::new(line.options.join(", "))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                }
                if let Some(note) = &line.note {
                    ui.label(
                        RichText::new(format!("· {note}"))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("quick_billing_cart_remove"),
                        ButtonVariant::Ghost,
                    )
                    .activated
                    {
                        remove = Some(index);
                    }
                    ui.label(RichText::new(money(line.gross())).strong());
                    if button(ui, theme, focus, "+", ButtonVariant::Ghost).activated {
                        change = Some((index, 1));
                    }
                    if button(ui, theme, focus, "−", ButtonVariant::Ghost).activated {
                        change = Some((index, -1));
                    }
                });
            });
        }
        if !state.cart.is_empty() {
            ui.add_space(8.0);
            let (reduced, standard) = state.cart_tax_split();
            for (key, amount) in [
                ("quick_billing_cart_subtotal", state.cart_net()),
                ("quick_billing_cart_tax7", reduced),
                ("quick_billing_cart_tax19", standard),
            ] {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(texts.get(key))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                    ui.label(money(amount));
                });
            }
            ui.horizontal(|ui| {
                ui.label(RichText::new(texts.get("quick_billing_cart_total")).strong());
                ui.label(
                    RichText::new(money(state.cart_gross()))
                        .size(FONT_TITLE)
                        .strong(),
                );
            });
            ui.add_space(8.0);
        }
        ui.horizontal_wrapped(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("quick_billing_pay"),
                ButtonVariant::Primary,
            )
            .activated
            {
                pay = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("quick_billing_cart_clear"),
                ButtonVariant::Ghost,
            )
            .activated
            {
                clear = true;
            }
        });
    });
    if let Some((index, delta)) = change {
        state.change_quantity(index, delta);
    }
    if let Some(index) = remove {
        state.remove_line(index);
    }
    if clear {
        state.clear_cart();
    }
    if pay {
        state.open_payment();
    }
}

fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut short: String = text.chars().take(limit.saturating_sub(1)).collect();
    short.push('…');
    short
}

fn menu(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut QuickBillingState,
    store: &Store,
) {
    let mut create = false;
    let mut edit = None;
    let mut toggle = None;
    ui.horizontal_wrapped(|ui| {
        if button(
            ui,
            theme,
            focus,
            texts.get("quick_billing_menu_new"),
            ButtonVariant::Primary,
        )
        .activated
        {
            create = true;
        }
    });
    if create {
        state.start_new_dish();
    }
    ui.add_space(8.0);
    let dishes = state.dishes.clone();
    card(ui, theme, |ui| {
        if dishes.is_empty() {
            if crate::components::empty_state_action(
                ui,
                theme,
                focus,
                texts.get("quick_billing_menu_no_dishes"),
                texts.get("quick_billing_menu_no_dishes_hint"),
                texts.get("quick_billing_menu_new"),
            )
            .activated
            {
                state.start_new_dish();
            }
            return;
        }
        for dish in &dishes {
            let photo = if dish.has_image() {
                dish.image_url
                    .as_deref()
                    .and_then(|url| crate::products::product_image_texture(ui.ctx(), url))
            } else {
                None
            };
            ui.horizontal_wrapped(|ui| {
                if let Some(texture) = &photo {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), egui::Sense::hover());
                    crate::products::paint_product_image(
                        ui.painter(),
                        rect,
                        texture,
                        true,
                        8.0,
                        theme.palette.surface_muted,
                    );
                }
                ui.label(RichText::new(dish.name.clone()).strong());
                badge(
                    ui,
                    theme,
                    if dish.category.is_empty() {
                        texts.get("quick_billing_all_categories")
                    } else {
                        dish.category.as_str()
                    },
                    Tone::Accent,
                );
                ui.label(money(dish.price));
                ui.label(
                    RichText::new(format!(
                        "{} % · {} {}",
                        dish.tax_rate_bp as f64 / 100.0,
                        dish.stock,
                        texts.get("quick_billing_stock_unit")
                    ))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
                );
                if !dish.enabled {
                    badge(
                        ui,
                        theme,
                        texts.get("quick_billing_dish_disabled"),
                        Tone::Neutral,
                    );
                }
                let toggle_key = if dish.enabled {
                    "quick_billing_dish_disable"
                } else {
                    "quick_billing_dish_enable"
                };
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get(toggle_key),
                    ButtonVariant::Ghost,
                )
                .activated
                {
                    toggle = Some(dish.id);
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("quick_billing_menu_edit"),
                    ButtonVariant::Secondary,
                )
                .activated
                {
                    edit = Some(dish.id);
                }
            });
            if !dish.options.is_empty() {
                ui.label(
                    RichText::new(
                        dish.options
                            .iter()
                            .map(DishOption::label)
                            .collect::<Vec<_>>()
                            .join(" · "),
                    )
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
                );
            }
            ui.add_space(4.0);
        }
    });
    if let Some(id) = edit {
        state.start_edit_dish(id);
    }
    if let Some(id) = toggle {
        if let Some(mut dish) = state.dish(id).cloned() {
            dish.enabled = !dish.enabled;
            dish.updated_at = socdof_core::now_millis();
            if store.update_quick_dish(&dish).is_err() {
                state.error = Some("quick_billing_error_dish");
            } else {
                state.reload = true;
                let _ = state.refresh(store);
            }
        }
    }
}

fn receipts(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut QuickBillingState,
) {
    let mut open = None;
    let mut print_journal = false;
    let receipts = state.receipts.clone();
    // The journal fills the window and keeps its columns aligned: a wrapping row dropped the status
    // badge onto a second line whenever the number was longer, so the four rows looked ragged.
    let card_width = ui.available_width();
    card(ui, theme, |ui| {
        ui.set_min_width(card_width - 2.0 * CARD_PADDING);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(texts.get("quick_billing_receipts_title"))
                    .size(FONT_TITLE)
                    .strong(),
            );
            if !receipts.is_empty()
                && button(
                    ui,
                    theme,
                    focus,
                    texts.get("quick_billing_print_journal"),
                    ButtonVariant::Secondary,
                )
                .activated
            {
                print_journal = true;
            }
        });
        ui.add_space(6.0);
        if receipts.is_empty() {
            empty_state(
                ui,
                theme,
                texts.get("quick_billing_receipts_empty"),
                texts.get("quick_billing_receipts_empty_hint"),
            );
            return;
        }
        // Below 560 pt the four columns do not fit, so the narrow panel keeps the wrapping row.
        let wide = ui.available_width() >= 560.0;
        for receipt in &receipts {
            if !wide {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&receipt.number).strong().monospace());
                    badge(
                        ui,
                        theme,
                        texts.get(status_key(receipt.status)),
                        status_tone(receipt.status),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{} · {}",
                            format_time(receipt.created_at),
                            texts.get(payment_key(receipt.payment))
                        ))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                    );
                    ui.label(RichText::new(money(receipt.gross())).strong());
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("quick_billing_receipt_view"),
                        ButtonVariant::Secondary,
                    )
                    .activated
                    {
                        open = Some(receipt.id);
                    }
                });
                ui.add_space(4.0);
                continue;
            }
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(112.0, 20.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.label(RichText::new(&receipt.number).strong().monospace());
                    },
                );
                ui.allocate_ui_with_layout(
                    Vec2::new(72.0, 20.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        badge(
                            ui,
                            theme,
                            texts.get(status_key(receipt.status)),
                            status_tone(receipt.status),
                        );
                    },
                );
                ui.allocate_ui_with_layout(
                    Vec2::new(190.0, 20.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        // Long payment names ("Apple Pay/NFC") printed over the amount, so the
                        // column clips its own text instead of growing into the next one.
                        ui.add_sized(
                            [190.0, 18.0],
                            egui::Label::new(
                                RichText::new(format!(
                                    "{} · {}",
                                    format_time(receipt.created_at),
                                    texts.get(payment_key(receipt.payment))
                                ))
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                            )
                            .truncate(true),
                        );
                    },
                );
                ui.label(RichText::new(money(receipt.gross())).strong());
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("quick_billing_receipt_view"),
                    ButtonVariant::Secondary,
                )
                .activated
                {
                    open = Some(receipt.id);
                }
            });
            ui.add_space(4.0);
        }
    });
    if let Some(id) = open {
        state.open_receipt(id);
    }
    if print_journal {
        state.print.open_journal();
    }
}

fn stats(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &QuickBillingState, now: i64) {
    let day = state.day_summary(now);
    let total = state.total_summary();
    let kpis: Vec<(String, String)> = vec![
        (
            format!(
                "{} · {}",
                texts.get("quick_billing_stats_revenue"),
                texts.get("quick_billing_stats_today")
            ),
            money(day.gross),
        ),
        (
            format!(
                "{} · {}",
                texts.get("quick_billing_stats_receipts"),
                texts.get("quick_billing_stats_today")
            ),
            day.receipts.to_string(),
        ),
        (
            texts.get("quick_billing_stats_average").to_string(),
            money(day.average()),
        ),
        (
            texts.get("quick_billing_stats_items").to_string(),
            day.items.to_string(),
        ),
        (
            format!(
                "{} · {}",
                texts.get("quick_billing_stats_revenue"),
                texts.get("quick_billing_stats_all")
            ),
            money(total.gross),
        ),
        (
            texts.get("quick_billing_stats_receipts").to_string(),
            total.receipts.to_string(),
        ),
    ];
    // Six cards: three per row on a wide window, so no row ends in a wide empty gap.
    kpi_cards_columns(
        ui,
        theme,
        &kpis,
        if ui.available_width() >= 900.0 { 3 } else { 2 },
    );

    ui.add_space(12.0);
    card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new(texts.get("quick_billing_stats_payments"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.add_space(6.0);
        // The card's row spacing is meant for blocks, not for a plain list: the three methods sat
        // 50 px apart and read as separate paragraphs.
        let row_spacing = ui.spacing().item_spacing.y;
        ui.spacing_mut().item_spacing.y = 4.0;
        for method in PaymentMethod::ALL {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(texts.get(payment_key(method)))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.label(money(day.payment_total(method)));
            });
        }
        ui.spacing_mut().item_spacing.y = row_spacing;
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!(
                "{} {} · {} {}",
                texts.get("quick_billing_cart_tax7"),
                money(day.tax_reduced),
                texts.get("quick_billing_cart_tax19"),
                money(day.tax_standard)
            ))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
        );
    });

    ui.add_space(12.0);
    let dishes = state.day_dish_sales(now);
    card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new(texts.get("quick_billing_stats_top_dishes"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.add_space(6.0);
        if dishes.is_empty() {
            empty_state(
                ui,
                theme,
                texts.get("quick_billing_stats_empty"),
                texts.get("quick_billing_stats_empty_hint"),
            );
            return;
        }
        for sale in &dishes {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("• {}", sale.name)).strong());
                ui.label(
                    RichText::new(format!("{}×", sale.quantity))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.label(money(sale.revenue));
            });
        }
    });

    ui.add_space(12.0);
    let options = state.day_option_sales(now);
    card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new(texts.get("quick_billing_stats_top_options"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.add_space(6.0);
        if options.is_empty() {
            ui.label(
                RichText::new(texts.get("quick_billing_stats_empty"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            return;
        }
        for (label, count) in &options {
            ui.horizontal(|ui| {
                ui.label(label);
                ui.label(RichText::new(format!("{count}×")).strong());
            });
        }
    });
}

fn settings(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut QuickBillingState,
    store: &Store,
) {
    let mut save = false;
    card(ui, theme, |ui| {
        ui.label(
            RichText::new(texts.get("quick_billing_settings_title"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.settings.store_name,
            texts.get("quick_billing_settings_store"),
            texts.get("quick_billing_settings_store_hint"),
            None,
        );
        ui.add_space(4.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.settings.receipt_footer,
            texts.get("quick_billing_settings_footer"),
            texts.get("quick_billing_settings_footer_hint"),
            None,
        );
        ui.add_space(8.0);
        if button(
            ui,
            theme,
            focus,
            texts.get("quick_billing_settings_save"),
            ButtonVariant::Primary,
        )
        .activated
        {
            save = true;
        }
    });
    if save && state.save_settings(store).is_err() {
        state.error = Some("quick_billing_error_save");
    }
}

/// Keeps a dialog inside the viewport on phone widths.
///
/// A modal sizes itself to its content, and the dish form lays out three text fields per option
/// row. Without a maximum width the window grew past the 432 px phone panel.
fn fit_dialog(ui: &mut egui::Ui) {
    let width = ui.ctx().screen_rect().width() - 96.0;
    ui.set_max_width(width.max(240.0));
}

fn option_sheet(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut QuickBillingState,
) {
    let Some(dish) = state.option_dish.and_then(|id| state.dish(id)).cloned() else {
        return;
    };
    let title = texts.get("quick_billing_options_title");
    let mut open = true;
    let mut confirm = false;
    let mut cancel = false;
    let mut toggled: Option<DishOption> = None;
    let still_open = modal_foreground(ctx, theme, &mut open, title, 560.0, |ui| {
        fit_dialog(ui);
        let photo = if dish.has_image() {
            dish.image_url
                .as_deref()
                .and_then(|url| crate::products::product_image_texture(ui.ctx(), url))
        } else {
            None
        };
        ui.horizontal(|ui| {
            if let Some(texture) = &photo {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), egui::Sense::hover());
                crate::products::paint_product_image(
                    ui.painter(),
                    rect,
                    texture,
                    true,
                    10.0,
                    theme.palette.surface_muted,
                );
            }
            ui.label(
                RichText::new(format!(
                    "{} {}",
                    tile_glyph(&dish.emoji, &dish.name),
                    dish.name
                ))
                .strong(),
            );
        });
        ui.add_space(6.0);
        let mut groups: Vec<String> = Vec::new();
        for option in &dish.options {
            if !groups.contains(&option.group) {
                groups.push(option.group.clone());
            }
        }
        for group in groups {
            ui.label(
                RichText::new(&group)
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            ui.horizontal_wrapped(|ui| {
                for option in dish.options.iter().filter(|item| item.group == group) {
                    let active = state
                        .option_choices
                        .iter()
                        .any(|chosen| chosen.group == option.group && chosen.name == option.name);
                    let label = if option.extra_price.cents() > 0 {
                        format!("{} (+{})", option.name, money(option.extra_price))
                    } else {
                        option.name.clone()
                    };
                    if button(
                        ui,
                        theme,
                        focus,
                        &label,
                        if active {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        },
                    )
                    .activated
                    {
                        toggled = Some(option.clone());
                    }
                }
            });
        }
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.option_note,
            texts.get("quick_billing_options_note"),
            texts.get("quick_billing_options_note_hint"),
            None,
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("quick_billing_options_add"),
                ButtonVariant::Primary,
            )
            .activated
            {
                confirm = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("quick_billing_payment_cancel"),
                ButtonVariant::Ghost,
            )
            .activated
            {
                cancel = true;
            }
        });
        confirm || cancel
    });
    if let Some(option) = toggled {
        state.toggle_option(&option);
    }
    if confirm && !state.confirm_options_in_dialog() {
        crate::motion::cancel_dialog_close(ctx, title);
    }
    if !still_open {
        state.option_dish = None;
    }
}

fn payment_sheet(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut QuickBillingState,
    store: &Store,
    now: i64,
) {
    if !state.payment_open {
        return;
    }
    let total = state.cart_gross();
    let title = texts.get("quick_billing_payment_title");
    let mut open = true;
    let mut complete = false;
    let mut cancel = false;
    let mut method = state.payment;
    let still_open = modal_foreground(ctx, theme, &mut open, title, DIALOG_WIDTH_FORM, |ui| {
        fit_dialog(ui);
        ui.label(
            RichText::new(format!(
                "{}: {}",
                texts.get("quick_billing_cart_total"),
                money(total)
            ))
            .size(FONT_TITLE)
            .strong(),
        );
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for candidate in PaymentMethod::ALL {
                let variant = if candidate == method {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                };
                if button(ui, theme, focus, texts.get(payment_key(candidate)), variant).activated {
                    method = candidate;
                }
            }
        });
        state.payment = method;
        ui.add_space(6.0);
        if method == PaymentMethod::Cash {
            text_field(
                ui,
                theme,
                focus,
                &mut state.tendered,
                texts.get("quick_billing_payment_tendered"),
                "20,00",
                None,
            );
            ui.label(
                RichText::new(format!(
                    "{}: {}",
                    texts.get("quick_billing_payment_change"),
                    money(state.change_due())
                ))
                .strong(),
            );
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("quick_billing_payment_complete"),
                ButtonVariant::Primary,
            )
            .activated
            {
                complete = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("quick_billing_payment_cancel"),
                ButtonVariant::Ghost,
            )
            .activated
            {
                cancel = true;
            }
        });
        complete || cancel
    });
    if complete {
        match state.complete_sale_in_dialog(store, now) {
            Ok(true) => crate::motion::mark_dialog_confirm(ctx, title),
            _ => crate::motion::cancel_dialog_close(ctx, title),
        }
    }
    if !still_open {
        if crate::motion::take_dialog_confirm(ctx, title) {
            state.cart.clear();
            state.status = Some("quick_billing_sale_saved");
        }
        state.payment_open = false;
    }
}

fn dish_form_dialog(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut QuickBillingState,
    store: &Store,
    now: i64,
) {
    let Some(mut draft) = state.dish_form.clone() else {
        return;
    };
    let editing = state.editing.is_some();
    let title = if editing {
        texts.get("quick_billing_dish_edit_title")
    } else {
        texts.get("quick_billing_dish_new_title")
    };
    let mut open = true;
    let mut save = false;
    let mut delete = false;
    let mut cancel = false;
    let mut add_option = false;
    let mut choose_image = false;
    let mut remove_image = false;
    let mut remove_option = None;
    let mut tax_choice = TAX_RATES
        .iter()
        .position(|rate| {
            Money::parse_scaled_decimal(rate, 2)
                == Money::parse_scaled_decimal(draft.tax_rate.trim(), 2)
        })
        .unwrap_or(0);

    let still_open = modal_foreground(ctx, theme, &mut open, title, 700.0, |ui| {
        fit_dialog(ui);
        text_field(
            ui,
            theme,
            focus,
            &mut draft.name,
            texts.get("quick_billing_dish_name"),
            texts.get("quick_billing_dish_name_hint"),
            None,
        );
        text_field(
            ui,
            theme,
            focus,
            &mut draft.category,
            texts.get("quick_billing_dish_category"),
            texts.get("quick_billing_dish_category_hint"),
            None,
        );
        if ui.available_width() < FORM_STACK_WIDTH {
            text_field(
                ui,
                theme,
                focus,
                &mut draft.price,
                texts.get("quick_billing_dish_price"),
                texts.get("quick_billing_dish_price_hint"),
                None,
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(texts.get("quick_billing_dish_tax"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            let labels: Vec<&str> = TAX_RATES.to_vec();
            if select(
                ui,
                theme,
                focus,
                &mut state.category_popup,
                "quick-billing-tax",
                &mut tax_choice,
                &labels,
            ) {
                draft.tax_rate = TAX_RATES[tax_choice.min(TAX_RATES.len() - 1)].to_string();
            }
        } else {
            ui.horizontal(|ui| {
                // A fixed block for the price: `text_field` fills its width, so it used to take
                // the whole row and squeeze the tax select.
                ui.allocate_ui_with_layout(
                    Vec2::new(150.0, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(150.0);
                        text_field(
                            ui,
                            theme,
                            focus,
                            &mut draft.price,
                            texts.get("quick_billing_dish_price"),
                            texts.get("quick_billing_dish_price_hint"),
                            None,
                        );
                    },
                );
                ui.label(
                    RichText::new(texts.get("quick_billing_dish_tax"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                let labels: Vec<&str> = TAX_RATES.to_vec();
                if select(
                    ui,
                    theme,
                    focus,
                    &mut state.category_popup,
                    "quick-billing-tax",
                    &mut tax_choice,
                    &labels,
                ) {
                    draft.tax_rate = TAX_RATES[tax_choice.min(TAX_RATES.len() - 1)].to_string();
                }
            });
        }
        text_field(
            ui,
            theme,
            focus,
            &mut draft.description,
            texts.get("quick_billing_dish_description"),
            texts.get("quick_billing_dish_description_hint"),
            None,
        );
        let has_picture = !draft.image_url.trim().is_empty();
        let picture = if has_picture {
            crate::products::product_image_texture(ui.ctx(), &draft.image_url)
        } else {
            None
        };
        let fallback_glyph = tile_glyph(&draft.emoji, &draft.name);
        ui.label(
            RichText::new(texts.get("quick_billing_dish_photo"))
                .size(FONT_SMALL)
                .strong(),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(64.0, 64.0), egui::Sense::hover());
            if let Some(texture) = &picture {
                crate::products::paint_product_image(
                    ui.painter(),
                    rect,
                    texture,
                    false,
                    12.0,
                    theme.palette.surface_muted,
                );
            } else {
                ui.painter().rect_filled(
                    rect,
                    egui::Rounding::same(12.0),
                    theme.palette.surface_muted,
                );
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    &fallback_glyph,
                    egui::FontId::proportional(24.0),
                    theme.palette.text,
                );
            }
            ui.vertical(|ui| {
                ui.horizontal_wrapped(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("quick_billing_dish_photo_choose"),
                        ButtonVariant::Secondary,
                    )
                    .activated
                    {
                        choose_image = true;
                    }
                    if has_picture
                        && button(
                            ui,
                            theme,
                            focus,
                            texts.get("quick_billing_dish_photo_remove"),
                            ButtonVariant::Ghost,
                        )
                        .activated
                    {
                        remove_image = true;
                    }
                });
                ui.label(
                    RichText::new(texts.get("quick_billing_dish_photo_hint"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            });
        });
        ui.add_space(8.0);
        ui.columns(2, |columns| {
            text_field(
                &mut columns[0],
                theme,
                focus,
                &mut draft.emoji,
                texts.get("quick_billing_dish_emoji"),
                "🍽️",
                None,
            );
            text_field(
                &mut columns[1],
                theme,
                focus,
                &mut draft.sku,
                texts.get("quick_billing_dish_sku"),
                "DISH-1",
                None,
            );
        });
        text_field(
            ui,
            theme,
            focus,
            &mut draft.stock,
            texts.get("quick_billing_dish_stock"),
            "0",
            None,
        );
        if switch(
            ui,
            theme,
            focus,
            &mut draft.enabled,
            texts.get("quick_billing_dish_enabled"),
        )
        .activated
        {
            // The switch already wrote the draft value.
        }

        ui.add_space(8.0);
        ui.label(
            RichText::new(texts.get("quick_billing_dish_options"))
                .size(FONT_SMALL)
                .strong()
                .color(theme.palette.text_muted),
        );
        for (index, option) in draft.options.iter_mut().enumerate() {
            ui.horizontal_wrapped(|ui| {
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut option.group,
                    texts.get("quick_billing_dish_option_group"),
                    "Beilage",
                    None,
                );
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut option.name,
                    texts.get("quick_billing_dish_option_name"),
                    "Pommes",
                    None,
                );
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut option.extra,
                    texts.get("quick_billing_dish_option_price"),
                    "0,00",
                    None,
                );
                switch(
                    ui,
                    theme,
                    focus,
                    &mut option.default,
                    texts.get("quick_billing_dish_option_default"),
                );
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("quick_billing_dish_option_remove"),
                    ButtonVariant::Ghost,
                )
                .activated
                {
                    remove_option = Some(index);
                }
            });
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("quick_billing_dish_option_add"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            add_option = true;
        }

        ui.add_space(10.0);
        if let Some(key) = state.error {
            ui.label(
                RichText::new(texts.get(key))
                    .size(FONT_SMALL)
                    .color(theme.palette.danger),
            );
        }
        ui.horizontal_wrapped(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("quick_billing_dish_save"),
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
                texts.get("quick_billing_dish_cancel"),
                ButtonVariant::Ghost,
            )
            .activated
            {
                cancel = true;
            }
            if editing
                && button(
                    ui,
                    theme,
                    focus,
                    texts.get("quick_billing_menu_delete"),
                    ButtonVariant::Danger,
                )
                .activated
            {
                delete = true;
            }
        });
        save || cancel
    });
    if remove_image {
        draft.image_url.clear();
        if matches!(
            state.error,
            Some("products_image_too_large" | "products_image_invalid")
        ) {
            state.error = None;
        }
    }
    if choose_image {
        if let Some(bytes) = choose_dish_photo() {
            if bytes.len() > socdof_core::domain::product::MAX_IMAGE_BYTES {
                state.error = Some("products_image_too_large");
            } else {
                match socdof_core::settings_service::encode_image_data_url(&bytes) {
                    Ok(data_url) => {
                        draft.image_url = data_url;
                        state.error = None;
                    }
                    Err(_) => state.error = Some("products_image_invalid"),
                }
            }
        }
    }
    if add_option {
        draft.options.push(DishOptionDraft {
            group: "Beilage".to_string(),
            name: String::new(),
            extra: "0.00".to_string(),
            default: false,
        });
    }
    if let Some(index) = remove_option {
        if index < draft.options.len() {
            draft.options.remove(index);
        }
    }
    if save {
        state.dish_form = Some(draft.clone());
        match state.save_dish_in_dialog(store, now) {
            Ok(true) => {}
            _ => crate::motion::cancel_dialog_close(ctx, title),
        }
    }
    if delete {
        state.confirm_delete = true;
    }
    if !still_open {
        state.dish_form = None;
        state.editing = None;
    } else if !save {
        state.dish_form = Some(draft);
    }

    if state.confirm_delete {
        let confirm_title = texts.get("quick_billing_menu_delete_title");
        let mut confirm_open = true;
        let mut confirmed = false;
        let mut cancel_confirm = false;
        let still_confirm = modal_foreground(
            ctx,
            theme,
            &mut confirm_open,
            confirm_title,
            DIALOG_WIDTH_CONFIRM,
            |ui| {
                fit_dialog(ui);
                ui.label(texts.get("quick_billing_menu_delete_body"));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("quick_billing_menu_delete_confirm"),
                        ButtonVariant::Danger,
                    )
                    .activated
                    {
                        confirmed = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("quick_billing_payment_cancel"),
                        ButtonVariant::Ghost,
                    )
                    .activated
                    {
                        cancel_confirm = true;
                    }
                });
                confirmed || cancel_confirm
            },
        );
        if confirmed {
            crate::motion::mark_dialog_confirm(ctx, confirm_title);
        }
        if !still_confirm {
            if crate::motion::take_dialog_confirm(ctx, confirm_title) {
                let _ = state.delete_dish(store);
            } else {
                state.confirm_delete = false;
            }
        }
    }
}

/// Opens the native file picker for a dish photo; only hosts with dialogs can pick a file.
#[cfg(feature = "dialogs")]
fn choose_dish_photo() -> Option<Vec<u8>> {
    let path = rfd::FileDialog::new()
        .add_filter(
            "Images",
            &["png", "jpg", "jpeg", "gif", "webp", "bmp", "ico"],
        )
        .pick_file()?;
    std::fs::read(path).ok()
}

/// Without the dialog feature the picker stays inert; tests call `set_dish_image_bytes`.
#[cfg(not(feature = "dialogs"))]
fn choose_dish_photo() -> Option<Vec<u8>> {
    None
}

fn receipt_dialog(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut QuickBillingState,
    store: &Store,
    now: i64,
) {
    let Some(receipt) = state.receipt_open.and_then(|id| state.receipt(id)).cloned() else {
        return;
    };
    let title = texts.get("quick_billing_receipt_view");
    let mut open = true;
    let mut storno = false;
    let mut print_receipt = false;
    let mut mail_receipt = false;
    let mut cancel = false;
    let still_open = modal_foreground(ctx, theme, &mut open, title, 620.0, |ui| {
        fit_dialog(ui);
        ui.label(
            RichText::new(&state.settings.store_name)
                .size(FONT_TITLE)
                .strong(),
        );
        ui.label(
            RichText::new(format!(
                "{} · {} · {}",
                receipt.number,
                crate::reports::format_date(receipt.created_at),
                format_time(receipt.created_at)
            ))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
        );
        ui.add_space(6.0);
        badge(
            ui,
            theme,
            texts.get(status_key(receipt.status)),
            status_tone(receipt.status),
        );
        ui.add_space(6.0);
        for line in &receipt.lines {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("{}× {}", line.quantity, line.name)).strong());
                ui.label(money(line.gross()));
            });
            if !line.options.is_empty() {
                ui.label(
                    RichText::new(line.options.join(", "))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            }
            if let Some(note) = &line.note {
                ui.label(
                    RichText::new(note)
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            }
        }
        ui.add_space(6.0);
        for (key, amount) in [
            ("quick_billing_receipt_net", receipt.net()),
            ("quick_billing_receipt_tax", receipt.tax()),
            ("quick_billing_receipt_gross", receipt.gross()),
            ("quick_billing_receipt_tendered", receipt.tendered),
            ("quick_billing_receipt_change", receipt.change),
        ] {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(texts.get(key))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.label(money(amount));
            });
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!(
                "{} · {}",
                texts.get(payment_key(receipt.payment)),
                texts.get("quick_billing_receipt_tse")
            ))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
        );
        ui.label(
            RichText::new(&receipt.tse_signature)
                .monospace()
                .size(FONT_SMALL),
        );
        if !state.settings.receipt_footer.trim().is_empty() {
            ui.add_space(6.0);
            ui.label(
                RichText::new(&state.settings.receipt_footer)
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
        }
        if receipt.status == ReceiptStatus::Completed {
            ui.add_space(10.0);
            if button(
                ui,
                theme,
                focus,
                texts.get("quick_billing_receipt_storno"),
                ButtonVariant::Danger,
            )
            .activated
            {
                storno = true;
                state.confirm_storno = true;
            }
        }
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("quick_billing_print_receipt"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                print_receipt = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("quick_billing_mail"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                mail_receipt = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("quick_billing_receipt_close"),
                ButtonVariant::Ghost,
            )
            .activated
            {
                cancel = true;
            }
        });
        cancel
    });
    if print_receipt {
        state.print.open_receipt(&receipt);
    }
    if mail_receipt {
        state.print.open_email(&receipt, &state.settings, texts);
    }
    if !still_open {
        state.receipt_open = None;
        state.confirm_storno = false;
    }

    if state.confirm_storno {
        let storno_title = texts.get("quick_billing_receipt_storno_title");
        let mut confirm_open = true;
        let mut confirmed = false;
        let mut cancel_confirm = false;
        let next = state.next_storno(now);
        let still_confirm = modal_foreground(
            ctx,
            theme,
            &mut confirm_open,
            storno_title,
            DIALOG_WIDTH_CONFIRM,
            |ui| {
                fit_dialog(ui);
                ui.label(texts.get("quick_billing_receipt_storno_body"));
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "{} {}",
                        texts.get("quick_billing_status_storno"),
                        next
                    ))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("quick_billing_receipt_storno_confirm"),
                        ButtonVariant::Danger,
                    )
                    .activated
                    {
                        confirmed = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("quick_billing_payment_cancel"),
                        ButtonVariant::Ghost,
                    )
                    .activated
                    {
                        cancel_confirm = true;
                    }
                });
                confirmed || cancel_confirm
            },
        );
        if confirmed {
            crate::motion::mark_dialog_confirm(ctx, storno_title);
        }
        if !still_confirm {
            if crate::motion::take_dialog_confirm(ctx, storno_title) {
                let _ = state.cancel_receipt(store, now);
            } else {
                state.confirm_storno = false;
            }
        }
    }
    let _ = storno;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::UiTexts;
    use socdof_core::domain::settings::{CompanyProfile, Language};

    const NOW: i64 = 1_795_780_800_000;

    fn state_with_dishes() -> (Store, QuickBillingState, QuickDish, QuickDish) {
        let store = Store::open_in_memory().expect("store");
        let texts = UiTexts::embedded(Language::De).expect("texts");
        seed_quick_billing(&store, &texts).expect("seed");
        let mut state = QuickBillingState::new();
        state.refresh(&store).expect("refresh");
        let schnitzel = state
            .dishes
            .iter()
            .find(|dish| !dish.options.is_empty())
            .cloned()
            .expect("schnitzel");
        let lemonade = state
            .dishes
            .iter()
            .find(|dish| dish.sku == "DRINK-LIMO")
            .cloned()
            .expect("lemonade");
        (store, state, schnitzel, lemonade)
    }

    #[test]
    fn two_payment_methods_and_a_storno_reach_sqlite_journal_and_statistics() {
        let (store, mut state, schnitzel, lemonade) = state_with_dishes();
        let stock_before = state.dish(schnitzel.id).unwrap().stock;

        // Cash sale with a side and a note.
        state.tap_dish(schnitzel.id);
        state.option_note = "Ohne Zitrone".to_string();
        state.confirm_options();
        assert_eq!(state.cart.len(), 1);
        assert_eq!(state.cart[0].options.len(), 1);
        assert_eq!(state.cart_gross(), Money::from_cents(1_850));
        state.open_payment();
        state.tendered = "20,00".to_string();
        assert_eq!(state.change_due(), Money::from_cents(150));
        state.complete_sale(&store, NOW).expect("cash sale");
        assert!(state.cart.is_empty());
        assert_eq!(state.status, Some("quick_billing_sale_saved"));

        // Card sale of a drink at the reduced rate.
        state.tap_dish(lemonade.id);
        state.open_payment();
        state.payment = PaymentMethod::Card;
        state.complete_sale(&store, NOW + 1_000).expect("card sale");

        let stored = store.list_quick_receipts().expect("journal");
        assert_eq!(stored.len(), 2);
        assert_eq!(stored[0].number, "BON-2026-0002");
        assert_eq!(stored[0].payment, PaymentMethod::Card);
        assert_eq!(stored[1].number, "BON-2026-0001");
        assert_eq!(stored[1].payment, PaymentMethod::Cash);
        assert_eq!(stored[1].change, Money::from_cents(150));
        assert_eq!(stored[1].lines[0].note.as_deref(), Some("Ohne Zitrone"));
        assert!(!stored[1].tse_signature.is_empty());
        assert_eq!(
            store.find_quick_dish(schnitzel.id).unwrap().unwrap().stock,
            stock_before - 1
        );

        let summary = state.total_summary();
        assert_eq!(summary.receipts, 2);
        assert_eq!(summary.gross, Money::from_cents(2_300));
        assert_eq!(summary.cash, Money::from_cents(1_850));
        assert_eq!(summary.card, Money::from_cents(450));

        // Cancel the cash sale: the original stays, a storno booking is added, stock returns.
        let cash_id = stored[1].id;
        state.open_receipt(cash_id);
        state.cancel_receipt(&store, NOW + 2_000).expect("storno");
        assert_eq!(state.status, Some("quick_billing_storno_saved"));
        assert!(state.receipt_open.is_none());

        let journal = state.receipts.clone();
        assert_eq!(journal.len(), 3);
        let storno = journal
            .iter()
            .find(|receipt| receipt.storno_of == Some(cash_id))
            .expect("storno booking");
        assert_eq!(storno.status, ReceiptStatus::Storno);
        assert_eq!(storno.number, "STO-2026-0001");
        assert_eq!(storno.gross(), Money::from_cents(-1_850));
        assert_eq!(
            journal
                .iter()
                .find(|receipt| receipt.id == cash_id)
                .unwrap()
                .status,
            ReceiptStatus::Cancelled
        );
        assert_eq!(
            store.find_quick_dish(schnitzel.id).unwrap().unwrap().stock,
            stock_before
        );

        let after = state.total_summary();
        assert_eq!(after.receipts, 1);
        assert_eq!(after.gross, Money::from_cents(450));
        assert_eq!(after.cash, Money::ZERO);
        assert_eq!(state.day_summary(NOW).gross, Money::from_cents(450));
        let sold = state.day_dish_sales(NOW);
        assert_eq!(sold.len(), 1);
        assert_eq!(sold[0].name, lemonade.name);
    }

    #[test]
    fn cash_below_total_is_rejected_and_writes_nothing() {
        let (store, mut state, schnitzel, _drink) = state_with_dishes();
        state.tap_dish(schnitzel.id);
        state.confirm_options();
        state.open_payment();
        state.tendered = "10,00".to_string();
        state.complete_sale(&store, NOW).expect("handled");
        assert_eq!(state.error, Some("quick_billing_error_tender"));
        assert!(state.payment_open);
        assert_eq!(state.cart.len(), 1);
        assert_eq!(store.quick_receipt_count().expect("count"), 0);
    }

    #[test]
    fn option_sheet_merges_equal_lines_and_keeps_one_option_per_group() {
        let (_store, mut state, schnitzel, _drink) = state_with_dishes();
        let fries = schnitzel
            .options
            .iter()
            .find(|option| option.extra_price.cents() > 0)
            .cloned()
            .expect("fries");
        state.tap_dish(schnitzel.id);
        // Default selection is the free side; choosing fries replaces it inside the group.
        state.toggle_option(&fries);
        state.confirm_options();
        assert_eq!(state.cart.len(), 1);
        assert_eq!(
            state.cart[0].options,
            vec!["Beilage: Pommes frites".to_string()]
        );
        assert_eq!(state.cart[0].unit_price, Money::from_cents(2_000));

        state.tap_dish(schnitzel.id);
        state.toggle_option(&fries);
        state.confirm_options();
        assert_eq!(state.cart.len(), 1, "equal lines must merge");
        assert_eq!(state.cart[0].quantity, 2);
        state.change_quantity(0, -1);
        state.change_quantity(0, -1);
        assert!(state.cart.is_empty());
    }

    #[test]
    fn dish_form_validates_and_stores_new_and_edited_dishes() {
        let (store, mut state, _schnitzel, _drink) = state_with_dishes();
        let before = store.quick_dish_count().expect("count");

        state.start_new_dish();
        state.save_dish(&store, NOW).expect("validation");
        assert_eq!(state.error, Some("quick_billing_error_dish_name"));
        assert_eq!(store.quick_dish_count().expect("count"), before);

        let mut draft = state.dish_form.clone().expect("form");
        draft.name = "Flammkuchen".to_string();
        draft.category = "Hauptgerichte".to_string();
        draft.price = "12,90".to_string();
        draft.stock = "12".to_string();
        draft.options.push(DishOptionDraft {
            group: "Beilage".to_string(),
            name: "Salat".to_string(),
            extra: "1,50".to_string(),
            default: true,
        });
        state.dish_form = Some(draft);
        state.save_dish(&store, NOW).expect("save");
        assert_eq!(store.quick_dish_count().expect("count"), before + 1);
        let stored = store
            .list_quick_dishes()
            .expect("dishes")
            .into_iter()
            .find(|dish| dish.name == "Flammkuchen")
            .expect("dish");
        assert_eq!(stored.price, Money::from_cents(1_290));
        assert_eq!(stored.options[0].extra_price, Money::from_cents(150));

        state.start_edit_dish(stored.id);
        let mut draft = state.dish_form.clone().expect("form");
        draft.price = "13,50".to_string();
        state.dish_form = Some(draft);
        state.save_dish(&store, NOW + 1).expect("update");
        assert_eq!(
            store.find_quick_dish(stored.id).unwrap().unwrap().price,
            Money::from_cents(1_350)
        );

        state.start_edit_dish(stored.id);
        state.delete_dish(&store).expect("delete");
        assert_eq!(store.quick_dish_count().expect("count"), before);
    }

    #[test]
    fn search_category_and_settings_persist() {
        let (store, mut state, _schnitzel, _drink) = state_with_dishes();
        state.query = "limo".to_string();
        let hits = state.filtered_dishes();
        assert_eq!(hits.len(), 1);
        assert!(hits[0].name.contains("Limonade"));

        state.query.clear();
        let category = state.categories().into_iter().next().expect("category");
        state.category = Some(category.clone());
        assert!(state
            .filtered_dishes()
            .iter()
            .all(|dish| dish.category == category));

        state.settings.store_name = "Bar 7".to_string();
        state.settings.receipt_footer = "Bis bald!".to_string();
        state.save_settings(&store).expect("settings");
        let reloaded = Store::open_in_memory();
        assert!(reloaded.is_ok());
        assert_eq!(
            state.settings,
            QuickBillingSettings {
                store_name: "Bar 7".to_string(),
                receipt_footer: "Bis bald!".to_string(),
            }
        );
    }

    #[test]
    fn disabled_dishes_cannot_be_sold_and_empty_cart_cannot_pay() {
        let (store, mut state, schnitzel, _drink) = state_with_dishes();
        let mut dish = schnitzel.clone();
        dish.enabled = false;
        store.update_quick_dish(&dish).expect("disable");
        state.reload = true;
        state.refresh(&store).expect("refresh");
        state.tap_dish(schnitzel.id);
        assert_eq!(state.error, Some("quick_billing_error_disabled"));
        assert!(state.cart.is_empty());

        state.open_payment();
        assert_eq!(state.error, Some("quick_billing_error_empty"));
        assert!(!state.payment_open);
    }

    fn sample_png() -> Vec<u8> {
        let mut bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut bytes, 2, 2);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().expect("header");
            writer
                .write_image_data(&[
                    255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
                ])
                .expect("pixels");
        }
        bytes
    }

    #[test]
    fn dish_photo_is_encoded_stored_and_cleared() {
        let (store, mut state, schnitzel, _drink) = state_with_dishes();
        state.start_edit_dish(schnitzel.id);
        assert!(state.set_dish_image_bytes(&sample_png()));
        assert!(state
            .dish_form
            .as_ref()
            .unwrap()
            .image_url
            .starts_with("data:image/png;base64,"));
        state.save_dish(&store, NOW + 1).expect("save");
        let stored = store.find_quick_dish(schnitzel.id).unwrap().unwrap();
        assert!(stored.has_image());

        state.start_edit_dish(schnitzel.id);
        state.clear_dish_image();
        state.save_dish(&store, NOW + 2).expect("save");
        assert!(!store
            .find_quick_dish(schnitzel.id)
            .unwrap()
            .unwrap()
            .has_image());

        state.start_edit_dish(schnitzel.id);
        assert!(!state.set_dish_image_bytes(b"kein Bild"));
        assert_eq!(state.error, Some("products_image_invalid"));
    }

    #[test]
    fn receipt_sheet_journal_and_mail_draft_carry_the_receipt() {
        let (store, mut state, schnitzel, _drink) = state_with_dishes();
        state.tap_dish(schnitzel.id);
        state.confirm_options();
        state.open_payment();
        state.complete_sale(&store, NOW).expect("sale");
        let receipt = state.receipts[0].clone();
        let texts = UiTexts::embedded(Language::De).expect("texts");
        let settings = state.settings.clone();
        let company = CompanyProfile::default();

        let pdf = crate::quick_billing_print::receipt_pdf(&texts, &settings, &company, &receipt);
        assert!(pdf.starts_with(b"%PDF"));
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains(&receipt.number));
        assert!(text.contains(&receipt.tse_signature));
        assert!(text.contains(&schnitzel.name));

        let journal = crate::quick_billing_print::journal_pdf(&texts, &settings, &state.receipts);
        assert!(journal.starts_with(b"%PDF"));
        let journal_text = String::from_utf8_lossy(&journal);
        assert!(journal_text.contains(&receipt.number));
        assert!(journal_text.contains("Bon-Journal"));

        let body = crate::quick_billing_print::mail_body(&receipt, &settings, &texts);
        assert!(body.contains(&receipt.number));
        assert!(body.contains(&receipt.tse_signature));

        let mut print = crate::quick_billing_print::QuickBillingPrint::default();
        print.open_receipt(&receipt);
        assert!(print.path.contains(&receipt.number));
        assert_eq!(
            print.kind,
            Some(crate::quick_billing_print::PrintKind::Receipt(receipt.id))
        );
        print.open_email(&receipt, &settings, &texts);
        assert!(print.subject.contains(&receipt.number));
        assert!(print.body.contains(&receipt.number));
        print.open_journal();
        assert_eq!(
            print.kind,
            Some(crate::quick_billing_print::PrintKind::Journal)
        );
    }
}
