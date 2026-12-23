//! Printable offer sheet: draws the offer as a DIN A4 PDF.
//!
//! The preview dialog in the invoices screen shows the same values: number (`ANG/...`), dates,
//! validity, the frozen recipient snapshot, positions, totals and note. The browser download and
//! the desktop file both go through [`crate::file_save::save_document`], like the quick billing
//! print dialogs.

use socdof_core::date;
use socdof_core::domain::contact::Contact;
use socdof_core::domain::offer::Offer;
use socdof_core::domain::settings::CompanyProfile;
use socdof_core::money::Money;
use socdof_core::pdf::writer::Document;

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

/// Writes the printable offer sheet of one offer.
pub fn offer_pdf(
    texts: &UiTexts,
    company: &CompanyProfile,
    offer: &Offer,
    recipient: &Contact,
) -> Vec<u8> {
    let title = format!("{} {}", texts.get("offers_document_title"), offer.number);
    let right = A4_WIDTH - MARGIN;
    let mut cursor = Cursor::new(&title);
    cursor.room(150.0);
    cursor.text_bold(MARGIN, cursor.y, 15.0, &company.name);
    cursor.y -= 14.0;
    let address = company_address(company);
    if !address.is_empty() {
        cursor.text(MARGIN, cursor.y, 8.5, &address);
        cursor.y -= 11.0;
    }
    cursor.y -= 8.0;
    cursor.text(MARGIN, cursor.y, 9.0, texts.get("offers_recipient"));
    cursor.y -= 12.0;
    for (index, line) in recipient_lines(recipient).iter().enumerate() {
        if index == 0 {
            cursor.text_bold(MARGIN, cursor.y, 10.0, line);
        } else {
            cursor.text(MARGIN, cursor.y, 9.0, line);
        }
        cursor.y -= 11.0;
    }
    cursor.y -= 8.0;
    cursor.text_right_bold(
        right,
        cursor.y + 26.0,
        16.0,
        texts.get("offers_document_title"),
    );
    cursor.text_right_bold(right, cursor.y + 12.0, 10.0, &offer.number);
    cursor.text_right(
        right,
        cursor.y,
        8.5,
        &format!(
            "{}: {}",
            texts.get("offers_date_label"),
            format_date(offer.issued_at)
        ),
    );
    cursor.y -= 11.0;
    cursor.text_right(
        right,
        cursor.y,
        8.5,
        &format!(
            "{}: {}",
            texts.get("offers_valid_until"),
            format_date(offer.valid_until)
        ),
    );
    if offer.status == socdof_core::domain::offer::OfferStatus::Converted {
        if let Some(number) = &offer.converted_invoice_number {
            cursor.y -= 11.0;
            cursor.text_right(
                right,
                cursor.y,
                8.5,
                &format!("{} {number}", texts.get("offers_invoice_ref")),
            );
        }
    }
    cursor.y -= 12.0;
    if let Some(subject) = offer
        .subject
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        cursor.room(24.0);
        cursor.text_bold(MARGIN, cursor.y, 11.0, subject.trim());
        cursor.y -= 14.0;
    }
    cursor.rule();

    // Column headers.
    cursor.room(18.0);
    cursor.text_bold(
        MARGIN,
        cursor.y,
        8.0,
        texts.get("invoices_line_description"),
    );
    cursor.text_right_bold(310.0, cursor.y, 8.0, texts.get("invoices_line_quantity"));
    cursor.text_right_bold(385.0, cursor.y, 8.0, texts.get("invoices_line_price"));
    cursor.text_right_bold(450.0, cursor.y, 8.0, texts.get("invoices_line_tax"));
    cursor.text_right_bold(right, cursor.y, 8.0, texts.get("invoices_col_total"));
    cursor.y -= 7.0;
    cursor.line(MARGIN, cursor.y, right, 0.4);
    cursor.y -= 10.0;

    for line in &offer.lines {
        cursor.room(16.0);
        cursor.text_bold(MARGIN, cursor.y, 9.0, line.description.trim());
        cursor.text_right(310.0, cursor.y, 9.0, &milli_text(line.quantity_milli));
        cursor.text_right(
            385.0,
            cursor.y,
            9.0,
            &money(&offer.currency_symbol, line.unit_price),
        );
        cursor.text_right(450.0, cursor.y, 9.0, &percent_text(line.tax_rate_bp));
        cursor.text_right_bold(
            right,
            cursor.y,
            9.0,
            &money(&offer.currency_symbol, line.gross()),
        );
        cursor.y -= 13.0;
    }
    cursor.rule();

    for (key, amount) in [
        ("invoices_total_net", offer.total_net()),
        ("invoices_total_tax", offer.total_tax()),
    ] {
        cursor.room(14.0);
        cursor.text(MARGIN, cursor.y, 9.0, texts.get(key));
        cursor.text_right(right, cursor.y, 9.0, &money(&offer.currency_symbol, amount));
        cursor.y -= 12.0;
    }
    cursor.room(18.0);
    cursor.text_bold(MARGIN, cursor.y, 11.0, texts.get("invoices_total_gross"));
    cursor.text_right_bold(
        right,
        cursor.y,
        11.0,
        &money(&offer.currency_symbol, offer.total_gross()),
    );
    cursor.y -= 16.0;

    if let Some(note) = offer
        .note
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        cursor.rule();
        for line in note.trim().lines() {
            cursor.room(12.0);
            cursor.text(MARGIN, cursor.y, 8.5, line);
            cursor.y -= 11.0;
        }
    }
    cursor.document.to_bytes()
}

/// Formats a contact line block, frozen snapshot included.
pub fn recipient_lines(recipient: &Contact) -> Vec<String> {
    let mut lines = vec![recipient.display_name()];
    if let Some(street) = recipient
        .street
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        lines.push(street.trim().to_string());
    }
    let city_line = [recipient.zip.as_deref(), recipient.city.as_deref()]
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if !city_line.is_empty() {
        lines.push(city_line);
    }
    if let Some(country) = recipient
        .country
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        lines.push(country.trim().to_string());
    }
    lines
}

/// Address lines of the company profile.
fn company_address(company: &CompanyProfile) -> String {
    [company.street.as_str(), company.zip_city.as_str()]
        .into_iter()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

fn format_date(ms: i64) -> String {
    let (year, month, day) = date::civil_from_millis(ms);
    format!("{day:02}.{month:02}.{year}")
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

fn percent_text(basis_points: i64) -> String {
    let percent = basis_points as f64 / 100.0;
    if basis_points % 100 == 0 {
        format!("{} %", basis_points / 100)
    } else {
        format!("{percent:.2} %").replace('.', ",")
    }
}

fn money(symbol: &str, amount: Money) -> String {
    amount.format_localized(symbol)
}

/// Cursor over the pages of the printable sheet.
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

    fn room(&mut self, needed: f64) {
        if self.y - needed < BOTTOM {
            self.document.new_page();
            self.y = TOP;
        }
    }

    fn rule(&mut self) {
        self.y -= 6.0;
        self.line(MARGIN, self.y, A4_WIDTH - MARGIN, 0.5);
        self.y -= 10.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use socdof_core::domain::contact::{Contact, ContactKind};
    use socdof_core::domain::invoice::InvoiceLine;
    use socdof_core::domain::offer::{Offer, OfferStatus};
    use uuid::Uuid;

    fn sample_offer() -> Offer {
        Offer {
            id: Uuid::new_v4(),
            number: "ANG/2026/0001".to_string(),
            contact_id: Uuid::nil(),
            status: OfferStatus::Draft,
            issued_at: 1_760_000_000_000,
            valid_until: 1_762_000_000_000,
            currency_symbol: "€".to_string(),
            subject: Some("Beratungspaket".to_string()),
            note: Some("Gültig 30 Tage".to_string()),
            converted_invoice_id: None,
            converted_invoice_number: None,
            lines: vec![InvoiceLine {
                description: "Beratungspaket Q1".to_string(),
                quantity_milli: 2_000,
                unit_price: Money::from_cents(15_000),
                tax_rate_bp: 1900,
                discount_bp: 0,
                product_id: None,
            }],
        }
    }

    fn sample_recipient() -> Contact {
        Contact {
            id: Uuid::nil(),
            kind: ContactKind::Company,
            name: Some("Einkauf Nordlicht".to_string()),
            company_name: Some("Nordlicht Handels GmbH".to_string()),
            street: Some("Hafenweg 4".to_string()),
            zip: Some("20457".to_string()),
            city: Some("Hamburg".to_string()),
            ..Contact::new(ContactKind::Company, 0)
        }
    }

    #[test]
    fn offer_pdf_contains_number_validity_recipient_and_positions() {
        let texts =
            UiTexts::embedded(socdof_core::domain::settings::Language::De).expect("catalogue");
        let company = CompanyProfile {
            name: "Strudelcode".to_string(),
            street: "Musterstr. 1".to_string(),
            zip_city: "20095 Hamburg".to_string(),
            ..CompanyProfile::default()
        };
        let offer = sample_offer();
        let recipient = sample_recipient();
        let bytes = offer_pdf(&texts, &company, &offer, &recipient);
        assert!(bytes.starts_with(b"%PDF-1.4"));
        let body = String::from_utf8_lossy(&bytes);
        assert!(body.contains("ANG/2026/0001"), "offer number is printed");
        assert!(body.contains("Beratungspaket"), "subject is printed");
        assert!(
            body.contains("Einkauf Nordlicht"),
            "frozen recipient is printed"
        );
        assert!(body.contains("Hafenweg 4"), "recipient address is printed");
        assert!(body.contains("09.10.2025"), "offer date is printed");
        assert!(body.contains("01.11.2025"), "validity date is printed");
        assert!(body.contains("Beratungspaket Q1"), "position is printed");
    }
}
