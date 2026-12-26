//! Persistence for recurring purchase order schedules. Positions are stored as JSON because a
//! schedule is always read and written as one template, never queried per position.

use rusqlite::{params, Connection, Row};
use uuid::Uuid;

use crate::domain::purchase::PurchaseOrderLine;
use crate::domain::recurring_invoice::RecurringInterval;
use crate::domain::recurring_purchase::RecurringPurchase;
use crate::error::{CoreError, CoreResult};

const COLUMNS: &str = "id, name, template_order_id, vendor_id, currency_symbol, note,
    lines_json, interval, next_run_at, active, last_run_at, last_order_id, last_order_number,
    created_at";

fn uuid_column(row: &Row<'_>, name: &str) -> rusqlite::Result<Uuid> {
    let value: String = row.get(name)?;
    Uuid::parse_str(&value).map_err(|_| rusqlite::Error::InvalidQuery)
}

fn optional_uuid(row: &Row<'_>, name: &str) -> rusqlite::Result<Option<Uuid>> {
    let value: Option<String> = row.get(name)?;
    match value {
        Some(value) if !value.trim().is_empty() => Uuid::parse_str(&value)
            .map(Some)
            .map_err(|_| rusqlite::Error::InvalidQuery),
        _ => Ok(None),
    }
}

fn row_to_schedule(row: &Row<'_>) -> rusqlite::Result<RecurringPurchase> {
    let lines_json: String = row.get("lines_json")?;
    let lines: Vec<PurchaseOrderLine> =
        serde_json::from_str(&lines_json).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let interval_text: String = row.get("interval")?;
    let interval =
        RecurringInterval::from_storage(&interval_text).ok_or(rusqlite::Error::InvalidQuery)?;
    Ok(RecurringPurchase {
        id: uuid_column(row, "id")?,
        name: row.get("name")?,
        template_order_id: optional_uuid(row, "template_order_id")?,
        vendor_id: uuid_column(row, "vendor_id")?,
        currency_symbol: row.get("currency_symbol")?,
        note: row.get("note")?,
        lines,
        interval,
        next_run_at: row.get("next_run_at")?,
        active: row.get::<_, i64>("active")? != 0,
        last_run_at: row.get("last_run_at")?,
        last_order_id: optional_uuid(row, "last_order_id")?,
        last_order_number: row.get("last_order_number")?,
        created_at: row.get("created_at")?,
    })
}

/// Inserts one recurring purchase order schedule.
pub fn insert(conn: &Connection, schedule: &RecurringPurchase) -> CoreResult<()> {
    schedule.validate().map_err(CoreError::Validation)?;
    let lines_json = serde_json::to_string(&schedule.lines)
        .map_err(|error| CoreError::Validation(error.to_string()))?;
    conn.execute(
        "INSERT INTO recurring_purchase_orders (id, name, template_order_id, vendor_id,
            currency_symbol, note, lines_json, interval, next_run_at, active, last_run_at,
            last_order_id, last_order_number, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            schedule.id.to_string(),
            schedule.name,
            schedule.template_order_id.map(|id| id.to_string()),
            schedule.vendor_id.to_string(),
            schedule.currency_symbol,
            schedule.note,
            lines_json,
            schedule.interval.as_str(),
            schedule.next_run_at,
            if schedule.active { 1_i64 } else { 0_i64 },
            schedule.last_run_at,
            schedule.last_order_id.map(|id| id.to_string()),
            schedule.last_order_number,
            schedule.created_at,
        ],
    )?;
    Ok(())
}

/// Updates one recurring purchase order schedule.
pub fn update(conn: &Connection, schedule: &RecurringPurchase) -> CoreResult<()> {
    schedule.validate().map_err(CoreError::Validation)?;
    let lines_json = serde_json::to_string(&schedule.lines)
        .map_err(|error| CoreError::Validation(error.to_string()))?;
    let changed = conn.execute(
        "UPDATE recurring_purchase_orders SET name = ?2, template_order_id = ?3,
            vendor_id = ?4, currency_symbol = ?5, note = ?6, lines_json = ?7, interval = ?8,
            next_run_at = ?9, active = ?10, last_run_at = ?11, last_order_id = ?12,
            last_order_number = ?13
         WHERE id = ?1",
        params![
            schedule.id.to_string(),
            schedule.name,
            schedule.template_order_id.map(|id| id.to_string()),
            schedule.vendor_id.to_string(),
            schedule.currency_symbol,
            schedule.note,
            lines_json,
            schedule.interval.as_str(),
            schedule.next_run_at,
            if schedule.active { 1_i64 } else { 0_i64 },
            schedule.last_run_at,
            schedule.last_order_id.map(|id| id.to_string()),
            schedule.last_order_number,
        ],
    )?;
    if changed == 0 {
        return Err(CoreError::NotFound(format!(
            "recurring_purchase {}",
            schedule.id
        )));
    }
    Ok(())
}

/// Deletes one recurring purchase order schedule.
pub fn delete(conn: &Connection, id: Uuid) -> CoreResult<()> {
    conn.execute(
        "DELETE FROM recurring_purchase_orders WHERE id = ?1",
        params![id.to_string()],
    )?;
    Ok(())
}

/// Lists all schedules ordered by next run date.
pub fn list(conn: &Connection) -> CoreResult<Vec<RecurringPurchase>> {
    let mut statement = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM recurring_purchase_orders ORDER BY next_run_at ASC, created_at ASC"
    ))?;
    let rows = statement.query_map([], row_to_schedule)?;
    let mut schedules = Vec::new();
    for row in rows {
        schedules.push(row?);
    }
    Ok(schedules)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date;
    use crate::domain::contact::{Contact, ContactKind};
    use crate::domain::purchase::PurchaseOrderLine;
    use crate::domain::recurring_invoice::add_months_clamped;
    use crate::money::Money;
    use crate::store::Store;

    fn schedule(vendor_id: Uuid, next_run_at: i64) -> RecurringPurchase {
        RecurringPurchase {
            id: Uuid::new_v4(),
            name: "Bürobedarf monatlich".to_string(),
            template_order_id: None,
            vendor_id,
            currency_symbol: "€".to_string(),
            note: Some("Bürobedarf".to_string()),
            lines: vec![PurchaseOrderLine {
                product_id: None,
                description: "Kopierpapier".to_string(),
                quantity_milli: 10_000,
                unit_cost: Money::from_cents(500),
                tax_rate_bp: 1900,
            }],
            interval: RecurringInterval::Monthly,
            next_run_at,
            active: true,
            last_run_at: None,
            last_order_id: None,
            last_order_number: None,
            created_at: 0,
        }
    }

    #[test]
    fn stores_updates_lists_and_deletes_purchase_schedules() {
        let store = Store::open_in_memory().expect("store");
        let mut vendor = Contact::new(ContactKind::Company, 0);
        vendor.name = Some("Lieferant AG".to_string());
        store.insert_contact(&vendor).expect("contact");
        let mut entry = schedule(vendor.id, 100);
        store.insert_recurring_purchase(&entry).expect("insert");
        let listed = store.recurring_purchases().expect("list");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].name, "Bürobedarf monatlich");
        assert_eq!(listed[0].lines.len(), 1);
        entry.name = "Bürobedarf neu".to_string();
        entry.active = false;
        store.update_recurring_purchase(&entry).expect("update");
        let listed = store.recurring_purchases().expect("list");
        assert_eq!(listed[0].name, "Bürobedarf neu");
        assert!(!listed[0].active);
        store.delete_recurring_purchase(entry.id).expect("delete");
        assert!(store.recurring_purchases().expect("list").is_empty());
    }

    #[test]
    fn run_due_creates_one_order_per_elapsed_period_and_advances_the_schedule() {
        let store = Store::open_in_memory().expect("store");
        let mut vendor = Contact::new(ContactKind::Company, 0);
        vendor.name = Some("Lieferant AG".to_string());
        store.insert_contact(&vendor).expect("contact");
        let start = date::days_from_civil(2026, 1, 15) * 86_400_000;
        let now = date::days_from_civil(2026, 3, 20) * 86_400_000;
        let entry = schedule(vendor.id, start);
        store.insert_recurring_purchase(&entry).expect("insert");

        let created = store.run_recurring_purchases_due(now).expect("run");
        assert_eq!(created.len(), 3);
        assert_eq!(created[0].order_date, start);
        assert_eq!(created[1].order_date, add_months_clamped(start, 1));
        assert_eq!(created[2].order_date, add_months_clamped(start, 2));
        for order in &created {
            assert_eq!(order.vendor_id, vendor.id);
            assert_eq!(order.total_gross(), Money::from_cents(5_950));
            assert_eq!(order.validate(), Ok(()));
        }
        assert_ne!(created[0].number, created[1].number);
        let listed = store.recurring_purchases().expect("list");
        assert_eq!(
            date::civil_from_millis(listed[0].next_run_at),
            (2026, 4, 15)
        );
        assert_eq!(listed[0].last_order_id, Some(created[2].id));
        assert_eq!(store.list_purchase_orders().expect("orders").len(), 3);

        let again = store.run_recurring_purchases_due(now).expect("run again");
        assert!(again.is_empty());
    }

    #[test]
    fn paused_purchase_schedules_do_not_run() {
        let store = Store::open_in_memory().expect("store");
        let mut vendor = Contact::new(ContactKind::Company, 0);
        vendor.name = Some("Lieferant AG".to_string());
        store.insert_contact(&vendor).expect("contact");
        let mut entry = schedule(vendor.id, 0);
        entry.active = false;
        store.insert_recurring_purchase(&entry).expect("insert");
        assert!(store
            .run_recurring_purchases_due(86_400_000)
            .expect("run")
            .is_empty());
        assert!(store.list_purchase_orders().expect("orders").is_empty());
    }
}
