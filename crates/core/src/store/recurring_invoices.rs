//! Persistence for recurring invoice schedules. Positions are stored as JSON because a schedule is
//! always read and written as one template, never queried per position.

use rusqlite::{params, Connection, Row};
use uuid::Uuid;

use crate::domain::invoice::InvoiceLine;
use crate::domain::recurring_invoice::{RecurringInterval, RecurringInvoice};
use crate::error::{CoreError, CoreResult};

const COLUMNS: &str = "id, name, template_invoice_id, contact_id, currency_symbol, subject, note,
    lines_json, interval, next_run_at, active, last_run_at, last_invoice_id, last_invoice_number,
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

fn row_to_schedule(row: &Row<'_>) -> rusqlite::Result<RecurringInvoice> {
    let lines_json: String = row.get("lines_json")?;
    let lines: Vec<InvoiceLine> =
        serde_json::from_str(&lines_json).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let interval_text: String = row.get("interval")?;
    let interval =
        RecurringInterval::from_storage(&interval_text).ok_or(rusqlite::Error::InvalidQuery)?;
    Ok(RecurringInvoice {
        id: uuid_column(row, "id")?,
        name: row.get("name")?,
        template_invoice_id: optional_uuid(row, "template_invoice_id")?,
        contact_id: uuid_column(row, "contact_id")?,
        currency_symbol: row.get("currency_symbol")?,
        subject: row.get("subject")?,
        note: row.get("note")?,
        lines,
        interval,
        next_run_at: row.get("next_run_at")?,
        active: row.get::<_, i64>("active")? != 0,
        last_run_at: row.get("last_run_at")?,
        last_invoice_id: optional_uuid(row, "last_invoice_id")?,
        last_invoice_number: row.get("last_invoice_number")?,
        created_at: row.get("created_at")?,
    })
}

/// Inserts one recurring invoice schedule.
pub fn insert(conn: &Connection, schedule: &RecurringInvoice) -> CoreResult<()> {
    schedule.validate().map_err(CoreError::Validation)?;
    let lines_json = serde_json::to_string(&schedule.lines)
        .map_err(|error| CoreError::Validation(error.to_string()))?;
    conn.execute(
        "INSERT INTO recurring_invoices (id, name, template_invoice_id, contact_id,
            currency_symbol, subject, note, lines_json, interval, next_run_at, active,
            last_run_at, last_invoice_id, last_invoice_number, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
        params![
            schedule.id.to_string(),
            schedule.name,
            schedule.template_invoice_id.map(|id| id.to_string()),
            schedule.contact_id.to_string(),
            schedule.currency_symbol,
            schedule.subject,
            schedule.note,
            lines_json,
            schedule.interval.as_str(),
            schedule.next_run_at,
            if schedule.active { 1_i64 } else { 0_i64 },
            schedule.last_run_at,
            schedule.last_invoice_id.map(|id| id.to_string()),
            schedule.last_invoice_number,
            schedule.created_at,
        ],
    )?;
    Ok(())
}

/// Updates one recurring invoice schedule.
pub fn update(conn: &Connection, schedule: &RecurringInvoice) -> CoreResult<()> {
    schedule.validate().map_err(CoreError::Validation)?;
    let lines_json = serde_json::to_string(&schedule.lines)
        .map_err(|error| CoreError::Validation(error.to_string()))?;
    let changed = conn.execute(
        "UPDATE recurring_invoices SET name = ?2, template_invoice_id = ?3, contact_id = ?4,
            currency_symbol = ?5, subject = ?6, note = ?7, lines_json = ?8, interval = ?9,
            next_run_at = ?10, active = ?11, last_run_at = ?12, last_invoice_id = ?13,
            last_invoice_number = ?14
         WHERE id = ?1",
        params![
            schedule.id.to_string(),
            schedule.name,
            schedule.template_invoice_id.map(|id| id.to_string()),
            schedule.contact_id.to_string(),
            schedule.currency_symbol,
            schedule.subject,
            schedule.note,
            lines_json,
            schedule.interval.as_str(),
            schedule.next_run_at,
            if schedule.active { 1_i64 } else { 0_i64 },
            schedule.last_run_at,
            schedule.last_invoice_id.map(|id| id.to_string()),
            schedule.last_invoice_number,
        ],
    )?;
    if changed == 0 {
        return Err(CoreError::NotFound(format!(
            "recurring_invoice {}",
            schedule.id
        )));
    }
    Ok(())
}

/// Deletes one recurring invoice schedule.
pub fn delete(conn: &Connection, id: Uuid) -> CoreResult<()> {
    conn.execute(
        "DELETE FROM recurring_invoices WHERE id = ?1",
        params![id.to_string()],
    )?;
    Ok(())
}

/// Lists all schedules ordered by next run date.
pub fn list(conn: &Connection) -> CoreResult<Vec<RecurringInvoice>> {
    let mut statement = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM recurring_invoices ORDER BY next_run_at ASC, created_at ASC"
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
    use crate::domain::invoice::InvoiceLine;
    use crate::domain::recurring_invoice::add_months_clamped;
    use crate::money::Money;
    use crate::store::Store;

    fn schedule(contact_id: Uuid, next_run_at: i64) -> RecurringInvoice {
        RecurringInvoice {
            id: Uuid::new_v4(),
            name: "Wartung monatlich".to_string(),
            template_invoice_id: None,
            contact_id,
            currency_symbol: "€".to_string(),
            subject: Some("Wartung".to_string()),
            note: None,
            lines: vec![InvoiceLine {
                description: "Wartungspauschale".to_string(),
                quantity_milli: 1_000,
                unit_price: Money::from_cents(15_000),
                tax_rate_bp: 1900,
                discount_bp: 0,
                product_id: None,
            }],
            interval: RecurringInterval::Monthly,
            next_run_at,
            active: true,
            last_run_at: None,
            last_invoice_id: None,
            last_invoice_number: None,
            created_at: 0,
        }
    }

    #[test]
    fn stores_updates_lists_and_deletes_schedules() {
        let store = Store::open_in_memory().expect("store");
        let mut contact = Contact::new(ContactKind::Company, 0);
        contact.name = Some("Muster AG".to_string());
        store.insert_contact(&contact).expect("contact");
        let mut entry = schedule(contact.id, 100);
        store.insert_recurring_invoice(&entry).expect("insert");
        let listed = store.recurring_invoices().expect("list");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].name, "Wartung monatlich");
        assert_eq!(listed[0].lines.len(), 1);
        entry.name = "Wartung neu".to_string();
        entry.active = false;
        store.update_recurring_invoice(&entry).expect("update");
        let listed = store.recurring_invoices().expect("list");
        assert_eq!(listed[0].name, "Wartung neu");
        assert!(!listed[0].active);
        store.delete_recurring_invoice(entry.id).expect("delete");
        assert!(store.recurring_invoices().expect("list").is_empty());
    }

    #[test]
    fn run_due_creates_one_invoice_per_elapsed_period_and_advances_the_schedule() {
        let store = Store::open_in_memory().expect("store");
        let mut contact = Contact::new(ContactKind::Company, 0);
        contact.name = Some("Muster AG".to_string());
        store.insert_contact(&contact).expect("contact");
        let start = date::days_from_civil(2026, 1, 15) * 86_400_000;
        let now = date::days_from_civil(2026, 3, 20) * 86_400_000;
        let entry = schedule(contact.id, start);
        store.insert_recurring_invoice(&entry).expect("insert");

        let created = store.run_recurring_due(now).expect("run");
        assert_eq!(created.len(), 3);
        assert_eq!(created[0].issued_at, start);
        assert_eq!(created[1].issued_at, add_months_clamped(start, 1));
        assert_eq!(created[2].issued_at, add_months_clamped(start, 2));
        for invoice in &created {
            assert_eq!(invoice.contact_id, contact.id);
            assert_eq!(invoice.total_gross(), Money::from_cents(17_850));
            assert_eq!(invoice.validate(), Ok(()));
        }
        assert_ne!(created[0].number, created[1].number);
        let listed = store.recurring_invoices().expect("list");
        assert_eq!(
            date::civil_from_millis(listed[0].next_run_at),
            (2026, 4, 15)
        );
        assert_eq!(listed[0].last_invoice_id, Some(created[2].id));
        assert_eq!(store.list_invoices().expect("invoices").len(), 3);

        let again = store.run_recurring_due(now).expect("run again");
        assert!(again.is_empty());
    }

    #[test]
    fn paused_schedules_do_not_run() {
        let store = Store::open_in_memory().expect("store");
        let mut contact = Contact::new(ContactKind::Company, 0);
        contact.name = Some("Muster AG".to_string());
        store.insert_contact(&contact).expect("contact");
        let mut entry = schedule(contact.id, 0);
        entry.active = false;
        store.insert_recurring_invoice(&entry).expect("insert");
        assert!(store.run_recurring_due(86_400_000).expect("run").is_empty());
        assert!(store.list_invoices().expect("invoices").is_empty());
    }
}
