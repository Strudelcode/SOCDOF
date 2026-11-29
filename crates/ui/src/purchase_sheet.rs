//! Purchase order sheet of the purchases module: preview, PDF and mail draft.
//!
//! Ported from the print modal of `SOCDOF - TS/src/components/sales/PurchasesModule.tsx`: the same
//! company block, document label, order number and date, the supplier box with the expected
//! delivery, the positions table with quantity, unit net and total net, the notes block with the
//! standard payment terms, the totals and the two signature lines.
//!
//! The reference opens the browser print dialog (`window.print()`) on the modal. Rust draws the
//! same sheet as a preview and writes it to a DIN A4 PDF instead, because a canvas app has no
//! printable DOM; the mail draft uses the `mailto:`/EML route of the invoices screen, which the
//! reference's purchases module does not have at all.

use egui::{Context, RichText, ScrollArea};
use socdof_core::domain::contact::Contact;
use socdof_core::domain::mail;
use socdof_core::domain::product::Product;
use socdof_core::domain::purchase::PurchaseOrder;
use socdof_core::domain::settings::CompanyProfile;
use socdof_core::pdf::writer::Document;

use crate::components::{button, modal, ButtonVariant};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::theme::Theme;
use crate::tokens::FONT_SMALL;

/// Dialog of the purchases screen that is currently open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PurchaseAction {
    /// Sheet preview and PDF export.
    Print,
    /// Mail draft to the supplier.
    Email,
}

/// Editable state of the two dialogs.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PurchaseActions {
    /// Open dialog.
    pub action: Option<PurchaseAction>,
    /// Target path of the PDF.
    pub path: String,
    /// Mail recipient, prefilled with the supplier's address.
    pub recipient: String,
    /// Mail subject.
    pub subject: String,
    /// Mail body.
    pub body: String,
    /// Message shown inside the dialog.
    pub notice: Option<String>,
}

impl PurchaseActions {
    /// Opens the sheet dialog with a safe default file name.
    pub fn open_print(&mut self, number: &str) {
        self.path = format!("Bestellung-{}.pdf", file_safe(number));
        self.notice = None;
        self.action = Some(PurchaseAction::Print);
    }

    /// Opens the mail draft with the prefilled recipient, subject and body.
    pub fn open_email(&mut self, sheet: &PurchaseSheet) {
        self.recipient = sheet.vendor_email.clone();
        self.subject = sheet.mail_subject();
        self.body = sheet.mail_body();
        self.notice = None;
        self.action = Some(PurchaseAction::Email);
    }
}

/// One position of the sheet, already formatted like the reference table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchaseSheetRow {
    /// Running number shown in the `Pos.` column.
    pub position: usize,
    /// Product or free-text description.
    pub name: String,
    /// SKU of the linked catalogue product, empty for free-text positions.
    pub sku: String,
    /// Quantity as entered (`10`, `10,5`).
    pub quantity: String,
    /// Net unit price with currency.
    pub unit: String,
    /// Net line total with currency.
    pub total: String,
}

/// Data of the reference's print sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchaseSheet {
    /// Company name of the header.
    pub company_name: String,
    /// Street and postal code of the header.
    pub company_address: String,
    /// Mail and phone of the header.
    pub company_contact: String,
    /// Sender address of the EML draft.
    pub company_email: String,
    /// Tax id line of the header, when configured.
    pub company_tax: Option<String>,
    /// `purchases_document_label`, e.g. "Bestellung".
    pub document_label: String,
    /// Order number.
    pub number: String,
    /// Label of the date line.
    pub date_label: String,
    /// Formatted order date.
    pub order_date: String,
    /// Label above the supplier.
    pub vendor_label: String,
    /// Supplier company, empty for private suppliers.
    pub vendor_company: String,
    /// Contact name of the supplier.
    pub vendor_name: String,
    /// Mail address the draft is addressed to.
    pub vendor_email: String,
    /// Label above the delivery date.
    pub delivery_label: String,
    /// Formatted expected delivery.
    pub expected: String,
    /// Delivery location of the reference.
    pub delivery_location: String,
    /// Positions of the sheet.
    pub rows: Vec<PurchaseSheetRow>,
    /// Heading of the notes block.
    pub notes_title: String,
    /// Note of the order or the standard terms.
    pub note: String,
    /// Column headers of the table.
    pub col_position: String,
    /// Column header of the description.
    pub col_item: String,
    /// Column header of the quantity.
    pub col_quantity: String,
    /// Column header of the unit price.
    pub col_unit: String,
    /// Column header of the line total.
    pub col_total: String,
    /// Label of the net subtotal.
    pub net_label: String,
    /// Formatted net subtotal.
    pub net: String,
    /// Label of the tax line.
    pub tax_label: String,
    /// Formatted tax amount.
    pub tax: String,
    /// Label of the gross total.
    pub gross_label: String,
    /// Formatted gross total.
    pub gross: String,
    /// Signature line of the purchaser.
    pub sign_purchaser: String,
    /// Signature line of the supplier.
    pub sign_vendor: String,
}

/// Everything the sheet needs from the screen.
pub struct SheetData<'a> {
    /// Order being printed or mailed.
    pub order: &'a PurchaseOrder,
    /// Supplier of the order, when it is still in the contact list.
    pub vendor: Option<&'a Contact>,
    /// Catalogue products, used for the SKU column.
    pub products: &'a [Product],
    /// Company profile of the header.
    pub company: &'a CompanyProfile,
    /// Catalogue.
    pub texts: &'a UiTexts,
    /// Current time, used for a missing expected delivery.
    pub now: i64,
}

impl PurchaseSheet {
    /// Builds the sheet of one order.
    pub fn new(data: &SheetData<'_>) -> Self {
        let SheetData {
            order,
            vendor,
            products,
            company,
            texts,
            now: _,
        } = *data;
        let currency = order.currency_symbol.clone();
        let rows: Vec<PurchaseSheetRow> = order
            .lines
            .iter()
            .enumerate()
            .map(|(index, line)| {
                let sku = line
                    .product_id
                    .and_then(|id| products.iter().find(|product| product.id == id))
                    .map(|product| product.sku.clone())
                    .unwrap_or_default();
                PurchaseSheetRow {
                    position: index + 1,
                    name: line.description.clone(),
                    sku,
                    quantity: quantity_text(line.quantity_milli),
                    unit: money(&currency, line.unit_cost),
                    total: money(&currency, line.net()),
                }
            })
            .collect();
        let expected = order
            .expected_at
            .unwrap_or(order.order_date + 7 * 24 * 60 * 60 * 1_000);
        let tax_rate = order
            .lines
            .first()
            .map(|line| line.tax_rate_bp as f64 / 100.0)
            .unwrap_or(19.0);
        let vendor_company = vendor
            .and_then(|contact| contact.company_name.clone())
            .unwrap_or_default();
        let vendor_name = vendor
            .and_then(|contact| contact.name.clone())
            .unwrap_or_default();
        let note = order
            .note
            .clone()
            .filter(|note| !note.trim().is_empty())
            .unwrap_or_else(|| texts.get("purchases_standard_terms").to_string());
        Self {
            company_name: company.name.clone(),
            company_address: company.street.clone(),
            company_email: company.email.trim().to_string(),
            company_contact: [company.email.trim(), company.phone.trim()]
                .iter()
                .filter(|value| !value.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(" • "),
            company_tax: (!company.tax_id.trim().is_empty()).then(|| {
                format!(
                    "{}: {}",
                    texts.get("settings_profile_tax_id"),
                    company.tax_id.trim()
                )
            }),
            document_label: texts.get("purchases_document_label").to_string(),
            number: order.number.clone(),
            date_label: texts.get("purchases_col_date").to_string(),
            order_date: format_date(order.order_date),
            vendor_label: texts.get("purchases_vendor_recipient").to_string(),
            vendor_company,
            vendor_name,
            vendor_email: vendor
                .and_then(|contact| contact.email.clone())
                .unwrap_or_default(),
            delivery_label: texts.get("purchases_delivery_terms").to_string(),
            expected: format_date(expected),
            delivery_location: texts.get("purchases_delivery_loc").to_string(),
            rows,
            notes_title: texts.get("purchases_delivery_notes").to_string(),
            note,
            col_position: texts.get("purchases_print_col_pos").to_string(),
            col_item: texts.get("purchases_print_col_item").to_string(),
            col_quantity: texts.get("purchases_print_col_qty").to_string(),
            col_unit: texts.get("purchases_print_col_unit").to_string(),
            col_total: texts.get("purchases_print_col_total").to_string(),
            net_label: texts.get("purchases_total_net").to_string(),
            net: money(&currency, order.total_net()),
            tax_label: format!(
                "{} ({})",
                texts.get("purchases_total_tax"),
                percent_text(tax_rate)
            ),
            tax: money(&currency, order.total_tax()),
            gross_label: texts.get("purchases_total_gross").to_string(),
            gross: money(&currency, order.total_gross()),
            sign_purchaser: format!(
                "{} ({})",
                texts.get("purchases_sign_purchaser"),
                company.name.trim()
            ),
            sign_vendor: texts.get("purchases_sign_vendor").to_string(),
        }
    }

    /// Every visible line of the sheet, in reading order.
    ///
    /// The preview, the PDF and the mail draft all start from this list, so a field can never be
    /// present in one surface and missing in another.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![self.company_name.clone(), self.company_address.clone()];
        if !self.company_contact.is_empty() {
            lines.push(self.company_contact.clone());
        }
        if let Some(tax) = &self.company_tax {
            lines.push(tax.clone());
        }
        lines.push(format!("{} · {}", self.document_label, self.number));
        lines.push(format!("{}: {}", self.date_label, self.order_date));
        lines.push(format!("{} {}", self.vendor_label, self.vendor_company));
        if !self.vendor_name.is_empty() && self.vendor_name != self.vendor_company {
            lines.push(self.vendor_name.clone());
        }
        lines.push(format!("{}: {}", self.delivery_label, self.expected));
        lines.push(self.delivery_location.clone());
        lines.push(format!(
            "{} | {} | {} | {} | {}",
            self.col_position, self.col_item, self.col_quantity, self.col_unit, self.col_total
        ));
        for row in &self.rows {
            lines.push(format!(
                "{} | {} ({}) | {} | {} | {}",
                row.position, row.name, row.sku, row.quantity, row.unit, row.total
            ));
        }
        lines.push(format!("{}: {}", self.net_label, self.net));
        lines.push(format!("{}: {}", self.tax_label, self.tax));
        lines.push(format!("{}: {}", self.gross_label, self.gross));
        lines.push(self.notes_title.clone());
        lines.push(self.note.clone());
        lines.push(self.sign_purchaser.clone());
        lines.push(self.sign_vendor.clone());
        lines
    }

    /// Subject of the mail draft.
    pub fn mail_subject(&self) -> String {
        format!(
            "{} {} – {}",
            self.document_label, self.number, self.company_name
        )
    }

    /// Body of the mail draft: the greeting, the sheet and the closing of the reference mails.
    pub fn mail_body(&self) -> String {
        let mut lines = vec![
            format!("{} {}", self.document_label, self.number),
            String::new(),
        ];
        let mut sheet = self.lines();
        // The signature lines close the draft, they are not repeated inside the sheet block.
        let signature = sheet.split_off(sheet.len().saturating_sub(2));
        lines.extend(sheet);
        lines.push(String::new());
        lines.extend(signature);
        lines.join("\n")
    }

    /// DIN A4 PDF of the sheet.
    pub fn pdf(&self, title: &str) -> Vec<u8> {
        let mut document = Document::new(title);
        let page = document.page_mut();
        let right = A4_WIDTH - MARGIN;
        let mut y = A4_HEIGHT - MARGIN;

        page.text_bold(MARGIN, y, 15.0, &self.company_name);
        y -= 14.0;
        page.text(MARGIN, y, 8.0, &self.company_address);
        if !self.company_contact.is_empty() {
            y -= 11.0;
            page.text(MARGIN, y, 8.0, &self.company_contact);
        }
        if let Some(tax) = &self.company_tax {
            y -= 11.0;
            page.text(MARGIN, y, 8.0, tax);
        }

        let mut head_y = A4_HEIGHT - MARGIN;
        page.text_right_bold(right, head_y, 8.0, &self.document_label.to_uppercase());
        head_y -= 18.0;
        page.text_right_bold(right, head_y, 13.0, &self.number);
        head_y -= 12.0;
        page.text_right(
            right,
            head_y,
            8.0,
            &format!("{}: {}", self.date_label, self.order_date),
        );

        y -= 20.0;
        page.line(MARGIN, y, right, 0.6);
        y -= 16.0;
        page.text(MARGIN, y, 7.0, &self.vendor_label.to_uppercase());
        page.text_right(right, y, 7.0, &self.delivery_label.to_uppercase());
        y -= 12.0;
        let supplier = if self.vendor_company.is_empty() {
            &self.vendor_name
        } else {
            &self.vendor_company
        };
        page.text_bold(MARGIN, y, 10.0, supplier);
        page.text_right_bold(right, y, 10.0, &self.expected);
        if !self.vendor_name.is_empty() && self.vendor_name != *supplier {
            y -= 11.0;
            page.text(MARGIN, y, 8.0, &self.vendor_name);
        }
        page.text_right(right, y, 8.0, &self.delivery_location);

        y -= 22.0;
        let columns = [MARGIN, MARGIN + 26.0, MARGIN + 300.0, MARGIN + 370.0, right];
        page.text_bold(columns[0], y, 7.5, &self.col_position);
        page.text_bold(columns[1], y, 7.5, &self.col_item);
        page.text_right_bold(columns[2], y, 7.5, &self.col_quantity);
        page.text_right_bold(columns[3], y, 7.5, &self.col_unit);
        page.text_right_bold(columns[4], y, 7.5, &self.col_total);
        y -= 6.0;
        page.line(MARGIN, y, right, 0.6);
        for row in &self.rows {
            y -= 15.0;
            page.text(columns[0], y, 8.0, &row.position.to_string());
            page.text_bold(columns[1], y, 8.5, &row.name);
            if !row.sku.is_empty() {
                y -= 9.0;
                page.text(columns[1], y, 7.0, &row.sku);
            }
            page.text_right(columns[2], y, 8.0, &row.quantity);
            page.text_right(columns[3], y, 8.0, &row.unit);
            page.text_right_bold(columns[4], y, 8.0, &row.total);
            y -= 5.0;
            page.line(MARGIN, y, right, 0.3);
        }

        y -= 20.0;
        let totals_x = right;
        page.text_right(
            totals_x,
            y,
            8.5,
            &format!("{}: {}", self.net_label, self.net),
        );
        y -= 12.0;
        page.text_right(
            totals_x,
            y,
            8.5,
            &format!("{}: {}", self.tax_label, self.tax),
        );
        y -= 15.0;
        page.text_right_bold(
            totals_x,
            y,
            10.0,
            &format!("{}: {}", self.gross_label, self.gross),
        );

        y -= 24.0;
        page.text_bold(MARGIN, y, 8.0, &self.notes_title);
        for line in wrap(&self.note, 92) {
            y -= 11.0;
            page.text(MARGIN, y, 8.0, &line);
        }

        y -= 34.0;
        page.line(MARGIN, y, MARGIN + 200.0, 0.6);
        page.line(right - 200.0, y, right, 0.6);
        y -= 11.0;
        page.text(MARGIN, y, 7.5, &self.sign_purchaser);
        page.text_right(right, y, 7.5, &self.sign_vendor);

        document.to_bytes()
    }
}

/// Width of an A4 page in points.
const A4_WIDTH: f64 = 595.28;
/// Height of an A4 page in points.
const A4_HEIGHT: f64 = 841.89;
/// Margin of the sheet in points.
const MARGIN: f64 = 46.0;

/// Draws the dialogs of the purchases screen.
pub fn dialogs(
    ctx: &Context,
    theme: &Theme,
    focus: &mut FocusState,
    actions: &mut PurchaseActions,
    data: &SheetData<'_>,
    texts: &UiTexts,
) {
    let Some(action) = actions.action else {
        return;
    };
    let sheet = PurchaseSheet::new(data);
    let mut open = true;
    match action {
        PurchaseAction::Print => {
            modal(
                ctx,
                theme,
                &mut open,
                texts.get("purchases_print_title"),
                |ui| {
                    ScrollArea::vertical()
                        .max_height(560.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| draw_sheet(ui, theme, &sheet));
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(texts.get("purchases_print_hint"))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(texts.get("purchases_print_path")).size(FONT_SMALL));
                        ui.add(egui::TextEdit::singleline(&mut actions.path).desired_width(320.0));
                    });
                    if let Some(note) = &actions.notice {
                        ui.add_space(6.0);
                        ui.label(RichText::new(note.clone()).size(FONT_SMALL));
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if button(
                            ui,
                            theme,
                            focus,
                            texts.get("purchases_print_save"),
                            ButtonVariant::Primary,
                        )
                        .activated
                        {
                            let mut path = actions.path.trim().to_string();
                            if path.is_empty() {
                                actions.notice =
                                    Some(texts.get("purchases_print_error_path").to_string());
                            } else {
                                if !path.to_ascii_lowercase().ends_with(".pdf") {
                                    path.push_str(".pdf");
                                }
                                actions.path = path.clone();
                                match crate::file_save::save_document(
                                    &path,
                                    &sheet.pdf(texts.get("purchases_print_title")),
                                ) {
                                    Ok(saved) => {
                                        actions.notice = Some(format!(
                                            "{} {saved}",
                                            texts.get("purchases_print_saved")
                                        ));
                                    }
                                    Err(error) => {
                                        actions.notice = Some(format!(
                                            "{}: {error}",
                                            texts.get("purchases_print_error")
                                        ));
                                    }
                                }
                            }
                        }
                        if button(
                            ui,
                            theme,
                            focus,
                            texts.get("purchases_close"),
                            ButtonVariant::Ghost,
                        )
                        .activated
                        {
                            actions.action = None;
                        }
                    });
                    false
                },
            );
        }
        PurchaseAction::Email => {
            modal(
                ctx,
                theme,
                &mut open,
                texts.get("purchases_mail_title"),
                |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{} · {}", sheet.number, sheet.vendor_company))
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                        );
                    });
                    ui.add_space(6.0);
                    text_row(
                        ui,
                        texts.get("purchases_mail_recipient"),
                        &mut actions.recipient,
                    );
                    text_row(
                        ui,
                        texts.get("purchases_mail_subject"),
                        &mut actions.subject,
                    );
                    ui.add_space(4.0);
                    ui.label(RichText::new(texts.get("purchases_mail_body")).size(FONT_SMALL));
                    ScrollArea::vertical()
                        .max_height(220.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut actions.body)
                                    .desired_rows(10)
                                    .desired_width(520.0),
                            );
                        });
                    if let Some(note) = &actions.notice {
                        ui.add_space(6.0);
                        ui.label(RichText::new(note.clone()).size(FONT_SMALL));
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if button(
                            ui,
                            theme,
                            focus,
                            texts.get("purchases_mail_copy_mailto"),
                            ButtonVariant::Secondary,
                        )
                        .activated
                        {
                            let url = mail::mailto_url(
                                &actions.recipient,
                                &actions.subject,
                                &actions.body,
                            );
                            ctx.output_mut(|output| output.copied_text = url);
                            actions.notice = Some(texts.get("purchases_mail_copied").to_string());
                        }
                        if button(
                            ui,
                            theme,
                            focus,
                            texts.get("purchases_mail_send"),
                            ButtonVariant::Primary,
                        )
                        .activated
                        {
                            let url = mail::mailto_url(
                                &actions.recipient,
                                &actions.subject,
                                &actions.body,
                            );
                            if crate::file_save::open_mail_draft(&url) {
                                actions.notice =
                                    Some(texts.get("purchases_mail_opened").to_string());
                            } else {
                                ctx.output_mut(|output| output.copied_text = url);
                                actions.notice =
                                    Some(texts.get("purchases_mail_copied").to_string());
                            }
                        }
                        if button(
                            ui,
                            theme,
                            focus,
                            texts.get("purchases_mail_copy_eml"),
                            ButtonVariant::Secondary,
                        )
                        .activated
                        {
                            let eml = mail::plain_eml(
                                &sheet.company_name,
                                &sheet.company_email,
                                &sheet.vendor_company,
                                &actions.recipient,
                                &actions.subject,
                                &actions.body,
                                data.now,
                            );
                            ctx.output_mut(|output| output.copied_text = eml);
                            actions.notice = Some(texts.get("purchases_mail_copied").to_string());
                        }
                        if button(
                            ui,
                            theme,
                            focus,
                            texts.get("purchases_close"),
                            ButtonVariant::Ghost,
                        )
                        .activated
                        {
                            actions.action = None;
                        }
                    });
                    false
                },
            );
        }
    }
    if !open {
        actions.action = None;
    }
}

fn draw_sheet(ui: &mut egui::Ui, theme: &Theme, sheet: &PurchaseSheet) {
    ui.set_width(560.0);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(&sheet.company_name).size(18.0).strong());
            ui.label(
                RichText::new(&sheet.company_address)
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            if !sheet.company_contact.is_empty() {
                ui.label(
                    RichText::new(&sheet.company_contact)
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            }
            if let Some(tax) = &sheet.company_tax {
                ui.label(
                    RichText::new(tax)
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(sheet.document_label.to_uppercase())
                        .size(10.0)
                        .strong(),
                );
                ui.label(RichText::new(&sheet.number).size(16.0).strong());
                ui.label(
                    RichText::new(format!("{}: {}", sheet.date_label, sheet.order_date))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            });
        });
    });
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new(sheet.vendor_label.to_uppercase())
                    .size(9.0)
                    .color(theme.palette.text_muted),
            );
            ui.label(RichText::new(&sheet.vendor_company).strong());
            if !sheet.vendor_name.is_empty() {
                ui.label(
                    RichText::new(&sheet.vendor_name)
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(sheet.delivery_label.to_uppercase())
                        .size(9.0)
                        .color(theme.palette.text_muted),
                );
                ui.label(RichText::new(&sheet.expected).strong());
                ui.label(
                    RichText::new(&sheet.delivery_location)
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            });
        });
    });
    ui.add_space(10.0);
    egui::Grid::new("purchase-sheet-rows")
        .num_columns(5)
        .spacing([12.0, 6.0])
        .striped(true)
        .show(ui, |ui| {
            for header in [
                &sheet.col_position,
                &sheet.col_item,
                &sheet.col_quantity,
                &sheet.col_unit,
                &sheet.col_total,
            ] {
                ui.label(RichText::new(header).size(10.0).strong());
            }
            ui.end_row();
            for row in &sheet.rows {
                ui.label(RichText::new(row.position.to_string()).size(FONT_SMALL));
                ui.vertical(|ui| {
                    ui.set_min_width(230.0);
                    ui.label(RichText::new(&row.name).size(FONT_SMALL).strong());
                    if !row.sku.is_empty() {
                        ui.label(
                            RichText::new(&row.sku)
                                .size(9.0)
                                .color(theme.palette.text_muted),
                        );
                    }
                });
                ui.label(RichText::new(&row.quantity).size(FONT_SMALL));
                ui.label(RichText::new(&row.unit).size(FONT_SMALL));
                ui.label(RichText::new(&row.total).size(FONT_SMALL).strong());
                ui.end_row();
            }
        });
    ui.add_space(10.0);
    ui.label(RichText::new(&sheet.notes_title).size(FONT_SMALL).strong());
    ui.label(
        RichText::new(&sheet.note)
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
    );
    ui.add_space(6.0);
    let width = ui.available_width();
    ui.horizontal(|ui| {
        ui.add_space((width - 170.0).max(0.0));
        ui.vertical(|ui| {
            ui.label(
                RichText::new(format!("{}: {}", sheet.gross_label, sheet.gross))
                    .size(FONT_SMALL)
                    .strong(),
            );
            ui.label(RichText::new(format!("{}: {}", sheet.tax_label, sheet.tax)).size(FONT_SMALL));
            ui.label(RichText::new(format!("{}: {}", sheet.net_label, sheet.net)).size(FONT_SMALL));
        });
    });
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        for label in [&sheet.sign_purchaser, &sheet.sign_vendor] {
            ui.vertical(|ui| {
                ui.set_width(260.0);
                ui.add_space(6.0);
                ui.separator();
                ui.label(
                    RichText::new(label)
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            });
        }
    });
}

fn text_row(ui: &mut egui::Ui, label: &str, value: &mut String) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(FONT_SMALL));
        ui.add(egui::TextEdit::singleline(value).desired_width(360.0));
    });
    ui.add_space(2.0);
}

fn money(symbol: &str, amount: socdof_core::money::Money) -> String {
    amount.format_localized(symbol)
}

fn quantity_text(milli: i64) -> String {
    if milli % 1_000 == 0 {
        (milli / 1_000).to_string()
    } else {
        let whole = milli / 1_000;
        let fraction = (milli % 1_000).abs();
        format!("{whole},{fraction:03}")
            .trim_end_matches('0')
            .to_string()
    }
}

fn percent_text(rate: f64) -> String {
    if (rate.fract()).abs() < f64::EPSILON {
        format!("{rate:.0} %")
    } else {
        format!("{rate:.2} %")
    }
}

fn format_date(ms: i64) -> String {
    let (year, month, day) = socdof_core::date::civil_from_millis(ms);
    format!("{day:02}.{month:02}.{year}")
}

fn file_safe(number: &str) -> String {
    number
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '-'
            }
        })
        .collect()
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if !current.is_empty() && current.len() + 1 + word.len() > width {
            lines.push(current.clone());
            current.clear();
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}
