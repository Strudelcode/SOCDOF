//! Recurring invoice schedules: a stored invoice template that creates draft invoices on a fixed
//! monthly, quarterly or yearly cadence.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::date;
use crate::domain::invoice::{Invoice, InvoiceLine, InvoiceStatus};
use crate::money::Money;

/// Cadence of a recurring invoice schedule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecurringInterval {
    /// Every month.
    Monthly,
    /// Every three months.
    Quarterly,
    /// Every twelve months.
    Yearly,
}

impl RecurringInterval {
    /// Stable storage representation.
    pub fn as_str(self) -> &'static str {
        match self {
            RecurringInterval::Monthly => "monthly",
            RecurringInterval::Quarterly => "quarterly",
            RecurringInterval::Yearly => "yearly",
        }
    }

    /// Parses the storage representation.
    pub fn from_storage(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "monthly" => Some(RecurringInterval::Monthly),
            "quarterly" => Some(RecurringInterval::Quarterly),
            "yearly" => Some(RecurringInterval::Yearly),
            _ => None,
        }
    }

    /// Catalogue key of the interval label.
    pub fn label_key(self) -> &'static str {
        match self {
            RecurringInterval::Monthly => "recurring_interval_monthly",
            RecurringInterval::Quarterly => "recurring_interval_quarterly",
            RecurringInterval::Yearly => "recurring_interval_yearly",
        }
    }

    /// Number of months one period spans.
    pub fn months(self) -> i64 {
        match self {
            RecurringInterval::Monthly => 1,
            RecurringInterval::Quarterly => 3,
            RecurringInterval::Yearly => 12,
        }
    }

    /// All intervals in display order.
    pub fn all() -> [Self; 3] {
        [
            RecurringInterval::Monthly,
            RecurringInterval::Quarterly,
            RecurringInterval::Yearly,
        ]
    }
}

/// A stored recurring invoice schedule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecurringInvoice {
    /// Stable identifier.
    pub id: Uuid,
    /// Display name of the series.
    pub name: String,
    /// Invoice the schedule was copied from, when still known.
    pub template_invoice_id: Option<Uuid>,
    /// Billed contact copied from the template invoice.
    pub contact_id: Uuid,
    /// Currency symbol copied from the template invoice.
    pub currency_symbol: String,
    /// Subject line copied from the template invoice.
    pub subject: Option<String>,
    /// Free text note copied from the template invoice.
    pub note: Option<String>,
    /// Positions copied from the template invoice.
    pub lines: Vec<InvoiceLine>,
    /// Cadence of the series.
    pub interval: RecurringInterval,
    /// Next issue date in milliseconds since the Unix epoch.
    pub next_run_at: i64,
    /// Whether due runs create invoices.
    pub active: bool,
    /// Time of the last run in milliseconds since the Unix epoch.
    pub last_run_at: Option<i64>,
    /// Last invoice created by this schedule.
    pub last_invoice_id: Option<Uuid>,
    /// Number of the last invoice created by this schedule.
    pub last_invoice_number: Option<String>,
    /// Creation time in milliseconds since the Unix epoch.
    pub created_at: i64,
}

impl RecurringInvoice {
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

    /// Validates the schedule before it is stored or used to create an invoice.
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("recurring_name_required".to_string());
        }
        if self.lines.is_empty() {
            return Err("recurring_lines_required".to_string());
        }
        if self.currency_symbol.trim().is_empty() {
            return Err("recurring_currency_required".to_string());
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

    /// Builds a draft invoice for the given issue date and invoice number.
    pub fn invoice_at(&self, number: String, issued_at: i64) -> Invoice {
        const DUE_DAYS: i64 = 14;
        const DAY_MS: i64 = 86_400_000;
        Invoice {
            id: Uuid::new_v4(),
            number,
            contact_id: self.contact_id,
            status: InvoiceStatus::Draft,
            issued_at,
            due_at: issued_at + DUE_DAYS * DAY_MS,
            currency_symbol: self.currency_symbol.clone(),
            note: self.note.clone(),
            subject: self.subject.clone(),
            sdi: Default::default(),
            channel: Default::default(),
            tax_total_override_cents: None,
            lines: self.lines.clone(),
        }
    }

    /// Next issue date one period after `from`, keeping the day of month when possible.
    pub fn advance_from(&self, from: i64) -> i64 {
        add_months_clamped(from, self.interval.months())
    }
}

/// Adds calendar months to a timestamp in UTC and keeps the time of day.
///
/// The day is clamped to the last day of the target month, so 31 January plus one month becomes
/// 28 (or 29) February. This keeps monthly schedules on the same calendar day and never skips into
/// the following month.
pub fn add_months_clamped(ms: i64, months: i64) -> i64 {
    const DAY_MS: i64 = 86_400_000;
    let days = ms.div_euclid(DAY_MS);
    let time = ms.rem_euclid(DAY_MS);
    let (year, month, day) = date::civil_from_millis(days * DAY_MS);
    let zero_based = (year * 12 + (month as i64 - 1)) + months;
    let target_year = zero_based.div_euclid(12);
    let target_month = (zero_based.rem_euclid(12) + 1) as u32;
    let target_day = day.min(days_in_month(target_year, target_month));
    date::days_from_civil(target_year, target_month, target_day) * DAY_MS + time
}

/// Number of days in a Gregorian month.
fn days_in_month(year: i64, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 30,
    }
}

fn is_leap_year(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_calendar_months_and_clamps_month_end() {
        let jan31 = date::days_from_civil(2026, 1, 31) * 86_400_000;
        assert_eq!(
            date::civil_from_millis(add_months_clamped(jan31, 1)),
            (2026, 2, 28)
        );
        let leap = date::days_from_civil(2024, 1, 31) * 86_400_000;
        assert_eq!(
            date::civil_from_millis(add_months_clamped(leap, 1)),
            (2024, 2, 29)
        );
        let dec31 = date::days_from_civil(2026, 12, 31) * 86_400_000;
        assert_eq!(
            date::civil_from_millis(add_months_clamped(dec31, 3)),
            (2027, 3, 31)
        );
    }

    #[test]
    fn builds_a_draft_invoice_from_the_schedule() {
        let schedule = RecurringInvoice {
            id: Uuid::new_v4(),
            name: "Wartung".to_string(),
            template_invoice_id: None,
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
            last_invoice_id: None,
            last_invoice_number: None,
            created_at: 0,
        };
        let invoice = schedule.invoice_at("INV/2026/0001".to_string(), 0);
        assert_eq!(invoice.number, "INV/2026/0001");
        assert_eq!(invoice.status, InvoiceStatus::Draft);
        assert_eq!(invoice.due_at, 14 * 86_400_000);
        assert_eq!(invoice.total_gross(), Money::from_cents(11_900));
        assert!(invoice.validate().is_ok());
    }
}
