//! Offers (Angebote) with positions and their conversion into invoices.
//!
//! An offer is a draft document with its own number series (`ANG/YYYY/NNNN`). Converting it creates
//! a new invoice in the invoice number series (`INV/YYYY/NNNN`) and marks the offer as converted,
//! so the same offer can never produce two invoices. The rules live here; persistence and the
//! atomic conversion are in `store::offers`.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::invoice::{Invoice, InvoiceChannel, InvoiceLine, InvoiceSdi, InvoiceStatus};
use crate::money::Money;

/// Lifecycle state of an offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OfferStatus {
    /// Still being edited.
    Draft,
    /// Converted into an invoice; the invoice number is stored on the offer.
    Converted,
}

impl OfferStatus {
    /// Stable storage representation.
    pub fn as_str(self) -> &'static str {
        match self {
            OfferStatus::Draft => "draft",
            OfferStatus::Converted => "converted",
        }
    }

    /// Parses the storage representation.
    pub fn from_storage(value: &str) -> Option<Self> {
        match value {
            "draft" => Some(OfferStatus::Draft),
            "converted" => Some(OfferStatus::Converted),
            _ => None,
        }
    }
}

/// A customer offer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer {
    /// Stable identifier.
    pub id: Uuid,
    /// Human readable offer number, unique per company (`ANG/YYYY/NNNN`).
    pub number: String,
    /// Offered contact; the recipient snapshot freezes its details at save time.
    pub contact_id: Uuid,
    /// Current lifecycle state.
    pub status: OfferStatus,
    /// Offer date in milliseconds since the Unix epoch.
    pub issued_at: i64,
    /// Last day the offer is valid, in milliseconds since the Unix epoch.
    pub valid_until: i64,
    /// Currency symbol used for printing (`€`, `$`, ...).
    pub currency_symbol: String,
    /// Subject line printed on the document.
    #[serde(default)]
    pub subject: Option<String>,
    /// Free text note printed above the totals.
    #[serde(default)]
    pub note: Option<String>,
    /// Invoice created from this offer, when converted.
    #[serde(default)]
    pub converted_invoice_id: Option<Uuid>,
    /// Number of the invoice created from this offer, shown as reference.
    #[serde(default)]
    pub converted_invoice_number: Option<String>,
    /// Positions of the offer.
    #[serde(default)]
    pub lines: Vec<InvoiceLine>,
}

impl Offer {
    /// Sum of all net position amounts.
    pub fn total_net(&self) -> Money {
        self.lines.iter().map(InvoiceLine::net).sum()
    }

    /// Sum of the tax amounts of all positions.
    pub fn total_tax(&self) -> Money {
        self.lines.iter().map(InvoiceLine::tax).sum()
    }

    /// Net plus tax.
    pub fn total_gross(&self) -> Money {
        self.total_net() + self.total_tax()
    }

    /// Validates the offer before it is stored. A draft without positions is allowed; the
    /// conversion checks that separately.
    pub fn validate(&self) -> Result<(), String> {
        if self.number.trim().is_empty() {
            return Err("number_required".to_string());
        }
        for line in &self.lines {
            if line.description.trim().is_empty() {
                return Err("line_description_required".to_string());
            }
            if line.quantity_milli <= 0 {
                return Err("line_quantity_invalid".to_string());
            }
            if line.unit_price.cents() < 0 {
                return Err("line_price_negative".to_string());
            }
            if !(0..=10_000).contains(&line.tax_rate_bp) {
                return Err("line_tax_rate_out_of_range".to_string());
            }
            if !(0..=10_000).contains(&line.discount_bp) {
                return Err("line_discount_out_of_range".to_string());
            }
        }
        Ok(())
    }

    /// Checks whether the offer can be converted into an invoice.
    ///
    /// Rejects an already converted offer and an offer without positions, so neither a second
    /// conversion nor an empty invoice can be created.
    pub fn validate_conversion(&self) -> Result<(), String> {
        if self.status == OfferStatus::Converted {
            return Err("offer_already_converted".to_string());
        }
        if self.lines.is_empty() {
            return Err("offer_lines_required".to_string());
        }
        self.validate()
    }

    /// Builds the invoice that the conversion stores.
    ///
    /// Positions, quantities, prices, taxes, discounts, subject and note are copied. The caller
    /// supplies the next number of the invoice series and the current time.
    pub fn converted_invoice(&self, number: String, now: i64, due_days: i64) -> Invoice {
        const DAY_MS: i64 = 24 * 60 * 60 * 1_000;
        Invoice {
            id: Uuid::new_v4(),
            number,
            contact_id: self.contact_id,
            status: InvoiceStatus::Draft,
            issued_at: now,
            due_at: now + due_days * DAY_MS,
            currency_symbol: self.currency_symbol.clone(),
            note: self.note.clone(),
            subject: self.subject.clone(),
            sdi: InvoiceSdi::default(),
            channel: InvoiceChannel::Own,
            tax_total_override_cents: None,
            lines: self.lines.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(description: &str, quantity_milli: i64, cents: i64) -> InvoiceLine {
        InvoiceLine {
            description: description.to_string(),
            quantity_milli,
            unit_price: Money::from_cents(cents),
            tax_rate_bp: 1900,
            discount_bp: 0,
            product_id: None,
        }
    }

    fn sample_offer() -> Offer {
        Offer {
            id: Uuid::new_v4(),
            number: "ANG/2026/0001".to_string(),
            contact_id: Uuid::new_v4(),
            status: OfferStatus::Draft,
            issued_at: 1_000,
            valid_until: 2_000,
            currency_symbol: "€".to_string(),
            subject: Some("Beratungspaket".to_string()),
            note: Some("Gültig 30 Tage".to_string()),
            converted_invoice_id: None,
            converted_invoice_number: None,
            lines: vec![line("Beratung", 2_000, 10_000)],
        }
    }

    #[test]
    fn converted_invoice_copies_lines_texts_and_currency() {
        let offer = sample_offer();
        let invoice = offer.converted_invoice("INV/2026/0007".to_string(), 5_000, 14);
        assert_eq!(invoice.number, "INV/2026/0007");
        assert_eq!(invoice.contact_id, offer.contact_id);
        assert_eq!(invoice.status, InvoiceStatus::Draft);
        assert_eq!(invoice.issued_at, 5_000);
        assert_eq!(invoice.due_at, 5_000 + 14 * 24 * 60 * 60 * 1_000);
        assert_eq!(invoice.subject, offer.subject);
        assert_eq!(invoice.note, offer.note);
        assert_eq!(invoice.lines, offer.lines);
        assert_eq!(invoice.total_gross(), offer.total_gross());
        assert_eq!(invoice.currency_symbol, "€");
    }

    #[test]
    fn conversion_rejects_empty_and_already_converted_offers() {
        let mut offer = sample_offer();
        assert!(offer.validate_conversion().is_ok());

        offer.lines.clear();
        assert_eq!(
            offer.validate_conversion(),
            Err("offer_lines_required".to_string())
        );

        let mut offer = sample_offer();
        offer.status = OfferStatus::Converted;
        assert_eq!(
            offer.validate_conversion(),
            Err("offer_already_converted".to_string())
        );
    }

    #[test]
    fn roundtrips_status_strings_and_validates_lines() {
        for status in [OfferStatus::Draft, OfferStatus::Converted] {
            assert_eq!(OfferStatus::from_storage(status.as_str()), Some(status));
        }

        let mut offer = sample_offer();
        offer.number = " ".to_string();
        assert_eq!(offer.validate(), Err("number_required".to_string()));

        let mut offer = sample_offer();
        offer.lines[0].quantity_milli = 0;
        assert_eq!(offer.validate(), Err("line_quantity_invalid".to_string()));

        let offer = Offer {
            lines: Vec::new(),
            ..sample_offer()
        };
        assert!(offer.validate().is_ok());
    }
}
