//! Printable restaurant receipt (Thermobon) and daily Z report as DIN A4 PDF.
//!
//! Ported from the print buttons of `SOCDOF - TS/src/components/sales/RestaurantModule.tsx`: the
//! reference prints the receipt modal and the Z-report modal with `window.print()`. Rust draws the
//! same content as a preview and writes it to a DIN A4 PDF, like the quick billing register.

use egui::{Context, RichText, ScrollArea};
use socdof_core::domain::restaurant::TableOrder;
use socdof_core::domain::settings::CompanyProfile;
use socdof_core::pdf::writer::Document;
use uuid::Uuid;

use crate::components::{button, modal_foreground, ButtonVariant};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::restaurant::DailyRestaurantReport;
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

/// Which restaurant sheet the print dialog shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestaurantPrintKind {
    /// Printable receipt of one paid order.
    Receipt(Uuid),
    /// Daily Z report with the totals of today.
    ZReport,
}

/// Editable state of the restaurant print dialogs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RestaurantPrint {
    /// Open dialog.
    pub kind: Option<RestaurantPrintKind>,
    /// Target path of the pending PDF.
    pub path: String,
    /// Message shown inside the dialog.
    pub notice: Option<String>,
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

impl RestaurantPrint {
    /// Opens the receipt sheet with a safe default file name.
    pub fn open_receipt(&mut self, order: &TableOrder) {
        let number = order.receipt_number.as_deref().unwrap_or("Beleg");
        self.path = format!("Beleg-{}.pdf", file_safe(number));
        self.notice = None;
        self.kind = Some(RestaurantPrintKind::Receipt(order.id));
    }

    /// Opens the Z report sheet with a default file name.
    pub fn open_z_report(&mut self, now: i64) {
        let (year, month, day) = socdof_core::date::civil_from_millis(now);
        self.path = format!("Z-Bon-{year:04}-{month:02}-{day:02}.pdf");
        self.notice = None;
        self.kind = Some(RestaurantPrintKind::ZReport);
    }
}

/// Localized money text like the screen.
fn money(cents: i64, currency: &str) -> String {
    socdof_core::money::Money::from_cents(cents).format_localized(currency)
}

/// Payment method label of a paid order.
fn payment_label(texts: &UiTexts, method: Option<&str>) -> String {
    match method {
        Some("card") => texts.get("restaurant_pay_card").to_string(),
        Some("nfc") => texts.get("restaurant_pay_nfc").to_string(),
        _ => texts.get("restaurant_pay_cash").to_string(),
    }
}

/// Date and time of the settlement in the interface format.
fn date_time(millis: i64) -> String {
    format!(
        "{} {}",
        crate::reports::format_date(millis),
        crate::quick_billing::format_time(millis)
    )
}

/// Company name of the receipt header, falling back to the sheet title.
fn company_name<'a>(company: &'a CompanyProfile, texts: &'a UiTexts) -> &'a str {
    let name = company.name.trim();
    if name.is_empty() {
        texts.get("restaurant_receipt_print_title")
    } else {
        name
    }
}

fn sheet_row(document: &mut Document, right: f64, y: f64, label: &str, value: &str, bold: bool) {
    if bold {
        document.page_mut().text_bold(MARGIN, y, 10.0, label);
        document.page_mut().text_right_bold(right, y, 10.0, value);
    } else {
        document.page_mut().text(MARGIN, y, 9.0, label);
        document.page_mut().text_right(right, y, 9.0, value);
    }
}

/// Writes the receipt of one paid order as printable DIN A4 sheet.
pub fn receipt_pdf(
    texts: &UiTexts,
    company: &CompanyProfile,
    currency: &str,
    order: &TableOrder,
    now: i64,
) -> Vec<u8> {
    let heading = texts.get("restaurant_receipt_heading");
    let mut document = Document::new(heading);
    let right = A4_WIDTH - MARGIN;
    let mut y = TOP;

    document
        .page_mut()
        .text_bold(MARGIN, y, 14.0, company_name(company, texts));
    y -= 13.0;
    for line in [company.street.trim(), company.zip_city.trim()] {
        if !line.is_empty() {
            document.page_mut().text(MARGIN, y, 8.5, line);
            y -= 11.0;
        }
    }
    if !company.tax_id.trim().is_empty() {
        document.page_mut().text(
            MARGIN,
            y,
            8.0,
            &format!("USt-IdNr: {}", company.tax_id.trim()),
        );
        y -= 11.0;
    }
    document.page_mut().text_bold(MARGIN, y, 11.0, heading);
    y -= 8.0;
    document.page_mut().line(MARGIN, y, right, 0.5);
    y -= 16.0;

    document
        .page_mut()
        .text(MARGIN, y, 9.0, &order.table_number);
    document
        .page_mut()
        .text_right(right, y, 9.0, &date_time(order.paid_at.unwrap_or(now)));
    y -= 13.0;
    if let Some(number) = &order.receipt_number {
        document.page_mut().text_right_bold(right, y, 10.0, number);
        y -= 12.0;
    }
    document.page_mut().line(MARGIN, y, right, 0.25);
    y -= 13.0;

    for item in &order.items {
        let label = format!("{}x {}", item.qty, item.name);
        sheet_row(
            &mut document,
            right,
            y,
            &label,
            &money(item.gross().cents(), currency),
            false,
        );
        y -= 12.0;
    }

    document.page_mut().line(MARGIN, y, right, 0.25);
    y -= 14.0;
    sheet_row(
        &mut document,
        right,
        y,
        texts.get("restaurant_receipt_net"),
        &money(order.subtotal_cents, currency),
        false,
    );
    y -= 12.0;
    sheet_row(
        &mut document,
        right,
        y,
        texts.get("restaurant_receipt_tax"),
        &money(order.tax_total_cents, currency),
        false,
    );
    y -= 12.0;
    if order.tip_cents > 0 {
        sheet_row(
            &mut document,
            right,
            y,
            texts.get("restaurant_tip"),
            &money(order.tip_cents, currency),
            false,
        );
        y -= 12.0;
    }
    sheet_row(
        &mut document,
        right,
        y,
        texts.get("restaurant_total"),
        &money(order.total_cents + order.tip_cents, currency),
        true,
    );
    y -= 14.0;
    sheet_row(
        &mut document,
        right,
        y,
        texts.get("restaurant_payment"),
        &payment_label(texts, order.payment_method.as_deref()),
        false,
    );
    y -= 18.0;

    if order.is_hospitality_receipt {
        document
            .page_mut()
            .text_bold(MARGIN, y, 9.5, texts.get("restaurant_hospitality_heading"));
        y -= 12.0;
        let host = if order.hospitality_host.trim().is_empty() {
            company_name(company, texts)
        } else {
            order.hospitality_host.trim()
        };
        document.page_mut().text(
            MARGIN,
            y,
            8.5,
            &format!("{}: {host}", texts.get("restaurant_host")),
        );
        y -= 11.0;
        if !order.hospitality_occasion.trim().is_empty() {
            document.page_mut().text(
                MARGIN,
                y,
                8.5,
                &format!(
                    "{}: {}",
                    texts.get("restaurant_occasion"),
                    order.hospitality_occasion.trim()
                ),
            );
            y -= 11.0;
        }
        if !order.hospitality_guests.trim().is_empty() {
            document.page_mut().text(
                MARGIN,
                y,
                8.5,
                &format!(
                    "{}: {}",
                    texts.get("restaurant_guests"),
                    order.hospitality_guests.trim()
                ),
            );
            y -= 11.0;
        }
        y -= 6.0;
    }

    document.page_mut().line(MARGIN, y, right, 0.25);
    y -= 13.0;
    document
        .page_mut()
        .text(MARGIN, y, 8.5, texts.get("restaurant_receipt_thanks"));
    y -= 11.0;
    // Same deterministic checksum line the reference prints under the receipt (no TSE hardware).
    document
        .page_mut()
        .text(MARGIN, y, 8.0, "GoBD TSE Signatur: OK-GASTRO-2026-X");
    document.to_bytes()
}

/// Writes the daily Z report as printable DIN A4 sheet.
pub fn z_report_pdf(
    texts: &UiTexts,
    company: &CompanyProfile,
    currency: &str,
    report: &DailyRestaurantReport,
    now: i64,
) -> Vec<u8> {
    let title = texts.get("restaurant_z_report");
    let mut document = Document::new(title);
    let right = A4_WIDTH - MARGIN;
    let mut y = TOP;

    document
        .page_mut()
        .text_bold(MARGIN, y, 14.0, company_name(company, texts));
    y -= 15.0;
    document.page_mut().text_bold(MARGIN, y, 11.5, title);
    y -= 13.0;
    document
        .page_mut()
        .text(MARGIN, y, 8.5, &crate::reports::format_date(now));
    y -= 8.0;
    document.page_mut().line(MARGIN, y, right, 0.5);
    y -= 18.0;

    let rows = [
        (
            texts.get("restaurant_kpi_today_orders"),
            report.receipts.to_string(),
            false,
        ),
        (
            texts.get("restaurant_kpi_cash"),
            money(report.cash_cents, currency),
            false,
        ),
        (
            texts.get("restaurant_kpi_card"),
            money(report.card_cents, currency),
            false,
        ),
        (
            texts.get("restaurant_kpi_tax"),
            money(report.tax_cents, currency),
            false,
        ),
        (
            texts.get("restaurant_kpi_revenue"),
            money(report.gross_cents, currency),
            true,
        ),
    ];
    for (label, value, bold) in rows {
        sheet_row(&mut document, right, y, label, &value, bold);
        y -= 14.0;
    }
    document.to_bytes()
}

/// Draws the print preview dialog of the restaurant module (receipt or Z report).
#[allow(clippy::too_many_arguments)]
pub fn dialogs(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    print: &mut RestaurantPrint,
    orders: &[TableOrder],
    company: &CompanyProfile,
    currency: &str,
    now: i64,
) {
    let Some(kind) = print.kind else {
        return;
    };
    let mut open = true;
    let mut cancel = false;
    match kind {
        RestaurantPrintKind::Receipt(id) => {
            let Some(order) = orders.iter().find(|order| order.id == id).cloned() else {
                print.kind = None;
                return;
            };
            let title = texts.get("restaurant_print_title");
            modal_foreground(ctx, theme, &mut open, title, 620.0, |ui| {
                ScrollArea::vertical()
                    .max_height(260.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        receipt_preview(ui, theme, texts, company, currency, &order, now)
                    });
                ui.add_space(8.0);
                ui.label(
                    RichText::new(texts.get("restaurant_print_hint"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(texts.get("restaurant_print_path")).size(FONT_SMALL));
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
                        texts.get("restaurant_print_save"),
                        ButtonVariant::Primary,
                    )
                    .activated
                    {
                        let mut path = print.path.trim().to_string();
                        if path.is_empty() {
                            print.notice =
                                Some(texts.get("restaurant_print_error_path").to_string());
                        } else {
                            if !path.to_ascii_lowercase().ends_with(".pdf") {
                                path.push_str(".pdf");
                            }
                            print.path = path.clone();
                            match crate::file_save::save_document(
                                &path,
                                &receipt_pdf(texts, company, currency, &order, now),
                            ) {
                                Ok(saved) => {
                                    print.notice = Some(format!(
                                        "{} {saved}",
                                        texts.get("restaurant_print_saved")
                                    ));
                                }
                                Err(error) => {
                                    print.notice = Some(format!(
                                        "{}: {error}",
                                        texts.get("restaurant_print_error")
                                    ));
                                }
                            }
                        }
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("restaurant_cancel"),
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
        RestaurantPrintKind::ZReport => {
            let report = crate::restaurant::daily_restaurant_report(orders, now);
            let title = texts.get("restaurant_z_report");
            modal_foreground(ctx, theme, &mut open, title, 620.0, |ui| {
                ScrollArea::vertical()
                    .max_height(260.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        z_report_preview(ui, theme, texts, company, currency, &report, now)
                    });
                ui.add_space(8.0);
                ui.label(
                    RichText::new(texts.get("restaurant_print_hint"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(texts.get("restaurant_print_path")).size(FONT_SMALL));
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
                        texts.get("restaurant_print_save"),
                        ButtonVariant::Primary,
                    )
                    .activated
                    {
                        let mut path = print.path.trim().to_string();
                        if path.is_empty() {
                            print.notice =
                                Some(texts.get("restaurant_print_error_path").to_string());
                        } else {
                            if !path.to_ascii_lowercase().ends_with(".pdf") {
                                path.push_str(".pdf");
                            }
                            print.path = path.clone();
                            match crate::file_save::save_document(
                                &path,
                                &z_report_pdf(texts, company, currency, &report, now),
                            ) {
                                Ok(saved) => {
                                    print.notice = Some(format!(
                                        "{} {saved}",
                                        texts.get("restaurant_print_saved")
                                    ));
                                }
                                Err(error) => {
                                    print.notice = Some(format!(
                                        "{}: {error}",
                                        texts.get("restaurant_print_error")
                                    ));
                                }
                            }
                        }
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("restaurant_cancel"),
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

/// On-screen preview of the printable receipt.
#[allow(clippy::too_many_arguments)]
fn receipt_preview(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    company: &CompanyProfile,
    currency: &str,
    order: &TableOrder,
    now: i64,
) {
    ui.label(RichText::new(company_name(company, texts)).strong());
    for line in [company.street.trim(), company.zip_city.trim()] {
        if !line.is_empty() {
            ui.label(RichText::new(line).size(FONT_SMALL));
        }
    }
    if !company.tax_id.trim().is_empty() {
        ui.label(
            RichText::new(format!("USt-IdNr: {}", company.tax_id.trim()))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
    }
    ui.add_space(4.0);
    ui.label(RichText::new(texts.get("restaurant_receipt_heading")).strong());
    ui.horizontal(|ui| {
        ui.label(order.table_number.clone());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(date_time(order.paid_at.unwrap_or(now)));
        });
    });
    if let Some(number) = &order.receipt_number {
        ui.label(RichText::new(number).monospace());
    }
    ui.separator();
    for item in &order.items {
        ui.horizontal(|ui| {
            ui.label(format!("{}x {}", item.qty, item.name));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(money(item.gross().cents(), currency));
            });
        });
    }
    ui.separator();
    let detail_rows = [
        (
            texts.get("restaurant_receipt_net"),
            money(order.subtotal_cents, currency),
            false,
        ),
        (
            texts.get("restaurant_receipt_tax"),
            money(order.tax_total_cents, currency),
            false,
        ),
    ];
    for (label, value, strong) in detail_rows {
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).size(FONT_SMALL));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let text = RichText::new(value).size(FONT_SMALL);
                ui.label(if strong { text.strong() } else { text });
            });
        });
    }
    if order.tip_cents > 0 {
        ui.horizontal(|ui| {
            ui.label(RichText::new(texts.get("restaurant_tip")).size(FONT_SMALL));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(money(order.tip_cents, currency))
                        .size(FONT_SMALL)
                        .strong(),
                );
            });
        });
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new(texts.get("restaurant_total")).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(money(order.total_cents + order.tip_cents, currency)).strong());
        });
    });
    ui.horizontal(|ui| {
        ui.label(RichText::new(texts.get("restaurant_payment")).size(FONT_SMALL));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(payment_label(texts, order.payment_method.as_deref()))
                    .size(FONT_SMALL),
            );
        });
    });
    if order.is_hospitality_receipt {
        ui.separator();
        ui.label(
            RichText::new(texts.get("restaurant_hospitality_heading"))
                .size(FONT_SMALL)
                .strong(),
        );
        let host = if order.hospitality_host.trim().is_empty() {
            company_name(company, texts)
        } else {
            order.hospitality_host.trim()
        };
        ui.label(
            RichText::new(format!("{}: {host}", texts.get("restaurant_host"))).size(FONT_SMALL),
        );
        if !order.hospitality_occasion.trim().is_empty() {
            ui.label(
                RichText::new(format!(
                    "{}: {}",
                    texts.get("restaurant_occasion"),
                    order.hospitality_occasion.trim()
                ))
                .size(FONT_SMALL),
            );
        }
        if !order.hospitality_guests.trim().is_empty() {
            ui.label(
                RichText::new(format!(
                    "{}: {}",
                    texts.get("restaurant_guests"),
                    order.hospitality_guests.trim()
                ))
                .size(FONT_SMALL),
            );
        }
    }
    ui.separator();
    ui.label(
        RichText::new(texts.get("restaurant_receipt_thanks"))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
    );
    ui.label(
        RichText::new("GoBD TSE Signatur: OK-GASTRO-2026-X")
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
    );
}

/// On-screen preview of the daily Z report.
fn z_report_preview(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    company: &CompanyProfile,
    currency: &str,
    report: &DailyRestaurantReport,
    now: i64,
) {
    ui.label(RichText::new(company_name(company, texts)).strong());
    ui.label(RichText::new(texts.get("restaurant_z_report")).strong());
    ui.label(
        RichText::new(crate::reports::format_date(now))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
    );
    ui.separator();
    let rows = [
        (
            texts.get("restaurant_kpi_today_orders"),
            report.receipts.to_string(),
        ),
        (
            texts.get("restaurant_kpi_cash"),
            money(report.cash_cents, currency),
        ),
        (
            texts.get("restaurant_kpi_card"),
            money(report.card_cents, currency),
        ),
        (
            texts.get("restaurant_kpi_tax"),
            money(report.tax_cents, currency),
        ),
        (
            texts.get("restaurant_kpi_revenue"),
            money(report.gross_cents, currency),
        ),
    ];
    for (label, value) in rows {
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).size(FONT_SMALL));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(value).strong());
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use socdof_core::domain::restaurant::{TableOrder, TableOrderItem};

    fn texts() -> UiTexts {
        UiTexts::embedded(socdof_core::domain::settings::Language::De).expect("catalogue")
    }

    fn sample_order() -> TableOrder {
        let mut order = TableOrder::new("Tisch 1", 1_000);
        order.receipt_number = Some("GASTRO/2026/0007".to_string());
        order.status = "paid".to_string();
        order.paid_at = Some(2_000);
        order.payment_method = Some("cash".to_string());
        order.items = vec![TableOrderItem {
            id: Uuid::new_v4(),
            menu_item_id: None,
            name: "Schnitzel Wiener Art".to_string(),
            price_cents: 1_250,
            tax_rate_bp: 700,
            qty: 2,
            category: "mains".to_string(),
            emoji: String::new(),
            notes: String::new(),
        }];
        order.subtotal_cents = 2_500;
        order.tax_total_cents = 175;
        order.total_cents = 2_675;
        order
    }

    #[test]
    fn receipt_sheet_and_preview_show_the_order() {
        let texts = texts();
        let order = sample_order();
        let pdf = receipt_pdf(&texts, &CompanyProfile::default(), "€", &order, 2_000);
        let raw = String::from_utf8_lossy(&pdf);
        assert!(raw.starts_with("%PDF"));
        for needle in [
            "GASTRO/2026/0007",
            "Tisch 1",
            "Schnitzel Wiener Art",
            "GoBD TSE Signatur",
        ] {
            assert!(raw.contains(needle), "missing {needle}");
        }
    }

    #[test]
    fn z_report_sheet_lists_the_daily_totals() {
        let texts = texts();
        let order = sample_order();
        let report = crate::restaurant::daily_restaurant_report(&[order], 2_000);
        assert_eq!(report.receipts, 1);
        let pdf = z_report_pdf(&texts, &CompanyProfile::default(), "€", &report, 2_000);
        let raw = String::from_utf8_lossy(&pdf);
        assert!(raw.starts_with("%PDF"));
        assert!(raw.contains("26,75"));
    }

    #[test]
    fn opening_the_sheets_uses_safe_default_names() {
        let mut print = RestaurantPrint::default();
        let order = sample_order();
        print.open_receipt(&order);
        assert_eq!(print.kind, Some(RestaurantPrintKind::Receipt(order.id)));
        assert_eq!(print.path, "Beleg-GASTRO-2026-0007.pdf");
        print.open_z_report(2_000);
        assert_eq!(print.kind, Some(RestaurantPrintKind::ZReport));
        assert!(print.path.starts_with("Z-Bon-"));
        assert!(print.path.ends_with(".pdf"));
    }
}
