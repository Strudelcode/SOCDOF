//! Printable monthly tax-advisor ledger sheet (DIN A4 PDF).
//!
//! The screen preview lives in [`crate::therapie`]; this module builds the same clean monthly
//! content for the PDF download: issuer, period, key figures, transactions and footer, without any
//! controls. Text labels come from the UI catalogue so all four languages print correctly.

use socdof_core::domain::tax_advisor_ledger::{LedgerChannel, LedgerKind, MonthlyLedgerData};
use socdof_core::money::Money;
use socdof_core::pdf::writer::{text_width, Document};

use crate::i18n::UiTexts;

/// Width of an A4 page in points.
const A4_WIDTH: f64 = 595.28;
/// Height of an A4 page in points.
const A4_HEIGHT: f64 = 841.89;
/// Left and right margin of the sheet in points.
const MARGIN: f64 = 46.0;
/// Top baseline of a fresh page.
const TOP: f64 = A4_HEIGHT - 56.0;
/// Lowest baseline before a new page starts.
const BOTTOM: f64 = 68.0;
/// Width of the description column in points.
const DESCRIPTION_WIDTH: f64 = 228.0;

/// Builds the monthly ledger as a printable DIN A4 PDF.
pub fn print_pdf(
    texts: &UiTexts,
    title: &str,
    owner: &str,
    currency: &str,
    month: &MonthlyLedgerData,
) -> Vec<u8> {
    let right = A4_WIDTH - MARGIN;
    let money = |value: Money| value.format_localized(currency);
    let period = format!("{} {}", month.month_name, month.year);
    let mut document = Document::new(title);
    let mut y = TOP;

    document.page_mut().text_bold(MARGIN, y, 18.0, title);
    y -= 22.0;
    document.page_mut().text(
        MARGIN,
        y,
        10.0,
        &format!("{}: {owner}", texts.get("therapie_ledger_print_issuer")),
    );
    y -= 15.0;
    document.page_mut().text(
        MARGIN,
        y,
        10.0,
        &format!("{}: {period}", texts.get("therapie_ledger_print_period")),
    );
    y -= 10.0;
    document.page_mut().line(MARGIN, y, right, 0.75);
    y -= 20.0;

    for (label_key, value) in [
        ("therapie_ledger_carryover", month.carry_over_total()),
        ("therapie_ledger_income", month.total_income()),
        ("therapie_ledger_expense", month.total_expense()),
        ("therapie_ledger_balance", month.current_balance_total()),
        ("therapie_ledger_channel_cash", month.current_balance_cash),
        ("therapie_ledger_channel_bank", month.current_balance_bank),
    ] {
        document
            .page_mut()
            .text(MARGIN, y, 9.5, texts.get(label_key));
        document.page_mut().text_right(right, y, 9.5, &money(value));
        y -= 16.0;
    }
    y -= 4.0;
    document.page_mut().line(MARGIN, y, right, 0.5);
    y -= 18.0;

    if month.transactions.is_empty() {
        document
            .page_mut()
            .text(MARGIN, y, 9.0, texts.get("therapie_ledger_print_empty"));
    } else {
        let header = |document: &mut Document, y: &mut f64| {
            let page = document.page_mut();
            page.text_bold(MARGIN, *y, 8.0, texts.get("therapie_ledger_col_date"));
            page.text_bold(
                MARGIN + 66.0,
                *y,
                8.0,
                texts.get("therapie_ledger_col_description"),
            );
            page.text_bold(342.0, *y, 8.0, texts.get("therapie_ledger_col_type"));
            page.text_right_bold(465.0, *y, 8.0, texts.get("therapie_ledger_col_income"));
            page.text_right_bold(right, *y, 8.0, texts.get("therapie_ledger_col_expense"));
            *y -= 7.0;
            page.line(MARGIN, *y, right, 0.4);
            *y -= 14.0;
        };
        header(&mut document, &mut y);

        for transaction in &month.transactions {
            if y - 20.0 < BOTTOM {
                draw_footer(&mut document, texts, right);
                document.new_page();
                y = TOP;
                header(&mut document, &mut y);
            }
            let is_income = transaction.kind == LedgerKind::Income;
            let amount = money(transaction.amount);
            let income_text = if is_income { amount.as_str() } else { "–" };
            let expense_text = if is_income { "–" } else { amount.as_str() };
            let page = document.page_mut();
            page.text(MARGIN, y, 8.5, &transaction.date);
            page.text(
                MARGIN + 66.0,
                y,
                8.5,
                &fit(&transaction.description, DESCRIPTION_WIDTH, 8.5),
            );
            page.text(
                342.0,
                y,
                8.5,
                texts.get(match transaction.channel {
                    LedgerChannel::Cash => "therapie_ledger_channel_cash",
                    LedgerChannel::Bank => "therapie_ledger_channel_bank",
                }),
            );
            page.text_right(465.0, y, 8.5, income_text);
            page.text_right(right, y, 8.5, expense_text);
            y -= 8.0;
            page.line(MARGIN, y, right, 0.25);
            y -= 14.0;
        }
    }

    draw_footer(&mut document, texts, right);
    document.to_bytes()
}

/// Draws the shared footer line at the bottom of the current page.
fn draw_footer(document: &mut Document, texts: &UiTexts, right: f64) {
    document.page_mut().line(MARGIN, 46.0, right, 0.4);
    document
        .page_mut()
        .text(MARGIN, 34.0, 8.0, texts.get("therapie_ledger_print_footer"));
}

/// Shortens text with an ellipsis when it does not fit into `width` points.
fn fit(text: &str, width: f64, size: f64) -> String {
    if text_width(text, size) <= width {
        return text.to_string();
    }
    let mut shortened = String::new();
    for character in text.chars() {
        let mut candidate = shortened.clone();
        candidate.push(character);
        candidate.push('…');
        if text_width(&candidate, size) > width {
            break;
        }
        shortened.push(character);
    }
    shortened.push('…');
    shortened
}
