//! Printable sheets of the quick billing register: the receipt, the journal and the mail draft.
//!
//! Ported from the print buttons of `SOCDOF - TS/src/components/sales/IOSBillingModule.tsx`: the
//! reference prints the receipt modal or the whole journal with `window.print()`. Rust draws the
//! same content as a preview and writes it to a DIN A4 PDF, like the purchase sheet of the
//! purchases module. The mail draft uses the `mailto:`/EML route of the invoices screen.

use egui::{Context, RichText, ScrollArea};
use socdof_core::domain::mail;
use socdof_core::domain::quick_billing::{summarize, QuickReceipt};
use socdof_core::domain::settings::CompanyProfile;
use socdof_core::pdf::writer::Document;
use socdof_core::store::quick_billing::QuickBillingSettings;
use uuid::Uuid;

use crate::components::{button, modal_foreground, ButtonVariant};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::quick_billing::{format_time, money, payment_key, status_key};
use crate::theme::Theme;
use crate::tokens::FONT_SMALL;

/// Width of an A4 page in points.
const A4_WIDTH: f64 = 595.28;
/// Height of an A4 page in points.
const A4_HEIGHT: f64 = 841.89;
/// Margin of the sheet in points.
const MARGIN: f64 = 46.0;
/// Top baseline of a fresh page.
const TOP: f64 = A4_HEIGHT - 56.0;
/// Lowest baseline before a new page starts.
const BOTTOM: f64 = 68.0;

/// Dialog of the register that is currently open for a receipt or the journal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrintKind {
    /// Printable receipt of one stored receipt.
    Receipt(Uuid),
    /// Printable journal over every stored receipt.
    Journal,
    /// Mail draft of one stored receipt.
    Email(Uuid),
}

/// Editable state of the print and mail dialogs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuickBillingPrint {
    /// Open dialog.
    pub kind: Option<PrintKind>,
    /// Target path of the PDF.
    pub path: String,
    /// Mail recipient.
    pub recipient: String,
    /// Mail subject.
    pub subject: String,
    /// Mail body.
    pub body: String,
    /// Message shown inside the dialog.
    pub notice: Option<String>,
}

impl QuickBillingPrint {
    /// Opens the receipt sheet with a safe default file name.
    pub fn open_receipt(&mut self, receipt: &QuickReceipt) {
        self.path = format!("Beleg-{}.pdf", file_safe(&receipt.number));
        self.notice = None;
        self.kind = Some(PrintKind::Receipt(receipt.id));
    }

    /// Opens the journal sheet with a default file name.
    pub fn open_journal(&mut self) {
        self.path = "Bon-Journal.pdf".to_string();
        self.notice = None;
        self.kind = Some(PrintKind::Journal);
    }

    /// Opens the mail draft with subject and body of the receipt.
    pub fn open_email(
        &mut self,
        receipt: &QuickReceipt,
        settings: &QuickBillingSettings,
        texts: &UiTexts,
    ) {
        self.recipient.clear();
        self.subject = format!(
            "{} {}",
            texts.get("quick_billing_print_receipt_title"),
            receipt.number
        );
        self.body = mail_body(receipt, settings, texts);
        self.notice = None;
        self.kind = Some(PrintKind::Email(receipt.id));
    }
}

/// File-system safe component of a receipt number.
fn file_safe(value: &str) -> String {
    value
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

/// Date and time of a timestamp in the interface format.
fn date_time(millis: i64) -> String {
    format!(
        "{} {}",
        crate::reports::format_date(millis),
        format_time(millis)
    )
}

/// Store name, falling back to the sheet title when the register has no name.
fn store_name<'a>(settings: &'a QuickBillingSettings, texts: &'a UiTexts) -> &'a str {
    let name = settings.store_name.trim();
    if name.is_empty() {
        texts.get("quick_billing_print_receipt_title")
    } else {
        name
    }
}

/// Company address line from the street and zip/city fields.
fn company_address(company: &CompanyProfile) -> String {
    [company.street.trim(), company.zip_city.trim()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Plain-text body of the receipt mail draft.
pub fn mail_body(
    receipt: &QuickReceipt,
    settings: &QuickBillingSettings,
    texts: &UiTexts,
) -> String {
    let mut lines = vec![
        store_name(settings, texts).to_string(),
        format!("{} · {}", receipt.number, date_time(receipt.created_at)),
        format!(
            "{}: {}",
            texts.get("quick_billing_payment_title"),
            texts.get(payment_key(receipt.payment))
        ),
    ];
    lines.push(String::new());
    for line in &receipt.lines {
        lines.push(format!(
            "{}× {}  {}",
            line.quantity,
            line.name,
            money(line.gross())
        ));
        if !line.options.is_empty() {
            lines.push(format!("  {}", line.options.join(", ")));
        }
        if let Some(note) = &line.note {
            lines.push(format!("  {}", note));
        }
    }
    lines.push(String::new());
    for (key, amount) in [
        ("quick_billing_receipt_net", receipt.net()),
        ("quick_billing_receipt_tax", receipt.tax()),
        ("quick_billing_receipt_gross", receipt.gross()),
        ("quick_billing_receipt_tendered", receipt.tendered),
        ("quick_billing_receipt_change", receipt.change),
    ] {
        lines.push(format!("{}: {}", texts.get(key), money(amount)));
    }
    lines.push(format!(
        "{}: {}",
        texts.get("quick_billing_receipt_tse"),
        receipt.tse_signature
    ));
    if !settings.receipt_footer.trim().is_empty() {
        lines.push(String::new());
        lines.push(settings.receipt_footer.trim().to_string());
    }
    lines.join("\n")
}

/// Cursor over the pages of a printable sheet.
struct Cursor {
    document: Document,
    y: f64,
}

impl Cursor {
    fn new(title: &str) -> Self {
        Self {
            document: Document::new(title),
            y: TOP,
        }
    }

    fn text(&mut self, x: f64, y: f64, size: f64, text: &str) {
        self.document.page_mut().text(x, y, size, text);
    }

    fn text_bold(&mut self, x: f64, y: f64, size: f64, text: &str) {
        self.document.page_mut().text_bold(x, y, size, text);
    }

    fn text_right(&mut self, x: f64, y: f64, size: f64, text: &str) {
        self.document.page_mut().text_right(x, y, size, text);
    }

    fn text_right_bold(&mut self, x: f64, y: f64, size: f64, text: &str) {
        self.document.page_mut().text_right_bold(x, y, size, text);
    }

    fn line(&mut self, x1: f64, y: f64, x2: f64, width: f64) {
        self.document.page_mut().line(x1, y, x2, width);
    }

    /// Makes sure `needed` points still fit above the bottom margin.
    fn room(&mut self, needed: f64) {
        if self.y - needed < BOTTOM {
            self.document.new_page();
            self.y = TOP;
        }
    }

    /// Horizontal rule between two sections.
    fn rule(&mut self) {
        self.y -= 6.0;
        self.document
            .page_mut()
            .line(MARGIN, self.y, A4_WIDTH - MARGIN, 0.5);
        self.y -= 10.0;
    }
}

/// Writes the printable receipt of one stored receipt.
pub fn receipt_pdf(
    texts: &UiTexts,
    settings: &QuickBillingSettings,
    company: &CompanyProfile,
    receipt: &QuickReceipt,
) -> Vec<u8> {
    let title = texts.get("quick_billing_print_receipt_title");
    let right = A4_WIDTH - MARGIN;
    let mut cursor = Cursor::new(title);
    cursor.room(120.0);
    cursor.text_bold(MARGIN, cursor.y, 15.0, store_name(settings, texts));
    cursor.y -= 15.0;
    let address = company_address(company);
    if !address.is_empty() {
        cursor.room(12.0);
        cursor.text(MARGIN, cursor.y, 8.5, &address);
        cursor.y -= 11.0;
    }
    cursor.room(14.0);
    cursor.text_right_bold(right, cursor.y + 4.0, 11.0, &receipt.number);
    cursor.text_right(right, cursor.y - 8.0, 8.5, &date_time(receipt.created_at));
    cursor.y -= 20.0;
    cursor.room(12.0);
    cursor.text(MARGIN, cursor.y, 8.5, texts.get(status_key(receipt.status)));
    cursor.rule();

    for line in &receipt.lines {
        cursor.room(26.0);
        let label = format!("{}× {}", line.quantity, line.name);
        cursor.text_bold(MARGIN, cursor.y, 9.5, &label);
        cursor.text_right_bold(right, cursor.y, 9.5, &money(line.gross()));
        cursor.y -= 12.0;
        if !line.options.is_empty() {
            cursor.room(12.0);
            cursor.text(MARGIN + 12.0, cursor.y, 8.0, &line.options.join(", "));
            cursor.y -= 10.0;
        }
        if let Some(note) = &line.note {
            cursor.room(12.0);
            cursor.text(MARGIN + 12.0, cursor.y, 8.0, note);
            cursor.y -= 10.0;
        }
        cursor.y -= 3.0;
    }
    cursor.rule();

    for (key, amount) in [
        ("quick_billing_receipt_net", receipt.net()),
        ("quick_billing_receipt_tax", receipt.tax()),
    ] {
        cursor.room(14.0);
        cursor.text(MARGIN, cursor.y, 9.0, texts.get(key));
        cursor.text_right(right, cursor.y, 9.0, &money(amount));
        cursor.y -= 12.0;
    }
    cursor.room(16.0);
    cursor.text_bold(
        MARGIN,
        cursor.y,
        11.0,
        texts.get("quick_billing_receipt_gross"),
    );
    cursor.text_right_bold(right, cursor.y, 11.0, &money(receipt.gross()));
    cursor.y -= 16.0;
    for (key, amount) in [
        ("quick_billing_receipt_tendered", receipt.tendered),
        ("quick_billing_receipt_change", receipt.change),
    ] {
        cursor.room(14.0);
        cursor.text(MARGIN, cursor.y, 8.5, texts.get(key));
        cursor.text_right(right, cursor.y, 8.5, &money(amount));
        cursor.y -= 11.0;
    }
    cursor.rule();
    cursor.room(30.0);
    cursor.text(
        MARGIN,
        cursor.y,
        8.5,
        &format!(
            "{}: {}",
            texts.get("quick_billing_payment_title"),
            texts.get(payment_key(receipt.payment))
        ),
    );
    cursor.y -= 12.0;
    cursor.text(
        MARGIN,
        cursor.y,
        8.0,
        texts.get("quick_billing_receipt_tse"),
    );
    cursor.y -= 11.0;
    cursor.text(MARGIN, cursor.y, 8.5, &receipt.tse_signature);
    if !settings.receipt_footer.trim().is_empty() {
        cursor.rule();
        cursor.room(14.0);
        cursor.text(MARGIN, cursor.y, 8.0, settings.receipt_footer.trim());
    }
    cursor.document.to_bytes()
}

/// Writes the printable journal over all stored receipts.
pub fn journal_pdf(
    texts: &UiTexts,
    settings: &QuickBillingSettings,
    receipts: &[QuickReceipt],
) -> Vec<u8> {
    let title = texts.get("quick_billing_print_journal_title");
    let right = A4_WIDTH - MARGIN;
    let mut cursor = Cursor::new(title);
    cursor.room(70.0);
    cursor.text_bold(MARGIN, cursor.y, 15.0, title);
    cursor.y -= 15.0;
    cursor.text(MARGIN, cursor.y, 8.5, store_name(settings, texts));
    cursor.rule();

    let columns = [MARGIN, MARGIN + 130.0, MARGIN + 250.0, MARGIN + 330.0];
    cursor.room(20.0);
    cursor.text_bold(
        columns[0],
        cursor.y,
        8.0,
        texts.get("quick_billing_print_col_number"),
    );
    cursor.text_bold(
        columns[1],
        cursor.y,
        8.0,
        texts.get("quick_billing_print_col_date"),
    );
    cursor.text_bold(
        columns[2],
        cursor.y,
        8.0,
        texts.get("quick_billing_print_col_status"),
    );
    cursor.text_bold(
        columns[3],
        cursor.y,
        8.0,
        texts.get("quick_billing_print_col_payment"),
    );
    cursor.text_right_bold(
        right,
        cursor.y,
        8.0,
        texts.get("quick_billing_receipt_gross"),
    );
    cursor.y -= 6.0;
    cursor.line(MARGIN, cursor.y, right, 0.4);
    cursor.y -= 12.0;

    for receipt in receipts {
        cursor.room(18.0);
        cursor.text_bold(columns[0], cursor.y, 8.5, &receipt.number);
        cursor.text(columns[1], cursor.y, 8.0, &date_time(receipt.created_at));
        cursor.text(
            columns[2],
            cursor.y,
            8.0,
            texts.get(status_key(receipt.status)),
        );
        cursor.text(
            columns[3],
            cursor.y,
            8.0,
            texts.get(payment_key(receipt.payment)),
        );
        cursor.text_right(right, cursor.y, 8.5, &money(receipt.gross()));
        cursor.y -= 15.0;
    }
    cursor.rule();

    let summary = summarize(receipts);
    cursor.room(24.0);
    cursor.text_bold(
        MARGIN,
        cursor.y,
        10.0,
        texts.get("quick_billing_stats_receipts"),
    );
    cursor.text_right_bold(right, cursor.y, 10.0, &summary.receipts.to_string());
    cursor.y -= 14.0;
    for (label, amount) in [
        ("quick_billing_receipt_net", summary.net),
        ("quick_billing_receipt_tax", summary.gross - summary.net),
        ("quick_billing_receipt_gross", summary.gross),
    ] {
        cursor.room(14.0);
        cursor.text(MARGIN, cursor.y, 9.0, texts.get(label));
        cursor.text_right(right, cursor.y, 9.0, &money(amount));
        cursor.y -= 12.0;
    }
    for (key, amount) in [
        ("quick_billing_payment_cash", summary.cash),
        ("quick_billing_payment_card", summary.card),
        ("quick_billing_payment_nfc", summary.nfc),
    ] {
        cursor.room(14.0);
        cursor.text(MARGIN, cursor.y, 8.5, texts.get(key));
        cursor.text_right(right, cursor.y, 8.5, &money(amount));
        cursor.y -= 11.0;
    }
    cursor.document.to_bytes()
}

/// Draws the receipt preview of the print dialog.
fn receipt_preview(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    settings: &QuickBillingSettings,
    receipt: &QuickReceipt,
) {
    ui.label(
        RichText::new(store_name(settings, texts))
            .size(16.0)
            .strong(),
    );
    ui.label(
        RichText::new(format!(
            "{} · {}",
            receipt.number,
            date_time(receipt.created_at)
        ))
        .size(FONT_SMALL)
        .color(theme.palette.text_muted),
    );
    ui.label(
        RichText::new(texts.get(status_key(receipt.status)))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
    );
    ui.separator();
    for line in &receipt.lines {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{}× {}", line.quantity, line.name)).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(money(line.gross()));
            });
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
    ui.separator();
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
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(money(amount));
            });
        });
    }
    ui.label(
        RichText::new(format!(
            "{}: {} · {}: {}",
            texts.get("quick_billing_payment_title"),
            texts.get(payment_key(receipt.payment)),
            texts.get("quick_billing_receipt_tse"),
            receipt.tse_signature
        ))
        .size(FONT_SMALL)
        .color(theme.palette.text_muted),
    );
    if !settings.receipt_footer.trim().is_empty() {
        ui.separator();
        ui.label(
            RichText::new(settings.receipt_footer.trim())
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
    }
}

/// Draws the dialogs of the register (receipt, journal and mail draft).
#[allow(clippy::too_many_arguments)]
pub fn dialogs(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    print: &mut QuickBillingPrint,
    settings: &QuickBillingSettings,
    company: &CompanyProfile,
    receipts: &[QuickReceipt],
    now: i64,
) {
    let Some(kind) = print.kind else {
        return;
    };
    let mut open = true;
    let mut cancel = false;
    match kind {
        PrintKind::Receipt(id) | PrintKind::Email(id) => {
            let Some(receipt) = receipts.iter().find(|item| item.id == id).cloned() else {
                print.kind = None;
                return;
            };
            if kind == PrintKind::Email(id) {
                let title = texts.get("quick_billing_mail_title");
                modal_foreground(ctx, theme, &mut open, title, 680.0, |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} · {}",
                            receipt.number,
                            store_name(settings, texts)
                        ))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                    );
                    ui.add_space(6.0);
                    mail_row(
                        ui,
                        texts.get("purchases_mail_recipient"),
                        &mut print.recipient,
                    );
                    mail_row(ui, texts.get("purchases_mail_subject"), &mut print.subject);
                    ui.add_space(4.0);
                    ui.label(RichText::new(texts.get("purchases_mail_body")).size(FONT_SMALL));
                    ScrollArea::vertical()
                        .max_height(220.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut print.body)
                                    .desired_rows(10)
                                    .desired_width(520.0),
                            );
                        });
                    if let Some(note) = &print.notice {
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
                            let url =
                                mail::mailto_url(&print.recipient, &print.subject, &print.body);
                            ctx.output_mut(|output| output.copied_text = url);
                            print.notice = Some(texts.get("purchases_mail_copied").to_string());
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
                            let url =
                                mail::mailto_url(&print.recipient, &print.subject, &print.body);
                            if crate::file_save::open_mail_draft(&url) {
                                print.notice = Some(texts.get("purchases_mail_opened").to_string());
                            } else {
                                ctx.output_mut(|output| output.copied_text = url);
                                print.notice = Some(texts.get("purchases_mail_copied").to_string());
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
                                &company.name,
                                &company.email,
                                "",
                                &print.recipient,
                                &print.subject,
                                &print.body,
                                now,
                            );
                            ctx.output_mut(|output| output.copied_text = eml);
                            print.notice = Some(texts.get("purchases_mail_copied").to_string());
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
                if !open {
                    print.kind = None;
                }
                return;
            }
            let title = texts.get("quick_billing_print_receipt_title");
            modal_foreground(ctx, theme, &mut open, title, 680.0, |ui| {
                ScrollArea::vertical()
                    .max_height(260.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        receipt_preview(ui, theme, texts, settings, &receipt)
                    });
                ui.add_space(8.0);
                ui.label(
                    RichText::new(texts.get("quick_billing_print_hint"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(texts.get("quick_billing_print_path")).size(FONT_SMALL));
                    ui.add(egui::TextEdit::singleline(&mut print.path).desired_width(320.0));
                });
                if let Some(note) = &print.notice {
                    ui.add_space(6.0);
                    ui.label(RichText::new(note.clone()).size(FONT_SMALL));
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("quick_billing_print_save"),
                        ButtonVariant::Primary,
                    )
                    .activated
                    {
                        let mut path = print.path.trim().to_string();
                        if path.is_empty() {
                            print.notice =
                                Some(texts.get("quick_billing_print_error_path").to_string());
                        } else {
                            if !path.to_ascii_lowercase().ends_with(".pdf") {
                                path.push_str(".pdf");
                            }
                            print.path = path.clone();
                            match crate::file_save::save_document(
                                &path,
                                &receipt_pdf(texts, settings, company, &receipt),
                            ) {
                                Ok(saved) => {
                                    print.notice = Some(format!(
                                        "{} {saved}",
                                        texts.get("quick_billing_print_saved")
                                    ));
                                }
                                Err(error) => {
                                    print.notice = Some(format!(
                                        "{}: {error}",
                                        texts.get("quick_billing_print_error")
                                    ));
                                }
                            }
                        }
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
        }
        PrintKind::Journal => {
            let title = texts.get("quick_billing_print_journal_title");
            modal_foreground(ctx, theme, &mut open, title, 680.0, |ui| {
                ScrollArea::vertical()
                    .max_height(260.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.label(RichText::new(store_name(settings, texts)).strong());
                        ui.separator();
                        for receipt in receipts {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&receipt.number).monospace().strong());
                                ui.label(
                                    RichText::new(date_time(receipt.created_at))
                                        .size(FONT_SMALL)
                                        .color(theme.palette.text_muted),
                                );
                                ui.label(
                                    RichText::new(texts.get(status_key(receipt.status)))
                                        .size(FONT_SMALL)
                                        .color(theme.palette.text_muted),
                                );
                                ui.label(
                                    RichText::new(texts.get(payment_key(receipt.payment)))
                                        .size(FONT_SMALL)
                                        .color(theme.palette.text_muted),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(money(receipt.gross()));
                                    },
                                );
                            });
                        }
                        ui.separator();
                        let summary = summarize(receipts);
                        for (label, amount) in [
                            (
                                format!(
                                    "{}: {}",
                                    texts.get("quick_billing_stats_receipts"),
                                    summary.receipts
                                ),
                                summary.gross,
                            ),
                            (
                                texts.get("quick_billing_receipt_net").to_string(),
                                summary.net,
                            ),
                            (
                                texts.get("quick_billing_receipt_tax").to_string(),
                                summary.gross - summary.net,
                            ),
                        ] {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(label).size(FONT_SMALL));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(money(amount));
                                    },
                                );
                            });
                        }
                    });
                ui.add_space(8.0);
                ui.label(
                    RichText::new(texts.get("quick_billing_print_hint"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(texts.get("quick_billing_print_path")).size(FONT_SMALL));
                    ui.add(egui::TextEdit::singleline(&mut print.path).desired_width(320.0));
                });
                if let Some(note) = &print.notice {
                    ui.add_space(6.0);
                    ui.label(RichText::new(note.clone()).size(FONT_SMALL));
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("quick_billing_print_save"),
                        ButtonVariant::Primary,
                    )
                    .activated
                    {
                        let mut path = print.path.trim().to_string();
                        if path.is_empty() {
                            print.notice =
                                Some(texts.get("quick_billing_print_error_path").to_string());
                        } else {
                            if !path.to_ascii_lowercase().ends_with(".pdf") {
                                path.push_str(".pdf");
                            }
                            print.path = path.clone();
                            match crate::file_save::save_document(
                                &path,
                                &journal_pdf(texts, settings, receipts),
                            ) {
                                Ok(saved) => {
                                    print.notice = Some(format!(
                                        "{} {saved}",
                                        texts.get("quick_billing_print_saved")
                                    ));
                                }
                                Err(error) => {
                                    print.notice = Some(format!(
                                        "{}: {error}",
                                        texts.get("quick_billing_print_error")
                                    ));
                                }
                            }
                        }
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
        }
    }
    if !open {
        print.kind = None;
    }
}

/// One label/field row of the mail dialog.
fn mail_row(ui: &mut egui::Ui, label: &str, value: &mut String) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(FONT_SMALL));
        ui.add(egui::TextEdit::singleline(value).desired_width(480.0));
    });
}
