//! Recurring offer schedules: a stored offer template that creates draft offers on a fixed
//! monthly, quarterly or yearly cadence.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::invoice::InvoiceLine;
use crate::domain::offer::{Offer, OfferStatus};
use crate::domain::recurring_invoice::add_months_clamped;
use crate::money::Money;

pub use crate::domain::recurring_invoice::RecurringInterval;

/// A stored recurring offer schedule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecurringOffer {
    /// Stable identifier.
    pub id: Uuid,
    /// Display name of the series.
    pub name: String,
    /// Offer the schedule was copied from, when still known.
    pub template_offer_id: Option<Uuid>,
    /// Offered contact copied from the template offer.
    pub contact_id: Uuid,
    /// Currency symbol copied from the template offer.
    pub currency_symbol: String,
    /// Subject line copied from the template offer.
    pub subject: Option<String>,
    /// Free text note copied from the template offer.
    pub note: Option<String>,
    /// Positions copied from the template offer.
    pub lines: Vec<InvoiceLine>,
    /// Cadence of the series.
    pub interval: RecurringInterval,
    /// Next issue date in milliseconds since the Unix epoch.
    pub next_run_at: i64,
    /// Whether due runs create offers.
    pub active: bool,
    /// Time of the last run in milliseconds since the Unix epoch.
    pub last_run_at: Option<i64>,
    /// Last offer created by this schedule.
    pub last_offer_id: Option<Uuid>,
    /// Number of the last offer created by this schedule.
    pub last_offer_number: Option<String>,
    /// Creation time in milliseconds since the Unix epoch.
    pub created_at: i64,
}

impl RecurringOffer {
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

    /// Validates the schedule before it is stored or used to create an offer.
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("recurring_offer_name_required".to_string());
        }
        if self.lines.is_empty() {
            return Err("recurring_offer_lines_required".to_string());
        }
        if self.currency_symbol.trim().is_empty() {
            return Err("recurring_offer_currency_required".to_string());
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

    /// Builds a draft offer for the given issue date and offer number. The offer is valid for 30
    /// days, like a new offer from the editor.
    pub fn offer_at(&self, number: String, issued_at: i64) -> Offer {
        const VALID_DAYS: i64 = 30;
        const DAY_MS: i64 = 86_400_000;
        Offer {
            id: Uuid::new_v4(),
            number,
            contact_id: self.contact_id,
            status: OfferStatus::Draft,
            issued_at,
            valid_until: issued_at + VALID_DAYS * DAY_MS,
            currency_symbol: self.currency_symbol.clone(),
            subject: self.subject.clone(),
            note: self.note.clone(),
            converted_invoice_id: None,
            converted_invoice_number: None,
            lines: self.lines.clone(),
        }
    }

    /// Next issue date one period after `from`, keeping the day of month when possible.
    pub fn advance_from(&self, from: i64) -> i64 {
        add_months_clamped(from, self.interval.months())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_draft_offer_from_the_schedule() {
        let schedule = RecurringOffer {
            id: Uuid::new_v4(),
            name: "Wartung".to_string(),
            template_offer_id: None,
            contact_id: Uuid::new_v4(),
            currency_symbol: "€".to_string(),
            subject: Some("Wartung".to_string()),
            note: None,
            lines: vec![InvoiceLine {
                description: "Wartung".to_string(),
                quantity_milli: 1_000,
                unit_price: Money::from_cents(10_000),
                tax_rate_bp: 1900,
                discount_bp: 0,
                product_id: None,
            }],
            interval: RecurringInterval::Monthly,
            next_run_at: 0,
            active: true,
            last_run_at: None,
            last_offer_id: None,
            last_offer_number: None,
            created_at: 0,
        };
        let offer = schedule.offer_at("ANG/2026/0001".to_string(), 0);
        assert_eq!(offer.number, "ANG/2026/0001");
        assert_eq!(offer.status, OfferStatus::Draft);
        assert_eq!(offer.valid_until, 30 * 86_400_000);
        assert_eq!(offer.total_gross(), Money::from_cents(11_900));
        assert!(offer.validate().is_ok());
    }
}
