//! Printable calendar sheet: the visible range with its appointments and invoice due dates.
//!
//! Ported from the print button of `SOCDOF - TS/src/components/apps/CalendarModule.tsx`: the
//! reference prints the calendar page with `window.print()`. Rust draws the same content as a
//! preview and writes it to a DIN A4 PDF, like the purchase sheet of the purchases module.

use socdof_core::pdf::writer::Document;

use crate::appointments::{entry_date, entry_time, status_key, CalendarEntry};
use crate::i18n::UiTexts;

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

/// Writes the visible calendar entries as a printable DIN A4 sheet.
pub fn print_pdf(texts: &UiTexts, title: &str, range: &str, entries: &[CalendarEntry]) -> Vec<u8> {
    let right = A4_WIDTH - MARGIN;
    let mut document = Document::new(title);
    let mut y = TOP;

    document.page_mut().text_bold(MARGIN, y, 15.0, title);
    y -= 15.0;
    document.page_mut().text(MARGIN, y, 9.0, range);
    y -= 8.0;
    document.page_mut().line(MARGIN, y, right, 0.5);
    y -= 16.0;

    if entries.is_empty() {
        document
            .page_mut()
            .text(MARGIN, y, 9.0, texts.get("appointments_print_empty"));
        return document.to_bytes();
    }

    for entry in entries {
        if y - 34.0 < BOTTOM {
            document.new_page();
            y = TOP;
        }
        let date = entry_date(entry);
        let time = entry_time(entry, texts);
        document
            .page_mut()
            .text_bold(MARGIN, y, 8.5, &format!("{date} · {time}"));
        document.page_mut().text_right(
            right,
            y,
            8.0,
            &format!(
                "{} · {}",
                texts.get(entry.category.label_key()),
                texts.get(status_key(entry.status))
            ),
        );
        y -= 12.0;
        document.page_mut().text_bold(MARGIN, y, 10.0, &entry.title);
        y -= 11.0;
        if let Some(location) = entry
            .location
            .as_deref()
            .filter(|value| !value.trim().is_empty())
        {
            document.page_mut().text(MARGIN, y, 8.0, location);
            y -= 10.0;
        }
        if let Some(notes) = entry
            .notes
            .as_deref()
            .filter(|value| !value.trim().is_empty())
        {
            document.page_mut().text(MARGIN, y, 8.0, notes);
            y -= 10.0;
        }
        y -= 4.0;
        document.page_mut().line(MARGIN, y, right, 0.25);
        y -= 14.0;
    }
    document.to_bytes()
}
