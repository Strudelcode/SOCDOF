//! Invoices with positions, totals and status.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::money::Money;

/// Lifecycle state of an invoice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InvoiceStatus {
    /// Still being edited.
    Draft,
    /// Sent to the customer.
    Sent,
    /// Paid in full.
    Paid,
    /// Past the due date without payment.
    Overdue,
    /// Cancelled, kept for the records.
    Cancelled,
}

impl InvoiceStatus {
    /// Stable storage representation.
    pub fn as_str(self) -> &'static str {
        match self {
            InvoiceStatus::Draft => "draft",
            InvoiceStatus::Sent => "sent",
            InvoiceStatus::Paid => "paid",
            InvoiceStatus::Overdue => "overdue",
            InvoiceStatus::Cancelled => "cancelled",
        }
    }

    /// Parses the storage representation.
    pub fn from_storage(value: &str) -> Option<Self> {
        match value {
            "draft" => Some(InvoiceStatus::Draft),
            "sent" => Some(InvoiceStatus::Sent),
            "paid" => Some(InvoiceStatus::Paid),
            "overdue" => Some(InvoiceStatus::Overdue),
            "cancelled" => Some(InvoiceStatus::Cancelled),
            _ => None,
        }
    }
}

/// One position of an invoice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoiceLine {
    /// Description shown on the printed invoice.
    pub description: String,
    /// Quantity in thousandths (`1000` = one unit).
    pub quantity_milli: i64,
    /// Net unit price.
    pub unit_price: Money,
    /// Tax rate in basis points (`1900` = 19 %).
    pub tax_rate_bp: i64,
    /// Position discount in basis points (`1000` = 10 %), applied before tax.
    #[serde(default)]
    pub discount_bp: i64,
    /// Catalogue product this position sells, when it came from the product list.
    ///
    /// The reference links a position to `product_id`; the link feeds `An Kunden vergeben` and the
    /// stock booking of a released invoice. A free-text position has no link.
    #[serde(default)]
    pub product_id: Option<Uuid>,
}

/// Sales channel an invoice came through.
///
/// The reference distinguishes a direct sale from a marketplace order; the channel is printed on the
/// document and travels with the invoice, it does not change the totals.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InvoiceChannel {
    /// Sold directly by the company.
    #[default]
    Own,
    /// Amazon marketplace order.
    Amazon,
    /// eBay marketplace order.
    Ebay,
    /// Company web shop.
    Shop,
}

impl InvoiceChannel {
    /// Stable storage representation.
    pub fn as_str(self) -> &'static str {
        match self {
            InvoiceChannel::Own => "own",
            InvoiceChannel::Amazon => "amazon",
            InvoiceChannel::Ebay => "ebay",
            InvoiceChannel::Shop => "shop",
        }
    }

    /// Parses the storage representation; an unknown value falls back to a direct sale.
    pub fn from_storage(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "amazon" => InvoiceChannel::Amazon,
            "ebay" => InvoiceChannel::Ebay,
            "shop" => InvoiceChannel::Shop,
            _ => InvoiceChannel::Own,
        }
    }

    /// Catalogue key of the channel label.
    pub fn label_key(self) -> &'static str {
        match self {
            InvoiceChannel::Own => "invoices_channel_own",
            InvoiceChannel::Amazon => "invoices_channel_amazon",
            InvoiceChannel::Ebay => "invoices_channel_ebay",
            InvoiceChannel::Shop => "invoices_channel_shop",
        }
    }

    /// All channels in display order.
    pub fn all() -> [Self; 4] {
        [
            InvoiceChannel::Own,
            InvoiceChannel::Amazon,
            InvoiceChannel::Ebay,
            InvoiceChannel::Shop,
        ]
    }
}

/// Italian e-invoicing block of an invoice (FatturaPA / SdI).
///
/// The reference keeps the transfer format, the recipient code, the certified e-mail, the tender and
/// project codes and the stamp duty on the invoice itself, so the Rust model carries them too.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvoiceSdi {
    /// Transfer format, `FPR12` (private) or `FPA12` (public administration).
    pub format: String,
    /// Codice Destinatario, seven characters (six for `FPA12`).
    pub recipient_code: String,
    /// Certified e-mail used when no recipient code is given.
    pub pec: String,
    /// Codice Identificativo Gara.
    pub cig: String,
    /// Codice Unico di Progetto.
    pub cup: String,
    /// Imposta di bollo (2,00 € stamp duty).
    pub bollo_virtuale: bool,
}

impl Default for InvoiceSdi {
    fn default() -> Self {
        Self {
            format: "FPR12".to_string(),
            recipient_code: String::new(),
            pec: String::new(),
            cig: String::new(),
            cup: String::new(),
            bollo_virtuale: false,
        }
    }
}

impl InvoiceLine {
    /// Net amount of this position, after its discount and before tax.
    pub fn net(&self) -> Money {
        let gross = self.unit_price.cents() * self.quantity_milli / 1_000;
        Money::from_cents(gross * (10_000 - self.discount_bp) / 10_000)
    }

    /// Tax amount of this position.
    pub fn tax(&self) -> Money {
        self.net().tax(self.tax_rate_bp)
    }

    /// Gross amount of this position.
    pub fn gross(&self) -> Money {
        self.net() + self.tax()
    }
}

/// A customer invoice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invoice {
    /// Stable identifier.
    pub id: Uuid,
    /// Human readable invoice number, unique per company.
    pub number: String,
    /// Billed contact.
    pub contact_id: Uuid,
    /// Current lifecycle state.
    pub status: InvoiceStatus,
    /// Issue date in milliseconds since the Unix epoch.
    pub issued_at: i64,
    /// Due date in milliseconds since the Unix epoch.
    pub due_at: i64,
    /// Currency symbol used for printing (`€`, `$`, ...).
    pub currency_symbol: String,
    /// Free text note printed above the totals.
    pub note: Option<String>,
    /// Subject line printed on the document and the letterhead.
    #[serde(default)]
    pub subject: Option<String>,
    /// Italian e-invoicing block (FatturaPA / SdI).
    #[serde(default)]
    pub sdi: InvoiceSdi,
    /// Sales channel the invoice came through (own shop, marketplace, ...).
    #[serde(default)]
    pub channel: InvoiceChannel,
    /// Optional stored VAT override for legacy POS/restaurant checkouts.
    #[serde(default)]
    pub tax_total_override_cents: Option<i64>,
    /// Positions of the invoice.
    pub lines: Vec<InvoiceLine>,
}

impl Invoice {
    /// Sum of all net position amounts.
    pub fn total_net(&self) -> Money {
        self.lines.iter().map(InvoiceLine::net).sum()
    }

    /// Sum of the tax amounts of all positions.
    pub fn total_tax(&self) -> Money {
        self.tax_total_override_cents
            .map(Money::from_cents)
            .unwrap_or_else(|| self.lines.iter().map(InvoiceLine::tax).sum())
    }

    /// Net plus tax.
    pub fn total_gross(&self) -> Money {
        self.total_net() + self.total_tax()
    }

    /// Validates the invoice before it is stored.
    pub fn validate(&self) -> Result<(), String> {
        if self.number.trim().is_empty() {
            return Err("number_required".to_string());
        }
        if self.lines.is_empty() {
            return Err("lines_required".to_string());
        }
        if self
            .tax_total_override_cents
            .is_some_and(|amount| amount < 0)
        {
            return Err("tax_total_override_negative".to_string());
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
        if self.sdi.recipient_code.len() > 7 {
            return Err("sdi_recipient_code_invalid".to_string());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_invoice() -> Invoice {
        Invoice {
            id: Uuid::new_v4(),
            number: "2026-0001".to_string(),
            contact_id: Uuid::new_v4(),
            status: InvoiceStatus::Draft,
            issued_at: 0,
            due_at: 0,
            currency_symbol: "€".to_string(),
            note: None,
            tax_total_override_cents: None,
            subject: None,
            sdi: Default::default(),
            channel: Default::default(),
            lines: vec![
                InvoiceLine {
                    description: "Beratung".to_string(),
                    quantity_milli: 2_500,
                    unit_price: Money::from_cents(8_000),
                    tax_rate_bp: 1900,
                    discount_bp: 0,
                    product_id: None,
                },
                InvoiceLine {
                    description: "Material".to_string(),
                    quantity_milli: 1_000,
                    unit_price: Money::from_cents(1_250),
                    tax_rate_bp: 700,
                    discount_bp: 0,
                    product_id: None,
                },
            ],
        }
    }

    #[test]
    fn stored_tax_override_preserves_legacy_pos_totals() {
        let mut invoice = sample_invoice();
        invoice.tax_total_override_cents = Some(3_889);
        assert_eq!(invoice.total_tax(), Money::from_cents(3_889));
        assert_eq!(invoice.total_gross(), Money::from_cents(25_139));
    }

    #[test]
    fn computes_line_and_invoice_totals() {
        let invoice = sample_invoice();
        assert_eq!(invoice.lines[0].net(), Money::from_cents(20_000));
        assert_eq!(invoice.lines[0].tax(), Money::from_cents(3_800));
        assert_eq!(invoice.lines[1].net(), Money::from_cents(1_250));
        assert_eq!(invoice.lines[1].tax(), Money::from_cents(88));
        assert_eq!(invoice.total_net(), Money::from_cents(21_250));
        assert_eq!(invoice.total_tax(), Money::from_cents(3_888));
        assert_eq!(invoice.total_gross(), Money::from_cents(25_138));
    }

    #[test]
    fn rejects_invalid_invoices() {
        let mut invoice = sample_invoice();
        invoice.number = " ".to_string();
        assert_eq!(invoice.validate(), Err("number_required".to_string()));

        invoice.number = "2026-0002".to_string();
        invoice.lines.clear();
        assert_eq!(invoice.validate(), Err("lines_required".to_string()));

        let mut invoice = sample_invoice();
        invoice.lines[0].quantity_milli = 0;
        assert_eq!(invoice.validate(), Err("line_quantity_invalid".to_string()));
    }

    #[test]
    fn roundtrips_status_and_kind_strings() {
        for status in [
            InvoiceStatus::Draft,
            InvoiceStatus::Sent,
            InvoiceStatus::Paid,
            InvoiceStatus::Overdue,
            InvoiceStatus::Cancelled,
        ] {
            assert_eq!(InvoiceStatus::from_storage(status.as_str()), Some(status));
        }
    }
}
