//! Recurring purchase order schedules: a stored supplier order template that creates draft
//! purchase orders on a fixed monthly, quarterly or yearly cadence.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::purchase::{PurchaseOrder, PurchaseOrderLine, PurchaseOrderStatus};
use crate::domain::recurring_invoice::{add_months_clamped, RecurringInterval};
use crate::money::Money;

/// A stored recurring purchase order schedule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecurringPurchase {
    /// Stable identifier.
    pub id: Uuid,
    /// Display name of the series.
    pub name: String,
    /// Order the schedule was copied from, when still known.
    pub template_order_id: Option<Uuid>,
    /// Supplier copied from the template order.
    pub vendor_id: Uuid,
    /// Currency symbol copied from the template order.
    pub currency_symbol: String,
    /// Free text note copied from the template order.
    pub note: Option<String>,
    /// Positions copied from the template order.
    pub lines: Vec<PurchaseOrderLine>,
    /// Cadence of the series.
    pub interval: RecurringInterval,
    /// Next order date in milliseconds since the Unix epoch.
    pub next_run_at: i64,
    /// Whether due runs create orders.
    pub active: bool,
    /// Time of the last run in milliseconds since the Unix epoch.
    pub last_run_at: Option<i64>,
    /// Last order created by this schedule.
    pub last_order_id: Option<Uuid>,
    /// Number of the last order created by this schedule.
    pub last_order_number: Option<String>,
    /// Creation time in milliseconds since the Unix epoch.
    pub created_at: i64,
}

impl RecurringPurchase {
    /// Sum of all net position amounts.
    pub fn total_net(&self) -> Money {
        self.lines.iter().map(PurchaseOrderLine::net).sum()
    }

    /// Sum of the tax amounts of all positions.
    pub fn total_tax(&self) -> Money {
        self.lines.iter().map(PurchaseOrderLine::tax).sum()
    }

    /// Net plus tax.
    pub fn total_gross(&self) -> Money {
        self.total_net() + self.total_tax()
    }

    /// Validates the schedule before it is stored or used to create an order.
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("recurring_purchase_name_required".to_string());
        }
        if self.lines.is_empty() {
            return Err("recurring_purchase_lines_required".to_string());
        }
        if self.currency_symbol.trim().is_empty() {
            return Err("recurring_purchase_currency_required".to_string());
        }
        for line in &self.lines {
            if line.description.trim().is_empty() {
                return Err("line_description_required".to_string());
            }
            if line.quantity_milli <= 0 {
                return Err("line_quantity_invalid".to_string());
            }
            if line.unit_cost.cents() < 0 {
                return Err("line_price_negative".to_string());
            }
            if !(0..=10_000).contains(&line.tax_rate_bp) {
                return Err("line_tax_rate_out_of_range".to_string());
            }
        }
        Ok(())
    }

    /// Builds a draft purchase order for the given order date and order number.
    pub fn order_at(&self, number: String, ordered_at: i64) -> PurchaseOrder {
        const DELIVERY_DAYS: i64 = 7;
        const DAY_MS: i64 = 86_400_000;
        PurchaseOrder {
            id: Uuid::new_v4(),
            number,
            vendor_id: self.vendor_id,
            status: PurchaseOrderStatus::Draft,
            order_date: ordered_at,
            expected_at: Some(ordered_at + DELIVERY_DAYS * DAY_MS),
            currency_symbol: self.currency_symbol.clone(),
            note: self.note.clone(),
            lines: self.lines.clone(),
            legacy_id: None,
            created_at: ordered_at,
            updated_at: ordered_at,
        }
    }

    /// Next order date one period after `from`, keeping the day of month when possible.
    pub fn advance_from(&self, from: i64) -> i64 {
        add_months_clamped(from, self.interval.months())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schedule() -> RecurringPurchase {
        RecurringPurchase {
            id: Uuid::new_v4(),
            name: "Bürobedarf".to_string(),
            template_order_id: None,
            vendor_id: Uuid::new_v4(),
            currency_symbol: "€".to_string(),
            note: Some("Monatlich".to_string()),
            lines: vec![PurchaseOrderLine {
                product_id: None,
                description: "Kopierpapier".to_string(),
                quantity_milli: 10_000,
                unit_cost: Money::from_cents(500),
                tax_rate_bp: 1900,
            }],
            interval: RecurringInterval::Monthly,
            next_run_at: 0,
            active: true,
            last_run_at: None,
            last_order_id: None,
            last_order_number: None,
            created_at: 0,
        }
    }

    #[test]
    fn builds_a_draft_order_from_the_schedule() {
        let order = schedule().order_at("BE-2026-0001".to_string(), 0);
        assert_eq!(order.number, "BE-2026-0001");
        assert_eq!(order.status, PurchaseOrderStatus::Draft);
        assert_eq!(order.expected_at, Some(7 * 86_400_000));
        assert_eq!(order.total_gross(), Money::from_cents(5_950));
        assert!(order.validate().is_ok());
    }

    #[test]
    fn schedules_validate_names_and_positions() {
        let mut entry = schedule();
        assert!(entry.validate().is_ok());
        entry.name = " ".to_string();
        assert!(entry.validate().is_err());
        let mut empty = schedule();
        empty.lines.clear();
        assert!(empty.validate().is_err());
        let mut bad = schedule();
        bad.lines[0].quantity_milli = 0;
        assert!(bad.validate().is_err());
    }
}
