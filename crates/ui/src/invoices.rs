//! Invoices module screen: the Phase 6 billing document.
//!
//! The screen works on the core store: list and search through [`Store::list_invoices`]/
//! [`Store::search_invoices`], writes through [`Store::insert_invoice`], [`Store::update_invoice`]
//! and [`Store::delete_invoice`], and moves the lifecycle through [`Store::set_invoice_status`].
//! Validation stays in the domain ([`socdof_core::domain::invoice::Invoice::validate`]); the screen
//! maps the returned snake_case codes to catalogue keys, so invalid input never reaches the
//! database.
//!
//! Views are list, detail and form. Every control registers in the shared [`FocusState`], every
//! visible string comes from the catalogue and all painting uses the design tokens.

use egui::{Align, Context, Layout, Rect, RichText, Rounding, Sense, Stroke, Vec2};
use socdof_core::date;
use socdof_core::document_layout;
use socdof_core::domain::contact::{Contact, ContactKind};
use socdof_core::domain::fattura_import::{self, ImportError, ImportedFattura};
use socdof_core::domain::fleet::{FleetTrip, FleetVehicle};
use socdof_core::domain::invoice::{Invoice, InvoiceLine, InvoiceStatus};
use socdof_core::domain::offer::{Offer, OfferStatus};
use socdof_core::domain::product::Product;
use socdof_core::domain::recurring_invoice::{RecurringInterval, RecurringInvoice};
use socdof_core::domain::recurring_offer::RecurringOffer;
use socdof_core::money::Money;
use socdof_core::store::Store;
use uuid::Uuid;

use crate::components::{
    badge, button, card, empty_state, modal, search_field_reserved, table_cell, table_columns,
    ButtonVariant, Tone, TABLE_ROW_HEIGHT,
};
use crate::controls::{
    date_field, select, text_field, DateFieldLabels, DateFieldState, PopupState,
};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::icons::Icon;
use crate::invoice_actions::{self, InvoiceActions};
use crate::invoice_templates::{self, InvoiceTemplatesState};
use crate::theme::Theme;
use crate::tokens::{with_alpha, FONT_BODY, FONT_SMALL, FONT_TITLE};

/// Fixed timestamp of the sample invoices, shared with the other module fixtures.
pub const SAMPLE_NOW_MS: i64 = crate::dashboard::SAMPLE_NOW_MS;

/// Length of one day in milliseconds.
const DAY_MS: i64 = 24 * 60 * 60 * 1_000;

/// Payment term of a new invoice.
const DUE_DAYS: i64 = 14;

/// Draft contact index that means no recipient is selected.
pub const NO_CONTACT: usize = usize::MAX;

/// Document kind shown by the list view.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DocumentTab {
    /// Invoices journal (default).
    #[default]
    Invoices,
    /// Document list of offers.
    Offers,
    /// Recurring invoice schedules.
    Recurring,
    /// Recurring offer schedules.
    RecurringOffers,
}

/// Editable values of one recurring invoice schedule in the foreground dialog.
#[derive(Debug, Clone, PartialEq)]
pub struct RecurringEditor {
    /// Invoice copied as the template.
    pub template_invoice: Option<Uuid>,
    /// Display name of the series.
    pub name: String,
    /// Next issue date in form format (`TT.MM.JJJJ`).
    pub next_run: String,
    /// Cadence of the series.
    pub interval: RecurringInterval,
    /// Catalogue key of the validation or storage error.
    pub error: Option<&'static str>,
}

/// Editable values of one recurring offer schedule in the foreground dialog.
#[derive(Debug, Clone, PartialEq)]
pub struct RecurringOfferEditor {
    /// Offer copied as the template.
    pub template_offer: Option<Uuid>,
    /// Display name of the series.
    pub name: String,
    /// Next issue date in form format (`TT.MM.JJJJ`).
    pub next_run: String,
    /// Cadence of the series.
    pub interval: RecurringInterval,
    /// Catalogue key of the validation or storage error.
    pub error: Option<&'static str>,
}

/// Editable values of one offer in the foreground editor dialog.
#[derive(Debug, Clone, PartialEq)]
pub struct OfferEditor {
    /// Stored offer being edited; `None` while creating a new one.
    pub id: Option<Uuid>,
    /// Offer number from the offer series.
    pub number: String,
    /// Index into the loaded contacts.
    pub contact: usize,
    /// Offer date in form format (`TT.MM.JJJJ`).
    pub issued: String,
    /// Last valid day in form format (`TT.MM.JJJJ`).
    pub valid_until: String,
    /// Subject line of the offer.
    pub subject: String,
    /// Optional note printed above the totals.
    pub note: String,
    /// Positions of the offer.
    pub lines: Vec<InvoiceLineDraft>,
    /// Dropdown state of the recipient select.
    pub contact_popup: PopupState,
    /// Catalogue key of the validation or storage error.
    pub error: Option<&'static str>,
}

/// State of the conversion confirmation dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferConvert {
    /// Offer that is about to be converted.
    pub offer_id: Uuid,
    /// Catalogue key of the last conversion error.
    pub error: Option<&'static str>,
}

/// State of the offer preview and print dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferPreview {
    /// Offer shown in the preview.
    pub offer_id: Uuid,
    /// Target file of the PDF print.
    pub path: String,
    /// Message shown inside the dialog.
    pub notice: Option<String>,
}

/// View currently shown by the invoices screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum InvoicesView {
    /// Searchable list of all invoices.
    #[default]
    List,
    /// Detail of the selected invoice with totals and status actions.
    Detail,
    /// Create or edit form with the positions.
    Form,
}

impl InvoicesView {
    /// Catalogue key of the view title.
    pub fn title_key(self) -> &'static str {
        match self {
            InvoicesView::List => "invoices_title",
            InvoicesView::Detail => "invoices_detail_title",
            InvoicesView::Form => "invoices_form_title",
        }
    }
}

/// Editable values of one invoice position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceLineDraft {
    /// Description printed on the invoice.
    pub description: String,
    /// Quantity in whole units or decimals, as entered.
    pub quantity: String,
    /// Net unit price as entered.
    pub unit_price: String,
    /// Tax rate in percent as entered.
    pub tax_rate: String,
    /// Discount in percent as entered, `0` when none.
    pub discount: String,
    /// Catalogue product this position sells; `None` for a free-text position.
    pub product: Option<Uuid>,
}

impl Default for InvoiceLineDraft {
    fn default() -> Self {
        Self {
            description: String::new(),
            quantity: "1".to_string(),
            unit_price: String::new(),
            tax_rate: "19".to_string(),
            discount: "0".to_string(),
            product: None,
        }
    }
}

impl InvoiceLineDraft {
    /// Fills the draft from a stored position.
    pub fn from_line(line: &InvoiceLine) -> Self {
        Self {
            description: line.description.clone(),
            quantity: milli_text(line.quantity_milli),
            unit_price: line.unit_price.to_decimal_string(),
            tax_rate: percent_text(line.tax_rate_bp),
            discount: percent_text(line.discount_bp),
            product: line.product_id,
        }
    }

    fn to_line(&self) -> Result<InvoiceLine, &'static str> {
        if self.description.trim().is_empty() {
            return Err("invoices_error_line_description");
        }
        let quantity_milli = parse_quantity(&self.quantity).ok_or("invoices_error_quantity")?;
        let unit_price = Money::parse(&self.unit_price).ok_or("invoices_error_price")?;
        if unit_price.cents() < 0 {
            return Err("invoices_error_price");
        }
        let tax_rate_bp = parse_percent_bp(&self.tax_rate).ok_or("invoices_error_tax")?;
        let discount_bp = if self.discount.trim().is_empty() {
            0
        } else {
            parse_percent_bp(&self.discount).ok_or("invoices_error_discount")?
        };

        Ok(InvoiceLine {
            description: self.description.trim().to_string(),
            quantity_milli,
            unit_price,
            tax_rate_bp,
            discount_bp,
            product_id: self.product,
        })
    }
}

/// Editable values of one invoice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceDraft {
    /// Human readable number, unique per company.
    pub number: String,
    /// Index into the loaded contacts.
    pub contact: usize,
    /// Invoice date as it is shown in the form (`TT.MM.JJJJ`, ISO also accepted on save).
    pub issued: String,
    /// Due date, same format as the invoice date.
    pub due: String,
    /// Subject line printed on the document and the letterhead.
    pub subject: String,
    /// Optional note printed above the totals.
    pub note: String,
    /// Transfer format of the Italian e-invoice (`FPR12` or `FPA12`).
    pub sdi_format: String,
    /// Codice Destinatario (SdI).
    pub sdi_recipient: String,
    /// Certified e-mail (PEC) used for delivery.
    pub sdi_pec: String,
    /// Codice Identificativo Gara.
    pub sdi_cig: String,
    /// Codice Unico di Progetto.
    pub sdi_cup: String,
    /// Imposta di bollo (2,00 € stamp duty).
    pub sdi_bollo: bool,
    /// Sales channel the invoice came through.
    pub channel: socdof_core::domain::invoice::InvoiceChannel,
    /// Positions of the invoice.
    pub lines: Vec<InvoiceLineDraft>,
}

impl Default for InvoiceDraft {
    fn default() -> Self {
        Self {
            number: String::new(),
            contact: 0,
            issued: String::new(),
            due: String::new(),
            subject: String::new(),
            note: String::new(),
            sdi_format: "FPR12".to_string(),
            sdi_recipient: String::new(),
            sdi_pec: String::new(),
            sdi_cig: String::new(),
            sdi_cup: String::new(),
            sdi_bollo: false,
            channel: Default::default(),
            lines: vec![InvoiceLineDraft::default()],
        }
    }
}

/// Day field text as the reference shows it (`04.12.2026`).
fn iso_day(ms: i64) -> String {
    date::format_date(ms)
}

/// Reads a day field written either as `DD.MM.YYYY` (what the form shows) or as `YYYY-MM-DD`.
fn parse_day(text: &str) -> Option<i64> {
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

/// Reads an ISO day (`2026-12-13`) into the form format (`13.12.2026`); `None` when invalid.
fn form_day(text: &str) -> Option<String> {
    let trimmed = text.trim();
    let (year, rest) = trimmed.split_once('-')?;
    let (month, day) = rest.split_once('-')?;
    if day.contains('-') {
        return None;
    }
    let year: i64 = year.parse().ok()?;
    let month: u32 = month.parse().ok()?;
    let day: u32 = day.parse().ok()?;
    let millis = date::days_from_civil(year, month, day) * DAY_MS;
    (date::civil_from_millis(millis) == (year, month, day)).then(|| date::format_date(millis))
}

/// Index of the stored customer named in an imported document, `None` when no contact matches.
fn contact_index(contacts: &[Contact], customer: &str) -> Option<usize> {
    let wanted = customer.trim().to_lowercase();
    if wanted.is_empty() {
        return None;
    }
    contacts.iter().position(|contact| {
        [contact.company_name.as_deref(), contact.name.as_deref()]
            .into_iter()
            .flatten()
            .any(|value| value.trim().to_lowercase() == wanted)
    })
}

/// Supplier and customer of an imported document, shown above the form.
fn describe_source(document: &ImportedFattura) -> String {
    match (document.vendor.name.trim(), document.customer_name.trim()) {
        ("", "") => String::new(),
        (vendor, "") => vendor.to_string(),
        ("", customer) => customer.to_string(),
        (vendor, customer) => format!("{vendor} → {customer}"),
    }
}

impl InvoiceDraft {
    /// Fills the draft from a stored invoice.
    pub fn from_invoice(invoice: &Invoice, contacts: &[Contact]) -> Self {
        Self {
            number: invoice.number.clone(),
            contact: contacts
                .iter()
                .position(|contact| contact.id == invoice.contact_id)
                .unwrap_or(0),
            issued: iso_day(invoice.issued_at),
            due: iso_day(invoice.due_at),
            subject: invoice.subject.clone().unwrap_or_default(),
            note: invoice.note.clone().unwrap_or_default(),
            sdi_format: if invoice.sdi.format.trim().is_empty() {
                "FPR12".to_string()
            } else {
                invoice.sdi.format.clone()
            },
            sdi_recipient: invoice.sdi.recipient_code.clone(),
            sdi_pec: invoice.sdi.pec.clone(),
            sdi_cig: invoice.sdi.cig.clone(),
            sdi_cup: invoice.sdi.cup.clone(),
            sdi_bollo: invoice.sdi.bollo_virtuale,
            channel: invoice.channel,
            lines: invoice
                .lines
                .iter()
                .map(InvoiceLineDraft::from_line)
                .collect(),
        }
    }

    /// Builds the invoice to store; `base` keeps id, dates, currency and status when editing.
    pub fn to_invoice(
        &self,
        base: Option<&Invoice>,
        contacts: &[Contact],
        now: i64,
    ) -> Result<Invoice, &'static str> {
        let contact = contacts.get(self.contact).ok_or("invoices_error_contact")?;
        if self.number.trim().is_empty() {
            return Err("invoices_error_number");
        }
        if self.lines.is_empty() {
            return Err("invoices_error_lines");
        }

        let mut lines = Vec::with_capacity(self.lines.len());
        for line in &self.lines {
            lines.push(line.to_line()?);
        }

        let issued_at = parse_day(&self.issued).ok_or("invoices_error_date")?;
        let due_at = parse_day(&self.due).ok_or("invoices_error_due")?;
        if due_at < issued_at {
            return Err("invoices_error_due");
        }
        let sdi_format = match self.sdi_format.trim() {
            "" | "FPR12" => "FPR12",
            "FPA12" => "FPA12",
            _ => return Err("invoices_error_sdi_format"),
        };
        let sdi_recipient = self.sdi_recipient.trim().to_uppercase();
        if sdi_recipient.len() > 7 {
            return Err("invoices_error_sdi_recipient");
        }
        let sdi_pec = self.sdi_pec.trim().to_string();
        if !sdi_pec.is_empty() && !sdi_pec.contains('@') {
            return Err("invoices_error_sdi_pec");
        }

        let mut invoice = match base {
            Some(invoice) => invoice.clone(),
            None => Invoice {
                id: Uuid::new_v4(),
                number: String::new(),
                contact_id: contact.id,
                status: InvoiceStatus::Draft,
                issued_at: now,
                due_at: now + DUE_DAYS * DAY_MS,
                currency_symbol: "€".to_string(),
                note: None,
                tax_total_override_cents: None,
                subject: None,
                sdi: Default::default(),
                channel: Default::default(),
                lines: Vec::new(),
            },
        };

        invoice.number = self.number.trim().to_string();
        invoice.contact_id = contact.id;
        invoice.issued_at = issued_at;
        invoice.due_at = due_at;
        invoice.subject = non_empty(&self.subject);
        invoice.note = non_empty(&self.note);
        invoice.channel = self.channel;
        invoice.sdi = socdof_core::domain::invoice::InvoiceSdi {
            format: sdi_format.to_string(),
            recipient_code: sdi_recipient,
            pec: sdi_pec,
            cig: self.sdi_cig.trim().to_string(),
            cup: self.sdi_cup.trim().to_string(),
            bollo_virtuale: self.sdi_bollo,
        };
        invoice.lines = lines;

        Ok(invoice)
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

/// Formats a money total while it counts up on first show; the settled string is exact.
fn counted_money(ui: &egui::Ui, id: egui::Id, symbol: &str, amount: Money) -> String {
    let target = amount.cents() as f64;
    let shown = crate::motion::count_up(ui.ctx(), id, target, crate::motion::COUNT_SECONDS);
    if (shown - target).abs() < f64::EPSILON {
        money(symbol, amount)
    } else {
        money(symbol, Money::from_cents(shown.round() as i64))
    }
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

/// Catalogue key of an invoice state, shared with the command palette badge.
pub(crate) fn status_key(status: InvoiceStatus) -> &'static str {
    match status {
        InvoiceStatus::Draft => "invoices_status_draft",
        InvoiceStatus::Sent => "invoices_status_sent",
        InvoiceStatus::Paid => "invoices_status_paid",
        InvoiceStatus::Overdue => "invoices_status_overdue",
        InvoiceStatus::Cancelled => "invoices_status_cancelled",
    }
}

fn status_tone(status: InvoiceStatus) -> Tone {
    match status {
        InvoiceStatus::Draft => Tone::Neutral,
        InvoiceStatus::Sent => Tone::Accent,
        InvoiceStatus::Paid => Tone::Success,
        InvoiceStatus::Overdue => Tone::Danger,
        InvoiceStatus::Cancelled => Tone::Warning,
    }
}

fn status_filter_key(status: InvoiceStatus) -> &'static str {
    match status {
        InvoiceStatus::Draft => "invoices_filter_draft",
        InvoiceStatus::Sent => "invoices_filter_sent",
        InvoiceStatus::Paid => "invoices_filter_paid",
        InvoiceStatus::Overdue => "invoices_filter_overdue",
        InvoiceStatus::Cancelled => "invoices_filter_cancelled",
    }
}

/// Draws one status chip with its count; the active chip uses the filled variant.
/// One tab of the segmented status control, drawn like `bg-white rounded-lg shadow-xs` in the
/// reference filter bar.
fn status_segment(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    label: &str,
    count: usize,
    selected: bool,
) -> bool {
    let text = format!("{label} ({count})");
    let galley = ui.painter().layout_no_wrap(
        text,
        egui::FontId::proportional(11.5),
        if selected {
            theme.palette.text
        } else {
            theme.palette.text_muted
        },
    );
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(galley.size().x + 14.0, 26.0), Sense::click());
    let focused = focus.register(response.id);
    if response.clicked() {
        focus.set_focus(Some(response.id));
    }
    if selected {
        ui.painter().rect(
            rect,
            Rounding::same(8.0),
            theme.palette.surface,
            Stroke::new(1.0_f32, theme.palette.border),
        );
    } else if response.hovered() || focused {
        ui.painter().rect_filled(
            rect,
            Rounding::same(8.0),
            with_alpha(theme.palette.surface, 120),
        );
    }
    ui.painter().galley(
        rect.center() - galley.size() / 2.0,
        galley,
        theme.palette.text,
    );
    response.clicked() || focus.activate(response.id)
}

/// Compact toolbar button with an icon, matching `px-3 py-2 text-xs rounded-xl` of the reference
/// filter bar.
fn toolbar_button(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    icon: Icon,
    label: &str,
    primary: bool,
    parity_id: &str,
) -> bool {
    let text_color = if primary {
        theme.palette.accent_on
    } else {
        theme.palette.text
    };
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        egui::FontId::new(12.0, crate::theme::semibold()),
        text_color,
    );
    let width = galley.size().x + 14.0 + 6.0 + 20.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click());
    let focused = focus.register(response.id);
    if response.clicked() {
        focus.set_focus(Some(response.id));
    }
    let (fill, stroke) = if primary {
        (
            if response.hovered() || focused {
                theme.accent.hover
            } else {
                theme.accent.base
            },
            Stroke::NONE,
        )
    } else {
        (
            theme.palette.surface,
            Stroke::new(1.0_f32, theme.palette.border),
        )
    };
    ui.painter().rect(rect, Rounding::same(10.0), fill, stroke);
    icon.draw(
        ui.painter(),
        Rect::from_center_size(
            egui::Pos2::new(rect.left() + 16.0, rect.center().y),
            Vec2::splat(14.0),
        ),
        if primary {
            theme.palette.accent_on
        } else {
            theme.accent.base
        },
        1.6,
    );
    ui.painter().galley(
        egui::Pos2::new(rect.left() + 27.0, rect.center().y - galley.size().y / 2.0),
        galley,
        text_color,
    );
    crate::parity::record("invoice-toolbar", parity_id, rect);
    if focused {
        ui.painter().rect_stroke(
            rect.expand(1.5),
            Rounding::same(11.0),
            Stroke::new(1.5_f32, theme.accent.base),
        );
    }
    response.clicked() || focus.activate(response.id)
}

/// Caption of the invoice journal card (`RECHNUNGSJOURNAL (0 EINTRÄGE)`).
fn journal_heading(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, count: usize) {
    ui.label(
        RichText::new(format!(
            "{} ({count} {})",
            texts.get("invoices_journal_title").to_uppercase(),
            texts.get("invoices_entries").to_uppercase()
        ))
        .size(11.0)
        .family(crate::theme::semibold())
        .color(theme.palette.text_muted),
    );
}

/// Header row of the journal, in the reference order (number, customer, date, due, status, gross,
/// actions).
fn table_head(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts) {
    if ui.available_width() < crate::components::FORM_STACK_WIDTH {
        return;
    }
    let gap = 16.0;
    let widths = table_columns(
        ui.available_width(),
        &[0.16, 0.22, 0.11, 0.11, 0.10, 0.18, 0.12],
        gap,
    );
    ui.spacing_mut().item_spacing.x = gap;
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        for (key, width) in [
            "invoices_col_number",
            "invoices_col_contact",
            "invoices_col_date",
            "invoices_col_due",
            "invoices_col_status",
            "invoices_col_gross",
            "invoices_col_actions",
        ]
        .into_iter()
        .zip(&widths)
        {
            table_cell(ui, *width, |ui| {
                ui.label(
                    RichText::new(texts.get(key))
                        .size(10.5)
                        .family(crate::theme::semibold())
                        .color(theme.palette.text_muted),
                );
            });
        }
    });
    ui.add_space(10.0);
}

fn suggest_number(invoices: &[Invoice], now: i64) -> String {
    let (year, _, _) = date::civil_from_millis(now);
    let prefix = format!("{year}-");
    let highest = invoices
        .iter()
        .filter_map(|invoice| invoice.number.strip_prefix(&prefix))
        .filter_map(|suffix| suffix.parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    format!("{prefix}{:04}", highest + 1)
}

/// Next free offer number of the year (`ANG/YYYY/NNNN`), taken from the loaded offers.
fn suggest_offer_number(offers: &[Offer], now: i64) -> String {
    let (year, _, _) = date::civil_from_millis(now);
    let prefix = format!("ANG/{year}/");
    let highest = offers
        .iter()
        .filter_map(|offer| offer.number.strip_prefix(&prefix))
        .filter_map(|suffix| suffix.parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    format!("{prefix}{:04}", highest + 1)
}

/// Catalogue key of an offer validation or storage code.
fn offer_validation_key(code: &str) -> &'static str {
    match code {
        "number_required" => "offers_error_number",
        "line_description_required" => "invoices_error_line_description",
        "line_quantity_invalid" => "invoices_error_quantity",
        "line_price_negative" => "invoices_error_price",
        "line_tax_rate_out_of_range" => "invoices_error_tax",
        "line_discount_out_of_range" => "invoices_error_discount",
        "offer_lines_required" => "offers_error_empty",
        "offer_already_converted" => "offers_error_already",
        _ => "offers_error_save",
    }
}

/// Catalogue key of an offer state badge.
pub(crate) fn offer_status_key(status: OfferStatus) -> &'static str {
    match status {
        OfferStatus::Draft => "offers_status_draft",
        OfferStatus::Converted => "offers_status_converted",
    }
}

fn offer_status_tone(status: OfferStatus) -> Tone {
    match status {
        OfferStatus::Draft => Tone::Neutral,
        OfferStatus::Converted => Tone::Success,
    }
}

fn draft_totals(draft: &InvoiceDraft) -> (Money, Money, Money) {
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

/// State of the invoices screen.
#[derive(Debug, Clone, PartialEq)]
pub struct InvoicesState {
    /// Search text; empty lists every invoice.
    pub query: String,
    /// Status filter of the list; `None` shows every status.
    pub status_filter: Option<InvoiceStatus>,
    /// Invoices matching the last loaded query.
    pub invoices: Vec<Invoice>,
    /// Customers selectable in the form.
    pub contacts: Vec<Contact>,
    /// Catalogue products selectable as a position.
    pub products: Vec<Product>,
    /// Fleet logbook trips selectable as a position.
    pub trips: Vec<FleetTrip>,
    /// Fleet vehicles used to resolve a trip contact.
    pub vehicles: Vec<FleetVehicle>,
    /// Kilometre rate in cents from the company profile; `None` when no rate is set.
    pub km_rate_cents: Option<i64>,
    /// Currency symbol of the company profile for rate and trip previews.
    pub currency: String,
    /// Frozen invoice recipients by invoice id, loaded with the list.
    pub invoice_recipients: std::collections::HashMap<Uuid, Contact>,
    /// Offers loaded with the list, newest first.
    pub offers: Vec<Offer>,
    /// Frozen offer recipients by offer id, loaded with the list.
    pub offer_recipients: std::collections::HashMap<Uuid, Contact>,
    /// Document kind shown by the list view.
    pub document_tab: DocumentTab,
    /// Offer status filter of the document list; `None` shows every status.
    pub offer_filter: Option<OfferStatus>,
    /// Open foreground offer editor dialog.
    pub offer_editor: Option<OfferEditor>,
    /// Open foreground conversion dialog.
    pub offer_convert: Option<OfferConvert>,
    /// Open foreground preview and print dialog of an offer.
    pub offer_preview: Option<OfferPreview>,
    /// Loaded recurring invoice schedules.
    pub recurring: Vec<RecurringInvoice>,
    /// Open foreground dialog for a new recurring invoice schedule.
    pub recurring_editor: Option<RecurringEditor>,
    /// Schedule waiting for delete confirmation.
    pub recurring_delete: Option<Uuid>,
    /// Loaded recurring offer schedules.
    pub recurring_offers: Vec<RecurringOffer>,
    /// Open foreground dialog for a new recurring offer schedule.
    pub recurring_offer_editor: Option<RecurringOfferEditor>,
    /// Offer schedule waiting for delete confirmation.
    pub recurring_offer_delete: Option<Uuid>,
    /// Invoice number of the last successful conversion, shown in the success badge.
    pub converted_invoice_number: Option<String>,
    /// Customer labels by contact id, rebuilt on every refresh so the list needs no scan.
    pub contact_labels: std::collections::HashMap<Uuid, String>,
    /// Selected invoice, shown by the detail view.
    pub selected: Option<Uuid>,
    /// Current view.
    pub view: InvoicesView,
    /// Editable values of the form.
    pub draft: InvoiceDraft,
    /// Dropdown state of the customer select.
    pub contact_popup: PopupState,
    /// Dropdown state of the SdI transfer format select.
    pub sdi_format_popup: PopupState,
    /// Popup of the sales channel select in the form.
    pub channel_popup: PopupState,
    /// Calendar page and popup state of the invoice date.
    pub issued_date: DateFieldState,
    /// Calendar page and popup state of the due date.
    pub due_date: DateFieldState,
    /// Whether the company profile has the fields a legal invoice needs.
    pub company_complete: bool,
    /// Set when the master-data banner asked for the settings screen.
    pub open_settings: bool,
    /// Dialogs of the detail view.
    pub actions: InvoiceActions,
    /// Print template manager.
    pub templates: InvoiceTemplatesState,
    /// Whether the delete confirmation is open.
    pub confirm_delete: bool,
    /// Whether the stock article picker dialog of the form is open.
    pub stock_picker_open: bool,
    /// Whether the logbook trip picker dialog of the form is open.
    pub trip_picker_open: bool,
    /// Set after a trip without a contact was added, to show the recipient hint.
    pub trip_without_contact: bool,
    /// Catalogue key of the validation or storage error.
    pub error: Option<&'static str>,
    /// Catalogue key of the last success message.
    pub status: Option<&'static str>,
    /// Set when the back button was activated.
    pub back: bool,
    /// Set when the toolbar asked for the FatturaPA file picker; the host opens it.
    pub import_request: bool,
    /// Draft handed from the detail view to the Editor module: title and formatted body.
    pub open_editor: Option<(String, String)>,
    /// Result of the last import: catalogue key and the detail it names, if any.
    pub import_feedback: Option<ImportFeedback>,
    /// Supplier and customer line of the last imported document, shown above the form.
    pub import_source: Option<String>,
    loaded_query: String,
    reload: bool,
}

impl Default for InvoicesState {
    fn default() -> Self {
        Self {
            query: String::new(),
            status_filter: None,
            invoices: Vec::new(),
            contacts: Vec::new(),
            products: Vec::new(),
            trips: Vec::new(),
            vehicles: Vec::new(),
            km_rate_cents: Some(50),
            currency: "€".to_string(),
            invoice_recipients: std::collections::HashMap::new(),
            offers: Vec::new(),
            offer_recipients: std::collections::HashMap::new(),
            document_tab: DocumentTab::Invoices,
            offer_filter: None,
            offer_editor: None,
            offer_convert: None,
            offer_preview: None,
            recurring: Vec::new(),
            recurring_editor: None,
            recurring_delete: None,
            recurring_offers: Vec::new(),
            recurring_offer_editor: None,
            recurring_offer_delete: None,
            converted_invoice_number: None,
            contact_labels: std::collections::HashMap::new(),
            selected: None,
            view: InvoicesView::List,
            draft: InvoiceDraft::default(),
            contact_popup: PopupState::default(),
            sdi_format_popup: PopupState::default(),
            channel_popup: PopupState::default(),
            issued_date: DateFieldState::default(),
            due_date: DateFieldState::default(),
            company_complete: true,
            open_settings: false,
            actions: InvoiceActions::default(),
            templates: InvoiceTemplatesState::new(),
            confirm_delete: false,
            stock_picker_open: false,
            trip_picker_open: false,
            trip_without_contact: false,
            error: None,
            status: None,
            back: false,
            import_request: false,
            open_editor: None,
            import_feedback: None,
            import_source: None,
            loaded_query: String::new(),
            reload: true,
        }
    }
}

/// Message of the FatturaPA import: the catalogue key of the sentence and the detail it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportFeedback {
    /// Catalogue key of the sentence.
    pub key: &'static str,
    /// Missing section, rejected value or document number; empty when the key alone is enough.
    pub detail: String,
}

impl ImportFeedback {
    /// Whether this message reports a failure.
    pub fn is_error(&self) -> bool {
        self.key.starts_with("invoices_import_error_") || self.key == "invoices_import_cancelled"
    }
}

impl InvoicesState {
    /// Creates an empty screen; the first [`InvoicesState::refresh`] loads the list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reloads the list when the query changed or a write invalidated it.
    pub fn refresh(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        if !self.reload && self.loaded_query == self.query {
            return Ok(());
        }

        self.invoices = if self.query.trim().is_empty() {
            store.list_invoices()?
        } else {
            store.search_invoices(&self.query)?
        };
        self.contacts = store.list_contacts()?;
        self.products = store.list_products()?;
        self.trips = store.fleet_trips()?;
        self.vehicles = store.fleet_vehicles()?;
        self.invoice_recipients = store.invoice_recipients()?;
        self.offers = store.list_offers()?;
        self.offer_recipients = store.offer_recipients()?;
        self.recurring = store.recurring_invoices()?;
        self.recurring_offers = store.recurring_offers()?;
        // Same condition as `company.complete_details_*` in the reference: a printed invoice needs
        // a street, a postal town and either a tax id or a bank account.
        let company = store.company_profile()?;
        self.currency = company.currency.clone();
        self.km_rate_cents = company.fleet_km_rate_cents;
        self.company_complete = !company.street.trim().is_empty()
            && !company.zip_city.trim().is_empty()
            && (!company.tax_id.trim().is_empty() || !company.iban.trim().is_empty());
        self.templates.ensure_loaded(store);
        self.contact_labels = self
            .contacts
            .iter()
            .map(|contact| (contact.id, contact_label(contact)))
            .collect();
        self.loaded_query = self.query.clone();
        self.reload = false;
        Ok(())
    }

    /// Marks the list dirty after another module creates an invoice.
    pub fn invalidate(&mut self) {
        self.reload = true;
    }

    /// Selected invoice, if it is still part of the loaded list.
    pub fn current(&self) -> Option<&Invoice> {
        self.selected
            .and_then(|id| self.invoices.iter().find(|invoice| invoice.id == id))
    }

    /// Opens the detail view of an invoice.
    pub fn select(&mut self, id: Uuid) {
        self.selected = Some(id);
        self.view = InvoicesView::Detail;
    }

    /// Sets the status chip of the list.
    pub fn filter_status(&mut self, status: Option<InvoiceStatus>) {
        self.status_filter = status;
    }

    /// Number of loaded invoices in the given status, printed on its chip.
    pub fn status_count(&self, status: InvoiceStatus) -> usize {
        self.invoices
            .iter()
            .filter(|invoice| invoice.status == status)
            .count()
    }

    /// Loaded invoices passing the status filter, in store order.
    pub fn visible_invoices(&self) -> Vec<&Invoice> {
        self.invoices
            .iter()
            .filter(|invoice| {
                self.status_filter
                    .map_or(true, |status| invoice.status == status)
            })
            .collect()
    }

    /// Recipient of an invoice as saved: the frozen snapshot first, the live contact as fallback.
    pub fn recipient_for(&self, invoice: &Invoice) -> Option<&Contact> {
        self.invoice_recipients.get(&invoice.id).or_else(|| {
            self.contacts
                .iter()
                .find(|contact| contact.id == invoice.contact_id)
        })
    }

    /// Customer label of an invoice, taken from its frozen recipient.
    pub fn recipient_label(&self, invoice: &Invoice) -> String {
        self.recipient_for(invoice)
            .map(contact_label)
            .unwrap_or_else(|| contact_name(&self.contacts, invoice.contact_id))
    }

    /// Recipient of an offer as saved: the frozen snapshot first, the live contact as fallback.
    pub fn offer_recipient_for(&self, offer: &Offer) -> Option<&Contact> {
        self.offer_recipients.get(&offer.id).or_else(|| {
            self.contacts
                .iter()
                .find(|contact| contact.id == offer.contact_id)
        })
    }

    /// Customer label of an offer, taken from its frozen recipient.
    pub fn offer_recipient_label(&self, offer: &Offer) -> String {
        self.offer_recipient_for(offer)
            .map(contact_label)
            .unwrap_or_else(|| contact_name(&self.contacts, offer.contact_id))
    }

    /// Customer label of a recurring schedule from the loaded contacts.
    pub fn recurring_recipient_label(&self, schedule: &RecurringInvoice) -> String {
        contact_name(&self.contacts, schedule.contact_id)
    }

    /// Opens the dialog for a new recurring invoice schedule.
    pub fn open_recurring_editor(&mut self, now: i64) {
        let template = self.invoices.first();
        let (template_id, name) = match template {
            Some(invoice) => (
                Some(invoice.id),
                invoice
                    .subject
                    .clone()
                    .filter(|text| !text.trim().is_empty())
                    .unwrap_or_else(|| format!("Serie {}", invoice.number)),
            ),
            None => (None, String::new()),
        };
        self.recurring_editor = Some(RecurringEditor {
            template_invoice: template_id,
            name,
            next_run: format_date(now),
            interval: RecurringInterval::Monthly,
            error: None,
        });
        self.error = None;
        self.status = None;
    }

    /// Saves the open recurring invoice dialog. Validation errors stay inside the dialog.
    pub fn save_recurring_editor(&mut self, store: &Store, now: i64) -> bool {
        let Some(editor) = self.recurring_editor.clone() else {
            return false;
        };
        let Some(template_id) = editor.template_invoice else {
            self.set_recurring_editor_error("recurring_error_template");
            return false;
        };
        let Some(template) = self
            .invoices
            .iter()
            .find(|invoice| invoice.id == template_id)
            .cloned()
        else {
            self.set_recurring_editor_error("recurring_error_template");
            return false;
        };
        if template.lines.is_empty() {
            self.set_recurring_editor_error("recurring_error_template_empty");
            return false;
        }
        if editor.name.trim().is_empty() {
            self.set_recurring_editor_error("recurring_error_name");
            return false;
        }
        let Some(next_run_at) = parse_day(&editor.next_run) else {
            self.set_recurring_editor_error("recurring_error_date");
            return false;
        };
        let schedule = RecurringInvoice {
            id: Uuid::new_v4(),
            name: editor.name.trim().to_string(),
            template_invoice_id: Some(template.id),
            contact_id: template.contact_id,
            currency_symbol: template.currency_symbol.clone(),
            subject: template.subject.clone(),
            note: template.note.clone(),
            lines: template.lines.clone(),
            interval: editor.interval,
            next_run_at,
            active: true,
            last_run_at: None,
            last_invoice_id: None,
            last_invoice_number: None,
            created_at: now,
        };
        match store.insert_recurring_invoice(&schedule) {
            Ok(()) => {
                self.recurring_editor = None;
                self.status = Some("recurring_created");
                self.error = None;
                self.reload = true;
                if self.refresh(store).is_err() {
                    self.error = Some("recurring_error_load");
                }
                true
            }
            Err(_) => {
                self.set_recurring_editor_error("recurring_error_load");
                false
            }
        }
    }

    fn set_recurring_editor_error(&mut self, key: &'static str) {
        if let Some(editor) = self.recurring_editor.as_mut() {
            editor.error = Some(key);
        }
    }

    /// Creates every invoice that is due across all active schedules.
    pub fn run_recurring_due(&mut self, store: &Store, now: i64) {
        match store.run_recurring_due(now) {
            Ok(created) => {
                self.status = Some(if created.is_empty() {
                    "recurring_ran_none"
                } else {
                    "recurring_ran"
                });
                self.error = None;
            }
            Err(_) => {
                self.status = None;
                self.error = Some("recurring_error_load");
            }
        }
        self.reload = true;
        let _ = self.refresh(store);
    }

    /// Creates one invoice from a schedule right now.
    pub fn run_recurring_now(&mut self, store: &Store, now: i64, id: Uuid) {
        match store.run_recurring_now(id, now) {
            Ok(_) => {
                self.status = Some("recurring_ran");
                self.error = None;
            }
            Err(_) => {
                self.status = None;
                self.error = Some("recurring_error_load");
            }
        }
        self.reload = true;
        let _ = self.refresh(store);
    }

    /// Pauses or resumes a recurring invoice schedule.
    pub fn toggle_recurring(&mut self, store: &Store, id: Uuid) {
        if let Some(mut schedule) = self.recurring.iter().find(|item| item.id == id).cloned() {
            schedule.active = !schedule.active;
            if store.update_recurring_invoice(&schedule).is_ok() {
                self.status = Some("recurring_saved");
                self.error = None;
            }
            self.reload = true;
            let _ = self.refresh(store);
        }
    }

    /// Deletes a recurring invoice schedule. Generated invoices stay.
    pub fn delete_recurring(&mut self, store: &Store, id: Uuid) {
        if store.delete_recurring_invoice(id).is_ok() {
            self.status = Some("recurring_deleted");
            self.error = None;
        }
        self.recurring_delete = None;
        self.reload = true;
        let _ = self.refresh(store);
    }

    /// Customer label of a recurring offer schedule from the loaded contacts.
    pub fn recurring_offer_recipient_label(&self, schedule: &RecurringOffer) -> String {
        contact_name(&self.contacts, schedule.contact_id)
    }

    /// Opens the dialog for a new recurring offer schedule.
    pub fn open_recurring_offer_editor(&mut self, now: i64) {
        let template = self
            .offers
            .iter()
            .find(|offer| !offer.lines.is_empty())
            .or_else(|| self.offers.first());
        let (template_id, name) = match template {
            Some(offer) => (
                Some(offer.id),
                offer
                    .subject
                    .clone()
                    .filter(|text| !text.trim().is_empty())
                    .unwrap_or_else(|| format!("Serie {}", offer.number)),
            ),
            None => (None, String::new()),
        };
        self.recurring_offer_editor = Some(RecurringOfferEditor {
            template_offer: template_id,
            name,
            next_run: format_date(now),
            interval: RecurringInterval::Monthly,
            error: None,
        });
        self.error = None;
        self.status = None;
    }

    /// Saves the open recurring offer dialog. Validation errors stay inside the dialog.
    pub fn save_recurring_offer_editor(&mut self, store: &Store, now: i64) -> bool {
        let Some(editor) = self.recurring_offer_editor.clone() else {
            return false;
        };
        let Some(template_id) = editor.template_offer else {
            self.set_recurring_offer_editor_error("recurring_offers_error_template");
            return false;
        };
        let Some(template) = self
            .offers
            .iter()
            .find(|offer| offer.id == template_id)
            .cloned()
        else {
            self.set_recurring_offer_editor_error("recurring_offers_error_template");
            return false;
        };
        if template.lines.is_empty() {
            self.set_recurring_offer_editor_error("recurring_offers_error_template_empty");
            return false;
        }
        if editor.name.trim().is_empty() {
            self.set_recurring_offer_editor_error("recurring_error_name");
            return false;
        }
        let Some(next_run_at) = parse_day(&editor.next_run) else {
            self.set_recurring_offer_editor_error("recurring_error_date");
            return false;
        };
        let schedule = RecurringOffer {
            id: Uuid::new_v4(),
            name: editor.name.trim().to_string(),
            template_offer_id: Some(template.id),
            contact_id: template.contact_id,
            currency_symbol: template.currency_symbol.clone(),
            subject: template.subject.clone(),
            note: template.note.clone(),
            lines: template.lines.clone(),
            interval: editor.interval,
            next_run_at,
            active: true,
            last_run_at: None,
            last_offer_id: None,
            last_offer_number: None,
            created_at: now,
        };
        match store.insert_recurring_offer(&schedule) {
            Ok(()) => {
                self.recurring_offer_editor = None;
                self.status = Some("recurring_offers_created");
                self.error = None;
                self.reload = true;
                if self.refresh(store).is_err() {
                    self.error = Some("recurring_error_load");
                }
                true
            }
            Err(_) => {
                self.set_recurring_offer_editor_error("recurring_error_load");
                false
            }
        }
    }

    fn set_recurring_offer_editor_error(&mut self, key: &'static str) {
        if let Some(editor) = self.recurring_offer_editor.as_mut() {
            editor.error = Some(key);
        }
    }

    /// Creates every offer that is due across all active schedules.
    pub fn run_recurring_offers_due(&mut self, store: &Store, now: i64) {
        match store.run_recurring_offers_due(now) {
            Ok(created) => {
                self.status = Some(if created.is_empty() {
                    "recurring_offers_ran_none"
                } else {
                    "recurring_offers_ran"
                });
                self.error = None;
            }
            Err(_) => {
                self.status = None;
                self.error = Some("recurring_error_load");
            }
        }
        self.reload = true;
        let _ = self.refresh(store);
    }

    /// Creates one offer from a schedule right now.
    pub fn run_recurring_offer_now(&mut self, store: &Store, now: i64, id: Uuid) {
        match store.run_recurring_offer_now(id, now) {
            Ok(_) => {
                self.status = Some("recurring_offers_ran");
                self.error = None;
            }
            Err(_) => {
                self.status = None;
                self.error = Some("recurring_error_load");
            }
        }
        self.reload = true;
        let _ = self.refresh(store);
    }

    /// Pauses or resumes a recurring offer schedule.
    pub fn toggle_recurring_offer(&mut self, store: &Store, id: Uuid) {
        if let Some(mut schedule) = self
            .recurring_offers
            .iter()
            .find(|item| item.id == id)
            .cloned()
        {
            schedule.active = !schedule.active;
            if store.update_recurring_offer(&schedule).is_ok() {
                self.status = Some("recurring_offers_saved");
                self.error = None;
            }
            self.reload = true;
            let _ = self.refresh(store);
        }
    }

    /// Deletes a recurring offer schedule. Generated offers stay.
    pub fn delete_recurring_offer(&mut self, store: &Store, id: Uuid) {
        if store.delete_recurring_offer(id).is_ok() {
            self.status = Some("recurring_offers_deleted");
            self.error = None;
        }
        self.recurring_offer_delete = None;
        self.reload = true;
        let _ = self.refresh(store);
    }

    /// Number of loaded offers in the given status, printed on its chip.
    pub fn offer_status_count(&self, status: OfferStatus) -> usize {
        self.offers
            .iter()
            .filter(|offer| offer.status == status)
            .count()
    }

    /// Loaded offers passing the status filter and the search text, in store order.
    pub fn visible_offers(&self) -> Vec<&Offer> {
        let query = self.query.trim().to_lowercase();
        self.offers
            .iter()
            .filter(|offer| {
                self.offer_filter
                    .map_or(true, |status| offer.status == status)
                    && (query.is_empty()
                        || offer.number.to_lowercase().contains(&query)
                        || self
                            .offer_recipient_label(offer)
                            .to_lowercase()
                            .contains(&query)
                        || offer
                            .subject
                            .as_deref()
                            .unwrap_or_default()
                            .to_lowercase()
                            .contains(&query)
                        || offer
                            .note
                            .as_deref()
                            .unwrap_or_default()
                            .to_lowercase()
                            .contains(&query))
            })
            .collect()
    }

    /// Opens the preview and print dialog of an offer.
    pub fn open_offer_preview(&mut self, offer: &Offer) {
        let safe: String = offer
            .number
            .chars()
            .map(|ch| {
                if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                    ch
                } else {
                    '-'
                }
            })
            .collect();
        self.offer_preview = Some(OfferPreview {
            offer_id: offer.id,
            path: format!("Angebot-{safe}.pdf"),
            notice: None,
        });
    }

    /// Opens the foreground editor for a new offer with the next offer number.
    pub fn start_new_offer(&mut self, now: i64) {
        self.offer_editor = Some(OfferEditor {
            id: None,
            number: suggest_offer_number(&self.offers, now),
            contact: 0,
            issued: iso_day(now),
            valid_until: iso_day(now + 30 * DAY_MS),
            subject: String::new(),
            note: String::new(),
            lines: vec![InvoiceLineDraft::default()],
            contact_popup: PopupState::default(),
            error: None,
        });
        self.error = None;
        self.status = None;
        self.converted_invoice_number = None;
    }

    /// Opens the foreground editor for a draft offer. Converted offers are read-only.
    pub fn start_edit_offer(&mut self, offer: &Offer) {
        if offer.status == OfferStatus::Converted {
            return;
        }
        self.offer_editor = Some(OfferEditor {
            id: Some(offer.id),
            number: offer.number.clone(),
            contact: self
                .contacts
                .iter()
                .position(|contact| contact.id == offer.contact_id)
                .unwrap_or(0),
            issued: iso_day(offer.issued_at),
            valid_until: iso_day(offer.valid_until),
            subject: offer.subject.clone().unwrap_or_default(),
            note: offer.note.clone().unwrap_or_default(),
            lines: offer
                .lines
                .iter()
                .map(InvoiceLineDraft::from_line)
                .collect(),
            contact_popup: PopupState::default(),
            error: None,
        });
        self.error = None;
        self.status = None;
        self.converted_invoice_number = None;
    }

    /// Validates and stores the offer in the editor dialog.
    pub fn save_offer(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        if self.save_offer_in_dialog(store, now)? {
            self.offer_editor = None;
        }
        Ok(())
    }

    /// Validates and stores the offer but keeps the editor state until the closing fade finishes.
    /// Returns whether the offer was stored; validation failures keep the dialog open.
    pub fn save_offer_in_dialog(
        &mut self,
        store: &Store,
        now: i64,
    ) -> socdof_core::CoreResult<bool> {
        let Some(editor) = self.offer_editor.clone() else {
            return Ok(false);
        };
        let Some(contact) = self.contacts.get(editor.contact) else {
            self.set_offer_editor_error("offers_error_contact");
            return Ok(false);
        };
        if editor.number.trim().is_empty() {
            self.set_offer_editor_error("offers_error_number");
            return Ok(false);
        }
        let Some(issued_at) = parse_day(&editor.issued) else {
            self.set_offer_editor_error("offers_error_date");
            return Ok(false);
        };
        let Some(valid_until) = parse_day(&editor.valid_until) else {
            self.set_offer_editor_error("offers_error_date");
            return Ok(false);
        };
        if valid_until < issued_at {
            self.set_offer_editor_error("offers_error_date");
            return Ok(false);
        }
        let mut lines = Vec::with_capacity(editor.lines.len());
        for line in &editor.lines {
            match line.to_line() {
                Ok(line) => lines.push(line),
                Err(key) => {
                    self.set_offer_editor_error(key);
                    return Ok(false);
                }
            }
        }
        let base = editor
            .id
            .and_then(|id| self.offers.iter().find(|offer| offer.id == id))
            .cloned();
        if base
            .as_ref()
            .is_some_and(|offer| offer.status == OfferStatus::Converted)
        {
            self.set_offer_editor_error("offers_error_already");
            return Ok(false);
        }
        let mut offer = base.clone().unwrap_or_else(|| Offer {
            id: Uuid::new_v4(),
            number: String::new(),
            contact_id: contact.id,
            status: OfferStatus::Draft,
            issued_at,
            valid_until,
            currency_symbol: self.currency.clone(),
            subject: None,
            note: None,
            converted_invoice_id: None,
            converted_invoice_number: None,
            lines: Vec::new(),
        });
        offer.number = editor.number.trim().to_string();
        offer.contact_id = contact.id;
        offer.issued_at = issued_at;
        offer.valid_until = valid_until;
        offer.subject = non_empty(&editor.subject);
        offer.note = non_empty(&editor.note);
        offer.lines = lines;
        if let Err(code) = offer.validate() {
            self.set_offer_editor_error(offer_validation_key(&code));
            return Ok(false);
        }

        if base.is_some() {
            store.update_offer(&offer)?;
        } else {
            store.insert_offer(&offer)?;
        }
        self.error = None;
        self.status = Some("offers_saved");
        self.converted_invoice_number = None;
        self.reload = true;
        self.refresh(store)?;
        let _ = now;
        Ok(true)
    }

    fn set_offer_editor_error(&mut self, key: &'static str) {
        if let Some(editor) = self.offer_editor.as_mut() {
            editor.error = Some(key);
        }
    }

    /// Opens the foreground conversion confirmation for an offer.
    pub fn open_convert(&mut self, offer: &Offer) {
        self.offer_convert = Some(OfferConvert {
            offer_id: offer.id,
            error: None,
        });
    }

    /// Converts the offer of the open dialog into a new invoice.
    ///
    /// Errors stay inside the dialog: an empty offer, an already converted offer and a failed
    /// invoice insert each show a clear message, and the dialog keeps its state.
    pub fn convert_offer(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        if self.convert_offer_in_dialog(store, now)? {
            self.offer_convert = None;
        }
        Ok(())
    }

    /// Converts the offer and keeps the confirmation state until the closing fade finishes.
    /// Returns whether the conversion succeeded; errors stay in the dialog.
    pub fn convert_offer_in_dialog(
        &mut self,
        store: &Store,
        now: i64,
    ) -> socdof_core::CoreResult<bool> {
        let Some(dialog) = self.offer_convert.clone() else {
            return Ok(false);
        };
        match store.convert_offer(dialog.offer_id, now) {
            Ok(invoice) => {
                self.selected = Some(invoice.id);
                self.view = InvoicesView::Detail;
                self.document_tab = DocumentTab::Invoices;
                self.offer_filter = None;
                self.query.clear();
                self.status = Some("offers_converted");
                self.converted_invoice_number = Some(invoice.number.clone());
                self.error = None;
                self.reload = true;
                self.refresh(store)?;
                Ok(true)
            }
            Err(error) => {
                let key = match &error {
                    socdof_core::CoreError::Validation(code) => match code.as_str() {
                        "offer_lines_required" => "offers_error_empty",
                        "offer_already_converted" => "offers_error_already",
                        _ => "offers_error_convert",
                    },
                    _ => "offers_error_convert",
                };
                if let Some(dialog) = self.offer_convert.as_mut() {
                    dialog.error = Some(key);
                }
                self.reload = true;
                self.refresh(store)?;
                Ok(false)
            }
        }
    }

    /// Appends a position filled from a catalogue product and keeps its link.
    ///
    /// Every call appends a new line; adding the same article twice is allowed and creates two
    /// separate positions the user can edit independently.
    pub fn add_product_line(&mut self, product: &Product) {
        self.draft.lines.push(InvoiceLineDraft {
            description: product.name.clone(),
            quantity: "1".to_string(),
            unit_price: product.price.to_decimal_string(),
            tax_rate: percent_text(product.tax_rate_bp),
            discount: "0".to_string(),
            product: Some(product.id),
        });
    }

    /// Contact linked to a trip, falling back to the contact of its vehicle.
    pub fn trip_contact_id(&self, trip: &FleetTrip) -> Option<Uuid> {
        trip.contact_id.or_else(|| {
            self.vehicles
                .iter()
                .find(|vehicle| vehicle.id == trip.vehicle_id)
                .and_then(|vehicle| vehicle.contact_id)
        })
    }

    /// Appends a logbook trip as a position at the stored kilometre rate and selects its contact.
    ///
    /// The rate is copied into the position unit price, so later settings changes do not alter the
    /// invoice. A trip without a contact leaves the recipient field empty.
    pub fn add_trip_line(&mut self, trip: &FleetTrip) {
        let Some(rate) = self.km_rate_cents.filter(|rate| *rate > 0) else {
            return;
        };
        let line = trip.billing_line(rate);
        self.draft.lines.push(InvoiceLineDraft {
            description: line.description,
            quantity: milli_text(line.quantity_milli),
            unit_price: line.unit_price.to_decimal_string(),
            tax_rate: percent_text(line.tax_rate_bp),
            discount: "0".to_string(),
            product: None,
        });
        let contact = self
            .trip_contact_id(trip)
            .and_then(|id| self.contacts.iter().position(|contact| contact.id == id));
        self.draft.contact = contact.unwrap_or(NO_CONTACT);
        self.trip_without_contact = contact.is_none();
    }

    /// Opens an empty form with the next number and the first customer.
    pub fn start_new(&mut self, now: i64) {
        self.selected = None;
        self.draft = InvoiceDraft {
            number: suggest_number(&self.invoices, now),
            contact: 0,
            issued: iso_day(now),
            due: iso_day(now + DUE_DAYS * DAY_MS),
            ..InvoiceDraft::default()
        };
        self.error = None;
        self.status = None;
        self.import_feedback = None;
        self.import_source = None;
        self.import_request = false;
        self.stock_picker_open = false;
        self.trip_picker_open = false;
        self.trip_without_contact = false;
        self.view = InvoicesView::Form;
    }

    /// Opens the form with the selected invoice.
    pub fn start_edit(&mut self) {
        let Some(invoice) = self.current() else {
            return;
        };
        self.draft = InvoiceDraft::from_invoice(invoice, &self.contacts);
        self.error = None;
        self.status = None;
        self.import_feedback = None;
        self.import_source = None;
        self.import_request = false;
        self.stock_picker_open = false;
        self.trip_picker_open = false;
        self.trip_without_contact = false;
        self.view = InvoicesView::Form;
    }

    /// Toolbar asked for the file picker; the host opens it on the next frame.
    pub fn request_import(&mut self) {
        self.import_request = true;
        self.import_feedback = None;
        self.error = None;
        self.status = None;
    }

    /// The picker was dismissed: nothing changes and one neutral message explains it.
    pub fn cancel_import(&mut self) {
        if !self.import_request {
            return;
        }
        self.import_request = false;
        self.import_feedback = Some(ImportFeedback {
            key: "invoices_import_cancelled",
            detail: String::new(),
        });
    }

    /// The host could not read or decode the file; the draft stays as it was.
    pub fn import_failed(&mut self, key: &'static str, detail: String) {
        self.import_request = false;
        self.import_feedback = Some(ImportFeedback { key, detail });
        self.error = None;
        self.status = None;
    }

    /// Parses a chosen FatturaPA document and fills the form with it.
    ///
    /// A rejected document leaves the previous draft untouched, so the screen never shows a
    /// half-built invoice. A parsed document only fills the form; nothing is written to the store
    /// until the normal save runs.
    pub fn import_document(&mut self, xml: &str, now: i64) {
        self.import_request = false;
        self.import_feedback = None;
        let document = match fattura_import::parse(xml) {
            Ok(document) => document,
            Err(error) => {
                let (key, detail) = match &error {
                    ImportError::Xml(detail) => ("invoices_import_error_xml", detail.clone()),
                    ImportError::NotAFattura(name) => {
                        ("invoices_import_error_not_fattura", name.clone())
                    }
                    ImportError::Missing(section) => {
                        ("invoices_import_error_missing", (*section).to_string())
                    }
                    ImportError::Amount(value) => ("invoices_import_error_amount", value.clone()),
                };
                self.import_feedback = Some(ImportFeedback { key, detail });
                self.error = None;
                self.status = None;
                return;
            }
        };
        let Some(issued) = form_day(&document.issued_on) else {
            self.import_feedback = Some(ImportFeedback {
                key: "invoices_import_error_date",
                detail: document.issued_on.clone(),
            });
            return;
        };
        let issued_ms = parse_day(&issued).unwrap_or(now);
        let due = document
            .due_on
            .as_deref()
            .and_then(form_day)
            .unwrap_or_else(|| iso_day(issued_ms + DUE_DAYS * DAY_MS));
        let contact = contact_index(&self.contacts, &document.customer_name).unwrap_or(0);
        let lines: Vec<InvoiceLineDraft> = document
            .lines
            .iter()
            .map(|line| InvoiceLineDraft {
                description: line.description.clone(),
                quantity: milli_text(line.quantity_milli),
                unit_price: line.unit_price.to_decimal_string(),
                tax_rate: percent_text(line.tax_rate_bp),
                discount: percent_text(line.discount_bp),
                product: None,
            })
            .collect();
        self.draft = InvoiceDraft {
            number: document.number.clone(),
            contact,
            issued,
            due,
            sdi_format: "FPR12".to_string(),
            sdi_bollo: document.stamp_duty,
            lines,
            ..InvoiceDraft::default()
        };
        self.selected = None;
        self.view = InvoicesView::Form;
        self.error = None;
        self.status = None;
        self.import_source = Some(describe_source(&document));
        self.trip_without_contact = false;
        self.import_feedback = Some(ImportFeedback {
            key: "invoices_import_loaded",
            detail: document.number.clone(),
        });
    }

    /// Leaves the form without writing.
    pub fn cancel_edit(&mut self) {
        self.error = None;
        self.import_feedback = None;
        self.import_source = None;
        self.import_request = false;
        self.stock_picker_open = false;
        self.trip_picker_open = false;
        self.trip_without_contact = false;
        self.view = if self.selected.is_some() {
            InvoicesView::Detail
        } else {
            InvoicesView::List
        };
    }

    /// Validates and stores the draft.
    ///
    /// Validation failures set [`InvoicesState::error`] and return `Ok(())`; storage errors are
    /// returned so the caller can report them.
    pub fn save(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let base = self.current().cloned();
        let invoice = match self.draft.to_invoice(base.as_ref(), &self.contacts, now) {
            Ok(invoice) => invoice,
            Err(key) => {
                self.error = Some(key);
                self.status = None;
                return Ok(());
            }
        };

        if let Err(code) = invoice.validate() {
            self.error = Some(validation_key(&code));
            self.status = None;
            return Ok(());
        }

        if base.is_some() {
            store.update_invoice(&invoice)?;
        } else {
            store.insert_invoice(&invoice)?;
        }

        self.selected = Some(invoice.id);
        self.view = InvoicesView::Detail;
        self.error = None;
        self.status = Some("invoices_saved");
        self.reload = true;
        self.refresh(store)?;
        Ok(())
    }

    /// Deletes the selected invoice after the caller confirmed it.
    pub fn delete_selected(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        let Some(id) = self.selected else {
            return Ok(());
        };

        store.delete_invoice(id)?;
        self.selected = None;
        self.view = InvoicesView::List;
        self.confirm_delete = false;
        self.error = None;
        self.status = Some("invoices_deleted");
        self.reload = true;
        self.refresh(store)?;
        Ok(())
    }

    /// Stores the selected invoice again as a fresh draft with the next free number.
    pub fn duplicate_selected(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let Some(invoice) = self.current().cloned() else {
            return Ok(());
        };
        self.duplicate(&invoice, store, now)
    }

    /// Copies an invoice into a new draft: same customer, note and positions, but a new id, the
    /// next free number, fresh dates and the draft status.
    pub fn duplicate(
        &mut self,
        invoice: &Invoice,
        store: &Store,
        now: i64,
    ) -> socdof_core::CoreResult<()> {
        let mut copy = invoice.clone();
        copy.id = Uuid::new_v4();
        // The reference takes the number from the whole journal, not from the filtered list.
        copy.number = suggest_number(&store.list_invoices()?, now);
        copy.issued_at = now;
        copy.due_at = now + DUE_DAYS * DAY_MS;
        copy.status = InvoiceStatus::Draft;

        if let Err(code) = copy.validate() {
            self.error = Some(validation_key(&code));
            self.status = None;
            return Ok(());
        }
        store.insert_invoice(&copy)?;

        self.selected = Some(copy.id);
        self.view = InvoicesView::Detail;
        self.error = None;
        self.status = Some("invoices_duplicated");
        self.reload = true;
        self.refresh(store)?;
        Ok(())
    }

    /// Releases and posts the selected invoice: it becomes `Sent` and its linked positions leave the
    /// warehouse. The booking is idempotent, so a second click books nothing again.
    pub fn book_selected(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let Some(id) = self.selected else {
            return Ok(());
        };

        match store.post_invoice(id, now) {
            Ok(()) => {
                self.error = None;
                self.status = Some("invoices_posted");
            }
            Err(error) => {
                self.error = Some(booking_key(&error));
                self.status = None;
            }
        }
        self.reload = true;
        self.refresh(store)?;
        Ok(())
    }

    /// Cancels the selected invoice and returns the stock of its posted positions to the warehouse.
    pub fn cancel_selected(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let Some(id) = self.selected else {
            return Ok(());
        };

        store.cancel_invoice(id, now)?;
        self.error = None;
        self.status = Some("invoices_status_saved");
        self.reload = true;
        self.refresh(store)?;
        Ok(())
    }

    /// Moves the selected invoice to the given lifecycle state.
    ///
    /// A cancellation goes through [`Store::cancel_invoice`], which also returns the stock of the
    /// positions that were booked when the invoice was posted.
    pub fn set_status(
        &mut self,
        store: &Store,
        status: InvoiceStatus,
        now: i64,
    ) -> socdof_core::CoreResult<()> {
        if status == InvoiceStatus::Cancelled {
            return self.cancel_selected(store, now);
        }
        let Some(id) = self.selected else {
            return Ok(());
        };

        store.set_invoice_status(id, status)?;
        self.error = None;
        self.status = Some("invoices_status_saved");
        self.reload = true;
        self.refresh(store)?;
        Ok(())
    }
}

/// Message for a failed stock booking of an invoice.
fn booking_key(error: &socdof_core::CoreError) -> &'static str {
    match error {
        socdof_core::CoreError::Validation(code) => match code.as_str() {
            "stock_insufficient" => "invoices_error_booking_stock",
            "invoice_not_postable" => "invoices_error_booking_state",
            _ => "invoices_error_status",
        },
        _ => "invoices_error_status",
    }
}

fn validation_key(code: &str) -> &'static str {
    match code {
        "number_required" => "invoices_error_number",
        "lines_required" => "invoices_error_lines",
        "line_description_required" => "invoices_error_line_description",
        "line_quantity_invalid" => "invoices_error_quantity",
        "line_price_negative" => "invoices_error_price",
        "line_tax_rate_out_of_range" => "invoices_error_tax",
        "line_discount_out_of_range" => "invoices_error_discount",
        "sdi_recipient_code_invalid" => "invoices_error_sdi_recipient",
        _ => "invoices_error_save",
    }
}

fn sample_line(
    description: String,
    quantity_milli: i64,
    unit_price_cents: i64,
    tax_rate_bp: i64,
) -> InvoiceLine {
    InvoiceLine {
        description,
        quantity_milli,
        unit_price: Money::from_cents(unit_price_cents),
        tax_rate_bp,
        discount_bp: 0,
        product_id: None,
    }
}

fn sample_invoice(
    contact_id: Uuid,
    number: &str,
    status: InvoiceStatus,
    issued_at: i64,
    lines: Vec<InvoiceLine>,
    note: Option<String>,
) -> Invoice {
    Invoice {
        id: Uuid::new_v4(),
        number: number.to_string(),
        contact_id,
        status,
        issued_at,
        due_at: issued_at + DUE_DAYS * DAY_MS,
        currency_symbol: "€".to_string(),
        note,
        tax_total_override_cents: None,
        subject: None,
        sdi: Default::default(),
        channel: Default::default(),
        lines,
    }
}

/// Seeds three deterministic invoices for the gallery and the golden snapshots.
///
/// The sample attaches to the first stored contact and is a no-op when the store already has
/// invoices, so it never overwrites data.
pub fn seed_invoices(store: &Store, texts: &UiTexts) -> socdof_core::CoreResult<()> {
    if store.invoice_count()? > 0 {
        return Ok(());
    }

    let contact = match store.list_contacts()?.into_iter().next() {
        Some(contact) => contact,
        None => {
            let mut contact = Contact::new(ContactKind::Company, SAMPLE_NOW_MS);
            contact.name = Some(texts.get("invoices_sample_contact").to_string());
            contact.company_name = contact.name.clone();
            store.insert_contact(&contact)?;
            contact
        }
    };

    let service = texts.get("invoices_sample_line_service").to_string();
    let material = texts.get("invoices_sample_line_material").to_string();

    store.insert_invoice(&sample_invoice(
        contact.id,
        "2026-0001",
        InvoiceStatus::Sent,
        SAMPLE_NOW_MS - 5 * DAY_MS,
        vec![
            sample_line(service.clone(), 2_500, 8_000, 1900),
            sample_line(material.clone(), 1_000, 1_250, 700),
        ],
        Some(texts.get("invoices_sample_note").to_string()),
    ))?;

    store.insert_invoice(&sample_invoice(
        contact.id,
        "2026-0002",
        InvoiceStatus::Paid,
        SAMPLE_NOW_MS - 20 * DAY_MS,
        vec![sample_line(service, 1_000, 12_000, 1900)],
        None,
    ))?;

    store.insert_invoice(&sample_invoice(
        contact.id,
        "2026-0003",
        InvoiceStatus::Draft,
        SAMPLE_NOW_MS - DAY_MS,
        vec![sample_line(material, 3_000, 450, 1900)],
        None,
    ))?;

    Ok(())
}

fn screen_header(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    title: &str,
    subtitle: &str,
) {
    crate::chrome::module_header(
        ui,
        theme,
        texts,
        focus,
        crate::chrome::ModuleHeader {
            app: crate::chrome::app_chrome("invoices"),
            title,
            subtitle,
            status: None,
        },
        &mut state.back,
    );
}

fn messages(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &InvoicesState) {
    if let Some(key) = state.status {
        let label = if key == "offers_converted" {
            match &state.converted_invoice_number {
                Some(number) => format!("{} · {number}", texts.get(key)),
                None => texts.get(key).to_string(),
            }
        } else {
            texts.get(key).to_string()
        };
        badge(ui, theme, &label, Tone::Success);
    }
    if let Some(key) = state.error {
        badge(ui, theme, texts.get(key), Tone::Danger);
    }
    if let Some(feedback) = &state.import_feedback {
        let text = if feedback.detail.is_empty() {
            texts.get(feedback.key).to_string()
        } else {
            format!("{}: {}", texts.get(feedback.key), feedback.detail)
        };
        let tone = if feedback.is_error() {
            Tone::Danger
        } else {
            Tone::Success
        };
        badge(ui, theme, &text, tone);
    }
}

/// Renders the invoices screen into the context.
/// Draws the module's scrollable content into an existing UI, allowing desktop-window hosting.
pub fn invoices_content(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    store: &Store,
    now: i64,
) {
    egui::ScrollArea::vertical().show(ui, |ui| match state.view {
        InvoicesView::List => list_view(ui, theme, texts, focus, state, store, now),
        InvoicesView::Detail => detail_view(ui, theme, texts, focus, state, store, now),
        InvoicesView::Form => form_view(ui, theme, texts, focus, state, store, now),
    });
}

/// Renders the full-screen invoices workflow, including refresh and confirmation dialogs.
/// Renders the full-screen invoices workflow.
pub fn invoices(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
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
            invoices_window(ctx, true, ui, theme, texts, focus, state, store, now);
        });
}

/// Renders the complete invoices workflow and its dialogs inside a native desktop window.
#[allow(clippy::too_many_arguments)]
pub fn invoices_window(
    ctx: &Context,
    active: bool,
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    store: &Store,
    now: i64,
) {
    let offer_dialog_open = state.offer_editor.is_some()
        || state.offer_convert.is_some()
        || state.offer_preview.is_some()
        || state.recurring_editor.is_some()
        || state.recurring_offer_editor.is_some();
    if active
        && !state.confirm_delete
        && !state.templates.open
        && !offer_dialog_open
        && ctx.input(|input| input.key_pressed(egui::Key::Escape))
    {
        match state.view {
            InvoicesView::List if state.document_tab == DocumentTab::Offers => {
                state.document_tab = DocumentTab::Invoices;
                state.offer_filter = None;
                state.query.clear();
            }
            InvoicesView::List if state.document_tab == DocumentTab::Recurring => {
                state.document_tab = DocumentTab::Invoices;
                state.query.clear();
            }
            InvoicesView::List if state.document_tab == DocumentTab::RecurringOffers => {
                state.document_tab = DocumentTab::Offers;
                state.query.clear();
            }
            InvoicesView::List => state.back = true,
            InvoicesView::Detail => state.view = InvoicesView::List,
            InvoicesView::Form
                if !state.stock_picker_open
                    && !state.trip_picker_open
                    && state.contact_popup.open.is_none()
                    && state.channel_popup.open.is_none()
                    && state.sdi_format_popup.open.is_none() =>
            {
                state.cancel_edit()
            }
            InvoicesView::Form => {}
        }
    }

    if state.refresh(store).is_err() {
        state.error = Some("invoices_error_load");
    }

    // The toolbar only sets the request; the host opens the file picker here, so the screen never
    // touches the filesystem and a browser keeps its own picker.
    #[cfg(all(feature = "dialogs", not(target_arch = "wasm32")))]
    if state.import_request {
        state.import_request = false;
        let title = texts.get("invoices_import");
        match rfd::FileDialog::new()
            .add_filter("FatturaPA", &["xml"])
            .set_title(title)
            .pick_file()
        {
            Some(path) => match std::fs::read(&path) {
                Ok(bytes) => match String::from_utf8(bytes) {
                    Ok(text) => state.import_document(&text, now),
                    Err(_) => state.import_failed(
                        "invoices_import_error_encoding",
                        path.display().to_string(),
                    ),
                },
                Err(error) => state.import_failed("invoices_import_error_read", error.to_string()),
            },
            None => state.cancel_import(),
        }
    }
    #[cfg(not(all(feature = "dialogs", not(target_arch = "wasm32"))))]
    if state.import_request {
        state.import_failed("invoices_import_error_unavailable", String::new());
    }

    invoices_content(ui, theme, texts, focus, state, store, now);

    offer_editor_dialog(ctx, theme, texts, focus, state, store, now);
    offer_convert_dialog(ctx, theme, texts, focus, state, store, now);
    offer_preview_dialog(ctx, theme, texts, focus, state, store);
    recurring_editor_dialog(ctx, theme, texts, focus, state, store, now);
    recurring_delete_dialog(ctx, theme, texts, focus, state, store);
    recurring_offer_editor_dialog(ctx, theme, texts, focus, state, store, now);
    recurring_offer_delete_dialog(ctx, theme, texts, focus, state, store);

    let mut open = state.confirm_delete;
    let mut confirm = false;
    {
        let focus = &mut *focus;
        modal(
            ctx,
            theme,
            &mut open,
            texts.get("invoices_delete_title"),
            |ui| {
                ui.label(texts.get("invoices_delete_body"));
                ui.add_space(12.0);
                let mut close = false;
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
                        confirm = true;
                        close = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("invoices_delete_cancel"),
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
        state.error = Some("invoices_error_delete");
    }

    if let Some(invoice) = state.current().cloned() {
        let company = store.company_profile().unwrap_or_default();
        let contact = state.recipient_for(&invoice).cloned();
        let customer = contact
            .as_ref()
            .map(contact_label)
            .unwrap_or_else(|| state.recipient_label(&invoice));
        let template = state
            .templates
            .active()
            .cloned()
            .unwrap_or_else(socdof_core::invoice_template::default_template);
        let layout = document_layout::load(store).unwrap_or_default();
        let changed = invoice_actions::dialogs(
            ctx,
            theme,
            texts,
            focus,
            &mut state.actions,
            &invoice_actions::DialogData {
                invoice: &invoice,
                customer: &customer,
                contact: contact.as_ref(),
                company: &company,
                store,
                now,
                template: &template,
                layout: &layout,
            },
        );
        if let Some(status) = changed {
            if state.set_status(store, status, now).is_err() {
                state.error = Some("invoices_error_status");
            }
        }
    }

    let preview_invoice = state
        .current()
        .cloned()
        .or_else(|| state.invoices.first().cloned());
    let preview_contact = preview_invoice
        .as_ref()
        .and_then(|invoice| state.recipient_for(invoice).cloned());
    let preview_company = store.company_profile().unwrap_or_default();
    let preview_currency = preview_invoice
        .as_ref()
        .map(|invoice| invoice.currency_symbol.as_str())
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(preview_company.currency.as_str());
    invoice_templates::templates_modal(
        ctx,
        theme,
        texts,
        focus,
        &mut state.templates,
        store,
        invoice_templates::TemplatePreview {
            invoice: preview_invoice.as_ref(),
            contact: preview_contact.as_ref(),
            company: &preview_company,
            currency: preview_currency,
        },
    );
}

/// Amber banner of the reference: shown while the company profile lacks the fields a legal
/// invoice needs (`company.complete_details_*` in `InvoicesModule.tsx`).
fn company_banner(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
) {
    if state.company_complete {
        return;
    }
    egui::Frame::none()
        .fill(with_alpha(theme.palette.warning, 16))
        .stroke(Stroke::new(1.0_f32, with_alpha(theme.palette.warning, 80)))
        .rounding(Rounding::same(12.0))
        .inner_margin(egui::Margin::symmetric(14.0, 12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (tile, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                ui.painter().rect(
                    tile,
                    Rounding::same(8.0),
                    with_alpha(theme.palette.warning, 30),
                    Stroke::NONE,
                );
                Icon::Warning.draw(
                    ui.painter(),
                    Rect::from_center_size(tile.center(), Vec2::splat(16.0)),
                    theme.palette.warning,
                    1.7,
                );
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(texts.get("invoices_company_banner_title"))
                            .size(FONT_SMALL)
                            .family(crate::theme::semibold())
                            .color(theme.palette.text),
                    );
                    ui.label(
                        RichText::new(texts.get("invoices_company_banner_desc"))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("invoices_company_banner_button"),
                        ButtonVariant::Warning,
                    )
                    .activated
                    {
                        state.open_settings = true;
                    }
                });
            });
        });
    ui.add_space(14.0);
}

fn list_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    store: &Store,
    now: i64,
) {
    messages(ui, theme, texts, state);
    company_banner(ui, theme, texts, focus, state);
    if state.document_tab == DocumentTab::Offers {
        offers_list_view(ui, theme, texts, focus, state, now);
        return;
    }
    if state.document_tab == DocumentTab::Recurring {
        recurring_list_view(ui, theme, texts, focus, state, store, now);
        return;
    }
    if state.document_tab == DocumentTab::RecurringOffers {
        recurring_offers_list_view(ui, theme, texts, focus, state, store, now);
        return;
    }

    let mut create = false;
    let mut templates = false;
    let compact = ui.available_width() < 1000.0;
    // The reference puts the status tabs, the live search and the two actions on one toolbar row
    // (`InvoicesModule.tsx`, top filter and search bar). The shared compact toolbar gives it the
    // same card shell as the settings toolbar.
    crate::chrome::compact_toolbar(ui, theme, |ui| {
        ui.horizontal(|ui| {
            egui::Frame::none()
                .fill(theme.palette.surface_muted)
                .rounding(Rounding::same(10.0))
                .inner_margin(egui::Margin::same(3.0))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let all = state.invoices.len();
                    if status_segment(
                        ui,
                        theme,
                        focus,
                        texts.get("invoices_filter_all"),
                        all,
                        state.status_filter.is_none(),
                    ) {
                        state.filter_status(None);
                    }
                    for status in [
                        InvoiceStatus::Draft,
                        InvoiceStatus::Sent,
                        InvoiceStatus::Paid,
                    ] {
                        if status_segment(
                            ui,
                            theme,
                            focus,
                            texts.get(status_filter_key(status)),
                            state.status_count(status),
                            state.status_filter == Some(status),
                        ) {
                            state.filter_status(Some(status));
                        }
                    }
                });
            ui.add_space(8.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if toolbar_button(
                    ui,
                    theme,
                    focus,
                    Icon::Plus,
                    texts.get("invoices_new"),
                    true,
                    "new",
                ) {
                    create = true;
                }
                if toolbar_button(
                    ui,
                    theme,
                    focus,
                    Icon::Upload,
                    texts.get("invoices_import"),
                    false,
                    "import",
                ) {
                    state.request_import();
                }
                let templates_label = if compact {
                    texts.get("invoices_templates_short")
                } else {
                    texts.get("invoices_templates_button")
                };
                if toolbar_button(
                    ui,
                    theme,
                    focus,
                    Icon::FileText,
                    templates_label,
                    false,
                    "templates",
                ) {
                    templates = true;
                }
                if toolbar_button(
                    ui,
                    theme,
                    focus,
                    Icon::FileText,
                    texts.get("recurring_title"),
                    false,
                    "recurring",
                ) {
                    state.document_tab = DocumentTab::Recurring;
                    state.query.clear();
                    state.error = None;
                    state.status = None;
                }
                if toolbar_button(
                    ui,
                    theme,
                    focus,
                    Icon::FileText,
                    texts.get("offers_title"),
                    false,
                    "offers",
                ) {
                    state.document_tab = DocumentTab::Offers;
                    state.offer_filter = None;
                    state.query.clear();
                    state.error = None;
                    state.status = None;
                    state.converted_invoice_number = None;
                }
                ui.allocate_ui_with_layout(
                    Vec2::new(268.0, 32.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        search_field_reserved(
                            ui,
                            theme,
                            focus,
                            &mut state.query,
                            texts.get("invoices_search"),
                            0.0,
                        );
                    },
                );
            });
        });
    });
    if templates {
        state.templates.open(store);
    }
    if state.import_request {
        return;
    }
    if create {
        state.start_new(now);
        return;
    }

    let visible = state.visible_invoices();
    ui.add_space(12.0);
    let filtering = state.status_filter.is_some();
    let searching = !state.query.trim().is_empty();
    let mut empty_create = false;
    if visible.is_empty() {
        card(ui, theme, |ui| {
            journal_heading(ui, theme, texts, 0);
            ui.add_space(12.0);
            ui.separator();
            table_head(ui, theme, texts);
            ui.separator();
            if searching || filtering {
                let hint = if filtering {
                    "invoices_filter_hint"
                } else {
                    "invoices_no_results_hint"
                };
                if crate::components::empty_state_action(
                    ui,
                    theme,
                    focus,
                    texts.get("invoices_no_results"),
                    texts.get(hint),
                    texts.get("empty_reset_filter"),
                )
                .activated
                {
                    state.query.clear();
                    state.status_filter = None;
                }
            } else {
                ui.add_space(28.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(texts.get("invoices_no_results"))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                    ui.add_space(12.0);
                    empty_create = button(
                        ui,
                        theme,
                        focus,
                        texts.get("invoices_new"),
                        ButtonVariant::Primary,
                    )
                    .activated;
                    ui.add_space(20.0);
                });
            }
        });
        if empty_create {
            state.start_new(now);
        }
        return;
    }

    let mut chosen = None;
    card(ui, theme, |ui| {
        journal_heading(ui, theme, texts, visible.len());
        ui.add_space(12.0);
        ui.separator();
        table_head(ui, theme, texts);
        ui.separator();
        ui.add_space(4.0);
        let gap = 16.0;
        let stacked = ui.available_width() < crate::components::FORM_STACK_WIDTH;
        let widths = table_columns(
            ui.available_width(),
            &[0.16, 0.22, 0.11, 0.11, 0.10, 0.18, 0.12],
            gap,
        );

        // A stacked row is narrow (number, customer, total, status); the card would shrink to its
        // content and leave half of the 360 px panel empty, so it keeps the full width.
        if stacked {
            ui.set_min_width(ui.available_width());
        }

        // Virtualised like the contact list: 100k invoices must not be laid out per frame.
        // A stacked row is taller than a grid row, so the virtualised height follows the layout.
        egui::ScrollArea::vertical()
            .id_source("socdof-invoices-rows")
            .max_height(ui.available_height().clamp(TABLE_ROW_HEIGHT, 720.0))
            .show_rows(
                ui,
                if stacked { 62.0 } else { TABLE_ROW_HEIGHT },
                visible.len(),
                |ui, range| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for invoice in &visible[range] {
                        let customer = state.recipient_label(invoice);
                        // The five fixed columns of the grid named the status cell too narrow for its
                        // badge at 432 px. The stacked row keeps the number, the contact and date and
                        // the total next to the status, each on its own line.
                        if stacked {
                            if button(ui, theme, focus, &invoice.number, ButtonVariant::Ghost)
                                .activated
                            {
                                chosen = Some(invoice.id);
                            }
                            ui.label(
                                RichText::new(format!(
                                    "{customer} · {}",
                                    format_date(invoice.issued_at)
                                ))
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                            );
                            ui.horizontal_wrapped(|ui| {
                                ui.label(money(&invoice.currency_symbol, invoice.total_gross()));
                                badge(
                                    ui,
                                    theme,
                                    texts.get(status_key(invoice.status)),
                                    status_tone(invoice.status),
                                );
                                if button(
                                    ui,
                                    theme,
                                    focus,
                                    texts.get("invoices_open"),
                                    ButtonVariant::Ghost,
                                )
                                .activated
                                {
                                    chosen = Some(invoice.id);
                                }
                            });
                            ui.add_space(6.0);
                            continue;
                        }
                        ui.horizontal(|ui| {
                            table_cell(ui, widths[0], |ui| {
                                if button(ui, theme, focus, &invoice.number, ButtonVariant::Ghost)
                                    .activated
                                {
                                    chosen = Some(invoice.id);
                                }
                            });
                            table_cell(ui, widths[1], |ui| {
                                ui.label(customer);
                            });
                            table_cell(ui, widths[2], |ui| {
                                ui.label(format_date(invoice.issued_at));
                            });
                            table_cell(ui, widths[3], |ui| {
                                ui.label(format_date(invoice.due_at));
                            });
                            table_cell(ui, widths[4], |ui| {
                                badge(
                                    ui,
                                    theme,
                                    texts.get(status_key(invoice.status)),
                                    status_tone(invoice.status),
                                );
                            });
                            table_cell(ui, widths[5], |ui| {
                                ui.label(money(&invoice.currency_symbol, invoice.total_gross()));
                            });
                            table_cell(ui, widths[6], |ui| {
                                if button(
                                    ui,
                                    theme,
                                    focus,
                                    texts.get("invoices_open"),
                                    ButtonVariant::Ghost,
                                )
                                .activated
                                {
                                    chosen = Some(invoice.id);
                                }
                            });
                        });
                    }
                },
            );
    });
    if let Some(id) = chosen {
        state.select(id);
    }
}
/// Caption of the offer document list (`ANGEBOTE (N EINTRÄGE)`).
fn offers_heading(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, count: usize) {
    ui.label(
        RichText::new(format!(
            "{} ({count} {})",
            texts.get("offers_title").to_uppercase(),
            texts.get("invoices_entries").to_uppercase()
        ))
        .size(11.0)
        .family(crate::theme::semibold())
        .color(theme.palette.text_muted),
    );
}

/// Document list of offers: drafts offer editing and the conversion into an invoice, converted
/// offers show their status and the invoice number.
fn offers_list_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    now: i64,
) {
    let mut create = false;
    let mut back = false;
    crate::chrome::compact_toolbar(ui, theme, |ui| {
        ui.horizontal(|ui| {
            egui::Frame::none()
                .fill(theme.palette.surface_muted)
                .rounding(Rounding::same(10.0))
                .inner_margin(egui::Margin::same(3.0))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let all = state.offers.len();
                    if status_segment(
                        ui,
                        theme,
                        focus,
                        texts.get("offers_filter_all"),
                        all,
                        state.offer_filter.is_none(),
                    ) {
                        state.offer_filter = None;
                    }
                    for (status, label_key) in [
                        (OfferStatus::Draft, "offers_filter_draft"),
                        (OfferStatus::Converted, "offers_filter_converted"),
                    ] {
                        if status_segment(
                            ui,
                            theme,
                            focus,
                            texts.get(label_key),
                            state.offer_status_count(status),
                            state.offer_filter == Some(status),
                        ) {
                            state.offer_filter = Some(status);
                        }
                    }
                });
            ui.add_space(8.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if toolbar_button(
                    ui,
                    theme,
                    focus,
                    Icon::Plus,
                    texts.get("offers_new"),
                    true,
                    "offer-new",
                ) {
                    create = true;
                }
                if toolbar_button(
                    ui,
                    theme,
                    focus,
                    Icon::FileText,
                    texts.get("recurring_offers_open"),
                    false,
                    "offer-recurring",
                ) {
                    state.document_tab = DocumentTab::RecurringOffers;
                    state.query.clear();
                    state.error = None;
                    state.status = None;
                }
                if toolbar_button(
                    ui,
                    theme,
                    focus,
                    Icon::Receipt,
                    texts.get("invoices_title"),
                    false,
                    "offers-invoices",
                ) {
                    back = true;
                }
                ui.allocate_ui_with_layout(
                    Vec2::new(268.0, 32.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        search_field_reserved(
                            ui,
                            theme,
                            focus,
                            &mut state.query,
                            texts.get("invoices_search"),
                            0.0,
                        );
                    },
                );
            });
        });
    });
    if back {
        state.document_tab = DocumentTab::Invoices;
        state.offer_filter = None;
        state.query.clear();
        return;
    }
    if create {
        state.start_new_offer(now);
        return;
    }

    let visible: Vec<Offer> = state.visible_offers().into_iter().cloned().collect();
    let searching = !state.query.trim().is_empty();
    let filtering = state.offer_filter.is_some();
    ui.add_space(12.0);
    if visible.is_empty() {
        card(ui, theme, |ui| {
            offers_heading(ui, theme, texts, 0);
            ui.add_space(12.0);
            ui.separator();
            if searching || filtering {
                if crate::components::empty_state_action(
                    ui,
                    theme,
                    focus,
                    texts.get("offers_no_results"),
                    texts.get("offers_empty_hint"),
                    texts.get("empty_reset_filter"),
                )
                .activated
                {
                    state.query.clear();
                    state.offer_filter = None;
                }
            } else {
                ui.add_space(20.0);
                if crate::components::empty_state_action(
                    ui,
                    theme,
                    focus,
                    texts.get("offers_empty_title"),
                    texts.get("offers_empty_hint"),
                    texts.get("offers_new"),
                )
                .activated
                {
                    create = true;
                }
                ui.add_space(12.0);
            }
        });
        if create {
            state.start_new_offer(now);
        }
        return;
    }

    let mut edit: Option<Offer> = None;
    let mut convert: Option<Offer> = None;
    let mut preview: Option<Offer> = None;
    card(ui, theme, |ui| {
        offers_heading(ui, theme, texts, visible.len());
        ui.add_space(6.0);
        ui.label(
            RichText::new(texts.get("offers_draft_hint"))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
        ui.add_space(8.0);
        ui.separator();
        for offer in &visible {
            let recipient = state.offer_recipient_label(offer);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if offer.status == OfferStatus::Draft {
                    if button(ui, theme, focus, &offer.number, ButtonVariant::Ghost).activated {
                        edit = Some(offer.clone());
                    }
                } else {
                    ui.label(RichText::new(&offer.number).strong());
                }
                badge(
                    ui,
                    theme,
                    texts.get(offer_status_key(offer.status)),
                    offer_status_tone(offer.status),
                );
                if offer.status == OfferStatus::Converted {
                    if let Some(number) = &offer.converted_invoice_number {
                        ui.label(
                            RichText::new(format!("{} {number}", texts.get("offers_invoice_ref")))
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                        );
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(money(&offer.currency_symbol, offer.total_gross())).strong(),
                    );
                });
            });
            ui.label(
                RichText::new(format!(
                    "{} · {} · {} {}",
                    recipient,
                    format_date(offer.issued_at),
                    texts.get("offers_valid_until"),
                    format_date(offer.valid_until)
                ))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
            );
            if let Some(subject) = &offer.subject {
                if !subject.trim().is_empty() {
                    ui.label(RichText::new(subject).size(FONT_SMALL));
                }
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if offer.status == OfferStatus::Draft {
                    let edit_button = button(
                        ui,
                        theme,
                        focus,
                        texts.get("invoices_edit"),
                        ButtonVariant::Secondary,
                    );
                    crate::parity::record(
                        "offer-action",
                        &format!("edit-{}", offer.number),
                        edit_button.response.rect,
                    );
                    if edit_button.activated {
                        edit = Some(offer.clone());
                    }
                    let convert_button = button(
                        ui,
                        theme,
                        focus,
                        texts.get("offers_convert"),
                        ButtonVariant::Primary,
                    );
                    crate::parity::record(
                        "offer-action",
                        &format!("convert-{}", offer.number),
                        convert_button.response.rect,
                    );
                    if convert_button.activated {
                        convert = Some(offer.clone());
                    }
                }
                let preview_button = button(
                    ui,
                    theme,
                    focus,
                    texts.get("offers_preview"),
                    ButtonVariant::Secondary,
                );
                crate::parity::record(
                    "offer-action",
                    &format!("preview-{}", offer.number),
                    preview_button.response.rect,
                );
                if preview_button.activated {
                    preview = Some(offer.clone());
                }
            });
            ui.add_space(8.0);
            ui.separator();
        }
    });
    if let Some(offer) = edit {
        state.start_edit_offer(&offer);
    }
    if let Some(offer) = convert {
        state.open_convert(&offer);
    }
    if let Some(offer) = preview {
        state.open_offer_preview(&offer);
    }
}

/// Foreground editor dialog for a new or draft offer. Escape closes the recipient dropdown first,
/// then the dialog.
fn offer_editor_dialog(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    store: &Store,
    now: i64,
) {
    if state.offer_editor.is_none() {
        return;
    }
    let contacts = state.contacts.clone();
    let popup_was_open = state
        .offer_editor
        .as_ref()
        .is_some_and(|editor| editor.contact_popup.open.is_some());
    let editing = state
        .offer_editor
        .as_ref()
        .and_then(|editor| editor.id)
        .is_some();
    let title = if editing {
        texts.get("offers_edit_title")
    } else {
        texts.get("offers_new")
    };
    let mut open = true;
    let mut save = false;
    let mut cancel = false;
    let mut add_line = false;
    let mut remove_line: Option<usize> = None;
    let escape = ctx.input(|input| input.key_pressed(egui::Key::Escape));
    if escape && !popup_was_open {
        crate::motion::begin_dialog_close(ctx, title);
    }
    let still_open =
        crate::components::modal_foreground(ctx, theme, &mut open, title, 760.0, |ui| {
            let Some(editor) = state.offer_editor.as_mut() else {
                return true;
            };
            ui.label(
                RichText::new(format!("{} · {}", texts.get("offers_title"), editor.number))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            ui.add_space(4.0);
            if contacts.is_empty() {
                empty_state(
                    ui,
                    theme,
                    texts.get("invoices_contact_empty"),
                    texts.get("invoices_contact_empty_hint"),
                );
            } else {
                let names: Vec<String> = contacts.iter().map(contact_label).collect();
                let labels: Vec<&str> = names.iter().map(String::as_str).collect();
                ui.label(
                    RichText::new(texts.get("offers_recipient"))
                        .size(FONT_SMALL)
                        .family(crate::theme::semibold())
                        .color(theme.palette.text_muted),
                );
                let mut selection = editor.contact.min(contacts.len().saturating_sub(1));
                if select(
                    ui,
                    theme,
                    focus,
                    &mut editor.contact_popup,
                    "offer-contact",
                    &mut selection,
                    &labels,
                ) {
                    editor.contact = selection;
                }
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let width = (ui.available_width() - 12.0).max(120.0) / 2.0;
                ui.vertical(|ui| {
                    ui.set_width(width);
                    text_field(
                        ui,
                        theme,
                        focus,
                        &mut editor.issued,
                        texts.get("invoices_issued"),
                        "TT.MM.JJJJ",
                        None,
                    );
                });
                ui.vertical(|ui| {
                    ui.set_width(width);
                    text_field(
                        ui,
                        theme,
                        focus,
                        &mut editor.valid_until,
                        texts.get("offers_valid_until"),
                        "TT.MM.JJJJ",
                        None,
                    );
                });
            });
            text_field(
                ui,
                theme,
                focus,
                &mut editor.subject,
                texts.get("offers_subject"),
                "",
                None,
            );
            text_field(
                ui,
                theme,
                focus,
                &mut editor.note,
                texts.get("offers_note"),
                "",
                None,
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new(texts.get("offers_lines_title"))
                    .family(crate::theme::semibold())
                    .color(theme.palette.text),
            );
            ui.add_space(4.0);
            if editor.lines.is_empty() {
                ui.label(
                    RichText::new(texts.get("offers_convert_empty"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.add_space(4.0);
            }
            let row_width = ui.available_width().max(280.0);
            let gap = ui.spacing().item_spacing.x;
            let stacked = row_width < 600.0;
            for (index, line) in editor.lines.iter_mut().enumerate() {
                if stacked {
                    ui.horizontal(|ui| {
                        let width = (row_width - 34.0 - gap).max(100.0);
                        form_input(
                            ui,
                            theme,
                            &mut line.description,
                            texts.get("invoices_line_description_hint"),
                            width,
                        );
                        if crate::components::icon_button(
                            ui,
                            theme,
                            focus,
                            Icon::Trash,
                            texts.get("offers_remove"),
                        )
                        .activated
                        {
                            remove_line = Some(index);
                        }
                    });
                    ui.horizontal(|ui| {
                        let width = ((row_width - 3.0 * gap) / 4.0).max(48.0);
                        form_input(
                            ui,
                            theme,
                            &mut line.quantity,
                            texts.get("invoices_line_quantity"),
                            width,
                        );
                        form_input(
                            ui,
                            theme,
                            &mut line.unit_price,
                            texts.get("invoices_line_price"),
                            width,
                        );
                        form_input(
                            ui,
                            theme,
                            &mut line.discount,
                            texts.get("invoices_col_discount"),
                            width,
                        );
                        form_input(
                            ui,
                            theme,
                            &mut line.tax_rate,
                            texts.get("invoices_line_tax"),
                            width,
                        );
                    });
                    ui.add_space(6.0);
                } else {
                    let description_width =
                        (row_width - 72.0 - 72.0 - 64.0 - 72.0 - 34.0 - 5.0 * gap).max(100.0);
                    ui.horizontal(|ui| {
                        form_input(
                            ui,
                            theme,
                            &mut line.description,
                            texts.get("invoices_line_description_hint"),
                            description_width,
                        );
                        form_input(
                            ui,
                            theme,
                            &mut line.quantity,
                            texts.get("invoices_line_quantity"),
                            72.0,
                        );
                        form_input(
                            ui,
                            theme,
                            &mut line.unit_price,
                            texts.get("invoices_line_price"),
                            72.0,
                        );
                        form_input(
                            ui,
                            theme,
                            &mut line.discount,
                            texts.get("invoices_col_discount"),
                            64.0,
                        );
                        form_input(
                            ui,
                            theme,
                            &mut line.tax_rate,
                            texts.get("invoices_line_tax"),
                            72.0,
                        );
                        if crate::components::icon_button(
                            ui,
                            theme,
                            focus,
                            Icon::Trash,
                            texts.get("offers_remove"),
                        )
                        .activated
                        {
                            remove_line = Some(index);
                        }
                    });
                }
            }
            ui.add_space(4.0);
            if button(
                ui,
                theme,
                focus,
                texts.get("offers_line_add"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                add_line = true;
            }
            if let Some(key) = editor.error {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(texts.get(key))
                        .size(FONT_SMALL)
                        .color(theme.palette.danger),
                );
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let save_button = button(
                    ui,
                    theme,
                    focus,
                    texts.get("invoices_save"),
                    ButtonVariant::Primary,
                );
                crate::parity::record("offer-action", "editor-save", save_button.response.rect);
                if save_button.activated {
                    save = true;
                }
                let cancel_button = button(
                    ui,
                    theme,
                    focus,
                    texts.get("invoices_cancel"),
                    ButtonVariant::Ghost,
                );
                crate::parity::record("offer-action", "editor-cancel", cancel_button.response.rect);
                if cancel_button.activated {
                    cancel = true;
                }
            });
            save || cancel
        });
    if !still_open {
        state.offer_editor = None;
        return;
    }
    if let Some(editor) = state.offer_editor.as_mut() {
        if add_line {
            editor.lines.push(InvoiceLineDraft::default());
        }
        if let Some(index) = remove_line {
            if index < editor.lines.len() {
                editor.lines.remove(index);
            }
        }
    }
    if save {
        match state.save_offer_in_dialog(store, now) {
            Ok(true) => {}
            Ok(false) => crate::motion::cancel_dialog_close(ctx, title),
            Err(_) => {
                state.set_offer_editor_error("offers_error_save");
                crate::motion::cancel_dialog_close(ctx, title);
            }
        }
    }
}

/// Foreground confirmation dialog of the offer → invoice bridge.
///
/// Empty offers and offers that were already converted get a clear message and no confirm
/// button. A failed conversion keeps the dialog open and reports the error. Escape closes it.
fn offer_convert_dialog(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    store: &Store,
    now: i64,
) {
    let Some(dialog) = state.offer_convert.clone() else {
        return;
    };
    let Some(offer) = state
        .offers
        .iter()
        .find(|offer| offer.id == dialog.offer_id)
        .cloned()
    else {
        state.offer_convert = None;
        return;
    };
    let recipient = state.offer_recipient_label(&offer);
    let next_number = store.next_invoice_number(now).unwrap_or_default();
    let title = texts.get("offers_convert_title");
    let mut open = true;
    let mut confirm = false;
    let mut close = false;
    let escape = ctx.input(|input| input.key_pressed(egui::Key::Escape));
    if escape {
        crate::motion::begin_dialog_close(ctx, title);
    }
    let still_open =
        crate::components::modal_foreground(ctx, theme, &mut open, title, 560.0, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&offer.number).strong());
                badge(
                    ui,
                    theme,
                    texts.get(offer_status_key(offer.status)),
                    offer_status_tone(offer.status),
                );
            });
            ui.label(
                RichText::new(format!("{}: {recipient}", texts.get("offers_recipient")))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            ui.label(RichText::new(money(&offer.currency_symbol, offer.total_gross())).strong());
            ui.add_space(6.0);
            if offer.status == OfferStatus::Converted {
                let mut message = texts.get("offers_convert_already").to_string();
                if let Some(number) = &offer.converted_invoice_number {
                    message.push_str(&format!(" {} {number}", texts.get("offers_invoice_ref")));
                }
                ui.label(
                    RichText::new(message)
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            } else if offer.lines.is_empty() {
                empty_state(
                    ui,
                    theme,
                    texts.get("offers_convert_empty"),
                    texts.get("invoices_lines_empty"),
                );
            } else {
                ui.label(
                    RichText::new(texts.get("offers_convert_hint"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!(
                        "{}: {next_number}",
                        texts.get("offers_convert_next")
                    ))
                    .size(FONT_SMALL)
                    .strong(),
                );
            }
            if let Some(key) = dialog.error {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(texts.get(key))
                        .size(FONT_SMALL)
                        .color(theme.palette.danger),
                );
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if offer.status == OfferStatus::Draft && !offer.lines.is_empty() {
                    let convert_button = button(
                        ui,
                        theme,
                        focus,
                        texts.get("offers_convert_confirm"),
                        ButtonVariant::Primary,
                    );
                    crate::parity::record(
                        "offer-action",
                        "convert-confirm",
                        convert_button.response.rect,
                    );
                    if convert_button.activated {
                        confirm = true;
                    }
                }
                let close_button = button(
                    ui,
                    theme,
                    focus,
                    texts.get("invoices_close"),
                    ButtonVariant::Secondary,
                );
                crate::parity::record("offer-action", "convert-close", close_button.response.rect);
                if close_button.activated {
                    close = true;
                }
            });
            confirm || close
        });
    if !still_open {
        state.offer_convert = None;
        return;
    }
    if confirm {
        match state.convert_offer_in_dialog(store, now) {
            Ok(true) => {}
            Ok(false) => crate::motion::cancel_dialog_close(ctx, title),
            Err(_) => {
                if let Some(dialog) = state.offer_convert.as_mut() {
                    dialog.error = Some("offers_error_convert");
                }
                crate::motion::cancel_dialog_close(ctx, title);
            }
        }
    }
}

/// Foreground preview and print dialog of an offer.
///
/// Shows the document as it is printed: company letterhead, frozen recipient snapshot, offer
/// number, date and validity, positions, totals and note. The PDF button writes the same values
/// through [`crate::offer_print::offer_pdf`]. Escape closes the dialog.
fn offer_preview_dialog(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    store: &Store,
) {
    let Some(preview) = state.offer_preview.clone() else {
        return;
    };
    let Some(offer) = state
        .offers
        .iter()
        .find(|offer| offer.id == preview.offer_id)
        .cloned()
    else {
        state.offer_preview = None;
        return;
    };
    let recipient = state.offer_recipient_for(&offer).cloned();
    let company = store.company_profile().unwrap_or_default();
    let title = texts.get("offers_preview_title");
    let mut open = true;
    let mut save = false;
    let mut close = false;
    let escape = ctx.input(|input| input.key_pressed(egui::Key::Escape));
    if escape {
        crate::motion::begin_dialog_close(ctx, title);
    }
    let still_open =
        crate::components::modal_foreground(ctx, theme, &mut open, title, 720.0, |ui| {
            egui::ScrollArea::vertical()
                .max_height(360.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    offer_preview_document(ui, theme, texts, &offer, recipient.as_ref(), &company);
                });
            ui.add_space(8.0);
            ui.label(
                RichText::new(texts.get("offers_preview_hint"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            ui.add_space(6.0);
            if let Some(current) = state.offer_preview.as_mut() {
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut current.path,
                    texts.get("offers_preview_path"),
                    "Angebot.pdf",
                    None,
                );
            }
            if let Some(note) = state
                .offer_preview
                .as_ref()
                .and_then(|current| current.notice.clone())
            {
                ui.add_space(6.0);
                ui.label(RichText::new(note).size(FONT_SMALL));
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let save_button = button(
                    ui,
                    theme,
                    focus,
                    texts.get("offers_preview_save"),
                    ButtonVariant::Primary,
                );
                crate::parity::record("offer-action", "preview-save", save_button.response.rect);
                if save_button.activated {
                    save = true;
                }
                let close_button = button(
                    ui,
                    theme,
                    focus,
                    texts.get("invoices_close"),
                    ButtonVariant::Secondary,
                );
                crate::parity::record("offer-action", "preview-close", close_button.response.rect);
                if close_button.activated {
                    close = true;
                }
            });
            close
        });
    if !still_open {
        state.offer_preview = None;
        return;
    }
    if save {
        if let Some(current) = state.offer_preview.as_mut() {
            let mut path = current.path.trim().to_string();
            if path.is_empty() {
                current.notice = Some(texts.get("offers_preview_error_path").to_string());
            } else {
                if !path.to_ascii_lowercase().ends_with(".pdf") {
                    path.push_str(".pdf");
                }
                current.path = path.clone();
                match recipient.as_ref() {
                    Some(contact) => match crate::file_save::save_document(
                        &path,
                        &crate::offer_print::offer_pdf(texts, &company, &offer, contact),
                    ) {
                        Ok(saved) => {
                            current.notice =
                                Some(format!("{} {saved}", texts.get("offers_preview_saved")));
                        }
                        Err(error) => {
                            current.notice = Some(format!(
                                "{}: {error}",
                                texts.get("offers_preview_error_save")
                            ));
                        }
                    },
                    None => {
                        current.notice =
                            Some(texts.get("offers_preview_error_recipient").to_string());
                    }
                }
            }
        }
    }
}

/// Document card of the offer preview.
fn offer_preview_document(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    offer: &Offer,
    recipient: Option<&Contact>,
    company: &socdof_core::domain::settings::CompanyProfile,
) {
    ui.label(RichText::new(company.name.trim()).size(16.0).strong());
    let address = [company.street.trim(), company.zip_city.trim()]
        .into_iter()
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    if !address.is_empty() {
        ui.label(
            RichText::new(address)
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
    }
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new(texts.get("offers_document_title"))
                    .size(FONT_TITLE)
                    .strong(),
            );
            ui.label(RichText::new(&offer.number).strong());
        });
        ui.with_layout(egui::Layout::right_to_left(Align::TOP), |ui| {
            badge(
                ui,
                theme,
                texts.get(offer_status_key(offer.status)),
                offer_status_tone(offer.status),
            );
            if let Some(number) = &offer.converted_invoice_number {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(format!("{} {number}", texts.get("offers_invoice_ref")))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                });
            }
        });
    });
    ui.add_space(4.0);
    ui.label(
        RichText::new(format!(
            "{}: {}",
            texts.get("offers_number_label"),
            offer.number
        ))
        .size(FONT_SMALL)
        .color(theme.palette.text_muted),
    );
    ui.label(
        RichText::new(format!(
            "{}: {}",
            texts.get("offers_date_label"),
            format_date(offer.issued_at)
        ))
        .size(FONT_SMALL)
        .color(theme.palette.text_muted),
    );
    ui.label(
        RichText::new(format!(
            "{}: {}",
            texts.get("offers_valid_until"),
            format_date(offer.valid_until)
        ))
        .size(FONT_SMALL)
        .strong(),
    );
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(6.0);
    ui.label(
        RichText::new(texts.get("offers_recipient"))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
    );
    match recipient {
        Some(contact) => {
            for (index, line) in crate::offer_print::recipient_lines(contact)
                .iter()
                .enumerate()
            {
                if index == 0 {
                    ui.label(RichText::new(line).strong());
                } else {
                    ui.label(RichText::new(line).size(FONT_SMALL));
                }
            }
            if let Some(tax_id) = contact
                .tax_id
                .as_deref()
                .filter(|value| !value.trim().is_empty())
            {
                ui.label(
                    RichText::new(format!(
                        "{}: {}",
                        texts.get("invoices_contact_tax_id"),
                        tax_id.trim()
                    ))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
                );
            }
        }
        None => {
            ui.label(
                RichText::new(texts.get("offers_preview_error_recipient"))
                    .size(FONT_SMALL)
                    .color(theme.palette.warning),
            );
        }
    }
    if let Some(subject) = offer
        .subject
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        ui.add_space(8.0);
        ui.label(RichText::new(subject.trim()).strong());
    }
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);
    ui.label(
        RichText::new(texts.get("offers_lines_title"))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
    );
    if offer.lines.is_empty() {
        ui.label(
            RichText::new(texts.get("invoices_lines_empty"))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
    }
    for line in &offer.lines {
        ui.horizontal(|ui| {
            ui.label(RichText::new(line.description.trim()).strong());
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(money(&offer.currency_symbol, line.gross())).strong());
                ui.label(
                    RichText::new(format!("{} %", percent_text(line.tax_rate_bp)))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.label(
                    RichText::new(format!(
                        "{} × {}",
                        milli_text(line.quantity_milli),
                        money(&offer.currency_symbol, line.unit_price)
                    ))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
                );
            });
        });
    }
    ui.add_space(6.0);
    ui.separator();
    for (key, amount) in [
        ("invoices_total_net", offer.total_net()),
        ("invoices_total_tax", offer.total_tax()),
    ] {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(texts.get(key))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                let value = counted_money(
                    ui,
                    egui::Id::new(("offer-preview-total", key)),
                    &offer.currency_symbol,
                    amount,
                );
                ui.label(value);
            });
        });
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new(texts.get("invoices_total_gross")).strong());
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            let value = counted_money(
                ui,
                egui::Id::new(("offer-preview-total", "gross")),
                &offer.currency_symbol,
                offer.total_gross(),
            );
            ui.label(RichText::new(value).strong());
        });
    });
    if let Some(note) = offer
        .note
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        ui.add_space(6.0);
        ui.separator();
        ui.label(RichText::new(note.trim()).size(FONT_SMALL));
    }
}

fn detail_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    store: &Store,
    now: i64,
) {
    let Some(invoice) = state.current().cloned() else {
        state.view = InvoicesView::List;
        return;
    };

    screen_header(
        ui,
        theme,
        texts,
        focus,
        state,
        texts.get("invoices_detail_title"),
        &invoice.number,
    );
    ui.add_space(8.0);
    messages(ui, theme, texts, state);
    ui.add_space(6.0);

    card(ui, theme, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(&invoice.number).size(FONT_TITLE).strong());
            badge(
                ui,
                theme,
                texts.get(status_key(invoice.status)),
                status_tone(invoice.status),
            );
        });
        ui.add_space(8.0);
        for (label, value) in [
            ("invoices_col_contact", state.recipient_label(&invoice)),
            ("invoices_issued", format_date(invoice.issued_at)),
            ("invoices_due", format_date(invoice.due_at)),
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
        if let Some(note) = &invoice.note {
            ui.add_space(6.0);
            ui.label(RichText::new(note).size(FONT_SMALL));
        }
    });

    ui.add_space(12.0);
    card(ui, theme, |ui| {
        ui.label(RichText::new(texts.get("invoices_lines_title")).strong());
        ui.add_space(6.0);
        // Six columns of amounts do not fit the phone panel: below the stacking width every line
        // shows its description first and the figures underneath.
        if ui.available_width() < crate::components::FORM_STACK_WIDTH {
            for line in &invoice.lines {
                ui.label(RichText::new(&line.description).strong());
                ui.label(
                    RichText::new(format!(
                        "{} × {} = {}",
                        milli_text(line.quantity_milli),
                        money(&invoice.currency_symbol, line.unit_price),
                        money(&invoice.currency_symbol, line.gross())
                    ))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
                );
                ui.label(
                    RichText::new(format!(
                        "{} {} · {} {}",
                        texts.get("invoices_total_net"),
                        money(&invoice.currency_symbol, line.net()),
                        texts.get("invoices_total_tax"),
                        money(&invoice.currency_symbol, line.tax())
                    ))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
                );
                ui.add_space(6.0);
            }
        } else {
            egui::Grid::new("socdof-invoice-lines")
                .num_columns(6)
                .spacing(egui::vec2(14.0, 6.0))
                .show(ui, |ui| {
                    for key in [
                        "invoices_line_description",
                        "invoices_line_quantity",
                        "invoices_line_price",
                        "invoices_total_net",
                        "invoices_total_tax",
                        "invoices_total_gross",
                    ] {
                        ui.label(
                            RichText::new(texts.get(key))
                                .size(FONT_SMALL)
                                .strong()
                                .color(theme.palette.text_muted),
                        );
                    }
                    ui.end_row();
                    for line in &invoice.lines {
                        ui.label(&line.description);
                        ui.label(milli_text(line.quantity_milli));
                        ui.label(money(&invoice.currency_symbol, line.unit_price));
                        ui.label(money(&invoice.currency_symbol, line.net()));
                        ui.label(money(&invoice.currency_symbol, line.tax()));
                        ui.label(money(&invoice.currency_symbol, line.gross()));
                        ui.end_row();
                    }
                });
        }
        ui.add_space(8.0);
        for (label, amount) in [
            ("invoices_total_net", invoice.total_net()),
            ("invoices_total_tax", invoice.total_tax()),
            ("invoices_total_gross", invoice.total_gross()),
        ] {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(texts.get(label))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                let value = counted_money(
                    ui,
                    egui::Id::new(("invoice-detail-total", label)),
                    &invoice.currency_symbol,
                    amount,
                );
                ui.label(RichText::new(value).strong());
            });
        }
    });

    ui.add_space(12.0);
    let mut mark = None;
    let mut post = false;
    let mut cancel = false;
    let mut edit = false;
    let mut duplicate = false;
    let mut delete = false;
    let mut dunning = false;
    let mut mail = false;
    let mut payment = false;
    let mut print = false;
    let mut fattura = false;
    let mut templates = false;
    let mut open_editor = false;
    // Up to nine actions do not fit one phone line; wrapping keeps every button reachable.
    ui.horizontal_wrapped(|ui| {
        // The draft goes out with one click: it becomes `Sent` and its positions leave the stock.
        if invoice.status == InvoiceStatus::Draft
            && button(
                ui,
                theme,
                focus,
                texts.get("invoices_post"),
                ButtonVariant::Primary,
            )
            .activated
        {
            post = true;
        }
        if invoice.status != InvoiceStatus::Sent && invoice.status != InvoiceStatus::Cancelled {
            let activated = button(
                ui,
                theme,
                focus,
                texts.get("invoices_mark_sent"),
                ButtonVariant::Secondary,
            )
            .activated;
            if activated {
                mark = Some(InvoiceStatus::Sent);
            }
        }
        if invoice.status != InvoiceStatus::Paid && invoice.status != InvoiceStatus::Cancelled {
            let activated = button(
                ui,
                theme,
                focus,
                texts.get("invoices_mark_paid"),
                ButtonVariant::Primary,
            )
            .activated;
            if activated {
                mark = Some(InvoiceStatus::Paid);
            }
        }
        if invoice.status == InvoiceStatus::Cancelled {
            let activated = button(
                ui,
                theme,
                focus,
                texts.get("invoices_reopen"),
                ButtonVariant::Secondary,
            )
            .activated;
            if activated {
                mark = Some(InvoiceStatus::Draft);
            }
        } else {
            let activated = button(
                ui,
                theme,
                focus,
                texts.get("invoices_cancel_invoice"),
                ButtonVariant::Danger,
            )
            .activated;
            if activated {
                cancel = true;
            }
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("invoices_dunning_button"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            dunning = true;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("invoices_mail_button"),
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
            texts.get("invoices_payment_button"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            payment = true;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("invoices_print_button"),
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
            texts.get("invoices_fattura_button"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            fattura = true;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("invoices_open_editor"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            open_editor = true;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("invoices_templates_button"),
            ButtonVariant::Ghost,
        )
        .activated
        {
            templates = true;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("invoices_edit"),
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
            texts.get("invoices_duplicate"),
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
            texts.get("invoices_delete"),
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
            texts.get("invoices_back"),
            ButtonVariant::Ghost,
        )
        .activated
        {
            state.view = InvoicesView::List;
        }
    });

    if post && state.book_selected(store, now).is_err() {
        state.error = Some("invoices_error_status");
    }
    if cancel && state.cancel_selected(store, now).is_err() {
        state.error = Some("invoices_error_status");
    }
    if let Some(status) = mark {
        if state.set_status(store, status, now).is_err() {
            state.error = Some("invoices_error_status");
        }
    }
    if edit {
        state.start_edit();
    }
    if duplicate && state.duplicate_selected(store, now).is_err() {
        state.error = Some("invoices_error_save");
    }
    if delete {
        state.confirm_delete = true;
    }
    if templates {
        state.templates.open(store);
    }
    if open_editor {
        let customer = state.recipient_label(&invoice);
        let mut body = format!(
            "{}: {}\n{}: {}\n{}: {}\n\n{}:\n",
            texts.get("invoices_col_contact"),
            customer,
            texts.get("invoices_issued"),
            format_date(invoice.issued_at),
            texts.get("invoices_due"),
            format_date(invoice.due_at),
            texts.get("invoices_lines_title"),
        );
        for line in &invoice.lines {
            body.push_str(&format!(
                "- {} × {} = {}\n",
                milli_text(line.quantity_milli),
                money(&invoice.currency_symbol, line.unit_price),
                money(&invoice.currency_symbol, line.gross())
            ));
        }
        body.push_str(&format!(
            "\n{}: {}\n{}: {}\n{}: {}",
            texts.get("invoices_total_net"),
            money(&invoice.currency_symbol, invoice.total_net()),
            texts.get("invoices_total_tax"),
            money(&invoice.currency_symbol, invoice.total_tax()),
            texts.get("invoices_total_gross"),
            money(&invoice.currency_symbol, invoice.total_gross())
        ));
        if let Some(note) = &invoice.note {
            body.push_str(&format!("\n\n{}: {}", texts.get("invoices_note"), note));
        }
        state.open_editor = Some((
            format!("{} {}", texts.get("invoices_detail_title"), invoice.number),
            body,
        ));
    }
    if print {
        state.actions.open_print(&invoice);
    }
    if fattura {
        let company = store.company_profile().unwrap_or_default();
        state.actions.open_fattura(&invoice, &company);
    }

    if dunning || mail || payment {
        let company = store.company_profile().unwrap_or_default();
        let contact = state.recipient_for(&invoice).cloned();
        let customer = contact
            .as_ref()
            .map(contact_label)
            .unwrap_or_else(|| state.recipient_label(&invoice));
        if dunning {
            state.actions.open_dunning(&invoice, now);
        }
        if mail {
            state
                .actions
                .open_email(&invoice, &customer, contact.as_ref(), &company);
        }
        if payment {
            state.actions.open_payment(now);
        }
    }
}

fn form_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    store: &Store,
    now: i64,
) {
    let editing = state.selected.is_some();
    let title = if editing {
        texts.get("invoices_edit_title")
    } else {
        texts.get("invoices_new_title")
    };
    let area = ui.max_rect();
    let ctx = ui.ctx().clone();
    let popup_was_open = state.contact_popup.open.is_some()
        || state.channel_popup.open.is_some()
        || state.sdi_format_popup.open.is_some();

    // The reference renders the form as a full page inside the invoices window: header,
    // scrollable body and a sticky action bar (`InvoicesModule.tsx`).
    let width = area.width();
    let height = area.height();
    let origin = area.min;
    let header_height = 58.0;
    let footer_height = 64.0;
    let body_height = (height - header_height - footer_height).max(120.0);

    let mut save = false;
    let mut cancel = false;
    let mut add_line = false;
    let mut remove_line = None;

    egui::Area::new(egui::Id::new("invoice-form-dialog"))
        .order(egui::Order::Foreground)
        .fixed_pos(origin)
        .show(&ctx, |ui| {
            ui.set_width(width);
            egui::Frame::none()
                .fill(theme.palette.surface)
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.allocate_ui_with_layout(
                        Vec2::new(width, header_height),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.add_space(20.0);
                            let (tile, _) =
                                ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                            ui.painter().rect(
                                tile,
                                Rounding::same(8.0),
                                crate::tokens::with_alpha(theme.accent.base, 22),
                                Stroke::NONE,
                            );
                            Icon::Receipt.draw(
                                ui.painter(),
                                Rect::from_center_size(tile.center(), Vec2::splat(17.0)),
                                theme.accent_text(),
                                1.7,
                            );
                            ui.add_space(10.0);
                            // The close button reserves its slot first so a long title can never
                            // run underneath it on phone widths.
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.add_space(12.0);
                                    if crate::components::icon_button(
                                        ui,
                                        theme,
                                        focus,
                                        Icon::Close,
                                        texts.get("invoices_close"),
                                    )
                                    .activated
                                    {
                                        cancel = true;
                                    }
                                    ui.add_space(8.0);
                                    ui.with_layout(
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(format!(
                                                        "{} ({})",
                                                        title, state.draft.number
                                                    ))
                                                    .size(14.0)
                                                    .family(crate::theme::semibold())
                                                    .color(theme.palette.text),
                                                )
                                                .wrap(true),
                                            );
                                        },
                                    );
                                },
                            );
                        },
                    );
                    ui.painter().line_segment(
                        [
                            egui::pos2(ui.min_rect().left(), ui.min_rect().top() + header_height),
                            egui::pos2(ui.min_rect().right(), ui.min_rect().top() + header_height),
                        ],
                        Stroke::new(1.0_f32, theme.palette.border),
                    );

                    egui::ScrollArea::vertical()
                        .max_height(body_height)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add_space(16.0);
                            ui.horizontal(|ui| {
                                // Reserve both paddings: the scroll area hands out the full window
                                // width, so the body used to end at the window edge on the right.
                                let column = (ui.available_width() - 40.0).max(240.0);
                                ui.add_space(20.0);
                                ui.vertical(|ui| {
                                    ui.set_width(column);
                                    messages(ui, theme, texts, state);
                                    if let Some(source) = &state.import_source {
                                        if !source.is_empty() {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(source)
                                                        .size(FONT_SMALL)
                                                        .color(theme.palette.text_muted),
                                                )
                                                .wrap(true),
                                            );
                                        }
                                    }
                                    company_banner(ui, theme, texts, focus, state);
                                    form_body(
                                        ui,
                                        theme,
                                        texts,
                                        focus,
                                        state,
                                        &mut add_line,
                                        &mut remove_line,
                                    );
                                    ui.add_space(16.0);
                                });
                            });
                        });

                    let footer_top = ui.min_rect().bottom();
                    ui.painter().line_segment(
                        [
                            egui::pos2(ui.min_rect().left(), footer_top),
                            egui::pos2(ui.min_rect().right(), footer_top),
                        ],
                        Stroke::new(1.0_f32, theme.palette.border),
                    );
                    ui.allocate_ui_with_layout(
                        Vec2::new(width, footer_height),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.add_space(20.0);
                            if button(
                                ui,
                                theme,
                                focus,
                                texts.get("invoices_cancel"),
                                ButtonVariant::Ghost,
                            )
                            .activated
                            {
                                cancel = true;
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.add_space(20.0);
                                    if button(
                                        ui,
                                        theme,
                                        focus,
                                        texts.get("invoices_save"),
                                        ButtonVariant::Primary,
                                    )
                                    .activated
                                    {
                                        save = true;
                                    }
                                },
                            );
                        },
                    );
                });
        });

    if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        if state.stock_picker_open {
            crate::motion::begin_dialog_close(&ctx, texts.get("invoices_stock_title"));
        } else if state.trip_picker_open {
            crate::motion::begin_dialog_close(&ctx, texts.get("invoices_trip_title"));
        } else if !popup_was_open {
            cancel = true;
        }
    }
    if add_line {
        state.draft.lines.push(InvoiceLineDraft::default());
    }
    if let Some(index) = remove_line {
        state.draft.lines.remove(index);
    }
    if save && state.save(store, now).is_err() {
        state.error = Some("invoices_error_save");
    }
    if cancel {
        state.cancel_edit();
    }
    stock_picker_dialog(&ctx, theme, texts, focus, state);
    trip_picker_dialog(&ctx, theme, texts, focus, state);
}

/// Body of the invoice dialog: customer, note, positions and totals.
/// Translated month, weekday and navigation labels of the date picker.
fn date_labels(texts: &UiTexts) -> DateFieldLabels<'_> {
    DateFieldLabels {
        weekdays: texts.weekday_names(),
        months: texts.month_names(),
        previous: texts.get("calendar_previous"),
        next: texts.get("calendar_next"),
    }
}

/// Dialog that lists warehouse articles and appends the chosen one as a position.
///
/// The dialog stays open after a pick, so the same or another article can be added several times.
fn stock_picker_dialog(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
) {
    let mut open = state.stock_picker_open;
    if !open {
        return;
    }
    let products = state.products.clone();
    let mut picked: Option<Product> = None;
    let still_open = crate::components::modal_foreground(
        ctx,
        theme,
        &mut open,
        texts.get("invoices_stock_title"),
        560.0,
        |ui| {
            let mut close = false;
            if products.is_empty() {
                empty_state(
                    ui,
                    theme,
                    texts.get("invoices_stock_empty"),
                    texts.get("invoices_stock_empty_hint"),
                );
            } else {
                ui.label(
                    RichText::new(texts.get("invoices_stock_hint"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.add_space(6.0);
                egui::ScrollArea::vertical()
                    .max_height(360.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        for product in &products {
                            egui::Frame::none()
                                .fill(theme.palette.surface_muted)
                                .stroke(Stroke::new(1.0_f32, theme.palette.border))
                                .rounding(Rounding::same(10.0))
                                .inner_margin(egui::Margin::same(10.0))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            let heading = if product.sku.trim().is_empty() {
                                                product.name.clone()
                                            } else {
                                                format!("{} · {}", product.name, product.sku)
                                            };
                                            ui.label(
                                                RichText::new(heading)
                                                    .family(crate::theme::semibold())
                                                    .color(theme.palette.text),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{}  ·  {}: {} {}",
                                                    money("€", product.price),
                                                    texts.get("invoices_stock_available"),
                                                    product.stock,
                                                    product.unit
                                                ))
                                                .size(FONT_SMALL)
                                                .color(theme.palette.text_muted),
                                            );
                                        });
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if button(
                                                    ui,
                                                    theme,
                                                    focus,
                                                    texts.get("invoices_stock_take"),
                                                    ButtonVariant::Secondary,
                                                )
                                                .activated
                                                {
                                                    picked = Some(product.clone());
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(6.0);
                        }
                    });
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("invoices_close"),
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
    state.stock_picker_open = still_open;
    if let Some(product) = picked {
        state.add_product_line(&product);
    }
}

/// Dialog that lists logbook trips and appends the chosen trips as positions.
fn trip_picker_dialog(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
) {
    let mut open = state.trip_picker_open;
    if !open {
        return;
    }
    let trips = state.trips.clone();
    let vehicles = state.vehicles.clone();
    let contacts = state.contacts.clone();
    let currency = state.currency.clone();
    let rate = state.km_rate_cents.filter(|rate| *rate > 0);
    let mut picked: Option<FleetTrip> = None;
    let still_open = crate::components::modal_foreground(
        ctx,
        theme,
        &mut open,
        texts.get("invoices_trip_title"),
        620.0,
        |ui| {
            let mut close = false;
            if rate.is_none() {
                empty_state(
                    ui,
                    theme,
                    texts.get("invoices_trip_rate_missing"),
                    texts.get("invoices_trip_rate_missing_hint"),
                );
            } else if trips.is_empty() {
                empty_state(
                    ui,
                    theme,
                    texts.get("invoices_trip_empty"),
                    texts.get("invoices_trip_empty_hint"),
                );
            } else {
                let rate_cents = rate.unwrap_or_default();
                let rate_text = format!(
                    "{} {}",
                    Money::from_cents(rate_cents).format_localized(&currency),
                    texts.get("settings_km_rate_unit")
                );
                ui.label(
                    RichText::new(texts.get("invoices_trip_hint"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.add_space(6.0);
                crate::components::card(ui, theme, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(360.0)
                        .show(ui, |ui| {
                            for trip in &trips {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(trip.billing_description())
                                                .family(crate::theme::semibold())
                                                .color(theme.palette.text),
                                        );
                                        let total =
                                            Money::from_cents(trip.billing_total_cents(rate_cents))
                                                .format_localized(&currency);
                                        ui.label(
                                            RichText::new(format!(
                                                "{} km × {} = {}",
                                                trip.distance_km, rate_text, total
                                            ))
                                            .size(FONT_SMALL)
                                            .color(theme.palette.text_muted),
                                        );
                                        let contact = trip
                                            .contact_id
                                            .or_else(|| {
                                                vehicles
                                                    .iter()
                                                    .find(|vehicle| vehicle.id == trip.vehicle_id)
                                                    .and_then(|vehicle| vehicle.contact_id)
                                            })
                                            .and_then(|id| {
                                                contacts
                                                    .iter()
                                                    .find(|contact| contact.id == id)
                                                    .map(contact_label)
                                            });
                                        ui.label(
                                            RichText::new(contact.unwrap_or_else(|| {
                                                texts.get("invoices_contact_none").to_string()
                                            }))
                                            .size(FONT_SMALL)
                                            .color(theme.palette.text_muted),
                                        );
                                    });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if button(
                                                ui,
                                                theme,
                                                focus,
                                                texts.get("invoices_stock_take"),
                                                ButtonVariant::Secondary,
                                            )
                                            .activated
                                            {
                                                picked = Some(trip.clone());
                                            }
                                        },
                                    );
                                });
                                ui.add_space(6.0);
                            }
                        });
                });
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("invoices_close"),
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
    state.trip_picker_open = still_open;
    if let Some(trip) = picked {
        state.add_trip_line(&trip);
    }
}

fn form_body(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    add_line: &mut bool,
    remove_line: &mut Option<usize>,
) {
    ui.label(
        RichText::new(texts.get("invoices_form_customer"))
            .size(FONT_SMALL)
            .family(crate::theme::semibold())
            .color(theme.palette.text),
    );
    ui.add_space(4.0);
    let customer = egui::Frame::none()
        .fill(theme.palette.surface_muted)
        .stroke(Stroke::new(1.0_f32, theme.palette.border))
        .rounding(Rounding::same(12.0))
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if state.contacts.is_empty() {
                ui.label(
                    RichText::new(texts.get("invoices_contact_empty"))
                        .size(FONT_SMALL)
                        .family(crate::theme::semibold())
                        .color(theme.palette.text),
                );
                ui.label(
                    RichText::new(texts.get("invoices_contact_empty_hint"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                return;
            }
            let names: Vec<String> = state.contacts.iter().map(contact_label).collect();
            let labels: Vec<&str> = names.iter().map(String::as_str).collect();
            ui.vertical(|ui| {
                if let Some(contact) = state.contacts.get(state.draft.contact) {
                    let display = contact_label(contact);
                    ui.label(
                        RichText::new(&display)
                            .size(FONT_SMALL)
                            .family(crate::theme::semibold())
                            .color(theme.palette.text),
                    );
                    if let Some(company) = contact
                        .company_name
                        .as_deref()
                        .map(str::trim)
                        .filter(|value| !value.is_empty() && *value != display)
                    {
                        ui.label(
                            RichText::new(format!(
                                "{}: {}",
                                texts.get("invoices_contact_company"),
                                company
                            ))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                        );
                    }
                    let address = [
                        contact.street.as_deref().map(str::trim),
                        Some(
                            [
                                contact.zip.as_deref().map(str::trim).unwrap_or(""),
                                contact.city.as_deref().map(str::trim).unwrap_or(""),
                            ]
                            .join(" ")
                            .trim()
                            .to_string(),
                        )
                        .as_deref(),
                        contact.country.as_deref().map(str::trim),
                    ]
                    .into_iter()
                    .flatten()
                    .filter(|value| !value.is_empty())
                    .collect::<Vec<_>>()
                    .join(", ");
                    if !address.is_empty() {
                        ui.label(
                            RichText::new(format!(
                                "{}: {}",
                                texts.get("invoices_contact_address"),
                                address
                            ))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                        );
                    }
                    if let Some(tax_id) = contact
                        .tax_id
                        .as_deref()
                        .map(str::trim)
                        .filter(|value| !value.is_empty())
                    {
                        ui.label(
                            RichText::new(format!(
                                "{}: {}",
                                texts.get("invoices_contact_tax_id"),
                                tax_id
                            ))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                        );
                    }
                    let contact_line = [
                        contact.email.as_deref().map(str::trim),
                        contact.phone.as_deref().map(str::trim),
                    ]
                    .into_iter()
                    .flatten()
                    .filter(|value| !value.is_empty())
                    .collect::<Vec<_>>()
                    .join(" · ");
                    if !contact_line.is_empty() {
                        ui.label(
                            RichText::new(contact_line)
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                        );
                    }
                }
                ui.add_space(6.0);
                let none_label = texts.get("invoices_contact_none");
                let mut all_labels = labels;
                all_labels.push(none_label);
                let mut selection = if state.draft.contact < state.contacts.len() {
                    state.draft.contact
                } else {
                    state.contacts.len()
                };
                if select(
                    ui,
                    theme,
                    focus,
                    &mut state.contact_popup,
                    "invoice-contact",
                    &mut selection,
                    &all_labels,
                ) {
                    state.draft.contact = if selection < state.contacts.len() {
                        selection
                    } else {
                        NO_CONTACT
                    };
                    state.trip_without_contact = false;
                }
                if state.draft.contact == NO_CONTACT && state.trip_without_contact {
                    ui.label(
                        RichText::new(texts.get("invoices_trip_no_contact_hint"))
                            .size(FONT_SMALL)
                            .color(theme.palette.warning),
                    );
                }
            });
        });
    // Width of the card that already sits inside the page. The e-invoice card below reuses it so
    // it lines up with the rest of the form instead of running 16 px further right.
    let form_width = customer.response.rect.width();

    ui.add_space(14.0);
    // The reference puts the invoice and due date side by side, then the subject across the form.
    if ui.available_width() < 560.0 {
        date_field(
            ui,
            theme,
            focus,
            &mut state.issued_date,
            &mut state.draft.issued,
            texts.get("invoices_date"),
            "TT.MM.JJJJ",
            &date_labels(texts),
        );
        ui.add_space(10.0);
        date_field(
            ui,
            theme,
            focus,
            &mut state.due_date,
            &mut state.draft.due,
            texts.get("invoices_due_date"),
            "TT.MM.JJJJ",
            &date_labels(texts),
        );
    } else {
        let width = (ui.available_width() - 16.0) / 2.0;
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(width, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(width);
                date_field(
                    ui,
                    theme,
                    focus,
                    &mut state.issued_date,
                    &mut state.draft.issued,
                    texts.get("invoices_date"),
                    "TT.MM.JJJJ",
                    &date_labels(texts),
                );
            });
            ui.add_space(16.0);
            ui.allocate_ui_with_layout(Vec2::new(width, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(width);
                date_field(
                    ui,
                    theme,
                    focus,
                    &mut state.due_date,
                    &mut state.draft.due,
                    texts.get("invoices_due_date"),
                    "TT.MM.JJJJ",
                    &date_labels(texts),
                );
            });
        });
    }
    ui.add_space(14.0);
    text_field(
        ui,
        theme,
        focus,
        &mut state.draft.subject,
        texts.get("invoices_subject"),
        texts.get("invoices_subject_hint"),
        None,
    );

    ui.add_space(14.0);
    // Sales channel: a direct sale or an order from a marketplace. It is printed on the document.
    let mut channel_choice = socdof_core::domain::invoice::InvoiceChannel::all()
        .iter()
        .position(|channel| *channel == state.draft.channel)
        .unwrap_or(0);
    let previous_channel = channel_choice;
    let channel_labels = socdof_core::domain::invoice::InvoiceChannel::all()
        .map(|channel| texts.get(channel.label_key()));
    ui.label(
        RichText::new(texts.get("invoices_channel"))
            .size(FONT_SMALL)
            .family(crate::theme::semibold())
            .color(theme.palette.text_muted),
    );
    ui.label(
        RichText::new(texts.get("invoices_channels_hint"))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
    );
    ui.add_space(4.0);
    ui.allocate_ui(Vec2::new(ui.available_width().min(240.0), 0.0), |ui| {
        select(
            ui,
            theme,
            focus,
            &mut state.channel_popup,
            "invoice-channel",
            &mut channel_choice,
            &channel_labels,
        );
    });
    if channel_choice != previous_channel {
        state.draft.channel = socdof_core::domain::invoice::InvoiceChannel::all()[channel_choice];
    }

    ui.add_space(14.0);
    let positions_header = |ui: &mut egui::Ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new(texts.get("invoices_lines_title").to_uppercase())
                    .size(FONT_SMALL)
                    .family(crate::theme::semibold())
                    .color(theme.palette.text_muted),
            );
            ui.label(
                RichText::new(texts.get("invoices_form_items_hint"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
        });
    };
    // On phone widths the reference stacks the hint and the add button instead of overlaying them.
    if ui.available_width() < 560.0 {
        positions_header(ui);
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("invoices_line_add"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                *add_line = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("invoices_stock_pick"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                state.stock_picker_open = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("invoices_trip_pick"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                state.trip_picker_open = true;
            }
        });
    } else {
        ui.horizontal(|ui| {
            positions_header(ui);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("invoices_line_add"),
                    ButtonVariant::Secondary,
                )
                .activated
                {
                    *add_line = true;
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("invoices_stock_pick"),
                    ButtonVariant::Secondary,
                )
                .activated
                {
                    state.stock_picker_open = true;
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("invoices_trip_pick"),
                    ButtonVariant::Secondary,
                )
                .activated
                {
                    state.trip_picker_open = true;
                }
            });
        });
    }
    ui.add_space(6.0);
    if state.draft.lines.is_empty() {
        empty_state(ui, theme, texts.get("invoices_lines_empty"), "");
        return;
    }

    let available = ui.available_width();
    let (widths, narrow) = position_table(available, crate::theme::text_scale(ui.ctx()));
    if narrow {
        for (index, line) in state.draft.lines.iter_mut().enumerate() {
            egui::Frame::none()
                .fill(theme.palette.surface)
                .stroke(Stroke::new(1.0_f32, theme.palette.border))
                .rounding(Rounding::same(10.0))
                .inner_margin(egui::Margin::same(10.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let description_width = ui.available_width();
                    form_input(
                        ui,
                        theme,
                        &mut line.description,
                        texts.get("invoices_line_description_hint"),
                        description_width,
                    );
                    ui.add_space(6.0);
                    // Stacked fields keep their column labels so the bare numbers in the inputs
                    // stay readable without the table header.
                    let field_label = |ui: &mut egui::Ui, key: &str| {
                        ui.label(
                            RichText::new(texts.get(key))
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                        );
                    };
                    ui.horizontal(|ui| {
                        let width = (ui.available_width() - 16.0) / 2.0;
                        ui.vertical(|ui| {
                            ui.set_width(width);
                            field_label(ui, "invoices_line_quantity");
                            form_input(ui, theme, &mut line.quantity, "0", width);
                        });
                        ui.vertical(|ui| {
                            ui.set_width(width);
                            field_label(ui, "invoices_line_price");
                            form_input(ui, theme, &mut line.unit_price, "0,00", width);
                        });
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let width = (ui.available_width() - 16.0) / 2.0;
                        ui.vertical(|ui| {
                            ui.set_width(width);
                            field_label(ui, "invoices_col_discount");
                            form_input(ui, theme, &mut line.discount, "0", width);
                        });
                        ui.vertical(|ui| {
                            ui.set_width(width);
                            field_label(ui, "invoices_line_tax");
                            form_input(ui, theme, &mut line.tax_rate, "19", width);
                        });
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if let Some(total) = draft_line_net(line) {
                            ui.label(
                                RichText::new(money("€", total))
                                    .size(FONT_SMALL)
                                    .family(crate::theme::semibold()),
                            );
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if crate::components::icon_button(
                                ui,
                                theme,
                                focus,
                                Icon::Trash,
                                texts.get("invoices_line_remove"),
                            )
                            .activated
                            {
                                *remove_line = Some(index);
                            }
                        });
                    });
                });
            ui.add_space(8.0);
        }
    } else {
        let headers = [
            texts.get("invoices_col_product"),
            texts.get("invoices_line_quantity"),
            texts.get("invoices_line_price"),
            texts.get("invoices_col_discount"),
            texts.get("invoices_line_tax"),
            texts.get("invoices_col_total"),
            "",
        ];
        egui::Frame::none()
            .stroke(Stroke::new(1.0_f32, theme.palette.border))
            .rounding(Rounding::same(10.0))
            .show(ui, |ui| {
                ui.set_width(available);
                egui::Frame::none()
                    .fill(theme.palette.surface_muted)
                    .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            for (index, header) in headers.iter().enumerate() {
                                ui.allocate_ui_with_layout(
                                    Vec2::new(widths[index], 18.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.set_min_width(widths[index]);
                                        if !header.is_empty() {
                                            ui.label(
                                                RichText::new(*header)
                                                    .size(FONT_SMALL)
                                                    .family(crate::theme::semibold())
                                                    .color(theme.palette.text_muted),
                                            );
                                        }
                                    },
                                );
                            }
                        });
                    });
                for (index, line) in state.draft.lines.iter_mut().enumerate() {
                    let top = ui.min_rect().top();
                    ui.painter().line_segment(
                        [
                            egui::pos2(ui.min_rect().left() + 12.0, top),
                            egui::pos2(ui.min_rect().right() - 12.0, top),
                        ],
                        Stroke::new(1.0_f32, with_alpha(theme.palette.border, 160)),
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        form_cell(ui, widths[0], |ui| {
                            form_input(
                                ui,
                                theme,
                                &mut line.description,
                                texts.get("invoices_line_description_hint"),
                                widths[0],
                            );
                        });
                        form_cell(ui, widths[1], |ui| {
                            form_input(
                                ui,
                                theme,
                                &mut line.quantity,
                                texts.get("invoices_line_quantity"),
                                widths[1],
                            );
                        });
                        form_cell(ui, widths[2], |ui| {
                            form_input(
                                ui,
                                theme,
                                &mut line.unit_price,
                                texts.get("invoices_line_price"),
                                widths[2],
                            );
                        });
                        form_cell(ui, widths[3], |ui| {
                            form_input(
                                ui,
                                theme,
                                &mut line.discount,
                                texts.get("invoices_col_discount"),
                                widths[3],
                            );
                        });
                        form_cell(ui, widths[4], |ui| {
                            form_input(
                                ui,
                                theme,
                                &mut line.tax_rate,
                                texts.get("invoices_line_tax"),
                                widths[4],
                            );
                        });
                        form_cell(ui, widths[5], |ui| {
                            if let Some(total) = draft_line_net(line) {
                                ui.label(
                                    RichText::new(money("€", total))
                                        .size(FONT_SMALL)
                                        .family(crate::theme::semibold())
                                        .color(theme.palette.text),
                                );
                            }
                        });
                        form_cell(ui, widths[6], |ui| {
                            if crate::components::icon_button(
                                ui,
                                theme,
                                focus,
                                Icon::Trash,
                                texts.get("invoices_line_remove"),
                            )
                            .activated
                            {
                                *remove_line = Some(index);
                            }
                        });
                    });
                    ui.add_space(8.0);
                }
            });
    }

    ui.add_space(16.0);
    sdi_block(ui, theme, texts, focus, state, form_width);
    ui.add_space(16.0);
    let (net, tax, gross) = draft_totals(&state.draft);
    if ui.available_width() < 640.0 {
        totals_block(ui, theme, texts, net, tax, gross);
    } else {
        // The totals card is laid out from the right edge first, so it can never be pushed
        // past the dialog on a width where the note field wants more room than is left.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            ui.add_space(20.0);
            ui.allocate_ui_with_layout(Vec2::new(284.0, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(284.0);
                totals_block(ui, theme, texts, net, tax, gross);
            });
            ui.add_space(16.0);
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
                ui.set_width(ui.available_width());
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut state.draft.note,
                    texts.get("invoices_note"),
                    texts.get("invoices_note_hint"),
                    None,
                );
            });
        });
    }
}

/// One fixed-width cell of a position row, keeping header and fields on the same grid.
/// Column widths of the position table and whether its rows have to stack.
///
/// The numeric columns grow with the text size, so a larger font never cuts the placeholder of the
/// price field. At the default size the factor is 1 and the table keeps the reference widths. The
/// description keeps at least 160 points; below that the rows stack like the phone layout.
fn position_table(available: f32, scale: f32) -> ([f32; 7], bool) {
    let fixed = [
        70.0 * scale,
        110.0 * scale,
        78.0 * scale,
        70.0 * scale,
        110.0 * scale,
        34.0,
    ];
    let gaps = 8.0 * 6.0;
    // 474 points hold the six numeric columns plus the two points of slack of the reference.
    let desc = available - 474.0 * scale - gaps - 24.0;
    (
        [
            desc.max(160.0),
            fixed[0],
            fixed[1],
            fixed[2],
            fixed[3],
            fixed[4],
            fixed[5],
        ],
        available < 700.0 || desc < 160.0,
    )
}

fn form_cell(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(
        Vec2::new(width, 34.0),
        egui::Layout::left_to_right(egui::Align::Center),
        add,
    );
}

/// One input of the position table, sized to its column with the field padding of the reference.
fn form_input(ui: &mut egui::Ui, theme: &Theme, value: &mut String, hint: &str, width: f32) {
    ui.add_sized(
        Vec2::new(width, 34.0),
        egui::TextEdit::singleline(value)
            .hint_text(hint)
            .margin(crate::tokens::FIELD_PADDING)
            .desired_width(width)
            .text_color(theme.palette.text),
    );
}

/// Right-aligned totals card of the invoice form.
fn totals_block(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    net: Money,
    tax: Money,
    gross: Money,
) {
    egui::Frame::none()
        .fill(theme.palette.surface_muted)
        .stroke(Stroke::new(1.0_f32, theme.palette.border))
        .rounding(Rounding::same(12.0))
        .inner_margin(egui::Margin::symmetric(14.0, 10.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            for (label, amount) in [("invoices_total_net", net), ("invoices_total_tax", tax)] {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(texts.get(label))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let value = counted_money(
                            ui,
                            egui::Id::new(("invoice-form-total", label)),
                            "€",
                            amount,
                        );
                        ui.label(RichText::new(value).size(FONT_SMALL));
                    });
                });
                ui.add_space(4.0);
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(texts.get("invoices_total_gross"))
                        .size(FONT_BODY)
                        .family(crate::theme::semibold()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let value = counted_money(
                        ui,
                        egui::Id::new(("invoice-form-total", "gross")),
                        "€",
                        gross,
                    );
                    ui.label(
                        RichText::new(value)
                            .size(FONT_BODY)
                            .family(crate::theme::semibold())
                            .color(theme.accent_text()),
                    );
                });
            });
        });
}

/// Net amount of one position as currently typed; `None` while the fields are incomplete.
fn draft_line_net(line: &InvoiceLineDraft) -> Option<Money> {
    let quantity = parse_quantity(&line.quantity)?;
    let unit_price = Money::parse(&line.unit_price)?;
    let discount_bp = if line.discount.trim().is_empty() {
        0
    } else {
        parse_percent_bp(&line.discount)?
    };
    let gross = unit_price.cents() * quantity / 1_000;
    Some(Money::from_cents(gross * (10_000 - discount_bp) / 10_000))
}

/// Italian e-invoicing block of the reference: transfer format, recipient code, PEC, CIG, CUP and
/// the stamp duty toggle, framed in the reference's soft green.
fn sdi_block(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    max_width: f32,
) {
    let success = theme.palette.success;
    // The frame grows to its content. Cap it at the positions card above so the green card lines
    // up with the rest of the form instead of pushing past its right edge.
    let card_width = ui.available_width().min(max_width).max(200.0);
    // Opaque tints mixed from the theme surface keep the card readable in both appearances;
    // a translucent success fill turns into a saturated green slab on the dark surface.
    let surface = theme.palette.surface;
    egui::Frame::none()
        .fill(crate::tokens::mix(surface, success, 0.10))
        .stroke(Stroke::new(
            1.0_f32,
            crate::tokens::mix(surface, success, 0.40),
        ))
        .rounding(Rounding::same(14.0))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            let inner = (card_width - 28.0).max(200.0);
            ui.set_max_width(inner);
            ui.set_width(inner);
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                Icon::Shield.draw(ui.painter(), rect, success, 1.6);
                ui.add_space(6.0);
                // The agency stays on the right and the title wraps in the room that is left;
                // on phone widths it moves under the title instead of squeezing it onto three
                // lines.
                if ui.available_width() < 480.0 {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(texts.get("invoices_sdi_title"))
                                .size(FONT_SMALL)
                                .family(crate::theme::semibold())
                                .color(theme.palette.text),
                        );
                        ui.label(
                            RichText::new(texts.get("invoices_sdi_agency"))
                                .size(FONT_SMALL)
                                .color(success),
                        );
                    });
                } else {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(texts.get("invoices_sdi_agency"))
                                .size(FONT_SMALL)
                                .color(success),
                        );
                        ui.add_space(8.0);
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(texts.get("invoices_sdi_title"))
                                        .size(FONT_SMALL)
                                        .family(crate::theme::semibold())
                                        .color(theme.palette.text),
                                )
                                .wrap(true),
                            );
                        });
                    });
                }
            });
            ui.add_space(10.0);

            let narrow = inner < 560.0;
            let row = |ui: &mut egui::Ui, state: &mut InvoicesState, focus: &mut FocusState| {
                if narrow {
                    text_field(
                        ui,
                        theme,
                        focus,
                        &mut state.draft.sdi_recipient,
                        texts.get("invoices_sdi_recipient"),
                        texts.get("invoices_sdi_recipient_hint"),
                        None,
                    );
                    ui.add_space(10.0);
                    text_field(
                        ui,
                        theme,
                        focus,
                        &mut state.draft.sdi_pec,
                        texts.get("invoices_sdi_pec"),
                        "kunde@pec.it",
                        None,
                    );
                    ui.add_space(10.0);
                    text_field(
                        ui,
                        theme,
                        focus,
                        &mut state.draft.sdi_cig,
                        texts.get("invoices_sdi_cig"),
                        texts.get("invoices_sdi_cig_hint"),
                        None,
                    );
                    ui.add_space(10.0);
                    text_field(
                        ui,
                        theme,
                        focus,
                        &mut state.draft.sdi_cup,
                        texts.get("invoices_sdi_cup"),
                        texts.get("invoices_sdi_cup_hint"),
                        None,
                    );
                    return;
                }
                // The row also gets egui's item spacing around every widget, so the two gaps
                // between the columns are wider than the explicit 16 px and would push the
                // third field past the card.
                let gap = 16.0 + ui.spacing().item_spacing.x;
                let width = (inner - 2.0 * gap).max(120.0) / 3.0;
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(width, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(width);
                            let mut choice = if state.draft.sdi_format == "FPA12" {
                                1
                            } else {
                                0
                            };
                            let previous = choice;
                            let labels = [
                                texts.get("invoices_sdi_format_fpr12"),
                                texts.get("invoices_sdi_format_fpa12"),
                            ];
                            ui.label(
                                RichText::new(texts.get("invoices_sdi_format"))
                                    .size(FONT_SMALL)
                                    .family(crate::theme::semibold())
                                    .color(theme.palette.text_muted),
                            );
                            ui.add_space(4.0);
                            select(
                                ui,
                                theme,
                                focus,
                                &mut state.sdi_format_popup,
                                "invoice-sdi-format",
                                &mut choice,
                                &labels,
                            );
                            if choice != previous {
                                state.draft.sdi_format =
                                    if choice == 1 { "FPA12" } else { "FPR12" }.to_string();
                            }
                        },
                    );
                    ui.add_space(16.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(width, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(width);
                            text_field(
                                ui,
                                theme,
                                focus,
                                &mut state.draft.sdi_recipient,
                                texts.get("invoices_sdi_recipient"),
                                texts.get("invoices_sdi_recipient_hint"),
                                None,
                            );
                        },
                    );
                    ui.add_space(16.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(width, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(width);
                            text_field(
                                ui,
                                theme,
                                focus,
                                &mut state.draft.sdi_pec,
                                texts.get("invoices_sdi_pec"),
                                "kunde@pec.it",
                                None,
                            );
                        },
                    );
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(width, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(width);
                            text_field(
                                ui,
                                theme,
                                focus,
                                &mut state.draft.sdi_cig,
                                texts.get("invoices_sdi_cig"),
                                texts.get("invoices_sdi_cig_hint"),
                                None,
                            );
                        },
                    );
                    ui.add_space(16.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(width, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(width);
                            text_field(
                                ui,
                                theme,
                                focus,
                                &mut state.draft.sdi_cup,
                                texts.get("invoices_sdi_cup"),
                                texts.get("invoices_sdi_cup_hint"),
                                None,
                            );
                        },
                    );
                });
            };
            row(ui, state, focus);
            ui.add_space(8.0);
            ui.checkbox(&mut state.draft.sdi_bollo, texts.get("invoices_sdi_bollo"));
        });
}

/// Lists recurring invoice schedules and their actions.
fn recurring_list_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    store: &Store,
    now: i64,
) {
    let mut create = false;
    let mut back = false;
    let mut run_due = false;
    let mut run_now: Option<Uuid> = None;
    let mut toggle: Option<Uuid> = None;
    let mut delete: Option<Uuid> = None;
    crate::chrome::compact_toolbar(ui, theme, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(texts.get("recurring_title"))
                    .size(FONT_TITLE)
                    .family(crate::theme::semibold())
                    .color(theme.palette.text),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if toolbar_button(
                    ui,
                    theme,
                    focus,
                    Icon::Plus,
                    texts.get("recurring_new"),
                    true,
                    "recurring-new",
                ) {
                    create = true;
                }
                if toolbar_button(
                    ui,
                    theme,
                    focus,
                    Icon::FileText,
                    texts.get("recurring_run_due"),
                    false,
                    "recurring-run-due",
                ) {
                    run_due = true;
                }
                if toolbar_button(
                    ui,
                    theme,
                    focus,
                    Icon::Receipt,
                    texts.get("recurring_back"),
                    false,
                    "recurring-back",
                ) {
                    back = true;
                }
            });
        });
    });
    if back {
        state.document_tab = DocumentTab::Invoices;
        state.query.clear();
        return;
    }
    if create {
        state.open_recurring_editor(now);
        return;
    }
    if run_due {
        state.run_recurring_due(store, now);
    }
    ui.add_space(8.0);
    ui.label(
        RichText::new(texts.get("recurring_hint"))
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
                texts.get("recurring_empty_title"),
                texts.get("recurring_empty_hint"),
                texts.get("recurring_empty_action"),
            )
            .activated
            {
                create = true;
            }
        });
        if create {
            state.open_recurring_editor(now);
        }
        return;
    }
    for schedule in &schedules {
        card(ui, theme, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(&schedule.name)
                            .size(FONT_BODY)
                            .family(crate::theme::semibold())
                            .color(theme.palette.text),
                    );
                    ui.label(
                        RichText::new(state.recurring_recipient_label(schedule))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if schedule.active {
                        badge(ui, theme, texts.get("recurring_active"), Tone::Success);
                    } else {
                        badge(ui, theme, texts.get("recurring_paused"), Tone::Neutral);
                    }
                    ui.label(
                        RichText::new(money(&schedule.currency_symbol, schedule.total_gross()))
                            .size(FONT_BODY)
                            .family(crate::theme::semibold())
                            .color(theme.palette.text),
                    );
                });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let interval = format!(
                    "{}: {}",
                    texts.get("recurring_interval"),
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
                        texts.get("recurring_next_run"),
                        format_date(schedule.next_run_at)
                    ))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
                );
                if let Some(number) = &schedule.last_invoice_number {
                    ui.label(
                        RichText::new(format!("{}: {number}", texts.get("recurring_last_invoice")))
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
                    texts.get("recurring_run_now"),
                    ButtonVariant::Primary,
                )
                .activated
                {
                    run_now = Some(schedule.id);
                }
                let toggle_label = if schedule.active {
                    texts.get("recurring_pause")
                } else {
                    texts.get("recurring_resume")
                };
                if button(ui, theme, focus, toggle_label, ButtonVariant::Secondary).activated {
                    toggle = Some(schedule.id);
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("recurring_delete"),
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
        state.run_recurring_now(store, now, id);
    }
    if let Some(id) = toggle {
        state.toggle_recurring(store, id);
    }
    if let Some(id) = delete {
        state.recurring_delete = Some(id);
    }
}

/// Lists recurring offer schedules and their actions.
fn recurring_offers_list_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    store: &Store,
    now: i64,
) {
    let mut create = false;
    let mut back = false;
    let mut run_due = false;
    let mut run_now: Option<Uuid> = None;
    let mut toggle: Option<Uuid> = None;
    let mut delete: Option<Uuid> = None;
    crate::chrome::compact_toolbar(ui, theme, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(texts.get("recurring_offers_title"))
                    .size(FONT_TITLE)
                    .family(crate::theme::semibold())
                    .color(theme.palette.text),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if toolbar_button(
                    ui,
                    theme,
                    focus,
                    Icon::Plus,
                    texts.get("recurring_new"),
                    true,
                    "recurring-offers-new",
                ) {
                    create = true;
                }
                if toolbar_button(
                    ui,
                    theme,
                    focus,
                    Icon::FileText,
                    texts.get("recurring_run_due"),
                    false,
                    "recurring-offers-run-due",
                ) {
                    run_due = true;
                }
                if toolbar_button(
                    ui,
                    theme,
                    focus,
                    Icon::Receipt,
                    texts.get("recurring_offers_back"),
                    false,
                    "recurring-offers-back",
                ) {
                    back = true;
                }
            });
        });
    });
    if back {
        state.document_tab = DocumentTab::Offers;
        state.query.clear();
        return;
    }
    if create {
        state.open_recurring_offer_editor(now);
        return;
    }
    if run_due {
        state.run_recurring_offers_due(store, now);
    }
    ui.add_space(8.0);
    ui.label(
        RichText::new(texts.get("recurring_offers_hint"))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
    );
    ui.add_space(10.0);
    let schedules = state.recurring_offers.clone();
    if schedules.is_empty() {
        card(ui, theme, |ui| {
            if crate::components::empty_state_action(
                ui,
                theme,
                focus,
                texts.get("recurring_offers_empty_title"),
                texts.get("recurring_offers_empty_hint"),
                texts.get("recurring_empty_action"),
            )
            .activated
            {
                create = true;
            }
        });
        if create {
            state.open_recurring_offer_editor(now);
        }
        return;
    }
    for schedule in &schedules {
        card(ui, theme, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(&schedule.name)
                            .size(FONT_BODY)
                            .family(crate::theme::semibold())
                            .color(theme.palette.text),
                    );
                    ui.label(
                        RichText::new(state.recurring_offer_recipient_label(schedule))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if schedule.active {
                        badge(ui, theme, texts.get("recurring_active"), Tone::Success);
                    } else {
                        badge(ui, theme, texts.get("recurring_paused"), Tone::Neutral);
                    }
                    ui.label(
                        RichText::new(money(&schedule.currency_symbol, schedule.total_gross()))
                            .size(FONT_BODY)
                            .family(crate::theme::semibold())
                            .color(theme.palette.text),
                    );
                });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let interval = format!(
                    "{}: {}",
                    texts.get("recurring_interval"),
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
                        texts.get("recurring_next_run"),
                        format_date(schedule.next_run_at)
                    ))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
                );
                if let Some(number) = &schedule.last_offer_number {
                    ui.label(
                        RichText::new(format!(
                            "{}: {number}",
                            texts.get("recurring_offers_last_offer")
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
                    texts.get("recurring_run_now"),
                    ButtonVariant::Primary,
                )
                .activated
                {
                    run_now = Some(schedule.id);
                }
                let toggle_label = if schedule.active {
                    texts.get("recurring_pause")
                } else {
                    texts.get("recurring_resume")
                };
                if button(ui, theme, focus, toggle_label, ButtonVariant::Secondary).activated {
                    toggle = Some(schedule.id);
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("recurring_delete"),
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
        state.run_recurring_offer_now(store, now, id);
    }
    if let Some(id) = toggle {
        state.toggle_recurring_offer(store, id);
    }
    if let Some(id) = delete {
        state.recurring_offer_delete = Some(id);
    }
}

/// Foreground dialog for a new recurring offer schedule.
fn recurring_offer_editor_dialog(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    store: &Store,
    now: i64,
) {
    if state.recurring_offer_editor.is_none() {
        return;
    }
    let offers = state.offers.clone();
    let labels: Vec<String> = offers
        .iter()
        .map(|offer| {
            format!(
                "{} · {} · {}",
                offer.number,
                state.offer_recipient_label(offer),
                money(&offer.currency_symbol, offer.total_gross())
            )
        })
        .collect();
    let title = texts.get("recurring_new");
    let mut open = true;
    let mut save = false;
    let mut cancel = false;
    if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        crate::motion::begin_dialog_close(ctx, title);
    }
    let still_open =
        crate::components::modal_foreground(ctx, theme, &mut open, title, 720.0, |ui| {
            let Some(editor) = state.recurring_offer_editor.as_mut() else {
                return false;
            };
            ui.label(
                RichText::new(texts.get("recurring_offers_template"))
                    .size(FONT_SMALL)
                    .family(crate::theme::semibold())
                    .color(theme.palette.text_muted),
            );
            ui.add_space(4.0);
            if offers.is_empty() {
                ui.label(
                    RichText::new(texts.get("recurring_offers_error_template"))
                        .size(FONT_SMALL)
                        .color(theme.palette.danger),
                );
            } else {
                egui::ScrollArea::vertical()
                    .id_source("recurring-offer-templates")
                    .max_height(150.0)
                    .show(ui, |ui| {
                        for (offer, label) in offers.iter().zip(labels.iter()) {
                            let selected = editor.template_offer == Some(offer.id);
                            let variant = if selected {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Secondary
                            };
                            if button(ui, theme, focus, label, variant).activated {
                                editor.template_offer = Some(offer.id);
                                if editor.name.trim().is_empty() {
                                    editor.name = offer
                                        .subject
                                        .clone()
                                        .filter(|text| !text.trim().is_empty())
                                        .unwrap_or_else(|| format!("Serie {}", offer.number));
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
                texts.get("recurring_name"),
                texts.get("recurring_offers_name_hint"),
                None,
            );
            ui.add_space(6.0);
            text_field(
                ui,
                theme,
                focus,
                &mut editor.next_run,
                texts.get("recurring_next_run"),
                "TT.MM.JJJJ",
                None,
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(texts.get("recurring_interval"))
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
                    if button(ui, theme, focus, texts.get(interval.label_key()), variant).activated
                    {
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
                    texts.get("invoices_cancel"),
                    ButtonVariant::Ghost,
                )
                .activated
                {
                    cancel = true;
                }
            });
            false
        });
    if save && state.save_recurring_offer_editor(store, now) {
        return;
    }
    if cancel {
        crate::motion::begin_dialog_close(ctx, title);
    }
    if !still_open || !open {
        state.recurring_offer_editor = None;
    }
}

/// Confirmation dialog before a recurring offer schedule is deleted.
fn recurring_offer_delete_dialog(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    store: &Store,
) {
    let Some(id) = state.recurring_offer_delete else {
        return;
    };
    let confirm = state
        .recurring_offers
        .iter()
        .any(|schedule| schedule.id == id);
    if !confirm {
        state.recurring_offer_delete = None;
        return;
    }
    let title = texts.get("recurring_offers_delete_title");
    if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        state.recurring_offer_delete = None;
        return;
    }
    let mut open = true;
    let mut delete = false;
    let mut cancel = false;
    let still_open =
        crate::components::modal_foreground(ctx, theme, &mut open, title, 480.0, |ui| {
            ui.label(texts.get("recurring_offers_delete_body"));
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
                    texts.get("invoices_delete_cancel"),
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
        state.delete_recurring_offer(store, id);
    } else if !still_open || !open || cancel {
        state.recurring_offer_delete = None;
    }
}

/// Foreground dialog for a new recurring invoice schedule.
fn recurring_editor_dialog(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    store: &Store,
    now: i64,
) {
    if state.recurring_editor.is_none() {
        return;
    }
    let invoices = state.invoices.clone();
    let labels: Vec<String> = invoices
        .iter()
        .map(|invoice| {
            format!(
                "{} · {} · {}",
                invoice.number,
                state.recipient_label(invoice),
                money(&invoice.currency_symbol, invoice.total_gross())
            )
        })
        .collect();
    let title = texts.get("recurring_new");
    let mut open = true;
    let mut save = false;
    let mut cancel = false;
    if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        crate::motion::begin_dialog_close(ctx, title);
    }
    let still_open =
        crate::components::modal_foreground(ctx, theme, &mut open, title, 720.0, |ui| {
            let Some(editor) = state.recurring_editor.as_mut() else {
                return false;
            };
            ui.label(
                RichText::new(texts.get("recurring_template"))
                    .size(FONT_SMALL)
                    .family(crate::theme::semibold())
                    .color(theme.palette.text_muted),
            );
            ui.add_space(4.0);
            if invoices.is_empty() {
                ui.label(
                    RichText::new(texts.get("recurring_error_template"))
                        .size(FONT_SMALL)
                        .color(theme.palette.danger),
                );
            } else {
                egui::ScrollArea::vertical()
                    .id_source("recurring-templates")
                    .max_height(150.0)
                    .show(ui, |ui| {
                        for (invoice, label) in invoices.iter().zip(labels.iter()) {
                            let selected = editor.template_invoice == Some(invoice.id);
                            let variant = if selected {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Secondary
                            };
                            if button(ui, theme, focus, label, variant).activated {
                                editor.template_invoice = Some(invoice.id);
                                if editor.name.trim().is_empty() {
                                    editor.name = invoice
                                        .subject
                                        .clone()
                                        .filter(|text| !text.trim().is_empty())
                                        .unwrap_or_else(|| format!("Serie {}", invoice.number));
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
                texts.get("recurring_name"),
                texts.get("recurring_name_hint"),
                None,
            );
            ui.add_space(6.0);
            text_field(
                ui,
                theme,
                focus,
                &mut editor.next_run,
                texts.get("recurring_next_run"),
                "TT.MM.JJJJ",
                None,
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(texts.get("recurring_interval"))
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
                    if button(ui, theme, focus, texts.get(interval.label_key()), variant).activated
                    {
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
                    texts.get("invoices_cancel"),
                    ButtonVariant::Ghost,
                )
                .activated
                {
                    cancel = true;
                }
            });
            false
        });
    if save && state.save_recurring_editor(store, now) {
        return;
    }
    if cancel {
        crate::motion::begin_dialog_close(ctx, title);
    }
    if !still_open || !open {
        state.recurring_editor = None;
    }
}

/// Confirmation dialog before a recurring invoice schedule is deleted.
fn recurring_delete_dialog(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut InvoicesState,
    store: &Store,
) {
    let Some(id) = state.recurring_delete else {
        return;
    };
    let confirm = state.recurring.iter().any(|schedule| schedule.id == id);
    if !confirm {
        state.recurring_delete = None;
        return;
    }
    let title = texts.get("recurring_delete_title");
    if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        state.recurring_delete = None;
        return;
    }
    let mut open = true;
    let mut delete = false;
    let mut cancel = false;
    let still_open =
        crate::components::modal_foreground(ctx, theme, &mut open, title, 480.0, |ui| {
            ui.label(texts.get("recurring_delete_body"));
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
                    texts.get("invoices_delete_cancel"),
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
        state.delete_recurring(store, id);
    } else if !still_open || !open || cancel {
        state.recurring_delete = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Appearance;
    use socdof_core::domain::settings::Language;

    fn contact(store: &Store, name: &str) -> Contact {
        let mut contact = Contact::new(ContactKind::Company, SAMPLE_NOW_MS);
        contact.name = Some(name.to_string());
        contact.company_name = contact.name.clone();
        store.insert_contact(&contact).expect("contact");
        contact
    }

    fn seeded() -> (Store, InvoicesState, UiTexts) {
        let store = Store::open_in_memory().expect("store");
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        contact(&store, "Muster GmbH");
        seed_invoices(&store, &texts).expect("seed");
        let mut state = InvoicesState::new();
        state.refresh(&store).expect("refresh");
        (store, state, texts)
    }

    fn render(state: &mut InvoicesState, store: &Store) -> String {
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
                invoices(ctx, &theme, &texts, &mut focus, state, store, SAMPLE_NOW_MS);
            }));
        }
        crate::snapshot::signature(&output.expect("invoice frame")).join("\n")
    }

    #[test]
    fn recurring_schedules_create_invoices_pause_and_delete() {
        let (store, mut state, texts) = seeded();
        state.document_tab = DocumentTab::Recurring;
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("recurring_empty_title")));
        assert!(painted.contains(texts.get("recurring_empty_action")));

        state.open_recurring_editor(SAMPLE_NOW_MS);
        let editor = state.recurring_editor.as_mut().expect("editor open");
        assert_eq!(editor.template_invoice, Some(state.invoices[0].id));
        editor.name = "Wartung monatlich".to_string();
        editor.next_run = format_date(SAMPLE_NOW_MS);
        editor.interval = RecurringInterval::Monthly;
        let before = state.invoices.len();
        assert!(state.save_recurring_editor(&store, SAMPLE_NOW_MS));
        assert!(state.recurring_editor.is_none());
        assert_eq!(state.recurring.len(), 1);
        assert_eq!(state.status, Some("recurring_created"));

        let painted = render(&mut state, &store);
        assert!(painted.contains("Wartung monatlich"));
        assert!(painted.contains(texts.get("recurring_active")));
        assert!(painted.contains(texts.get("recurring_run_now")));

        state.run_recurring_due(&store, SAMPLE_NOW_MS);
        assert_eq!(state.status, Some("recurring_ran"));
        assert_eq!(store.list_invoices().expect("invoices").len(), before + 1);
        assert_eq!(state.recurring.len(), 1);
        assert!(state.recurring[0].last_invoice_number.is_some());
        assert!(state.recurring[0].next_run_at > SAMPLE_NOW_MS);

        let id = state.recurring[0].id;
        state.toggle_recurring(&store, id);
        assert!(!state.recurring[0].active);
        assert_eq!(state.status, Some("recurring_saved"));
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("recurring_paused")));
        assert!(painted.contains(texts.get("recurring_resume")));

        state.delete_recurring(&store, id);
        assert!(state.recurring.is_empty());
        assert_eq!(state.status, Some("recurring_deleted"));
        assert_eq!(store.list_invoices().expect("invoices").len(), before + 1);
    }

    #[test]
    fn recurring_offer_schedules_create_offers_pause_and_delete() {
        let (store, mut state, texts) = seeded();
        let contact_id = store.list_contacts().expect("contacts")[0].id;
        let template = Offer {
            id: Uuid::new_v4(),
            number: "ANG/2026/0001".to_string(),
            contact_id,
            status: OfferStatus::Draft,
            issued_at: SAMPLE_NOW_MS,
            valid_until: SAMPLE_NOW_MS + 30 * DAY_MS,
            currency_symbol: "€".to_string(),
            subject: Some("Wartung".to_string()),
            note: None,
            converted_invoice_id: None,
            converted_invoice_number: None,
            lines: vec![InvoiceLine {
                description: "Wartungspauschale".to_string(),
                quantity_milli: 1_000,
                unit_price: Money::from_cents(15_000),
                tax_rate_bp: 1900,
                discount_bp: 0,
                product_id: None,
            }],
        };
        store.insert_offer(&template).expect("template offer");
        state.invalidate();
        state.refresh(&store).expect("refresh");
        state.document_tab = DocumentTab::RecurringOffers;
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("recurring_offers_empty_title")));
        assert!(painted.contains(texts.get("recurring_empty_action")));

        state.open_recurring_offer_editor(SAMPLE_NOW_MS);
        let editor = state.recurring_offer_editor.as_mut().expect("editor open");
        assert_eq!(editor.template_offer, Some(template.id));
        editor.name = "Wartung monatlich".to_string();
        editor.next_run = format_date(SAMPLE_NOW_MS);
        editor.interval = RecurringInterval::Monthly;
        let before = state.offers.len();
        assert!(state.save_recurring_offer_editor(&store, SAMPLE_NOW_MS));
        assert!(state.recurring_offer_editor.is_none());
        assert_eq!(state.recurring_offers.len(), 1);
        assert_eq!(state.status, Some("recurring_offers_created"));

        let painted = render(&mut state, &store);
        assert!(painted.contains("Wartung monatlich"));
        assert!(painted.contains(texts.get("recurring_active")));
        assert!(painted.contains(texts.get("recurring_run_now")));

        state.run_recurring_offers_due(&store, SAMPLE_NOW_MS);
        assert_eq!(state.status, Some("recurring_offers_ran"));
        assert_eq!(store.list_offers().expect("offers").len(), before + 1);
        assert_eq!(state.recurring_offers.len(), 1);
        assert!(state.recurring_offers[0].last_offer_number.is_some());
        assert!(state.recurring_offers[0].next_run_at > SAMPLE_NOW_MS);

        let id = state.recurring_offers[0].id;
        state.toggle_recurring_offer(&store, id);
        assert!(!state.recurring_offers[0].active);
        assert_eq!(state.status, Some("recurring_offers_saved"));
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("recurring_paused")));
        assert!(painted.contains(texts.get("recurring_resume")));

        state.delete_recurring_offer(&store, id);
        assert!(state.recurring_offers.is_empty());
        assert_eq!(state.status, Some("recurring_offers_deleted"));
        assert_eq!(store.list_offers().expect("offers").len(), before + 1);
    }

    #[test]
    fn the_position_columns_grow_with_the_text_size() {
        // Default size: the reference widths and the description of the wide form.
        let (reference, stacked) = super::position_table(1100.0, 1.0);
        assert!(!stacked);
        assert_eq!(
            &reference[1..],
            &[70.0, 110.0, 78.0, 70.0, 110.0, 34.0],
            "the numeric columns keep their reference widths"
        );
        assert!((reference[0] - 554.0).abs() < 0.01);

        // 150 percent: every numeric column grows with its text, so the price placeholder fits.
        let (large, stacked) = super::position_table(1100.0, 1.5);
        assert!(!stacked);
        assert!(large[2] >= 165.0, "the price column grows with its text");
        assert!(large[0] < reference[0]);

        // A card that is too narrow for the description stacks instead of squeezing it away.
        assert!(super::position_table(760.0, 1.5).1);
    }

    #[test]
    fn master_data_banner_follows_the_reference_condition() {
        // The reference shows the banner while the address or the tax block is still incomplete.
        let store = Store::open_in_memory().expect("store");
        let mut state = InvoicesState::new();
        state.refresh(&store).expect("refresh");
        assert!(!state.company_complete);

        let mut profile = store.company_profile().expect("profile");
        profile.street = "Hauptstraße 1".to_string();
        profile.zip_city = "10115 Berlin".to_string();
        store.save_company_profile(&profile).expect("save");
        state.invalidate();
        state.refresh(&store).expect("refresh");
        // Street and postal town alone are not enough: the reference also needs tax id or IBAN.
        assert!(!state.company_complete);

        profile.tax_id = "123/456/78901".to_string();
        store.save_company_profile(&profile).expect("save");
        state.invalidate();
        state.refresh(&store).expect("refresh");
        assert!(state.company_complete);

        let mut profile = store.company_profile().expect("profile");
        profile.zip_city.clear();
        store.save_company_profile(&profile).expect("save");
        state.invalidate();
        state.refresh(&store).expect("refresh");
        assert!(!state.company_complete);
    }

    #[test]
    fn creates_edits_and_deletes_an_invoice() {
        let store = Store::open_in_memory().expect("store");
        contact(&store, "Muster GmbH");
        let mut state = InvoicesState::new();
        state.refresh(&store).expect("refresh");
        state.start_new(SAMPLE_NOW_MS);
        assert_eq!(state.draft.number, "2026-0001");

        state.draft.lines[0].description = "Beratung".to_string();
        state.draft.lines[0].quantity = "2".to_string();
        state.draft.lines[0].unit_price = "50".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("insert");

        assert!(state.error.is_none());
        assert_eq!(state.view, InvoicesView::Detail);
        let stored = store.list_invoices().expect("list")[0].clone();
        assert_eq!(stored.total_net(), Money::from_cents(10_000));
        assert_eq!(stored.total_gross(), Money::from_cents(11_900));

        state.start_edit();
        state.draft.lines[0].quantity = "3".to_string();
        state.save(&store, SAMPLE_NOW_MS + 1).expect("update");
        assert_eq!(
            store
                .find_invoice(stored.id)
                .expect("find")
                .unwrap()
                .total_net(),
            Money::from_cents(15_000)
        );

        state.delete_selected(&store).expect("delete");
        assert_eq!(store.invoice_count().expect("count"), 0);
        assert_eq!(state.view, InvoicesView::List);
    }

    #[test]
    fn stores_dates_subject_discount_and_the_sdi_block() {
        let store = Store::open_in_memory().expect("store");
        contact(&store, "Muster GmbH");
        let mut state = InvoicesState::new();
        state.refresh(&store).expect("refresh");
        state.start_new(SAMPLE_NOW_MS);

        state.draft.issued = "01.12.2026".to_string();
        state.draft.due = "15.12.2026".to_string();
        state.draft.subject = "Wartung".to_string();
        state.draft.lines[0].description = "Beratung".to_string();
        state.draft.lines[0].quantity = "2".to_string();
        state.draft.lines[0].unit_price = "100".to_string();
        state.draft.lines[0].discount = "10".to_string();
        state.draft.sdi_format = "FPA12".to_string();
        state.draft.sdi_recipient = "abcdef".to_string();
        state.draft.sdi_pec = "kunde@pec.it".to_string();
        state.draft.sdi_cig = "9876543210".to_string();
        state.draft.sdi_cup = "J1234567890001".to_string();
        state.draft.sdi_bollo = true;
        state.draft.channel = socdof_core::domain::invoice::InvoiceChannel::Amazon;
        state.save(&store, SAMPLE_NOW_MS).expect("insert");

        let stored = store.list_invoices().expect("list")[0].clone();
        assert_eq!(
            stored.issued_at,
            socdof_core::date::parse_iso8601("2026-12-01").expect("date")
        );
        assert_eq!(
            stored.due_at,
            socdof_core::date::parse_iso8601("2026-12-15").expect("date")
        );
        assert_eq!(stored.subject.as_deref(), Some("Wartung"));
        assert_eq!(stored.lines[0].discount_bp, 1_000);
        assert_eq!(stored.total_net(), Money::from_cents(18_000));
        assert_eq!(stored.total_gross(), Money::from_cents(21_420));
        assert_eq!(stored.sdi.format, "FPA12");
        assert_eq!(stored.sdi.recipient_code, "ABCDEF");
        assert_eq!(stored.sdi.pec, "kunde@pec.it");
        assert_eq!(stored.sdi.cig, "9876543210");
        assert_eq!(stored.sdi.cup, "J1234567890001");
        assert!(stored.sdi.bollo_virtuale);
        assert_eq!(
            stored.channel,
            socdof_core::domain::invoice::InvoiceChannel::Amazon
        );

        state.start_edit();
        assert_eq!(state.draft.issued, "01.12.2026");
        assert_eq!(state.draft.due, "15.12.2026");
        assert_eq!(state.draft.lines[0].discount, "10");
        assert_eq!(state.draft.sdi_recipient, "ABCDEF");
        assert_eq!(state.draft.sdi_cig, "9876543210");
        assert!(state.draft.sdi_bollo);
        assert_eq!(
            state.draft.channel,
            socdof_core::domain::invoice::InvoiceChannel::Amazon
        );
    }

    #[test]
    fn releasing_an_invoice_books_the_stock_once_and_a_cancel_returns_it() {
        let store = Store::open_in_memory().expect("store");
        contact(&store, "Muster GmbH");
        let mut state = InvoicesState::new();
        state.refresh(&store).expect("refresh");

        let mut product = socdof_core::domain::product::Product::new("Sensor", SAMPLE_NOW_MS);
        product.price = Money::from_cents(2_500);
        product.stock = 4;
        store.insert_product(&product).expect("product");

        state.start_new(SAMPLE_NOW_MS);
        state.draft.number = "2026-0100".to_string();
        state.draft.issued = "01.12.2026".to_string();
        state.draft.due = "15.12.2026".to_string();
        state.draft.lines[0].description = "Sensor".to_string();
        state.draft.lines[0].quantity = "3".to_string();
        state.draft.lines[0].unit_price = "25".to_string();
        state.draft.lines[0].product = Some(product.id);
        state.save(&store, SAMPLE_NOW_MS).expect("insert");
        let id = state.selected.expect("selected");
        assert_eq!(store.list_products().expect("products")[0].stock, 4);

        state.book_selected(&store, SAMPLE_NOW_MS).expect("posted");
        assert_eq!(store.list_products().expect("products")[0].stock, 1);
        assert_eq!(
            store.find_invoice(id).expect("find").unwrap().status,
            InvoiceStatus::Sent
        );
        assert_eq!(state.status, Some("invoices_posted"));

        // The button is gone after posting, and a repeat call books nothing again.
        state
            .book_selected(&store, SAMPLE_NOW_MS)
            .expect("reposted");
        assert_eq!(store.list_products().expect("products")[0].stock, 1);

        state
            .cancel_selected(&store, SAMPLE_NOW_MS)
            .expect("cancel");
        assert_eq!(store.list_products().expect("products")[0].stock, 4);
        assert_eq!(
            store.find_invoice(id).expect("find").unwrap().status,
            InvoiceStatus::Cancelled
        );
    }

    #[test]
    fn rejects_invalid_dates_and_discounts() {
        let store = Store::open_in_memory().expect("store");
        contact(&store, "Muster GmbH");
        let mut state = InvoicesState::new();
        state.refresh(&store).expect("refresh");
        state.start_new(SAMPLE_NOW_MS);
        state.draft.lines[0].description = "Beratung".to_string();
        state.draft.lines[0].unit_price = "100".to_string();

        state.draft.issued = "32.12.2026".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("save");
        assert_eq!(state.error, Some("invoices_error_date"));

        state.draft.issued = "15.12.2026".to_string();
        state.draft.due = "01.12.2026".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("save");
        assert_eq!(state.error, Some("invoices_error_due"));

        state.draft.due = "15.12.2026".to_string();
        state.draft.lines[0].discount = "150".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("save");
        assert_eq!(state.error, Some("invoices_error_discount"));

        state.draft.lines[0].discount = "0".to_string();
        state.draft.sdi_recipient = "ABCDEFGH".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("save");
        assert_eq!(state.error, Some("invoices_error_sdi_recipient"));
    }

    #[test]
    fn moves_the_invoice_through_its_status() {
        let (store, mut state, _texts) = seeded();
        let id = state.invoices[0].id;
        state.select(id);
        state
            .set_status(&store, InvoiceStatus::Paid, 0)
            .expect("status");
        assert_eq!(
            store.find_invoice(id).expect("find").unwrap().status,
            InvoiceStatus::Paid
        );
        assert_eq!(state.status, Some("invoices_status_saved"));

        state
            .set_status(&store, InvoiceStatus::Cancelled, 0)
            .expect("status");
        assert_eq!(
            store.find_invoice(id).expect("find").unwrap().status,
            InvoiceStatus::Cancelled
        );
    }

    #[test]
    fn rejects_invalid_positions_and_contacts() {
        let store = Store::open_in_memory().expect("store");
        let mut state = InvoicesState::new();
        state.refresh(&store).expect("refresh");
        state.start_new(SAMPLE_NOW_MS);
        state.draft.lines[0].description = "Beratung".to_string();
        state.draft.lines[0].unit_price = "50".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("validation ok");
        assert_eq!(state.error, Some("invoices_error_contact"));

        contact(&store, "Muster GmbH");
        state.reload = true;
        state.refresh(&store).expect("reload contacts");
        state.draft.lines[0].quantity = "0".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("validation ok");
        assert_eq!(state.error, Some("invoices_error_quantity"));

        state.draft.lines[0].quantity = "1".to_string();
        state.draft.lines[0].description.clear();
        state.save(&store, SAMPLE_NOW_MS).expect("validation ok");
        assert_eq!(state.error, Some("invoices_error_line_description"));
    }

    #[test]
    fn searches_invoices_through_the_store() {
        let (store, mut state, _texts) = seeded();
        assert_eq!(state.invoices.len(), 3);

        state.query = "0002".to_string();
        state.refresh(&store).expect("search");

        assert_eq!(state.invoices.len(), 1);
        assert_eq!(state.invoices[0].number, "2026-0002");
    }

    #[test]
    fn renders_the_list_the_detail_and_the_form() {
        let (store, mut state, texts) = seeded();

        let painted = render(&mut state, &store);
        assert!(painted.contains(&texts.get("invoices_journal_title").to_uppercase()));
        assert!(painted.contains("2026-0001"));
        assert!(painted.contains(texts.get("invoices_status_sent")));
        assert!(painted.contains(texts.get("invoices_new")));

        let id = state.invoices[0].id;
        state.select(id);
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("invoices_lines_title")));
        assert!(painted.contains(texts.get("invoices_total_gross")));
        assert!(painted.contains(texts.get("invoices_mark_paid")));

        state.start_edit();
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("invoices_save")));
        assert!(painted.contains(texts.get("invoices_line_add")));
    }

    #[test]
    fn seeding_is_idempotent_and_uses_the_store() {
        let (store, _state, texts) = seeded();
        seed_invoices(&store, &texts).expect("second seed");
        assert_eq!(store.invoice_count().expect("count"), 3);
        let statuses: Vec<InvoiceStatus> = store
            .list_invoices()
            .expect("list")
            .iter()
            .map(|invoice| invoice.status)
            .collect();
        assert!(statuses.contains(&InvoiceStatus::Sent));
        assert!(statuses.contains(&InvoiceStatus::Paid));
        assert!(statuses.contains(&InvoiceStatus::Draft));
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
    fn filters_the_list_by_status_through_the_chips() {
        let (store, mut state, texts) = seeded();
        assert_eq!(state.status_count(InvoiceStatus::Sent), 1);
        assert_eq!(state.status_count(InvoiceStatus::Draft), 1);
        assert_eq!(state.status_count(InvoiceStatus::Paid), 1);
        assert_eq!(state.status_count(InvoiceStatus::Overdue), 0);
        assert_eq!(state.visible_invoices().len(), 3);

        let painted = render(&mut state, &store);
        assert!(painted.contains(&format!("{} (3)", texts.get("invoices_filter_all"))));
        assert!(painted.contains(&format!("{} (1)", texts.get("invoices_filter_paid"))));

        state.filter_status(Some(InvoiceStatus::Paid));
        let visible = state.visible_invoices();
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].status, InvoiceStatus::Paid);

        state.filter_status(Some(InvoiceStatus::Overdue));
        assert!(state.visible_invoices().is_empty());
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("invoices_filter_hint")));

        state.filter_status(None);
        assert_eq!(state.visible_invoices().len(), 3);
    }

    #[test]
    fn duplicates_an_invoice_as_a_fresh_draft() {
        let (store, mut state, _texts) = seeded();
        let original = state
            .invoices
            .iter()
            .find(|invoice| invoice.status == InvoiceStatus::Sent)
            .cloned()
            .expect("sent invoice");

        state
            .duplicate(&original, &store, SAMPLE_NOW_MS)
            .expect("duplicate");

        assert!(state.error.is_none());
        assert_eq!(state.status, Some("invoices_duplicated"));
        assert_eq!(state.view, InvoicesView::Detail);
        let copy = state.current().cloned().expect("selected copy");
        assert_ne!(copy.id, original.id);
        assert_eq!(copy.number, "2026-0004");
        assert_eq!(copy.status, InvoiceStatus::Draft);
        assert_eq!(copy.contact_id, original.contact_id);
        assert_eq!(copy.note, original.note);
        assert_eq!(copy.lines, original.lines);
        assert_eq!(copy.issued_at, SAMPLE_NOW_MS);
        assert_eq!(copy.due_at, SAMPLE_NOW_MS + DUE_DAYS * DAY_MS);
        assert_eq!(store.invoice_count().expect("count"), 4);

        // The next duplicate takes the following free number from the whole journal.
        state
            .duplicate(&copy, &store, SAMPLE_NOW_MS + 1)
            .expect("second duplicate");
        assert_eq!(state.current().expect("copy").number, "2026-0005");
        assert_eq!(store.invoice_count().expect("count"), 5);
    }

    /// FatturaPA document as the generator writes it, with the given customer name.
    fn fattura_xml(customer: &str) -> String {
        use socdof_core::domain::fattura::{generate, FatturaOptions};
        use socdof_core::domain::settings::CompanyProfile;

        let issued = date::days_from_civil(2026, 3, 9) * DAY_MS;
        let invoice = Invoice {
            id: Uuid::new_v4(),
            number: "IT-2026-42".to_string(),
            contact_id: Uuid::nil(),
            status: InvoiceStatus::Draft,
            issued_at: issued,
            due_at: issued + DUE_DAYS * DAY_MS,
            currency_symbol: "€".to_string(),
            note: None,
            tax_total_override_cents: None,
            subject: None,
            sdi: Default::default(),
            channel: Default::default(),
            lines: vec![InvoiceLine {
                description: "Beratung".to_string(),
                quantity_milli: 2_000,
                unit_price: Money::from_cents(12_500),
                tax_rate_bp: 2_200,
                discount_bp: 0,
                product_id: None,
            }],
        };
        let company = CompanyProfile {
            name: "Lieferant AG".to_string(),
            street: "Via Roma 1".to_string(),
            zip_city: "00100 Roma".to_string(),
            country: "IT".to_string(),
            tax_id: "IT01234567890".to_string(),
            currency: "EUR".to_string(),
            ..CompanyProfile::default()
        };
        let mut buyer = Contact::new(ContactKind::Company, SAMPLE_NOW_MS);
        buyer.company_name = Some(customer.to_string());
        generate(
            &invoice,
            &company,
            Some(&buyer),
            None,
            &FatturaOptions::default(),
        )
        .xml
    }

    #[test]
    fn imports_a_document_into_an_editable_draft_without_writing() {
        let (store, mut state, _texts) = seeded();
        let before = store.invoice_count().expect("count");

        state.import_document(&fattura_xml("Muster GmbH"), SAMPLE_NOW_MS);

        assert_eq!(state.view, InvoicesView::Form);
        assert_eq!(state.draft.number, "IT-2026-42");
        assert_eq!(state.draft.issued, "09.03.2026");
        assert_eq!(state.draft.due, "23.03.2026");
        assert_eq!(state.draft.lines.len(), 1);
        assert_eq!(state.draft.lines[0].description, "Beratung");
        assert_eq!(state.draft.lines[0].quantity, "2");
        assert_eq!(state.draft.lines[0].unit_price, "125.00");
        assert_eq!(state.draft.lines[0].tax_rate, "22");
        assert_eq!(state.draft.lines[0].discount, "0");
        assert_eq!(
            state.contacts[state.draft.contact].company_name.as_deref(),
            Some("Muster GmbH")
        );
        assert_eq!(
            state.import_source.as_deref(),
            Some("Lieferant AG → Muster GmbH")
        );
        let feedback = state.import_feedback.clone().expect("feedback");
        assert_eq!(feedback.key, "invoices_import_loaded");
        assert!(!feedback.is_error());
        assert_eq!(state.error, None);
        // Nothing was written: the draft is a form, not a stored invoice.
        assert_eq!(store.invoice_count().expect("count"), before);
        assert!(!store
            .list_invoices()
            .expect("list")
            .iter()
            .any(|invoice| invoice.number == "IT-2026-42"));
    }

    #[test]
    fn a_saved_import_becomes_a_stored_invoice_with_its_lines_and_totals() {
        let (store, mut state, _texts) = seeded();
        let before = store.invoice_count().expect("count");
        state.import_document(&fattura_xml("Muster GmbH"), SAMPLE_NOW_MS);

        state.save(&store, SAMPLE_NOW_MS).expect("save");

        assert_eq!(state.error, None);
        assert_eq!(state.view, InvoicesView::Detail);
        assert_eq!(store.invoice_count().expect("count"), before + 1);
        let stored = store
            .list_invoices()
            .expect("list")
            .into_iter()
            .find(|invoice| invoice.number == "IT-2026-42")
            .expect("stored import");
        assert_eq!(stored.lines.len(), 1);
        assert_eq!(stored.lines[0].tax_rate_bp, 2_200);
        assert_eq!(stored.total_gross(), Money::from_cents(30_500));
        assert_eq!(date::civil_from_millis(stored.issued_at), (2026, 3, 9));
    }

    #[test]
    fn a_cancelled_pick_reports_it_and_changes_nothing() {
        let (_store, mut state, _texts) = seeded();
        state.start_new(SAMPLE_NOW_MS);
        let draft = state.draft.clone();
        state.request_import();
        assert!(state.import_request);

        state.cancel_import();

        assert!(!state.import_request);
        assert_eq!(state.draft, draft);
        assert_eq!(state.view, InvoicesView::Form);
        let feedback = state.import_feedback.expect("feedback");
        assert_eq!(feedback.key, "invoices_import_cancelled");
        // A second cancel without a request adds no message.
        state.import_feedback = None;
        state.cancel_import();
        assert!(state.import_feedback.is_none());
    }

    #[test]
    fn rejected_documents_name_the_reason_and_keep_the_draft() {
        let (store, mut state, _texts) = seeded();
        let before = store.invoice_count().expect("count");
        state.start_new(SAMPLE_NOW_MS);
        state.draft.number = "BLEIBT-SO".to_string();
        let good = fattura_xml("Muster GmbH");

        let cases: [(&str, &str); 4] = [
            ("<p:FatturaElettronica>", "invoices_import_error_xml"),
            ("<root/>", "invoices_import_error_not_fattura"),
            (
                "<p:FatturaElettronica xmlns:p=\"x\"/>",
                "invoices_import_error_missing",
            ),
            (
                &good.replace(
                    "<PrezzoUnitario>125.00</PrezzoUnitario>",
                    "<PrezzoUnitario>abc</PrezzoUnitario>",
                ),
                "invoices_import_error_amount",
            ),
        ];
        for (xml, key) in cases {
            state.import_document(xml, SAMPLE_NOW_MS);
            assert_eq!(state.draft.number, "BLEIBT-SO", "draft changed by {key}");
            assert_eq!(state.view, InvoicesView::Form, "view changed by {key}");
            let feedback = state.import_feedback.clone().expect("feedback");
            assert_eq!(feedback.key, key);
            assert!(!feedback.detail.is_empty(), "{key} names no detail");
        }
        state.import_failed(
            "invoices_import_error_read",
            "Zugriff verweigert".to_string(),
        );
        assert_eq!(
            state.import_feedback.as_ref().expect("read").key,
            "invoices_import_error_read"
        );
        assert_eq!(store.invoice_count().expect("count"), before);
        assert_eq!(state.draft.number, "BLEIBT-SO");
    }

    #[test]
    fn an_unreadable_day_keeps_the_form_and_names_the_date() {
        let (_store, mut state, _texts) = seeded();
        state.start_new(SAMPLE_NOW_MS);
        state.draft.number = "BLEIBT-SO".to_string();
        let xml = fattura_xml("Muster GmbH")
            .replace("<Data>2026-03-09</Data>", "<Data>2026-13-45</Data>");

        state.import_document(&xml, SAMPLE_NOW_MS);

        assert_eq!(state.draft.number, "BLEIBT-SO");
        assert_eq!(state.view, InvoicesView::Form);
        assert_eq!(
            state.import_feedback.expect("feedback").key,
            "invoices_import_error_date"
        );
    }

    #[test]
    fn a_position_from_the_product_list_keeps_its_link_and_counts_for_the_customer() {
        let (store, mut state, _texts) = seeded();
        let mut product = Product::new("Kabel 3 m", SAMPLE_NOW_MS);
        product.price = Money::from_cents(1_250);
        product.stock = 20;
        store.insert_product(&product).expect("product");
        state.refresh(&store).expect("refresh");

        state.start_new(SAMPLE_NOW_MS);
        state.draft.lines.clear();
        state.add_product_line(&product);
        assert_eq!(state.draft.lines.len(), 1);
        assert_eq!(state.draft.lines[0].description, "Kabel 3 m");
        assert_eq!(state.draft.lines[0].unit_price, "12.50");
        assert_eq!(state.draft.lines[0].tax_rate, "19");
        assert_eq!(state.draft.lines[0].product, Some(product.id));
        state.save(&store, SAMPLE_NOW_MS).expect("save");

        let stored = store
            .list_invoices()
            .expect("list")
            .into_iter()
            .find(|invoice| {
                invoice
                    .lines
                    .iter()
                    .any(|line| line.product_id == Some(product.id))
            })
            .expect("stored link");
        assert_eq!(stored.lines[0].product_id, Some(product.id));

        // The catalogue counts the units of the non-cancelled invoices.
        let mut products = crate::products::ProductsState::new();
        products.refresh(&store).expect("products");
        assert_eq!(products.sold.get(&product.id).copied(), Some(1));

        // A cancelled invoice gives the unit back.
        store
            .set_invoice_status(stored.id, InvoiceStatus::Cancelled)
            .expect("cancel");
        products.refresh(&store).expect("products again");
        assert_eq!(products.sold.get(&product.id).copied().unwrap_or(0), 0);
    }

    #[test]
    fn stock_picker_adds_articles_repeatedly_and_explains_an_empty_stock() {
        let (store, mut state, texts) = seeded();
        state.start_new(SAMPLE_NOW_MS);
        state.stock_picker_open = true;
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("invoices_stock_title")));
        assert!(painted.contains(texts.get("invoices_stock_empty")));
        assert!(painted.contains(texts.get("invoices_stock_empty_hint")));

        let mut first = Product::new("Kabel 3 m", SAMPLE_NOW_MS);
        first.sku = "KAB-3".to_string();
        first.unit = "Stk".to_string();
        first.price = Money::from_cents(1_250);
        first.stock = 17;
        let mut second = Product::new("Montage", SAMPLE_NOW_MS);
        second.unit = "h".to_string();
        second.price = Money::from_cents(8_000);
        second.stock = 4;
        store.insert_product(&first).expect("first product");
        store.insert_product(&second).expect("second product");
        state.invalidate();
        state.refresh(&store).expect("refresh");
        state.start_new(SAMPLE_NOW_MS);
        state.stock_picker_open = true;
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("invoices_stock_pick")));
        assert!(painted.contains("Kabel 3 m"));
        assert!(painted.contains("KAB-3"));
        assert!(painted.contains("12,50 €") || painted.contains("12.50"));
        assert!(painted.contains(texts.get("invoices_stock_available")));
        assert!(painted.contains("17 Stk"));
        assert!(painted.contains("Montage"));
        assert!(
            painted.contains("8,00 €")
                || painted.contains("8.000")
                || painted.contains("80,00 €")
                || painted.contains("8.00")
        );
        assert!(painted.contains("4 h"));
        assert!(painted.contains(texts.get("invoices_stock_take")));

        // Every pick appends a new line; picking the same article twice is allowed on purpose.
        state.draft.lines.clear();
        state.add_product_line(&first);
        state.add_product_line(&first);
        state.add_product_line(&second);
        assert_eq!(state.draft.lines.len(), 3);
        assert_eq!(state.draft.lines[0].description, "Kabel 3 m");
        assert_eq!(state.draft.lines[1].description, "Kabel 3 m");
        assert_eq!(state.draft.lines[0].product, Some(first.id));
        assert_eq!(state.draft.lines[1].product, Some(first.id));
        assert_eq!(state.draft.lines[2].description, "Montage");
        assert_eq!(state.draft.lines[2].unit_price, "80.00");
        assert_eq!(state.draft.lines[2].tax_rate, "19");
    }

    #[test]
    fn choosing_a_contact_fills_the_recipient_and_freezes_saved_invoices() {
        let store = Store::open_in_memory().expect("store");
        let mut first = contact(&store, "Muster GmbH");
        first.company_name = Some("Muster Holding".to_string());
        first.street = Some("Hauptstraße 5".to_string());
        first.zip = Some("10115".to_string());
        first.city = Some("Berlin".to_string());
        first.country = Some("Deutschland".to_string());
        first.tax_id = Some("DE111111111".to_string());
        first.email = Some("info@muster.example".to_string());
        store.update_contact(&first).expect("first contact");
        let mut second = contact(&store, "Nordlicht AG");
        second.company_name = Some("Nordlicht AG".to_string());
        second.street = Some("Hafenweg 9".to_string());
        second.zip = Some("20457".to_string());
        second.city = Some("Hamburg".to_string());
        second.tax_id = Some("DE222222222".to_string());
        store.update_contact(&second).expect("second contact");

        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        let mut state = InvoicesState::new();
        state.refresh(&store).expect("refresh");
        state.start_new(SAMPLE_NOW_MS);
        let painted = render(&mut state, &store);
        assert!(painted.contains("Muster GmbH"));
        assert!(painted.contains("Muster Holding"));
        assert!(painted.contains("Hauptstraße 5"));
        assert!(painted.contains("10115 Berlin"));
        assert!(painted.contains("DE111111111"));
        assert!(painted.contains(texts.get("invoices_contact_tax_id")));

        state.draft.contact = 1;
        let painted = render(&mut state, &store);
        assert!(painted.contains("Nordlicht AG"));
        assert!(painted.contains("Hafenweg 9"));
        assert!(painted.contains("DE222222222"));
        assert!(!painted.contains("DE111111111"));

        state.draft.lines[0].description = "Beratung".to_string();
        state.draft.lines[0].unit_price = "100".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("save");
        let saved = state.current().cloned().expect("saved invoice");
        let frozen = store
            .invoice_recipient(&saved)
            .expect("recipient query")
            .expect("frozen recipient");
        assert_eq!(frozen.display_name(), "Nordlicht AG");
        assert_eq!(frozen.street.as_deref(), Some("Hafenweg 9"));
        assert_eq!(frozen.tax_id.as_deref(), Some("DE222222222"));

        // Editing the contact afterwards must not rewrite the saved invoice.
        second.street = Some("Neuer Weg 1".to_string());
        second.city = Some("Kiel".to_string());
        second.tax_id = Some("DE999999999".to_string());
        store.update_contact(&second).expect("contact edit");
        let frozen = store
            .invoice_recipient(&saved)
            .expect("recipient query")
            .expect("frozen recipient");
        assert_eq!(frozen.street.as_deref(), Some("Hafenweg 9"));
        assert_eq!(frozen.city.as_deref(), Some("Hamburg"));
        assert_eq!(frozen.tax_id.as_deref(), Some("DE222222222"));
        state.invalidate();
        state.refresh(&store).expect("refresh");
        assert_eq!(state.recipient_label(&saved), "Nordlicht AG");
        let painted = render(&mut state, &store);
        assert!(painted.contains("Nordlicht AG"));
        assert!(!painted.contains("Neuer Weg 1"));

        // Editing other fields keeps the frozen recipient; picking another contact refreshes it.
        state.start_edit();
        state.draft.note = "Geänderte Notiz".to_string();
        state.save(&store, SAMPLE_NOW_MS + 1).expect("edit note");
        let edited = state.current().cloned().expect("edited invoice");
        let frozen = store
            .invoice_recipient(&edited)
            .expect("recipient query")
            .expect("frozen recipient");
        assert_eq!(frozen.street.as_deref(), Some("Hafenweg 9"));
        state.start_edit();
        state.draft.contact = 0;
        state
            .save(&store, SAMPLE_NOW_MS + 2)
            .expect("change contact");
        let changed = state.current().cloned().expect("changed invoice");
        let recipient = store
            .invoice_recipient(&changed)
            .expect("recipient query")
            .expect("recipient");
        assert_eq!(recipient.display_name(), "Muster GmbH");
        assert_eq!(recipient.tax_id.as_deref(), Some("DE111111111"));
    }

    #[test]
    fn a_form_without_contacts_explains_it_and_refuses_to_save() {
        let store = Store::open_in_memory().expect("store");
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        let mut state = InvoicesState::new();
        state.refresh(&store).expect("refresh");
        state.start_new(SAMPLE_NOW_MS);
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("invoices_contact_empty")));
        assert!(painted.contains(texts.get("invoices_contact_empty_hint")));
        state.draft.lines[0].description = "Beratung".to_string();
        state.draft.lines[0].unit_price = "50".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("save attempt");
        assert_eq!(state.error, Some("invoices_error_contact"));
        assert_eq!(state.view, InvoicesView::Form);
        assert_eq!(store.invoice_count().expect("count"), 0);
    }

    fn fleet_vehicle(store: &Store, contact: Option<Uuid>) -> FleetVehicle {
        let mut vehicle = FleetVehicle {
            id: Uuid::new_v4(),
            license_plate: "M-SO 2026".to_string(),
            make: "VW".to_string(),
            model: "Transporter".to_string(),
            vehicle_type: "van".to_string(),
            fuel_type: "diesel".to_string(),
            vin: String::new(),
            current_odometer: 10_000,
            assigned_driver: "Meyer".to_string(),
            contact_id: contact,
            year: Some(2024),
            next_inspection_due: String::new(),
            notes: String::new(),
            status: "active".to_string(),
            created_at: SAMPLE_NOW_MS,
        };
        vehicle.license_plate = "M-SO 2026".to_string();
        store.insert_fleet_vehicle(&vehicle).expect("vehicle");
        vehicle
    }

    fn fleet_trip(store: &Store, vehicle: &FleetVehicle, contact: Option<Uuid>) -> FleetTrip {
        let trip = FleetTrip {
            id: Uuid::new_v4(),
            vehicle_id: vehicle.id,
            vehicle_plate: vehicle.license_plate.clone(),
            driver: "Meyer".to_string(),
            date: "2026-12-22".to_string(),
            start_time: "08:30".to_string(),
            end_time: "09:30".to_string(),
            start_location: "Berlin".to_string(),
            end_location: "Potsdam".to_string(),
            purpose: "business".to_string(),
            reason: "Kundentermin".to_string(),
            customer_name: String::new(),
            contact_id: contact,
            start_km: 10_000,
            end_km: 10_030,
            distance_km: 30,
            notes: String::new(),
            created_at: SAMPLE_NOW_MS,
        };
        store.insert_fleet_trip(&trip).expect("trip");
        trip
    }

    fn set_km_rate(store: &Store, rate: Option<i64>, currency: &str) {
        let mut profile = store.company_profile().expect("profile");
        profile.name = "Beispiel GmbH".to_string();
        profile.currency = currency.to_string();
        profile.fleet_km_rate_cents = rate;
        socdof_core::settings_service::save_company_profile(store, &profile).expect("profile save");
    }

    #[test]
    fn trip_picker_adds_trips_with_rate_freezes_it_and_uses_the_contact() {
        let store = Store::open_in_memory().expect("store");
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        let customer = contact(&store, "Nordlicht AG");
        set_km_rate(&store, Some(75), "€");
        let vehicle = fleet_vehicle(&store, Some(customer.id));
        let trip = fleet_trip(&store, &vehicle, None);
        let texts2 = &texts;
        let mut state = InvoicesState::new();
        state.refresh(&store).expect("refresh");
        state.start_new(SAMPLE_NOW_MS);
        state.trip_picker_open = true;
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts2.get("invoices_trip_title")));
        assert!(painted.contains(texts2.get("invoices_trip_pick")));
        assert!(painted.contains("22.12.2026 · Berlin – Potsdam · M-SO 2026"));
        assert!(painted.contains("30 km"));
        assert!(painted.contains("Nordlicht AG"));
        assert!(painted.contains(texts2.get("invoices_stock_take")));

        state.draft.lines.clear();
        state.add_trip_line(&trip);
        state.add_trip_line(&trip);
        assert_eq!(state.draft.lines.len(), 2);
        assert_eq!(
            state.draft.lines[0].description,
            "22.12.2026 · Berlin – Potsdam · M-SO 2026"
        );
        assert_eq!(state.draft.lines[0].quantity, "30");
        assert_eq!(state.draft.lines[0].unit_price, "0.75");
        assert_eq!(state.draft.lines[0].tax_rate, "19");
        assert_eq!(state.draft.contact, 0);
        state.save(&store, SAMPLE_NOW_MS).expect("save");
        let saved = state.current().cloned().expect("saved invoice");
        assert_eq!(saved.lines[0].unit_price.cents(), 75);
        assert_eq!(saved.lines[0].quantity_milli, 30_000);

        // A later rate change never rewrites a saved invoice, but new pickups use the new rate.
        set_km_rate(&store, Some(100), "€");
        state.invalidate();
        state.refresh(&store).expect("refresh");
        assert_eq!(state.km_rate_cents, Some(100));
        let unchanged = state.current().cloned().expect("still saved");
        assert_eq!(unchanged.lines[0].unit_price.cents(), 75);
        state.start_new(SAMPLE_NOW_MS + 1);
        state.draft.lines.clear();
        state.add_trip_line(&trip);
        assert_eq!(state.draft.lines[0].unit_price, "1.00");
        assert!(state.draft.lines[0].description.contains("22.12.2026"));
    }

    #[test]
    fn trip_picker_explains_missing_rate_empty_logbook_and_trip_without_contact() {
        let store = Store::open_in_memory().expect("store");
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        let customer = contact(&store, "Muster GmbH");
        set_km_rate(&store, None, "€");
        let vehicle = fleet_vehicle(&store, None);
        let mut state = InvoicesState::new();
        state.refresh(&store).expect("refresh");
        state.start_new(SAMPLE_NOW_MS);
        state.trip_picker_open = true;
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("invoices_trip_rate_missing")));
        assert!(painted.contains(texts.get("invoices_trip_rate_missing_hint")));
        assert!(!painted.contains(texts.get("invoices_stock_take")));

        set_km_rate(&store, Some(50), "€");
        state.invalidate();
        state.refresh(&store).expect("refresh");
        state.start_new(SAMPLE_NOW_MS);
        state.trip_picker_open = true;
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("invoices_trip_empty")));
        assert!(painted.contains(texts.get("invoices_trip_empty_hint")));

        let trip = fleet_trip(&store, &vehicle, Some(customer.id));
        state.invalidate();
        state.refresh(&store).expect("refresh");
        state.start_new(SAMPLE_NOW_MS);
        state.draft.contact = NO_CONTACT;
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("invoices_contact_none")));
        assert!(!painted.contains(texts.get("invoices_trip_no_contact_hint")));

        let without_contact = FleetTrip {
            id: Uuid::new_v4(),
            vehicle_id: vehicle.id,
            contact_id: None,
            ..trip
        };
        state.draft.lines.clear();
        state.add_trip_line(&without_contact);
        assert_eq!(state.draft.contact, NO_CONTACT);
        assert!(state.trip_without_contact);
        let painted = render(&mut state, &store);
        assert!(painted.contains("22.12.2026 · Berlin – Potsdam · M-SO 2026"));
        assert!(painted.contains(texts.get("invoices_trip_no_contact_hint")));
    }

    fn offer_fixture(store: &Store, contact_id: Uuid, lines: Vec<InvoiceLine>) -> Offer {
        let offer = Offer {
            id: Uuid::new_v4(),
            number: "ANG/2026/0001".to_string(),
            contact_id,
            status: OfferStatus::Draft,
            issued_at: SAMPLE_NOW_MS,
            valid_until: SAMPLE_NOW_MS + 30 * DAY_MS,
            currency_symbol: "€".to_string(),
            subject: Some("Beratungspaket".to_string()),
            note: Some("Gültig 30 Tage".to_string()),
            converted_invoice_id: None,
            converted_invoice_number: None,
            lines,
        };
        store.insert_offer(&offer).expect("offer");
        offer
    }

    fn offer_line() -> InvoiceLine {
        InvoiceLine {
            description: "Beratung".to_string(),
            quantity_milli: 2_000,
            unit_price: Money::from_cents(10_000),
            tax_rate_bp: 1900,
            discount_bp: 500,
            product_id: None,
        }
    }

    #[test]
    fn offer_document_list_converts_a_draft_into_an_invoice_and_marks_it() {
        let (store, mut state, texts) = seeded();
        let mut customer = contact(&store, "Nordlicht GmbH");
        customer.street = Some("Hafenstraße 4".to_string());
        store.update_contact(&customer).expect("update");
        let offer = offer_fixture(&store, customer.id, vec![offer_line()]);
        state.invalidate();
        state.refresh(&store).expect("refresh");

        assert_eq!(state.document_tab, DocumentTab::Invoices);
        assert_eq!(state.offers.len(), 1);
        assert_eq!(state.offer_status_count(OfferStatus::Draft), 1);
        state.document_tab = DocumentTab::Offers;
        let painted = render(&mut state, &store);
        assert!(painted.contains("ANG/2026/0001"));
        assert!(painted.contains(texts.get("offers_convert")));
        assert!(painted.contains(texts.get("offers_status_draft")));

        // The list opens the conversion dialog, which previews the next invoice number.
        state.open_convert(&offer);
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("offers_convert_title")));
        assert!(painted.contains(texts.get("offers_convert_next")));
        assert!(painted.contains("INV/2026/0001"));

        state.convert_offer(&store, SAMPLE_NOW_MS).expect("convert");
        assert!(state.offer_convert.is_none());
        assert_eq!(state.document_tab, DocumentTab::Invoices);
        assert_eq!(state.view, InvoicesView::Detail);
        assert_eq!(state.status, Some("offers_converted"));
        assert_eq!(
            state.converted_invoice_number.as_deref(),
            Some("INV/2026/0001")
        );

        let invoice = state.current().cloned().expect("selected invoice");
        assert_eq!(invoice.number, "INV/2026/0001");
        assert_eq!(invoice.contact_id, customer.id);
        assert_eq!(invoice.lines, offer.lines);
        assert_eq!(invoice.subject, offer.subject);
        assert_eq!(invoice.note, offer.note);
        assert_eq!(invoice.total_gross(), offer.total_gross());
        let painted = render(&mut state, &store);
        assert!(painted.contains("INV/2026/0001"));
        assert!(painted.contains(texts.get("offers_converted")));

        // The offer keeps its own number and shows the converted state and invoice reference.
        state.document_tab = DocumentTab::Offers;
        state.view = InvoicesView::List;
        let painted = render(&mut state, &store);
        assert!(painted.contains("ANG/2026/0001"));
        assert!(painted.contains(texts.get("offers_status_converted")));
        assert!(painted.contains("INV/2026/0001"));
        assert!(!painted.contains(texts.get("offers_convert")));
        assert_eq!(state.offer_status_count(OfferStatus::Converted), 1);
    }

    #[test]
    fn offer_conversion_keeps_the_frozen_recipient_and_rejects_a_second_run() {
        let (store, mut state, texts) = seeded();
        let mut customer = contact(&store, "Altname GmbH");
        customer.street = Some("Alte Straße 1".to_string());
        store.update_contact(&customer).expect("update");
        let offer = offer_fixture(&store, customer.id, vec![offer_line()]);
        state.invalidate();
        state.refresh(&store).expect("refresh");

        // The contact changes after the offer was saved; the offer snapshot stays frozen.
        let mut changed = store.find_contact(customer.id).expect("find").unwrap();
        changed.name = Some("Neuname AG".to_string());
        changed.street = Some("Neue Straße 9".to_string());
        store.update_contact(&changed).expect("update");
        state.invalidate();
        state.refresh(&store).expect("refresh");
        assert!(state.offer_recipient_label(&offer).contains("Altname GmbH"));

        state.open_convert(&offer);
        state.convert_offer(&store, SAMPLE_NOW_MS).expect("convert");
        let invoice = state.current().cloned().expect("invoice");
        let snapshot = state.recipient_for(&invoice).cloned().expect("snapshot");
        assert_eq!(snapshot.name.as_deref(), Some("Altname GmbH"));
        assert_eq!(snapshot.street.as_deref(), Some("Alte Straße 1"));

        // A second conversion is rejected clearly at the core and in the dialog.
        let error = store
            .convert_offer(offer.id, SAMPLE_NOW_MS)
            .expect_err("second conversion");
        assert!(matches!(
            error,
            socdof_core::CoreError::Validation(ref code) if code == "offer_already_converted"
        ));
        assert_eq!(store.list_invoices().expect("invoices").len(), 4);

        state.open_convert(&offer);
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("offers_convert_already")));
        assert!(!painted.contains(texts.get("offers_convert_confirm")));
        state
            .convert_offer(&store, SAMPLE_NOW_MS)
            .expect("rejected");
        let dialog = state.offer_convert.clone().expect("dialog stays open");
        assert_eq!(dialog.error, Some("offers_error_already"));
        assert_eq!(store.list_invoices().expect("invoices").len(), 4);
    }

    #[test]
    fn offer_without_positions_is_rejected_and_empty_list_has_a_hint() {
        let (store, mut state, texts) = seeded();
        assert!(state.offers.is_empty());
        state.document_tab = DocumentTab::Offers;
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("offers_empty_title")));
        assert!(painted.contains(texts.get("offers_empty_hint")));
        assert!(painted.contains(texts.get("offers_new")));

        let customer = store.list_contacts().expect("contacts").remove(0);
        let empty = offer_fixture(&store, customer.id, Vec::new());
        state.invalidate();
        state.refresh(&store).expect("refresh");
        state.open_convert(&empty);
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("offers_convert_empty")));
        assert!(!painted.contains(texts.get("offers_convert_confirm")));

        state
            .convert_offer(&store, SAMPLE_NOW_MS)
            .expect("rejected");
        let dialog = state.offer_convert.clone().expect("dialog stays open");
        assert_eq!(dialog.error, Some("offers_error_empty"));
        assert_eq!(store.list_invoices().expect("invoices").len(), 3);
        assert_eq!(
            store.find_offer(empty.id).expect("find").unwrap().status,
            OfferStatus::Draft
        );
    }

    #[test]
    fn offer_preview_shows_validity_and_frozen_recipient_and_prints_pdf() {
        let (store, mut state, texts) = seeded();
        let mut customer = contact(&store, "Altname GmbH");
        customer.street = Some("Alte Straße 1".to_string());
        customer.tax_id = Some("DE123456789".to_string());
        store.update_contact(&customer).expect("update");
        let offer = offer_fixture(&store, customer.id, vec![offer_line()]);
        // The live contact changes after saving; the preview and PDF keep the frozen snapshot.
        let mut changed = store.find_contact(customer.id).expect("find").unwrap();
        changed.name = Some("Neuname AG".to_string());
        changed.street = Some("Neue Straße 9".to_string());
        store.update_contact(&changed).expect("update again");
        state.invalidate();
        state.refresh(&store).expect("refresh");
        state.document_tab = DocumentTab::Offers;
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("offers_preview")));

        state.open_offer_preview(&offer);
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("offers_preview_title")));
        assert!(painted.contains("ANG/2026/0001"));
        assert!(painted.contains(texts.get("offers_number_label")));
        assert!(painted.contains(texts.get("offers_valid_until")));
        assert!(painted.contains(&format_date(offer.valid_until)));
        assert!(painted.contains(texts.get("offers_date_label")));
        assert!(painted.contains("Altname GmbH"));
        assert!(painted.contains("Alte Straße 1"));
        assert!(painted.contains("DE123456789"));
        assert!(!painted.contains("Neuname AG"));
        assert!(!painted.contains("Neue Straße 9"));
        assert!(painted.contains("Beratungspaket"));
        assert!(painted.contains(texts.get("offers_preview_save")));
        assert!(painted.contains("Angebot-ANG-2026-0001.pdf"));

        let recipient = state
            .offer_recipient_for(&offer)
            .cloned()
            .expect("snapshot");
        let company = store.company_profile().unwrap_or_default();
        let pdf = crate::offer_print::offer_pdf(&texts, &company, &offer, &recipient);
        let body = String::from_utf8_lossy(&pdf);
        assert!(body.starts_with("%PDF-1.4"));
        assert!(body.contains("ANG/2026/0001"));
        assert!(body.contains("Altname GmbH"));
        assert!(body.contains("Alte Stra"));
        assert!(!body.contains("Neuname AG"));
        assert!(body.contains("Helvetica"));

        // Escape closes the preview and leaves the document list in place.
        state.offer_preview = None;
        state.document_tab = DocumentTab::Offers;
        let painted = render(&mut state, &store);
        assert!(!painted.contains(texts.get("offers_preview_title")));
        assert!(painted.contains("ANG/2026/0001"));
    }

    #[test]
    fn offer_editor_saves_a_draft_and_validates_input() {
        let (store, mut state, texts) = seeded();
        state.start_new_offer(SAMPLE_NOW_MS);
        assert_eq!(
            state.offer_editor.as_ref().expect("editor").number,
            "ANG/2026/0001"
        );
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("offers_new")));
        assert!(painted.contains(texts.get("offers_lines_title")));
        assert!(painted.contains(texts.get("offers_line_add")));

        // A blank position row is rejected with the shared line message.
        state.offer_editor.as_mut().expect("editor").issued = "22.12.2026".to_string();
        state.offer_editor.as_mut().expect("editor").valid_until = "21.01.2027".to_string();
        state.save_offer(&store, SAMPLE_NOW_MS).expect("save");
        assert_eq!(
            state.offer_editor.as_ref().expect("editor").error,
            Some("invoices_error_line_description")
        );
        assert_eq!(store.list_offers().expect("offers").len(), 0);

        let editor = state.offer_editor.as_mut().expect("editor");
        editor.lines.clear();
        editor.lines.push(InvoiceLineDraft {
            description: "Beratung".to_string(),
            quantity: "2".to_string(),
            unit_price: "100".to_string(),
            tax_rate: "19".to_string(),
            discount: "0".to_string(),
            product: None,
        });
        editor.subject = "Beratungspaket".to_string();
        editor.note = "Gültig 30 Tage".to_string();
        state.save_offer(&store, SAMPLE_NOW_MS).expect("save");
        assert!(state.offer_editor.is_none());
        assert_eq!(state.status, Some("offers_saved"));
        let offers = store.list_offers().expect("offers");
        assert_eq!(offers.len(), 1);
        assert_eq!(offers[0].number, "ANG/2026/0001");
        assert_eq!(offers[0].lines.len(), 1);
        assert_eq!(offers[0].total_gross(), Money::from_cents(23_800));

        // A second new offer takes the next offer number.
        state.start_new_offer(SAMPLE_NOW_MS);
        assert_eq!(
            state.offer_editor.as_ref().expect("editor").number,
            "ANG/2026/0002"
        );
        state.offer_editor.as_mut().expect("editor").issued = "32.12.2026".to_string();
        state.offer_editor.as_mut().expect("editor").lines.clear();
        state.save_offer(&store, SAMPLE_NOW_MS).expect("save");
        assert_eq!(
            state.offer_editor.as_ref().expect("editor").error,
            Some("offers_error_date")
        );
    }

    #[test]
    fn offer_dialogs_close_on_escape_and_keep_the_list() {
        let (store, mut state, _texts) = seeded();
        let customer = store.list_contacts().expect("contacts").remove(0);
        let offer = offer_fixture(&store, customer.id, vec![offer_line()]);
        state.invalidate();
        state.refresh(&store).expect("refresh");
        state.document_tab = DocumentTab::Offers;
        state.open_convert(&offer);

        let ctx = crate::theme::headless_context();
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        let theme = Theme::new(Appearance::Light, "indigo");
        let mut focus = FocusState::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1000.0, 1400.0),
            )),
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            invoices(
                ctx,
                &theme,
                &texts,
                &mut focus,
                &mut state,
                &store,
                SAMPLE_NOW_MS,
            );
        });
        assert!(state.offer_convert.is_none());
        assert_eq!(state.document_tab, DocumentTab::Offers);
        assert!(!state.back);

        state.start_new_offer(SAMPLE_NOW_MS);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1000.0, 1400.0),
            )),
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            invoices(
                ctx,
                &theme,
                &texts,
                &mut focus,
                &mut state,
                &store,
                SAMPLE_NOW_MS,
            );
        });
        assert!(state.offer_editor.is_none());
        assert_eq!(state.document_tab, DocumentTab::Offers);

        // A second Escape on the offer list returns to the invoices journal.
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1000.0, 1400.0),
            )),
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            invoices(
                ctx,
                &theme,
                &texts,
                &mut focus,
                &mut state,
                &store,
                SAMPLE_NOW_MS,
            );
        });
        assert_eq!(state.document_tab, DocumentTab::Invoices);
        assert!(!state.back);
    }

    #[test]
    fn day_fields_follow_the_form_format_and_reject_impossible_dates() {
        assert_eq!(form_day("2026-03-09"), Some("09.03.2026".to_string()));
        assert_eq!(form_day(" 2026-12-31 "), Some("31.12.2026".to_string()));
        assert_eq!(form_day("2026-02-30"), None);
        assert_eq!(form_day("09.03.2026"), None);
        assert_eq!(form_day("2026-13-01"), None);
        assert_eq!(form_day(""), None);
    }
}
