//! Products module screen: catalogue, stock levels and reordering.
//!
//! The screen works on the core store: list and search through
//! [`Store::list_products`]/[`Store::search_products`], writes through [`Store::insert_product`],
//! [`Store::update_product`] and [`Store::delete_product`], and books stock through
//! [`Store::adjust_stock`], which writes the movement history and the new level in one transaction.
//! Validation stays in the domain; the screen maps the returned codes to catalogue keys.
//!
//! Views are list, detail and form. Detail adds the stock booking, the form never edits the stock
//! level directly so every change keeps a movement. Every control registers in the shared
//! [`FocusState`], every visible string comes from the catalogue and all painting uses the tokens.

use egui::{Context, RichText};
use socdof_core::domain::contact::ContactType;
use socdof_core::domain::invoice::InvoiceStatus;
use socdof_core::domain::label::{LabelFormat, ProductLabel};
use socdof_core::domain::product::Product;
use socdof_core::domain::reorder::{self, ReorderPlan, Threshold};
use socdof_core::domain::stock::{StockMove, StockMoveKind};
use socdof_core::money::Money;
use socdof_core::store::Store;
use uuid::Uuid;

use crate::components::{
    badge, button, card, empty_state, modal, search_field_reserved, ButtonVariant, Tone,
};
use crate::controls::{select, switch, text_field, PopupState};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::icons::Icon;
use crate::theme::Theme;
use crate::tokens::{FONT_SMALL, FONT_TITLE};

/// Fixed timestamp of the sample products, shared with the other module fixtures.
pub const SAMPLE_NOW_MS: i64 = crate::dashboard::SAMPLE_NOW_MS;

/// View currently shown by the products screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ProductsView {
    /// Searchable list of all products.
    #[default]
    List,
    /// Detail of the selected product with the stock booking.
    Detail,
    /// Create or edit form.
    Form,
    /// Double-entry movement journal and location filters.
    Journal,
}

impl ProductsView {
    /// Catalogue key of the view title.
    pub fn title_key(self) -> &'static str {
        match self {
            ProductsView::List => "products_title",
            ProductsView::Detail => "products_detail_title",
            ProductsView::Form => "products_form_title",
            ProductsView::Journal => "stock_journal_title",
        }
    }
}

/// Filter chip of the product list.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ProductsFilter {
    /// Every loaded product.
    #[default]
    All,
    /// Products of one stored category; the empty string groups the uncategorised ones.
    Category(String),
    /// Products at or below their reorder level.
    LowStock,
}

/// Editable values of one product. Stock is deliberately not part of the draft.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductDraft {
    /// Display name.
    pub name: String,
    /// SKU / article number.
    pub sku: String,
    /// Category.
    pub category: String,
    /// Unit of measure.
    pub unit: String,
    /// Net sales price as entered.
    pub price: String,
    /// Net cost price as entered.
    pub cost_price: String,
    /// Tax rate in percent as entered.
    pub tax_rate: String,
    /// Reorder level.
    pub reorder_level: String,
    /// Target stock for replenishment.
    pub target_stock: String,
    /// Whether the product is active.
    pub active: bool,
    /// Whether it is excluded from reorder suggestions.
    pub exclude_from_reorder: bool,
    /// Barcode / EAN.
    pub barcode: String,
    /// Amazon ASIN.
    pub asin: String,
    /// Supplier or shop link.
    pub web_link: String,
    /// Shop the link points to.
    pub source_domain: String,
    /// Free-form description.
    pub description: String,
    /// Uploaded product picture as an image data URL; empty uses the emoji preview.
    pub image_url: String,
}

impl Default for ProductDraft {
    fn default() -> Self {
        Self {
            name: String::new(),
            sku: String::new(),
            category: String::new(),
            unit: "Stk".to_string(),
            price: String::new(),
            cost_price: String::new(),
            tax_rate: "19".to_string(),
            reorder_level: "0".to_string(),
            target_stock: "0".to_string(),
            active: true,
            exclude_from_reorder: false,
            barcode: String::new(),
            asin: String::new(),
            web_link: String::new(),
            source_domain: String::new(),
            description: String::new(),
            image_url: String::new(),
        }
    }
}

impl ProductDraft {
    /// Fills the draft from a stored product.
    pub fn from_product(product: &Product) -> Self {
        Self {
            name: product.name.clone(),
            sku: product.sku.clone(),
            category: product.category.clone(),
            unit: product.unit.clone(),
            price: product.price.to_decimal_string(),
            cost_price: product.cost_price.to_decimal_string(),
            tax_rate: format!("{}", product.tax_rate_bp as f64 / 100.0),
            reorder_level: product.reorder_level.to_string(),
            target_stock: product.target_stock.to_string(),
            active: product.active,
            exclude_from_reorder: product.exclude_from_reorder,
            barcode: product.barcode.clone().unwrap_or_default(),
            asin: product.asin.clone().unwrap_or_default(),
            web_link: product.web_link.clone().unwrap_or_default(),
            source_domain: product.source_domain.clone().unwrap_or_default(),
            description: product.description.clone().unwrap_or_default(),
            image_url: product.image_url.clone().unwrap_or_default(),
        }
    }

    /// Builds the product to store; `base` keeps id, stock and creation time when editing.
    pub fn to_product(&self, base: Option<&Product>, now: i64) -> Result<Product, &'static str> {
        let price = Money::parse(&self.price).ok_or("products_error_price")?;
        let cost_price = if self.cost_price.trim().is_empty() {
            Money::ZERO
        } else {
            Money::parse(&self.cost_price).ok_or("products_error_price")?
        };
        let tax_rate_bp = parse_percent_bp(&self.tax_rate).ok_or("products_error_tax")?;
        let reorder_level = parse_count(&self.reorder_level).ok_or("products_error_number")?;
        let target_stock = parse_count(&self.target_stock).ok_or("products_error_number")?;

        let mut product = match base {
            Some(product) => product.clone(),
            None => Product::new(self.name.trim(), now),
        };

        product.name = self.name.trim().to_string();
        product.sku = self.sku.trim().to_string();
        product.category = self.category.trim().to_string();
        product.unit = self.unit.trim().to_string();
        product.price = price;
        product.cost_price = cost_price;
        product.tax_rate_bp = tax_rate_bp;
        product.reorder_level = reorder_level;
        product.target_stock = target_stock;
        product.active = self.active;
        product.exclude_from_reorder = self.exclude_from_reorder;
        product.barcode = optional(&self.barcode);
        product.asin = optional(&self.asin);
        product.web_link = optional(&self.web_link);
        product.source_domain = optional(&self.source_domain);
        product.description = optional(&self.description);
        product.image_url = optional(&self.image_url);
        product.updated_at = now;

        Ok(product)
    }
}

fn parse_percent_bp(input: &str) -> Option<i64> {
    let basis_points = Money::parse_scaled_decimal(input, 2)?;
    (0..=10_000).contains(&basis_points).then_some(basis_points)
}

fn parse_count(input: &str) -> Option<i64> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Some(0);
    }
    trimmed.parse::<i64>().ok().filter(|value| *value >= 0)
}

fn optional(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// State of the products screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductsState {
    /// Search text; empty lists every product.
    pub query: String,
    /// Category or stock filter of the list.
    pub filter: ProductsFilter,
    /// Link entered for the import in the form.
    pub link_input: String,
    /// Catalogue key of the result of the last link import.
    pub link_note: Option<&'static str>,
    /// Products matching the last loaded query.
    pub products: Vec<Product>,
    /// Units handed to customers per product, summed over the completed counter sales.
    pub sold: std::collections::HashMap<Uuid, i64>,
    /// Number of counter sales the allocation figures were computed from.
    loaded_orders: Option<i64>,
    /// Currency symbol of the company profile, for every amount of the module.
    pub currency_symbol: String,
    /// Selected product, shown by the detail view.
    pub selected: Option<Uuid>,
    /// Current view.
    pub view: ProductsView,
    /// Editable values of the form.
    pub draft: ProductDraft,
    /// Quantity entered for the next stock booking.
    pub stock_amount: String,
    /// Whether the label preview is open.
    pub label_open: bool,
    /// Format of the label preview.
    pub label_format: LabelFormat,
    /// Product shown by the label preview.
    pub label: Option<ProductLabel>,
    /// Whether the reorder assistant is open.
    pub reorder_open: bool,
    /// Reorder plan of the assistant.
    pub reorder: Option<ReorderPlan>,
    /// Popup state of the marketplace select.
    pub reorder_popup: PopupState,
    /// Whether the fixed threshold mode is active.
    pub reorder_fixed_mode: bool,
    /// Fixed threshold as entered.
    pub reorder_fixed: String,
    /// Message of the reorder assistant.
    pub reorder_note: Option<String>,
    /// Whether the delete confirmation is open.
    pub confirm_delete: bool,
    /// Double-entry stock journal state.
    pub stock_moves: crate::stock_moves::StockMovesState,
    /// Catalogue key of the validation or storage error.
    pub error: Option<&'static str>,
    /// Catalogue key of the last success message.
    pub status: Option<&'static str>,
    /// Set when the back button was activated.
    pub back: bool,
    loaded_query: String,
    reload: bool,
}

impl Default for ProductsState {
    fn default() -> Self {
        Self {
            query: String::new(),
            filter: ProductsFilter::All,
            link_input: String::new(),
            link_note: None,
            products: Vec::new(),
            sold: std::collections::HashMap::new(),
            loaded_orders: None,
            currency_symbol: "€".to_string(),
            selected: None,
            view: ProductsView::List,
            draft: ProductDraft::default(),
            stock_amount: String::new(),
            label_open: false,
            label_format: LabelFormat::Standard,
            label: None,
            reorder_open: false,
            reorder: None,
            reorder_popup: PopupState::default(),
            reorder_fixed_mode: false,
            reorder_fixed: "5".to_string(),
            reorder_note: None,
            confirm_delete: false,
            stock_moves: crate::stock_moves::StockMovesState::default(),
            error: None,
            status: None,
            back: false,
            loaded_query: String::new(),
            reload: true,
        }
    }
}

impl ProductsState {
    /// Creates an empty screen; the first [`ProductsState::refresh`] loads the list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reloads the list when the query changed or a write invalidated it.
    pub fn refresh(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        // A sale at the counter changes `An Kunden vergeben` without touching the catalogue, so the
        // invoice count decides whether the figures have to be recomputed.
        let (invoices, cancelled) = store.invoice_journal_signature()?;
        let orders = invoices + cancelled * 1_000_000;
        if !self.reload && self.loaded_query == self.query && self.loaded_orders == Some(orders) {
            return Ok(());
        }

        self.products = if self.query.trim().is_empty() {
            store.list_products()?
        } else {
            store.search_products(&self.query)?
        };
        self.currency_symbol = store
            .company_profile()
            .ok()
            .map(|profile| profile.currency.trim().to_string())
            .filter(|currency| !currency.is_empty())
            .unwrap_or_else(|| "€".to_string());
        // `An Kunden vergeben` of the reference counts the units of the non-cancelled invoices. The
        // invoice line carries the product link since round 138, so the journal is the only source;
        // a counter sale writes its own invoice, so adding the till orders would count them twice.
        self.sold.clear();
        for invoice in store.list_invoices()? {
            if invoice.status == InvoiceStatus::Cancelled {
                continue;
            }
            for line in &invoice.lines {
                let Some(product_id) = line.product_id else {
                    continue;
                };
                let units = line.quantity_milli / 1_000;
                if units == 0 {
                    continue;
                }
                *self.sold.entry(product_id).or_insert(0) += units;
            }
        }

        self.loaded_orders = Some(orders);
        self.loaded_query = self.query.clone();
        self.reload = false;
        Ok(())
    }

    /// Sets the filter chip of the list.
    pub fn set_filter(&mut self, filter: ProductsFilter) {
        self.filter = filter;
    }

    /// Categories of the loaded products in first-seen order, including the empty one.
    pub fn categories(&self) -> Vec<String> {
        let mut categories: Vec<String> = Vec::new();
        for product in &self.products {
            if !categories.contains(&product.category) {
                categories.push(product.category.clone());
            }
        }
        categories
    }

    /// Number of loaded products at or below their reorder level.
    pub fn low_stock_count(&self) -> usize {
        self.products
            .iter()
            .filter(|product| product.needs_reorder())
            .count()
    }

    /// Loaded products passing the filter chip.
    pub fn visible_products(&self) -> Vec<&Product> {
        self.products
            .iter()
            .filter(|product| match &self.filter {
                ProductsFilter::All => true,
                ProductsFilter::Category(category) => &product.category == category,
                ProductsFilter::LowStock => product.needs_reorder(),
            })
            .collect()
    }

    /// Selected product, if it is still part of the loaded list.
    pub fn current(&self) -> Option<&Product> {
        self.selected
            .and_then(|id| self.products.iter().find(|product| product.id == id))
    }

    /// Opens the detail view of a product.
    pub fn select(&mut self, id: Uuid) {
        self.selected = Some(id);
        self.stock_amount.clear();
        self.view = ProductsView::Detail;
    }

    /// Opens the label preview of the selected product.
    pub fn open_label(&mut self) {
        let Some(product) = self.current() else {
            return;
        };
        self.label = Some(ProductLabel::from_product(product, "€"));
        self.label_format = LabelFormat::Standard;
        self.label_open = true;
    }

    /// Opens the reorder assistant for the loaded products.
    pub fn open_reorder(&mut self) {
        self.reorder = Some(ReorderPlan::new(&self.products, Threshold::Individual));
        self.reorder_fixed_mode = false;
        self.reorder_fixed = reorder::FIXED_THRESHOLD.to_string();
        self.reorder_note = None;
        self.reorder_open = true;
    }

    /// Opens an empty form.
    pub fn start_new(&mut self) {
        self.selected = None;
        self.draft = ProductDraft::default();
        self.link_input.clear();
        self.link_note = None;
        self.error = None;
        self.status = None;
        self.view = ProductsView::Form;
    }

    /// Opens the form with the selected product.
    pub fn start_edit(&mut self) {
        let Some(product) = self.current() else {
            return;
        };
        // The reference prefills the import field with the stored link of the article.
        let link = product.web_link.clone().unwrap_or_default();
        self.draft = ProductDraft::from_product(product);
        self.link_input = link;
        self.link_note = None;
        self.error = None;
        self.status = None;
        self.view = ProductsView::Form;
    }

    /// Stores the selected product again as a copy with a `-COPY` SKU and empty stock.
    ///
    /// Matches `handleDuplicateProduct` of the reference: the copy keeps category, prices, unit and
    /// catalogue links, gets a fresh id and the given name suffix (localised by the caller) and
    /// starts with no stock, so it cannot inherit the stock level of the original.
    pub fn duplicate_selected(
        &mut self,
        store: &Store,
        name_suffix: &str,
        now: i64,
    ) -> socdof_core::CoreResult<()> {
        let Some(product) = self.current().cloned() else {
            return Ok(());
        };
        let mut copy = product.clone();
        copy.id = Uuid::new_v4();
        copy.name = format!("{}{name_suffix}", product.name);
        copy.sku = format!("{}-COPY", product.sku);
        copy.stock = 0;
        copy.legacy_id = None;
        copy.created_at = now;
        copy.updated_at = now;

        if let Err(code) = copy.validate() {
            self.error = Some(product_validation_key(&code));
            self.status = None;
            return Ok(());
        }
        store.insert_product(&copy)?;

        self.selected = Some(copy.id);
        self.view = ProductsView::Detail;
        self.error = None;
        self.status = Some("products_duplicated");
        self.reload = true;
        self.refresh(store)?;
        Ok(())
    }

    /// Fills the form from the link in [`ProductsState::link_input`].
    ///
    /// The extractor lives in the core; the screen only maps its result to catalogue labels, so an
    /// unrecognised link keeps every field and reports `products_link_invalid` instead.
    pub fn import_link(&mut self, texts: &UiTexts) {
        let Some(extracted) = socdof_core::product_link::extract_product_from_url(&self.link_input)
        else {
            self.link_note = Some("products_link_invalid");
            return;
        };

        let host = extracted.source_domain.clone();
        let fallback = match extracted.store {
            socdof_core::product_link::LinkStore::Amazon => extracted
                .asin
                .as_ref()
                .map(|asin| format!("{} ({asin})", texts.get("products_link_amazon_item"))),
            socdof_core::product_link::LinkStore::Ebay => extracted
                .item_number
                .as_ref()
                .map(|number| format!("{} (#{number})", texts.get("products_link_ebay_item"))),
            _ => None,
        };
        self.draft.name = extracted
            .name
            .or(fallback)
            .unwrap_or_else(|| format!("{} {host}", texts.get("products_link_generic_name")));
        // The reference only keeps a SKU that is already in use; an empty or auto-generated one is
        // replaced by the marketplace SKU.
        if self.draft.sku.trim().is_empty() || self.draft.sku.starts_with("PRD-") {
            if let Some(sku) = extracted.sku {
                self.draft.sku = sku;
            }
        }
        self.draft.category = texts.get(link_category_key(extracted.store)).to_string();
        self.draft.web_link = self.link_input.trim().to_string();
        self.draft.source_domain = host.clone();
        if let Some(asin) = extracted.asin {
            self.draft.asin = asin;
        }
        if self.draft.description.trim().is_empty() {
            self.draft.description = format!("{} {host}", texts.get("products_link_imported_from"));
        }
        self.link_note = Some("products_link_applied");
        self.error = None;
    }

    /// Stores picked image bytes as the draft picture after the checks of the reference upload.
    ///
    /// Rejects files above [`socdof_core::domain::product::MAX_IMAGE_BYTES`] and content the decoders
    /// cannot read; returns whether the picture was accepted.
    pub fn set_image_bytes(&mut self, bytes: &[u8]) -> bool {
        if bytes.len() > socdof_core::domain::product::MAX_IMAGE_BYTES {
            self.error = Some("products_image_too_large");
            return false;
        }
        match socdof_core::settings_service::encode_image_data_url(bytes) {
            Ok(data_url) => {
                self.draft.image_url = data_url;
                self.error = None;
                true
            }
            Err(_) => {
                self.error = Some("products_image_invalid");
                false
            }
        }
    }

    /// Removes the draft picture so the form falls back to the emoji preview.
    pub fn clear_image(&mut self) {
        self.draft.image_url.clear();
        if matches!(
            self.error,
            Some("products_image_too_large" | "products_image_invalid")
        ) {
            self.error = None;
        }
    }

    /// Leaves the form without writing.
    pub fn cancel_edit(&mut self) {
        self.error = None;
        self.view = if self.selected.is_some() {
            ProductsView::Detail
        } else {
            ProductsView::List
        };
    }

    /// Validates and stores the draft.
    ///
    /// Validation failures set [`ProductsState::error`] and return `Ok(())`; storage errors are
    /// returned so the caller can report them.
    pub fn save(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let base = self.current().cloned();
        let product = match self.draft.to_product(base.as_ref(), now) {
            Ok(product) => product,
            Err(key) => {
                self.error = Some(key);
                self.status = None;
                return Ok(());
            }
        };

        if let Err(code) = product.validate() {
            self.error = Some(product_validation_key(&code));
            self.status = None;
            return Ok(());
        }

        if base.is_some() {
            store.update_product(&product)?;
        } else {
            store.insert_product(&product)?;
        }

        self.selected = Some(product.id);
        self.view = ProductsView::Detail;
        self.error = None;
        self.status = Some("products_saved");
        self.reload = true;
        self.refresh(store)?;
        Ok(())
    }

    /// Deletes the selected product after the caller confirmed it.
    pub fn delete_selected(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        let Some(id) = self.selected else {
            return Ok(());
        };

        store.delete_product(id)?;
        self.selected = None;
        self.view = ProductsView::List;
        self.confirm_delete = false;
        self.error = None;
        self.status = Some("products_deleted");
        self.reload = true;
        self.refresh(store)?;
        Ok(())
    }

    /// Books a stock movement for the selected product.
    ///
    /// Invalid quantities and rejected movements (for example an outgoing booking above the
    /// available stock) set [`ProductsState::error`] instead of writing anything.
    pub fn adjust_stock(
        &mut self,
        store: &Store,
        kind: StockMoveKind,
        now: i64,
    ) -> socdof_core::CoreResult<()> {
        let Some(product) = self.current() else {
            return Ok(());
        };
        let quantity = match self.stock_amount.trim().parse::<i64>() {
            Ok(quantity) if quantity > 0 => quantity,
            _ => {
                self.error = Some("products_error_number");
                self.status = None;
                return Ok(());
            }
        };

        let movement = StockMove {
            id: Uuid::new_v4(),
            product_id: product.id,
            kind,
            quantity,
            reason: None,
            created_at: now,
        };

        match store.adjust_stock(&movement) {
            Ok(_) => {
                self.error = None;
                self.status = Some("products_stock_saved");
                self.stock_amount.clear();
                self.reload = true;
                self.refresh(store)?;
            }
            Err(_) => {
                self.error = Some("products_error_stock");
                self.status = None;
            }
        }
        Ok(())
    }
}

/// Catalogue key of the default category of a marketplace.
fn link_category_key(store: socdof_core::product_link::LinkStore) -> &'static str {
    use socdof_core::product_link::LinkStore;
    match store {
        LinkStore::Amazon => "products_link_category_amazon",
        LinkStore::Otto => "products_link_category_department",
        LinkStore::MediaMarkt | LinkStore::Saturn => "products_link_category_electronics",
        LinkStore::Digitec | LinkStore::Galaxus => "products_link_category_tech",
        LinkStore::Geizhals | LinkStore::Idealo => "products_link_category_comparison",
        LinkStore::Ebay => "products_link_category_marketplace",
        LinkStore::Shop => "products_link_category_shop",
    }
}

/// Label of a category chip; the uncategorised group reads as the localised general category.
fn category_label(texts: &UiTexts, category: &str) -> String {
    if category.trim().is_empty() {
        texts.get("products_category_general").to_string()
    } else {
        category.to_string()
    }
}

/// Draws one filter chip with its count; the active chip uses the filled variant.
fn filter_chip(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    label: &str,
    count: usize,
    selected: bool,
) -> bool {
    let text = format!("{label} ({count})");
    let variant = if selected {
        ButtonVariant::Secondary
    } else {
        ButtonVariant::Ghost
    };
    button(ui, theme, focus, text.as_str(), variant).activated
}

fn product_validation_key(code: &str) -> &'static str {
    match code {
        "name_required" => "products_error_name",
        "price_negative" | "cost_price_negative" => "products_error_price",
        "tax_rate_out_of_range" => "products_error_tax",
        _ => "products_error_number",
    }
}

fn stock_move(product_id: Uuid, kind: StockMoveKind, quantity: i64, now: i64) -> StockMove {
    StockMove {
        id: Uuid::new_v4(),
        product_id,
        kind,
        quantity,
        reason: None,
        created_at: now,
    }
}

/// Seeds two deterministic products with stock movements for the gallery and the snapshots.
///
/// Stock is booked through [`Store::adjust_stock`], so the fixture uses the same write path as the
/// screen. The function is a no-op when the store already has products.
pub fn seed_products(store: &Store, texts: &UiTexts) -> socdof_core::CoreResult<()> {
    if store.product_count()? > 0 {
        return Ok(());
    }

    let category = texts.get("products_sample_category").to_string();

    let mut coffee = Product::new(texts.get("products_sample_product_a"), SAMPLE_NOW_MS);
    coffee.sku = "A-100".to_string();
    coffee.category = category.clone();
    coffee.unit = "kg".to_string();
    coffee.price = Money::from_cents(990);
    coffee.cost_price = Money::from_cents(500);
    coffee.reorder_level = 15;
    coffee.target_stock = 30;
    store.insert_product(&coffee)?;
    store.adjust_stock(&stock_move(coffee.id, StockMoveKind::In, 12, SAMPLE_NOW_MS))?;

    let mut cup = Product::new(texts.get("products_sample_product_b"), SAMPLE_NOW_MS);
    cup.sku = "B-204".to_string();
    cup.category = category;
    cup.unit = "Stk".to_string();
    cup.price = Money::from_cents(450);
    cup.cost_price = Money::from_cents(200);
    cup.reorder_level = 5;
    cup.target_stock = 20;
    store.insert_product(&cup)?;
    store.adjust_stock(&stock_move(cup.id, StockMoveKind::In, 50, SAMPLE_NOW_MS))?;

    Ok(())
}

fn screen_header(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ProductsState,
    title: &str,
    subtitle: &str,
) {
    crate::chrome::module_header(
        ui,
        theme,
        texts,
        focus,
        crate::chrome::ModuleHeader {
            app: crate::chrome::app_chrome("products"),
            title,
            subtitle,
            status: None,
        },
        &mut state.back,
    );
}

fn messages(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &ProductsState) {
    if let Some(key) = state.status {
        badge(ui, theme, texts.get(key), Tone::Success);
    }
    if let Some(key) = state.error {
        badge(ui, theme, texts.get(key), Tone::Danger);
    }
}

fn money(amount: Money, symbol: &str) -> String {
    amount.format_localized(symbol)
}
/// Renders the products screen into the context.
/// Renders products in the full application work area.
pub fn products(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ProductsState,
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
            products_window(ctx, true, ui, theme, texts, focus, state, store, now);
        });
}
/// Renders products inside one native desktop child window.
#[allow(clippy::too_many_arguments)]
pub fn products_window(
    ctx: &Context,
    active: bool,
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ProductsState,
    store: &Store,
    now: i64,
) {
    if active && !state.confirm_delete && ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        match state.view {
            ProductsView::List => state.back = true,
            ProductsView::Detail => state.view = ProductsView::List,
            ProductsView::Form => state.cancel_edit(),
            // The stock journal handles Escape itself: first the transfer form, then the back step.
            ProductsView::Journal => {}
        }
    }

    if state.refresh(store).is_err() {
        state.error = Some("products_error_load");
    }

    egui::ScrollArea::vertical().show(ui, |ui| match state.view {
        ProductsView::List => list_view(ui, theme, texts, focus, state, store, now),
        ProductsView::Detail => detail_view(ui, theme, texts, focus, state, store, now),
        ProductsView::Form => form_view(ui, theme, texts, focus, state, store, now),
        ProductsView::Journal => {
            if crate::stock_moves::stock_moves_window(
                ctx,
                active,
                ui,
                theme,
                texts,
                focus,
                &mut state.stock_moves,
                store,
                now,
                true,
            ) {
                state.view = ProductsView::List;
            }
        }
    });

    let mut open = state.confirm_delete;
    let mut confirm = false;
    {
        let focus = &mut *focus;
        modal(
            ctx,
            theme,
            &mut open,
            texts.get("products_delete_title"),
            |ui| {
                ui.label(texts.get("products_delete_body"));
                ui.add_space(12.0);
                let mut close = false;
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("products_delete_confirm"),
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
                        texts.get("products_delete_cancel"),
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
        state.error = Some("products_error_delete");
    }

    label_modal(ctx, theme, texts, focus, state);
    reorder_modal(ctx, theme, texts, focus, state, store, now);
}

/// Label preview of the selected product: format selector, the fields of the legacy label and the
/// QR code of the same payload the TypeScript modal encodes.
fn label_modal(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ProductsState,
) {
    if !state.label_open {
        return;
    }
    let Some(label) = state.label.clone() else {
        state.label_open = false;
        return;
    };
    let mut format = state.label_format;
    let mut open = state.label_open;
    let mut close = false;
    modal(
        ctx,
        theme,
        &mut open,
        texts.get("products_label_title"),
        |ui| {
            ui.horizontal(|ui| {
                for candidate in LabelFormat::all() {
                    let variant = if candidate == format {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    };
                    if button(ui, theme, focus, texts.get(candidate.label_key()), variant).activated
                    {
                        format = candidate;
                    }
                }
            });
            ui.add_space(10.0);
            ui.label(
                RichText::new(&label.category)
                    .size(FONT_SMALL)
                    .strong()
                    .color(theme.palette.text_muted),
            );
            ui.label(RichText::new(&label.name).size(FONT_TITLE).strong());
            ui.label(format!("SKU: {}", label.sku));
            if let Some(asin) = &label.asin {
                ui.label(RichText::new(format!("ASIN: {asin}")).size(FONT_SMALL));
            }
            ui.add_space(6.0);
            ui.label(
                RichText::new(texts.get("products_label_price"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            ui.label(RichText::new(label.price_text()).size(FONT_TITLE).strong());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(socdof_core::domain::label::SCAN_HINT)
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.label(RichText::new(&label.unit).size(FONT_SMALL));
            });

            if let Ok(code) = label.qr() {
                let size = 120.0;
                let (rect, _) =
                    ui.allocate_exact_size(egui::Vec2::splat(size), egui::Sense::hover());
                let module = size / code.size() as f32;
                let painter = ui.painter();
                painter.rect_filled(rect, 0.0, egui::Color32::WHITE);
                for row in 0..code.size() {
                    for column in 0..code.size() {
                        if code.dark(row, column) {
                            let min = egui::pos2(
                                rect.left() + column as f32 * module,
                                rect.top() + row as f32 * module,
                            );
                            painter.rect_filled(
                                egui::Rect::from_min_size(min, egui::Vec2::splat(module)),
                                0.0,
                                egui::Color32::from_rgb(15, 23, 42),
                            );
                        }
                    }
                }
            }

            ui.add_space(10.0);
            if button(
                ui,
                theme,
                focus,
                texts.get("products_label_close"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                close = true;
            }
            close
        },
    );
    state.label_format = format;
    state.label_open = open && !close;
}

/// Reorder assistant: threshold, marketplace, search, quantities, the Amazon cart link and the
/// generated draft order.
fn reorder_modal(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ProductsState,
    store: &Store,
    now: i64,
) {
    if !state.reorder_open {
        return;
    }
    let Some(mut plan) = state.reorder.take() else {
        state.reorder_open = false;
        return;
    };
    let products = state.products.clone();
    let mut popup = state.reorder_popup;
    let mut fixed_mode = state.reorder_fixed_mode;
    let mut fixed = state.reorder_fixed.clone();
    let mut note = state.reorder_note.clone();
    let mut open = state.reorder_open;
    let mut close = false;
    let mut create_order = false;
    let mut copy_list = false;

    modal(
        ctx,
        theme,
        &mut open,
        texts.get("products_reorder_title"),
        |ui| {
            ui.label(
                RichText::new(texts.get("products_reorder_subtitle"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                let individual = if fixed_mode {
                    ButtonVariant::Ghost
                } else {
                    ButtonVariant::Primary
                };
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("products_reorder_threshold_individual"),
                    individual,
                )
                .activated
                    && fixed_mode
                {
                    fixed_mode = false;
                    plan.set_threshold(Threshold::Individual, &products);
                }
                let fixed_variant = if fixed_mode {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                };
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("products_reorder_threshold_fixed"),
                    fixed_variant,
                )
                .activated
                    && !fixed_mode
                {
                    fixed_mode = true;
                    let value = parse_count(&fixed).unwrap_or(reorder::FIXED_THRESHOLD);
                    plan.set_threshold(Threshold::Fixed(value.max(1)), &products);
                }
            });
            if fixed_mode {
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut fixed,
                    texts.get("products_reorder_threshold"),
                    "5",
                    None,
                );
                if let Some(value) = parse_count(&fixed) {
                    let wanted = Threshold::Fixed(value.max(1));
                    if plan.threshold != wanted {
                        plan.set_threshold(wanted, &products);
                    }
                }
            }

            ui.add_space(6.0);
            let domains = [
                "amazon.de",
                "amazon.com",
                "amazon.co.uk",
                "amazon.fr",
                "amazon.es",
                "amazon.it",
            ];
            let labels: Vec<&str> = domains.to_vec();
            let mut selected = domains
                .iter()
                .position(|domain| *domain == plan.domain)
                .unwrap_or(0);
            if select(
                ui,
                theme,
                focus,
                &mut popup,
                "socdof-reorder-domain",
                &mut selected,
                &labels,
            ) {
                plan.domain = domains[selected].to_string();
            }
            ui.add_space(6.0);
            search_field_reserved(
                ui,
                theme,
                focus,
                &mut plan.query,
                texts.get("products_reorder_search"),
                160.0,
            );
            switch(
                ui,
                theme,
                focus,
                &mut plan.excluded_only,
                texts.get("products_reorder_excluded_only"),
            );

            ui.add_space(8.0);
            let stats = plan.stats();
            ui.horizontal(|ui| {
                badge(
                    ui,
                    theme,
                    &format!(
                        "{} {}",
                        stats.low_stock_count,
                        texts.get("products_reorder_kpi_low")
                    ),
                    Tone::Warning,
                );
                badge(
                    ui,
                    theme,
                    &format!(
                        "{} {}",
                        stats.total_units,
                        texts.get("products_reorder_kpi_units")
                    ),
                    Tone::Accent,
                );
                badge(
                    ui,
                    theme,
                    &format!(
                        "{} {}",
                        stats.asin_ready_count,
                        texts.get("products_reorder_kpi_asin")
                    ),
                    Tone::Success,
                );
                badge(
                    ui,
                    theme,
                    &format!(
                        "{} {}",
                        stats.estimated_cost.format_localized("€"),
                        texts.get("products_reorder_kpi_cost")
                    ),
                    Tone::Neutral,
                );
            });

            ui.add_space(8.0);
            if plan.lines.is_empty() {
                empty_state(
                    ui,
                    theme,
                    texts.get("products_reorder_empty"),
                    texts.get("products_reorder_empty_hint"),
                );
            }
            for index in plan.visible() {
                let name = plan.lines[index].product.name.clone();
                let sku = plan.lines[index].product.sku.clone();
                let quantity = plan.lines[index].quantity;
                let excluded = plan.lines[index].product.exclude_from_reorder;
                let mut included = plan.lines[index].included;
                let mut minus = false;
                let mut plus = false;
                let mut permanent = false;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&name).strong());
                    ui.label(
                        RichText::new(&sku)
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                    if button(ui, theme, focus, "-", ButtonVariant::Ghost).activated {
                        minus = true;
                    }
                    ui.label(RichText::new(quantity.to_string()).strong());
                    if button(ui, theme, focus, "+", ButtonVariant::Ghost).activated {
                        plus = true;
                    }
                    switch(
                        ui,
                        theme,
                        focus,
                        &mut included,
                        texts.get("products_reorder_include"),
                    );
                    let variant = if excluded {
                        ButtonVariant::Danger
                    } else {
                        ButtonVariant::Ghost
                    };
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("products_reorder_exclude"),
                        variant,
                    )
                    .activated
                    {
                        permanent = true;
                    }
                });
                if minus {
                    plan.adjust(index, -1);
                }
                if plus {
                    plan.adjust(index, 1);
                }
                if included != plan.lines[index].included {
                    plan.toggle(index);
                }
                if permanent {
                    if let Some(product) = plan.set_permanent_exclusion(index, !excluded) {
                        let _ = store.update_product(&product);
                    }
                }
            }

            ui.add_space(8.0);
            let url = plan.cart_url();
            if url.is_empty() {
                ui.label(
                    RichText::new(texts.get("products_reorder_cart_empty"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            } else {
                ui.label(
                    RichText::new(texts.get("products_reorder_cart"))
                        .size(FONT_SMALL)
                        .strong(),
                );
                ui.label(RichText::new(url).size(FONT_SMALL));
            }
            if let Some(message) = &note {
                ui.add_space(6.0);
                ui.label(
                    RichText::new(message.clone())
                        .size(FONT_SMALL)
                        .color(theme.palette.success),
                );
            }

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("products_reorder_copy"),
                    ButtonVariant::Secondary,
                )
                .activated
                {
                    copy_list = true;
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("products_reorder_create_order"),
                    ButtonVariant::Primary,
                )
                .activated
                {
                    create_order = true;
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("products_reorder_close"),
                    ButtonVariant::Ghost,
                )
                .activated
                {
                    close = true;
                }
            });
            close
        },
    );

    if copy_list {
        let stamp = socdof_core::date::format_iso8601(now);
        let date = if stamp.len() >= 10 {
            format!("{}.{}.{}", &stamp[8..10], &stamp[5..7], &stamp[0..4])
        } else {
            stamp
        };
        let list = plan.replenishment_text("€", &date);
        if !list.is_empty() {
            ctx.output_mut(|output| output.copied_text = list);
            note = Some(texts.get("products_reorder_copied").to_string());
        }
    }
    if create_order {
        let stamp = socdof_core::date::format_iso8601(now);
        let year: i32 = stamp
            .get(0..4)
            .and_then(|year| year.parse().ok())
            .unwrap_or(2026);
        let number = reorder::order_number(year, 1000 + (now.rem_euclid(9000)) as u16);
        let vendor = store.list_contacts().ok().and_then(|contacts| {
            contacts.into_iter().find(|contact| {
                matches!(
                    contact.contact_type,
                    ContactType::Vendor | ContactType::Both
                )
            })
        });
        note = match vendor {
            None => Some(texts.get("products_reorder_no_vendor").to_string()),
            Some(vendor) => match plan.draft_order(vendor.id, number.clone(), now, "€") {
                None => Some(texts.get("products_reorder_empty").to_string()),
                Some(order) => match store.insert_purchase_order(&order) {
                    Ok(()) => Some(format!(
                        "{} {}",
                        texts.get("products_reorder_order_created"),
                        number
                    )),
                    Err(_) => Some(texts.get("products_reorder_error").to_string()),
                },
            },
        };
    }

    state.reorder_popup = popup;
    state.reorder_fixed_mode = fixed_mode;
    state.reorder_fixed = fixed;
    state.reorder_note = note;
    state.reorder = Some(plan);
    state.reorder_open = open && !close;
}

/// One row action of the catalogue table, applied after the row was drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RowAction {
    Edit,
    Stock,
    Duplicate,
    Delete,
}

/// Compact icon button of the action column, like the icon buttons of the reference.
fn icon_action(ui: &mut egui::Ui, theme: &Theme, icon: Icon, tip: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::click());
    let color = if response.hovered() {
        theme.palette.text
    } else {
        theme.palette.text_muted
    };
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, egui::Rounding::same(6.0), theme.palette.surface_muted);
    }
    icon.draw(ui.painter(), rect.shrink(5.0), color, 1.3);
    response.on_hover_text(tip)
}

/// Texture of a stored product picture, decoded once and cached in the context.
///
/// The handle lives in egui's temporary data under a hash of the data URL, so the screen state
/// stays plain data and two products never share a picture.
pub(crate) fn product_image_texture(ctx: &Context, data_url: &str) -> Option<egui::TextureHandle> {
    use std::hash::{Hash, Hasher};
    let data_url = data_url.trim();
    if data_url.is_empty() {
        return None;
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    data_url.hash(&mut hasher);
    let hash = hasher.finish();
    let id = egui::Id::new(("socdof-product-image", hash));
    if let Some(handle) = ctx.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
        return Some(handle);
    }
    let (width, height, pixels) = socdof_core::settings_service::decode_data_url_rgba(data_url)?;
    let image = egui::ColorImage::from_rgba_unmultiplied([width, height], &pixels);
    let handle = ctx.load_texture(
        format!("socdof-product-image-{hash}"),
        image,
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|data| data.insert_temp(id, handle.clone()));
    Some(handle)
}

/// Paints a product picture into a tile: `cover` crops to fill the square like the reference
/// table, otherwise the whole picture fits with a small padding like the form preview.
pub(crate) fn paint_product_image(
    painter: &egui::Painter,
    rect: egui::Rect,
    texture: &egui::TextureHandle,
    cover: bool,
    rounding: f32,
    background: egui::Color32,
) {
    painter.rect_filled(rect, egui::Rounding::same(rounding), background);
    let size = texture.size_vec2();
    if size.x <= 0.0 || size.y <= 0.0 || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let clip = painter.with_clip_rect(rect);
    if cover {
        let rect_ratio = rect.width() / rect.height();
        let texture_ratio = size.x / size.y;
        let uv = if texture_ratio > rect_ratio {
            let fraction = rect_ratio / texture_ratio;
            let offset = (1.0 - fraction) * 0.5;
            egui::Rect::from_min_max(egui::pos2(offset, 0.0), egui::pos2(offset + fraction, 1.0))
        } else {
            let fraction = texture_ratio / rect_ratio;
            let offset = (1.0 - fraction) * 0.5;
            egui::Rect::from_min_max(egui::pos2(0.0, offset), egui::pos2(1.0, offset + fraction))
        };
        clip.image(texture.id(), rect, uv, egui::Color32::WHITE);
    } else {
        let available = rect.shrink(4.0).size();
        if available.x <= 0.0 || available.y <= 0.0 {
            return;
        }
        let scale = (available.x / size.x).min(available.y / size.y);
        let draw_rect = egui::Rect::from_center_size(rect.center(), size * scale);
        clip.image(
            texture.id(),
            draw_rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
    }
}

/// Opens the native file picker for a product picture; only hosts with dialogs can pick a file.
#[cfg(feature = "dialogs")]
fn choose_product_image(state: &mut ProductsState) {
    let Some(path) = rfd::FileDialog::new()
        .add_filter(
            "Images",
            &["png", "jpg", "jpeg", "gif", "webp", "bmp", "ico"],
        )
        .pick_file()
    else {
        return;
    };
    match std::fs::read(&path) {
        Ok(bytes) => {
            state.set_image_bytes(&bytes);
        }
        Err(_) => {
            state.error = Some("products_image_invalid");
        }
    }
}

/// Without the dialog feature the picker button stays inert; tests call `set_image_bytes`.
#[cfg(not(feature = "dialogs"))]
fn choose_product_image(_state: &mut ProductsState) {}

fn list_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ProductsState,
    store: &Store,
    now: i64,
) {
    let subtitle = format!(
        "{} · {}",
        texts.count("count_products", state.products.len()),
        texts.get("products_subtitle"),
    );
    screen_header(
        ui,
        theme,
        texts,
        focus,
        state,
        texts.get("products_title"),
        &subtitle,
    );
    ui.add_space(8.0);
    messages(ui, theme, texts, state);
    ui.add_space(6.0);

    // Category chips and the low stock chip mirror the filter bar of the reference catalogue.
    ui.horizontal_wrapped(|ui| {
        let all = state.products.len();
        let selected = state.filter == ProductsFilter::All;
        if filter_chip(
            ui,
            theme,
            focus,
            texts.get("products_filter_all"),
            all,
            selected,
        ) {
            state.set_filter(ProductsFilter::All);
        }
        for category in state.categories() {
            let label = category_label(texts, &category);
            let count = state
                .products
                .iter()
                .filter(|product| product.category == category)
                .count();
            let selected = state.filter == ProductsFilter::Category(category.clone());
            if filter_chip(ui, theme, focus, &label, count, selected) {
                state.set_filter(ProductsFilter::Category(category));
            }
        }
        let low_stock = state.low_stock_count();
        if filter_chip(
            ui,
            theme,
            focus,
            texts.get("products_filter_low_stock"),
            low_stock,
            state.filter == ProductsFilter::LowStock,
        ) {
            state.set_filter(ProductsFilter::LowStock);
        }
    });
    ui.add_space(4.0);

    let mut create = false;
    let mut open_journal = false;
    ui.horizontal_wrapped(|ui| {
        search_field_reserved(
            ui,
            theme,
            focus,
            &mut state.query,
            texts.get("products_search"),
            150.0,
        );
        if button(
            ui,
            theme,
            focus,
            texts.get("products_new"),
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
            texts.get("stock_journal_button"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            open_journal = true;
        }
    });
    if open_journal {
        state.view = ProductsView::Journal;
        return;
    }
    if create {
        state.start_new();
        return;
    }

    let visible = state.visible_products();
    ui.add_space(12.0);
    if visible.is_empty() {
        let filtering = state.filter != ProductsFilter::All;
        let searching = !state.query.trim().is_empty();
        card(ui, theme, |ui| {
            if searching || filtering {
                // Search or chip without matches: the hint names the way out of the filter.
                let hint = if filtering {
                    "products_filter_hint"
                } else {
                    "products_no_results_hint"
                };
                if crate::components::empty_state_action(
                    ui,
                    theme,
                    focus,
                    texts.get("products_no_results"),
                    texts.get(hint),
                    texts.get("empty_reset_filter"),
                )
                .activated
                {
                    state.query.clear();
                    state.set_filter(ProductsFilter::All);
                }
            } else if crate::components::empty_state_action(
                ui,
                theme,
                focus,
                texts.get("products_empty_title"),
                texts.get("products_empty_hint"),
                texts.get("products_new"),
            )
            .activated
            {
                state.start_new();
            }
        });
        return;
    }

    let mut chosen = None;
    let mut action: Option<(Uuid, RowAction)> = None;
    card(ui, theme, |ui| {
        // Five columns with an unwrapping name button do not fit the phone panel: below the
        // stacking width each product keeps its name on the first line and the figures below it.
        if ui.available_width() < crate::components::FORM_STACK_WIDTH {
            for product in &visible {
                if button(ui, theme, focus, &product.name, ButtonVariant::Ghost).activated {
                    chosen = Some(product.id);
                }
                ui.label(
                    RichText::new(format!(
                        "{} · {} {} · {}",
                        product.sku,
                        product.stock,
                        product.unit,
                        money(product.price, &state.currency_symbol)
                    ))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
                );
                if product.needs_reorder() {
                    badge(ui, theme, texts.get("products_low_stock"), Tone::Warning);
                } else {
                    badge(ui, theme, texts.get("products_in_stock"), Tone::Success);
                }
                ui.add_space(6.0);
            }
            return;
        }
        // The reference lists the catalogue as a full-width table with the thumbnail, the category,
        // the purchase and sale price, the margin, the stock, the units handed to customers and the
        // row actions (`ProductsModule.tsx`, desktop table view). A plain grid shrank to its content
        // and left half of the window empty.
        let gap = 12.0;
        let widths = crate::components::table_columns(
            ui.available_width(),
            &[0.05, 0.15, 0.09, 0.10, 0.09, 0.09, 0.09, 0.08, 0.12, 0.14],
            gap,
        );
        ui.spacing_mut().item_spacing.x = gap;
        ui.horizontal(|ui| {
            for (index, key) in [
                "products_col_image",
                "products_col_name",
                "products_col_sku",
                "products_col_category",
                "products_cost",
                "products_col_sale",
                "products_col_margin",
                "products_col_stock",
                "products_col_allocated",
                "products_col_actions",
            ]
            .into_iter()
            .enumerate()
            {
                crate::components::table_cell(ui, widths[index], |ui| {
                    let label = RichText::new(texts.get(key))
                        .size(FONT_SMALL)
                        .strong()
                        .color(theme.palette.text_muted);
                    // The reference right-aligns the cost, sale and margin columns.
                    if matches!(
                        key,
                        "products_cost" | "products_col_sale" | "products_col_margin"
                    ) {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(label);
                        });
                    } else {
                        ui.label(label);
                    }
                });
            }
        });
        ui.separator();
        for product in &visible {
            ui.horizontal(|ui| {
                crate::components::table_cell(ui, widths[0], |ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
                    let picture = product
                        .image_url
                        .as_deref()
                        .and_then(|data_url| product_image_texture(ui.ctx(), data_url));
                    if let Some(texture) = picture {
                        paint_product_image(
                            ui.painter(),
                            rect,
                            &texture,
                            true,
                            8.0,
                            theme.palette.surface_muted,
                        );
                    } else {
                        ui.painter().rect_filled(
                            rect,
                            egui::Rounding::same(8.0),
                            theme.palette.surface_muted,
                        );
                        let emoji = crate::components::tile_glyph(
                            product.image_emoji.as_deref().unwrap_or_default(),
                            &product.name,
                        );
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            emoji,
                            egui::FontId::proportional(16.0),
                            theme.palette.text,
                        );
                    }
                });
                crate::components::table_cell(ui, widths[1], |ui| {
                    if button(ui, theme, focus, &product.name, ButtonVariant::Ghost).activated {
                        chosen = Some(product.id);
                    }
                });
                crate::components::table_cell(ui, widths[2], |ui| {
                    ui.label(&product.sku);
                });
                crate::components::table_cell(ui, widths[3], |ui| {
                    let category = if product.category.trim().is_empty() {
                        texts.get("products_category_general")
                    } else {
                        product.category.as_str()
                    };
                    ui.label(category);
                });
                crate::components::table_cell(ui, widths[4], |ui| {
                    let text = money(product.cost_price, &state.currency_symbol);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(text);
                    });
                });
                crate::components::table_cell(ui, widths[5], |ui| {
                    let text = money(product.price, &state.currency_symbol);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(text);
                    });
                });
                crate::components::table_cell(ui, widths[6], |ui| {
                    let margin =
                        Money::from_cents(product.price.cents() - product.cost_price.cents());
                    let text = money(margin, &state.currency_symbol);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(text);
                    });
                });
                crate::components::table_cell(ui, widths[7], |ui| {
                    // The reference shows the quantity and its unit inside the status pill.
                    let label = format!("{} {}", product.stock, product.unit);
                    if product.needs_reorder() {
                        badge(ui, theme, &label, Tone::Warning);
                    } else {
                        badge(ui, theme, &label, Tone::Success);
                    }
                });
                crate::components::table_cell(ui, widths[8], |ui| {
                    let units = state.sold.get(&product.id).copied().unwrap_or(0);
                    if units > 0 {
                        badge(
                            ui,
                            theme,
                            &format!("{} {}", units, product.unit),
                            Tone::Accent,
                        );
                    } else {
                        ui.label(
                            RichText::new("–")
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                        );
                    }
                });
                crate::components::table_cell(ui, widths[9], |ui| {
                    ui.horizontal(|ui| {
                        if icon_action(ui, theme, Icon::Edit, texts.get("products_edit")).clicked()
                        {
                            action = Some((product.id, RowAction::Edit));
                        }
                        if icon_action(ui, theme, Icon::Layers, texts.get("products_stock_title"))
                            .clicked()
                        {
                            action = Some((product.id, RowAction::Stock));
                        }
                        if icon_action(ui, theme, Icon::Package, texts.get("products_duplicate"))
                            .clicked()
                        {
                            action = Some((product.id, RowAction::Duplicate));
                        }
                        if icon_action(ui, theme, Icon::Trash, texts.get("products_delete"))
                            .clicked()
                        {
                            action = Some((product.id, RowAction::Delete));
                        }
                    });
                });
            });
        }
    });
    if let Some(id) = chosen {
        state.select(id);
    }
    if let Some((id, row_action)) = action {
        state.select(id);
        match row_action {
            RowAction::Edit => state.start_edit(),
            RowAction::Stock => state.view = ProductsView::Detail,
            RowAction::Duplicate => {
                let suffix = format!(" {}", texts.get("products_copy_suffix"));
                let _ = state.duplicate_selected(store, &suffix, now);
            }
            RowAction::Delete => state.confirm_delete = true,
        }
    }
}

fn detail_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ProductsState,
    store: &Store,
    now: i64,
) {
    let Some(product) = state.current().cloned() else {
        state.view = ProductsView::List;
        return;
    };

    let subtitle = product.sku.clone();
    screen_header(
        ui,
        theme,
        texts,
        focus,
        state,
        texts.get("products_detail_title"),
        &subtitle,
    );
    ui.add_space(8.0);
    messages(ui, theme, texts, state);
    ui.add_space(6.0);

    card(ui, theme, |ui| {
        if let Some(texture) = product
            .image_url
            .as_deref()
            .and_then(|data_url| product_image_texture(ui.ctx(), data_url))
        {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(72.0, 72.0), egui::Sense::hover());
            paint_product_image(
                ui.painter(),
                rect,
                &texture,
                false,
                12.0,
                theme.palette.surface_muted,
            );
            ui.add_space(8.0);
        }
        // A long product name pushed its badges past the phone panel; wrapping keeps them on the
        // next line.
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(&product.name).size(FONT_TITLE).strong());
            if product.needs_reorder() {
                badge(ui, theme, texts.get("products_low_stock"), Tone::Warning);
            } else {
                badge(ui, theme, texts.get("products_in_stock"), Tone::Success);
            }
            if !product.active {
                badge(ui, theme, texts.get("products_inactive"), Tone::Neutral);
            }
        });
        ui.add_space(8.0);
        for (label, value) in [
            ("products_col_sku", product.sku.clone()),
            ("products_category", product.category.clone()),
            ("products_unit", product.unit.clone()),
            (
                "products_price",
                money(product.price, &state.currency_symbol),
            ),
            (
                "products_cost",
                money(product.cost_price, &state.currency_symbol),
            ),
            (
                "products_tax",
                format!("{} %", product.tax_rate_bp as f64 / 100.0),
            ),
            (
                "products_col_stock",
                format!("{} {}", product.stock, product.unit),
            ),
            ("products_reorder", product.reorder_level.to_string()),
            ("products_target", product.target_stock.to_string()),
            (
                "products_barcode",
                product.barcode.clone().unwrap_or_default(),
            ),
            ("products_asin", product.asin.clone().unwrap_or_default()),
            (
                "products_web_link",
                product.web_link.clone().unwrap_or_default(),
            ),
            (
                "products_source_domain",
                product.source_domain.clone().unwrap_or_default(),
            ),
            (
                "products_description",
                product.description.clone().unwrap_or_default(),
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
    });

    ui.add_space(12.0);
    let mut book_in = false;
    let mut book_out = false;
    card(ui, theme, |ui| {
        ui.label(RichText::new(texts.get("products_stock_title")).strong());
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.stock_amount,
            texts.get("products_stock_amount"),
            texts.get("products_stock_amount_hint"),
            None,
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("products_stock_in"),
                ButtonVariant::Primary,
            )
            .activated
            {
                book_in = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("products_stock_out"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                book_out = true;
            }
        });
    });

    ui.add_space(12.0);
    let mut edit = false;
    let mut duplicate = false;
    let mut delete = false;
    let mut label = false;
    let mut reorder = false;
    // Five actions do not fit one phone line; wrapping keeps every button inside the panel.
    ui.horizontal_wrapped(|ui| {
        if button(
            ui,
            theme,
            focus,
            texts.get("products_edit"),
            ButtonVariant::Primary,
        )
        .activated
        {
            edit = true;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("products_duplicate"),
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
            texts.get("products_delete"),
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
            texts.get("products_back"),
            ButtonVariant::Ghost,
        )
        .activated
        {
            state.view = ProductsView::List;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("products_label_button"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            label = true;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("products_reorder_button"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            reorder = true;
        }
    });

    if book_in {
        state
            .adjust_stock(store, StockMoveKind::In, now)
            .expect("stock booking");
    }
    if book_out {
        state
            .adjust_stock(store, StockMoveKind::Out, now)
            .expect("stock booking");
    }
    if edit {
        state.start_edit();
    }
    if duplicate
        && state
            .duplicate_selected(store, texts.get("products_copy_name_suffix"), now)
            .is_err()
    {
        state.error = Some("products_error_save");
    }
    if delete {
        state.confirm_delete = true;
    }
    if label {
        state.open_label();
    }
    if reorder {
        state.open_reorder();
    }
}

fn form_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ProductsState,
    store: &Store,
    now: i64,
) {
    let editing = state.selected.is_some();
    let title = if editing {
        texts.get("products_edit_title")
    } else {
        texts.get("products_new_title")
    };
    let subtitle = texts.get("products_subtitle").to_string();
    screen_header(ui, theme, texts, focus, state, title, &subtitle);
    ui.add_space(8.0);
    messages(ui, theme, texts, state);
    ui.add_space(6.0);

    let mut save = false;
    let mut cancel = false;
    let mut import_link = false;
    let mut choose_image = false;
    let mut remove_image = false;
    card(ui, theme, |ui| {
        // Optional link import: the reference fills title, category, ASIN and shop from a pasted
        // marketplace or shop URL.
        text_field(
            ui,
            theme,
            focus,
            &mut state.link_input,
            texts.get("products_link_label"),
            texts.get("products_link_hint"),
            None,
        );
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("products_link_button"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                import_link = true;
            }
            if let Some(key) = state.link_note {
                let tone = if key == "products_link_invalid" {
                    Tone::Danger
                } else {
                    Tone::Success
                };
                badge(ui, theme, texts.get(key), tone);
            }
        });
        ui.add_space(10.0);
        let has_picture = !state.draft.image_url.trim().is_empty();
        let picture = if has_picture {
            product_image_texture(ui.ctx(), &state.draft.image_url)
        } else {
            None
        };
        let fallback_glyph = crate::components::tile_glyph("", &state.draft.name);
        ui.label(
            RichText::new(texts.get("products_image_label"))
                .size(FONT_SMALL)
                .strong(),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(64.0, 64.0), egui::Sense::hover());
            if let Some(texture) = &picture {
                paint_product_image(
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
                        texts.get("products_image_choose"),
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
                            texts.get("products_image_remove"),
                            ButtonVariant::Ghost,
                        )
                        .activated
                    {
                        remove_image = true;
                    }
                });
                ui.label(
                    RichText::new(texts.get("products_image_hint"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            });
        });
        ui.add_space(10.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.name,
            texts.get("products_name"),
            texts.get("products_name_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.sku,
            texts.get("products_sku"),
            texts.get("products_sku_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.category,
            texts.get("products_category"),
            texts.get("products_category_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.description,
            texts.get("products_description"),
            texts.get("products_description_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.unit,
            texts.get("products_unit"),
            texts.get("products_unit_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.price,
            texts.get("products_price"),
            texts.get("products_price_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.cost_price,
            texts.get("products_cost"),
            texts.get("products_cost_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.tax_rate,
            texts.get("products_tax"),
            texts.get("products_tax_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.reorder_level,
            texts.get("products_reorder"),
            texts.get("products_reorder_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.target_stock,
            texts.get("products_target"),
            texts.get("products_target_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.barcode,
            texts.get("products_barcode"),
            texts.get("products_barcode_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.asin,
            texts.get("products_asin"),
            texts.get("products_asin_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.web_link,
            texts.get("products_web_link"),
            texts.get("products_web_link_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.source_domain,
            texts.get("products_source_domain"),
            texts.get("products_source_domain_hint"),
            None,
        );
        ui.add_space(6.0);
        switch(
            ui,
            theme,
            focus,
            &mut state.draft.active,
            texts.get("products_active"),
        );
        switch(
            ui,
            theme,
            focus,
            &mut state.draft.exclude_from_reorder,
            texts.get("products_exclude_reorder"),
        );
        if let Some(key) = state.error {
            ui.add_space(6.0);
            ui.label(
                RichText::new(texts.get(key))
                    .size(FONT_SMALL)
                    .color(theme.palette.danger),
            );
        }
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("products_save"),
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
                texts.get("products_cancel"),
                ButtonVariant::Ghost,
            )
            .activated
            {
                cancel = true;
            }
        });
    });

    if choose_image {
        choose_product_image(state);
    }
    if remove_image {
        state.clear_image();
    }
    if import_link {
        state.import_link(texts);
    }
    if save && state.save(store, now).is_err() {
        state.error = Some("products_error_save");
    }
    if cancel {
        state.cancel_edit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Appearance;
    use socdof_core::domain::pos::{PaymentMethod, PosOrder, PosOrderLine};
    use socdof_core::domain::settings::Language;

    fn seeded() -> (Store, ProductsState, UiTexts) {
        let store = Store::open_in_memory().expect("store");
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        seed_products(&store, &texts).expect("seed");
        let mut state = ProductsState::new();
        state.refresh(&store).expect("refresh");
        (store, state, texts)
    }

    fn render(state: &mut ProductsState, store: &Store) -> String {
        let ctx = crate::theme::headless_context();
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        let theme = Theme::new(Appearance::Light, "indigo");
        let mut focus = FocusState::default();
        let mut output = None;
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::Vec2::new(900.0, 1400.0),
                )),
                ..Default::default()
            };
            output = Some(ctx.run(input, |ctx| {
                products(ctx, &theme, &texts, &mut focus, state, store, SAMPLE_NOW_MS);
            }));
        }
        crate::snapshot::signature(&output.expect("products frame")).join("\n")
    }

    #[test]
    fn creates_edits_and_deletes_a_product() {
        let store = Store::open_in_memory().expect("store");
        let mut state = ProductsState::new();
        state.refresh(&store).expect("refresh");
        assert!(state.products.is_empty());

        state.start_new();
        state.draft.name = "Kaffee".to_string();
        state.draft.sku = "A-100".to_string();
        state.draft.price = "9,90".to_string();
        state.draft.cost_price = "5,00".to_string();
        state.draft.reorder_level = "10".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("insert");

        assert!(state.error.is_none());
        assert_eq!(state.view, ProductsView::Detail);
        assert_eq!(store.product_count().expect("count"), 1);
        let id = store.list_products().expect("list")[0].id;
        assert_eq!(state.selected, Some(id));

        state.start_edit();
        state.draft.name = "Kaffee 1 kg".to_string();
        state.draft.price = "10,50".to_string();
        state.save(&store, SAMPLE_NOW_MS + 1).expect("update");
        let stored = store.find_product(id).expect("find").expect("product");
        assert_eq!(stored.name, "Kaffee 1 kg");
        assert_eq!(stored.price, Money::from_cents(1_050));
        assert_eq!(stored.tax_rate_bp, 1_900);

        state.delete_selected(&store).expect("delete");
        assert_eq!(store.product_count().expect("count"), 0);
        assert_eq!(state.view, ProductsView::List);
    }

    #[test]
    fn books_stock_in_and_out_through_the_store() {
        let (store, mut state, _texts) = seeded();
        let coffee = state.products[0].clone();
        state.select(coffee.id);

        state.stock_amount = "8".to_string();
        state
            .adjust_stock(&store, StockMoveKind::In, SAMPLE_NOW_MS + 2)
            .expect("stock in");
        assert_eq!(state.error, None);
        assert_eq!(
            store.find_product(coffee.id).expect("find").unwrap().stock,
            20
        );
        assert_eq!(state.products[0].stock, 20);

        state.stock_amount = "5".to_string();
        state
            .adjust_stock(&store, StockMoveKind::Out, SAMPLE_NOW_MS + 3)
            .expect("stock out");
        assert_eq!(
            store.find_product(coffee.id).expect("find").unwrap().stock,
            15
        );

        state.stock_amount = "999".to_string();
        state
            .adjust_stock(&store, StockMoveKind::Out, SAMPLE_NOW_MS + 4)
            .expect("rejected booking stays an error");
        assert_eq!(state.error, Some("products_error_stock"));
        assert_eq!(
            store.find_product(coffee.id).expect("find").unwrap().stock,
            15
        );
    }

    #[test]
    fn parses_tax_rates_exactly_without_float_rounding() {
        assert_eq!(parse_percent_bp("19"), Some(1_900));
        assert_eq!(parse_percent_bp("19,5"), Some(1_950));
        assert_eq!(parse_percent_bp("0,01"), Some(1));
        assert_eq!(parse_percent_bp("100"), Some(10_000));
        assert_eq!(parse_percent_bp("100,01"), None);
        assert_eq!(parse_percent_bp("19,001"), None);
        assert_eq!(parse_percent_bp("1e2"), None);
        assert_eq!(parse_percent_bp("-1"), None);
    }

    #[test]
    fn rejects_invalid_prices_and_quantities() {
        let store = Store::open_in_memory().expect("store");
        let mut state = ProductsState::new();
        state.start_new();
        state.draft.name = "Kaffee".to_string();
        state.draft.price = "abc".to_string();
        state
            .save(&store, SAMPLE_NOW_MS)
            .expect("validation returns ok");
        assert_eq!(state.error, Some("products_error_price"));
        assert_eq!(state.view, ProductsView::Form);
        assert_eq!(store.product_count().expect("count"), 0);

        state.draft.price = "9,90".to_string();
        state.draft.tax_rate = "120".to_string();
        state
            .save(&store, SAMPLE_NOW_MS)
            .expect("validation returns ok");
        assert_eq!(state.error, Some("products_error_tax"));
        assert_eq!(store.product_count().expect("count"), 0);
    }

    #[test]
    fn search_filters_the_list_through_the_store() {
        let (store, mut state, _texts) = seeded();
        assert_eq!(state.products.len(), 2);

        let target = state.products[0].name.clone();
        state.query = target.clone();
        state.refresh(&store).expect("search");

        assert_eq!(state.products.len(), 1);
        assert_eq!(state.products[0].name, target);
    }

    #[test]
    fn renders_the_list_the_detail_and_the_form() {
        let (store, mut state, texts) = seeded();

        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("products_title")));
        assert!(painted.contains(texts.get("products_sample_product_a")));
        // The reference marks a low stock in the quantity pill, not in a separate status column.
        assert!(painted.contains("12 kg"));
        assert!(painted.contains(texts.get("products_new")));
        // The reference table lists category, purchase price, sale price and margin beside the
        // name, the SKU and the stock.
        for key in [
            "products_col_image",
            "products_col_category",
            "products_cost",
            "products_col_sale",
            "products_col_margin",
            "products_col_stock",
            "products_col_allocated",
            "products_col_actions",
        ] {
            assert!(painted.contains(texts.get(key)), "{key} header missing");
        }
        let first = state.products.first().expect("seeded product");
        let margin = Money::from_cents(first.price.cents() - first.cost_price.cents());
        assert!(painted.contains(&money(margin, &state.currency_symbol)));

        let id = state.products[0].id;
        state.select(id);
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("products_edit")));
        assert!(painted.contains(texts.get("products_stock_title")));
        assert!(painted.contains(texts.get("products_stock_in")));

        state.start_edit();
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("products_save")));
        assert!(painted.contains(texts.get("products_tax")));
    }

    #[test]
    fn counts_the_units_handed_to_customers_from_the_counter_sales() {
        let (store, mut state, _texts) = seeded();
        let product = state.products[0].clone();
        assert_eq!(state.sold.get(&product.id).copied().unwrap_or(0), 0);

        let order = PosOrder {
            id: Uuid::new_v4(),
            receipt_number: "BON-0001".to_string(),
            contact_id: None,
            payment_method: PaymentMethod::Cash,
            paid_at: SAMPLE_NOW_MS,
            currency_symbol: "€".to_string(),
            note: None,
            tax_total_override_cents: None,
            cash_given: None,
            discount_bp: 0,
            lines: vec![PosOrderLine {
                product_id: Some(product.id),
                description: product.name.clone(),
                quantity_milli: 3_000,
                unit_price: product.price,
                tax_rate_bp: product.tax_rate_bp,
            }],
            legacy_id: None,
        };
        // The reference counts the units of the non-cancelled invoices, and a counter sale writes
        // its own invoice with the product link, so the checkout hands both over.
        let mut customer = socdof_core::domain::contact::Contact::new(
            socdof_core::domain::contact::ContactKind::Company,
            SAMPLE_NOW_MS,
        );
        customer.name = Some("Laufkunde".to_string());
        store.insert_contact(&customer).expect("contact");
        let invoice = socdof_core::domain::invoice::Invoice {
            id: Uuid::new_v4(),
            number: "BON-0001".to_string(),
            contact_id: customer.id,
            status: socdof_core::domain::invoice::InvoiceStatus::Sent,
            issued_at: SAMPLE_NOW_MS,
            due_at: SAMPLE_NOW_MS,
            currency_symbol: "€".to_string(),
            note: None,
            tax_total_override_cents: None,
            subject: None,
            sdi: Default::default(),
            channel: Default::default(),
            lines: vec![socdof_core::domain::invoice::InvoiceLine {
                description: product.name.clone(),
                quantity_milli: 3_000,
                unit_price: product.price,
                tax_rate_bp: product.tax_rate_bp,
                discount_bp: 0,
                product_id: Some(product.id),
            }],
        };
        store
            .pos_checkout(&order, Some(&invoice))
            .expect("checkout");

        state.refresh(&store).expect("refresh");
        assert_eq!(state.sold.get(&product.id).copied(), Some(3));
        let painted = render(&mut state, &store);
        assert!(painted.contains(&format!("3 {}", product.unit)));
    }

    #[test]
    fn keeps_the_catalogue_links_through_the_draft() {
        let mut product = Product::new("Kaffee", 0);
        product.sku = "KAF-1".to_string();
        product.price = Money::from_cents(1_299);
        product.barcode = Some("1234567890123".to_string());
        product.asin = Some("B08N5WRWNW".to_string());
        product.web_link = Some("https://www.amazon.de/dp/B08N5WRWNW".to_string());
        product.source_domain = Some("Amazon (DE)".to_string());

        let mut draft = ProductDraft::from_product(&product);
        assert_eq!(draft.asin, "B08N5WRWNW");
        assert_eq!(draft.source_domain, "Amazon (DE)");
        draft.asin = format!(" {} ", draft.asin);
        let saved = draft.to_product(Some(&product), 5).expect("product");
        assert_eq!(saved.asin.as_deref(), Some("B08N5WRWNW"));
        assert_eq!(
            saved.web_link.as_deref(),
            Some("https://www.amazon.de/dp/B08N5WRWNW")
        );
        assert_eq!(saved.barcode.as_deref(), Some("1234567890123"));

        let mut draft = ProductDraft::from_product(&product);
        draft.asin = "  ".to_string();
        draft.web_link.clear();
        let saved = draft.to_product(Some(&product), 6).expect("product");
        assert_eq!(saved.asin, None);
        assert_eq!(saved.web_link, None);
    }

    #[test]
    fn label_and_reorder_use_the_domain_logic() {
        let (store, mut state, texts) = seeded();
        let id = state.products[0].id;
        state.select(id);
        state.open_label();
        assert!(state.label_open);
        let label = state.label.clone().expect("label");
        assert_eq!(label.sku, state.products[0].sku);
        assert!(!label.payload.is_empty());
        assert_eq!(state.label_format, LabelFormat::Standard);
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("products_label_title")));

        state.label_open = false;
        state.open_reorder();
        assert!(state.reorder_open);
        let plan = state.reorder.clone().expect("plan");
        assert_eq!(plan.lines.len(), plan.stats().low_stock_count);
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("products_reorder_title")));
    }

    #[test]
    fn filters_the_catalogue_by_category_and_low_stock() {
        let (store, mut state, texts) = seeded();
        let category = texts.get("products_sample_category").to_string();
        assert_eq!(state.categories(), vec![category.clone()]);
        assert_eq!(state.low_stock_count(), 1);
        assert_eq!(state.visible_products().len(), 2);

        state.set_filter(ProductsFilter::LowStock);
        let visible = state.visible_products();
        assert_eq!(visible.len(), 1);
        assert!(visible[0].needs_reorder());
        let painted = render(&mut state, &store);
        assert!(painted.contains(&format!("{} (1)", texts.get("products_filter_low_stock"))));

        state.set_filter(ProductsFilter::Category("Fehlend".to_string()));
        assert!(state.visible_products().is_empty());
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("products_filter_hint")));

        state.set_filter(ProductsFilter::All);
        assert_eq!(state.visible_products().len(), 2);

        // A product without a category groups under the localised general category.
        let mut extra = Product::new("Ohne Kategorie", SAMPLE_NOW_MS);
        extra.sku = "C-1".to_string();
        store.insert_product(&extra).expect("extra");
        let mut fresh = ProductsState::new();
        fresh.refresh(&store).expect("refresh");
        assert!(fresh.categories().contains(&String::new()));
        fresh.set_filter(ProductsFilter::Category(String::new()));
        assert_eq!(fresh.visible_products().len(), 1);
        assert_eq!(
            category_label(&texts, ""),
            texts.get("products_category_general")
        );
    }

    #[test]
    fn duplicates_a_product_as_a_copy_with_empty_stock() {
        let (store, mut state, texts) = seeded();
        let original = state
            .products
            .iter()
            .find(|product| !product.needs_reorder())
            .cloned()
            .expect("stocked product");
        state.select(original.id);

        state
            .duplicate_selected(
                &store,
                texts.get("products_copy_name_suffix"),
                SAMPLE_NOW_MS,
            )
            .expect("duplicate");

        assert!(state.error.is_none());
        assert_eq!(state.status, Some("products_duplicated"));
        assert_eq!(state.view, ProductsView::Detail);
        let copy = state.current().cloned().expect("copy");
        assert_ne!(copy.id, original.id);
        assert_eq!(
            copy.name,
            format!(
                "{}{}",
                original.name,
                texts.get("products_copy_name_suffix")
            )
        );
        assert_eq!(copy.sku, format!("{}-COPY", original.sku));
        assert_eq!(copy.stock, 0);
        assert_eq!(copy.category, original.category);
        assert_eq!(copy.price, original.price);
        assert_eq!(copy.cost_price, original.cost_price);
        assert_eq!(store.product_count().expect("count"), 3);
    }

    #[test]
    fn imports_product_data_from_a_link() {
        let (_store, mut state, texts) = seeded();
        state.start_new();
        state.link_input =
            "https://www.amazon.de/Kaffee-Vollautomat-Edelstahl/dp/B08N5WRWNW".to_string();
        state.import_link(&texts);

        assert_eq!(state.link_note, Some("products_link_applied"));
        assert_eq!(state.draft.name, "Kaffee Vollautomat Edelstahl");
        assert_eq!(state.draft.sku, "AMZ-B08N5WRWNW");
        assert_eq!(state.draft.asin, "B08N5WRWNW");
        assert_eq!(state.draft.source_domain, "Amazon (DE)");
        assert_eq!(state.draft.web_link, state.link_input);
        assert_eq!(
            state.draft.category,
            texts.get("products_link_category_amazon")
        );
        assert_eq!(
            state.draft.description,
            format!("{} Amazon (DE)", texts.get("products_link_imported_from"))
        );

        // A SKU that is already in use survives the import; an auto-generated one does not.
        state.draft.sku = "EIGEN-1".to_string();
        state.import_link(&texts);
        assert_eq!(state.draft.sku, "EIGEN-1");

        // Shop links fall back to the localised generic name.
        state.link_input = "https://example.com/artikel-1".to_string();
        state.import_link(&texts);
        assert_eq!(state.draft.name, "Artikel 1");
        assert_eq!(state.draft.source_domain, "example.com");
        assert_eq!(
            state.draft.category,
            texts.get("products_link_category_shop")
        );

        // An unrecognised link keeps every field and reports the failure.
        state.link_input = "kein link".to_string();
        let name = state.draft.name.clone();
        state.import_link(&texts);
        assert_eq!(state.link_note, Some("products_link_invalid"));
        assert_eq!(state.draft.name, name);
        assert_eq!(state.draft.source_domain, "example.com");
    }

    #[test]
    fn seeding_is_idempotent_and_books_stock() {
        let (store, _state, texts) = seeded();
        seed_products(&store, &texts).expect("second seed");
        assert_eq!(store.product_count().expect("count"), 2);
        let products = store.list_products().expect("list");
        assert_eq!(
            products.iter().map(|product| product.stock).sum::<i64>(),
            62
        );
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
    fn stores_an_uploaded_product_image_offline_and_removes_it() {
        let (store, mut state, _texts) = seeded();
        state.start_new();
        state.draft.name = "Bildartikel".to_string();
        state.draft.sku = "IMG-1".to_string();
        state.draft.price = "9,90".to_string();
        assert!(state.set_image_bytes(&sample_png()));
        assert!(state.error.is_none());
        assert!(state.draft.image_url.starts_with("data:image/png;base64,"));

        state.save(&store, SAMPLE_NOW_MS).expect("save");
        assert_eq!(state.view, ProductsView::Detail);
        let stored = state.current().cloned().expect("saved");
        assert!(stored.has_image());
        assert_eq!(
            stored.image_url.as_deref(),
            Some(state.draft.image_url.as_str())
        );
        assert_eq!(
            store
                .find_product(stored.id)
                .expect("find")
                .expect("product")
                .image_url,
            stored.image_url
        );

        // Reopening the form shows the stored picture; removing it clears the column.
        state.start_edit();
        assert_eq!(state.draft.image_url, stored.image_url.clone().unwrap());
        state.clear_image();
        assert!(state.draft.image_url.is_empty());
        assert!(state.error.is_none());
        state.save(&store, SAMPLE_NOW_MS + 1).expect("save cleared");
        let cleared = store
            .find_product(stored.id)
            .expect("find")
            .expect("product");
        assert_eq!(cleared.image_url, None);
        assert!(!cleared.has_image());
    }

    #[test]
    fn rejects_oversized_and_unreadable_product_images() {
        let (_store, mut state, _texts) = seeded();
        state.start_new();
        let oversized = vec![0u8; socdof_core::domain::product::MAX_IMAGE_BYTES + 1];
        assert!(!state.set_image_bytes(&oversized));
        assert_eq!(state.error, Some("products_image_too_large"));
        assert!(state.draft.image_url.is_empty());

        assert!(!state.set_image_bytes(b"kein Bild"));
        assert_eq!(state.error, Some("products_image_invalid"));
        assert!(state.draft.image_url.is_empty());

        state.clear_image();
        assert_eq!(state.error, None);
    }
}
