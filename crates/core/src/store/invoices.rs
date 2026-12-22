//! Invoice persistence, including positions written in the same transaction.

use rusqlite::{params, Connection, OptionalExtension, Row};
use uuid::Uuid;

use crate::domain::contact::{Contact, ContactKind};
use crate::domain::invoice::{Invoice, InvoiceChannel, InvoiceLine, InvoiceSdi, InvoiceStatus};
use crate::domain::payment::{InvoicePayment, PaymentMethod};
use crate::domain::stock::{StockJournalEntry, StockLocation, StockMove};
use crate::error::{CoreError, CoreResult};
use crate::money::Money;
use crate::store::{contacts, products, stock_journal};

const COLUMNS: &str = "id, number, contact_id, status, issued_at, due_at, currency_symbol, note,
    subject, sdi_format, sdi_recipient_code, sdi_pec, sdi_cig, sdi_cup, sdi_bollo_virtuale,
    tax_total_override_cents, channel";

/// Inserts an invoice and all of its positions atomically.
pub fn insert(conn: &Connection, invoice: &Invoice) -> CoreResult<()> {
    let transaction = conn.unchecked_transaction()?;
    insert_rows(&transaction, invoice)?;
    transaction.commit()?;
    Ok(())
}

/// Prefix of the reference invoice series for one year (`INV/2026/`).
///
/// `SOCDOF - TS/src/lib/db.ts::getNextInvoiceNumber` builds the number as
/// `INV/<year>/<four-digit sequence>`; the Rust edition uses the same rule so the two editions
/// print identical document numbers.
pub fn number_prefix(year: i64) -> String {
    format!("INV/{year:04}/")
}

/// Next free number of the reference series, one past the highest stored number of the year.
pub fn next_number(conn: &Connection, now: i64) -> CoreResult<String> {
    let (year, _, _) = crate::date::civil_from_millis(now);
    let prefix = number_prefix(year);
    let mut statement = conn.prepare("SELECT number FROM invoices WHERE number LIKE ?1")?;
    let rows = statement.query_map(params![format!("{prefix}%")], |row| row.get::<_, String>(0))?;
    let mut highest = 0_u32;
    for number in rows {
        let number = number?;
        let Some(suffix) = number.strip_prefix(&prefix) else {
            continue;
        };
        if let Ok(sequence) = suffix.parse::<u32>() {
            highest = highest.max(sequence);
        }
    }
    Ok(format!("{prefix}{:04}", highest + 1))
}

/// Inserts an invoice, its positions and the stock movements it causes in one transaction.
///
/// Selling more than is in stock rejects the whole invoice, so the document and the stock history
/// can never disagree.
pub fn insert_with_stock(
    conn: &Connection,
    invoice: &Invoice,
    movements: &[StockMove],
) -> CoreResult<()> {
    invoice.validate().map_err(CoreError::Validation)?;

    let transaction = conn.unchecked_transaction()?;
    insert_rows(&transaction, invoice)?;
    for movement in movements {
        products::apply_stock(&transaction, movement)?;
    }
    transaction.commit()?;
    Ok(())
}

/// Writes the invoice and its positions without opening a transaction of its own.
pub(crate) fn insert_rows(conn: &Connection, invoice: &Invoice) -> CoreResult<()> {
    invoice.validate().map_err(CoreError::Validation)?;

    conn.execute(
        "INSERT INTO invoices (id, number, contact_id, status, issued_at, due_at, currency_symbol, note,
            subject, sdi_format, sdi_recipient_code, sdi_pec, sdi_cig, sdi_cup, sdi_bollo_virtuale,
            tax_total_override_cents, channel)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
        params![
            invoice.id.to_string(),
            invoice.number,
            invoice.contact_id.to_string(),
            invoice.status.as_str(),
            invoice.issued_at,
            invoice.due_at,
            invoice.currency_symbol,
            invoice.note,
            invoice.subject,
            invoice.sdi.format,
            invoice.sdi.recipient_code,
            invoice.sdi.pec,
            invoice.sdi.cig,
            invoice.sdi.cup,
            invoice.sdi.bollo_virtuale as i64,
            invoice.tax_total_override_cents,
            invoice.channel.as_str(),
        ],
    )?;

    snapshot_recipient(conn, invoice.id, invoice.contact_id)?;
    insert_lines(conn, invoice)?;
    Ok(())
}

/// Copies the current contact details onto the invoice so later contact edits stay out of old
/// documents.
fn snapshot_recipient(conn: &Connection, invoice_id: Uuid, contact_id: Uuid) -> CoreResult<()> {
    let Some(contact) = contacts::find(conn, contact_id)? else {
        return Ok(());
    };
    let name = contact
        .name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            if contact
                .company_name
                .as_deref()
                .is_some_and(|value| !value.trim().is_empty())
            {
                String::new()
            } else {
                [contact.first_name.as_deref(), contact.last_name.as_deref()]
                    .into_iter()
                    .flatten()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .collect::<Vec<_>>()
                    .join(" ")
            }
        });
    conn.execute(
        "INSERT INTO invoice_recipient_snapshots (invoice_id, name, company_name, street, zip, city,
            country, email, phone, tax_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
         ON CONFLICT(invoice_id) DO UPDATE SET
            name = excluded.name, company_name = excluded.company_name, street = excluded.street,
            zip = excluded.zip, city = excluded.city, country = excluded.country,
            email = excluded.email, phone = excluded.phone, tax_id = excluded.tax_id",
        params![
            invoice_id.to_string(),
            name,
            contact.company_name.unwrap_or_default(),
            contact.street.unwrap_or_default(),
            contact.zip.unwrap_or_default(),
            contact.city.unwrap_or_default(),
            contact.country.unwrap_or_default(),
            contact.email.unwrap_or_default(),
            contact.phone.unwrap_or_default(),
            contact.tax_id.unwrap_or_default(),
        ],
    )?;
    Ok(())
}

fn optional_text(value: Option<String>) -> Option<String> {
    value.filter(|text| !text.trim().is_empty())
}

fn contact_from_snapshot(contact_id: Uuid, row: &Row<'_>) -> rusqlite::Result<Contact> {
    let mut contact = Contact::new(ContactKind::Company, 0);
    contact.id = contact_id;
    contact.name = optional_text(row.get("name")?);
    contact.company_name = optional_text(row.get("company_name")?);
    contact.street = optional_text(row.get("street")?);
    contact.zip = optional_text(row.get("zip")?);
    contact.city = optional_text(row.get("city")?);
    contact.country = optional_text(row.get("country")?);
    contact.email = optional_text(row.get("email")?);
    contact.phone = optional_text(row.get("phone")?);
    contact.tax_id = optional_text(row.get("tax_id")?);
    Ok(contact)
}

/// Recipient of one invoice: the frozen snapshot when present, otherwise the live contact.
pub fn recipient(
    conn: &Connection,
    invoice_id: Uuid,
    contact_id: Uuid,
) -> CoreResult<Option<Contact>> {
    let row = conn
        .query_row(
            "SELECT name, company_name, street, zip, city, country, email, phone, tax_id
             FROM invoice_recipient_snapshots WHERE invoice_id = ?1",
            params![invoice_id.to_string()],
            |row| contact_from_snapshot(contact_id, row),
        )
        .optional()?;
    if row.is_some() {
        return Ok(row);
    }
    contacts::find(conn, contact_id)
}

/// Frozen recipients of all invoices, keyed by invoice id.
pub fn recipients(conn: &Connection) -> CoreResult<std::collections::HashMap<Uuid, Contact>> {
    let mut statement = conn.prepare(
        "SELECT s.invoice_id, i.contact_id, s.name, s.company_name, s.street, s.zip, s.city,
                s.country, s.email, s.phone, s.tax_id
         FROM invoice_recipient_snapshots s
         JOIN invoices i ON i.id = s.invoice_id",
    )?;
    let rows = statement.query_map([], |row| {
        let invoice_text: String = row.get(0)?;
        let contact_text: String = row.get(1)?;
        let invoice_id =
            Uuid::parse_str(&invoice_text).map_err(|_| rusqlite::Error::InvalidQuery)?;
        let contact_id =
            Uuid::parse_str(&contact_text).map_err(|_| rusqlite::Error::InvalidQuery)?;
        let contact = contact_from_snapshot(contact_id, row)?;
        Ok((invoice_id, contact))
    })?;
    let mut map = std::collections::HashMap::new();
    for row in rows {
        let (invoice_id, contact) = row?;
        map.insert(invoice_id, contact);
    }
    Ok(map)
}

fn insert_lines(conn: &Connection, invoice: &Invoice) -> CoreResult<()> {
    for (position, line) in invoice.lines.iter().enumerate() {
        conn.execute(
            "INSERT INTO invoice_lines (invoice_id, position, description, quantity_milli,
                unit_price_cents, tax_rate_bp, discount_bp, product_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                invoice.id.to_string(),
                position as i64,
                line.description,
                line.quantity_milli,
                line.unit_price.cents(),
                line.tax_rate_bp,
                line.discount_bp,
                line.product_id.map(|id| id.to_string()),
            ],
        )?;
    }

    Ok(())
}

/// Replaces an invoice header and all of its positions in one transaction.
pub fn update(conn: &Connection, invoice: &Invoice) -> CoreResult<()> {
    invoice.validate().map_err(CoreError::Validation)?;

    let transaction = conn.unchecked_transaction()?;
    let previous_contact: Option<String> = transaction
        .query_row(
            "SELECT contact_id FROM invoices WHERE id = ?1",
            params![invoice.id.to_string()],
            |row| row.get(0),
        )
        .optional()?;
    let changed = transaction.execute(
        "UPDATE invoices SET number = ?2, contact_id = ?3, status = ?4, issued_at = ?5,
            due_at = ?6, currency_symbol = ?7, note = ?8, subject = ?9, sdi_format = ?10,
            sdi_recipient_code = ?11, sdi_pec = ?12, sdi_cig = ?13, sdi_cup = ?14,
            sdi_bollo_virtuale = ?15, tax_total_override_cents = ?16, channel = ?17 WHERE id = ?1",
        params![
            invoice.id.to_string(),
            invoice.number,
            invoice.contact_id.to_string(),
            invoice.status.as_str(),
            invoice.issued_at,
            invoice.due_at,
            invoice.currency_symbol,
            invoice.note,
            invoice.subject,
            invoice.sdi.format,
            invoice.sdi.recipient_code,
            invoice.sdi.pec,
            invoice.sdi.cig,
            invoice.sdi.cup,
            invoice.sdi.bollo_virtuale as i64,
            invoice.tax_total_override_cents,
            invoice.channel.as_str(),
        ],
    )?;
    if changed == 0 {
        return Err(CoreError::NotFound(invoice.id.to_string()));
    }

    // A recipient change freezes the new contact; editing other fields of an existing invoice keeps
    // the recipient as it was printed. Databases before schema v31 get their snapshot filled once.
    let snapshot_exists: bool = transaction.query_row(
        "SELECT EXISTS(SELECT 1 FROM invoice_recipient_snapshots WHERE invoice_id = ?1)",
        params![invoice.id.to_string()],
        |row| row.get(0),
    )?;
    if previous_contact.as_deref() != Some(invoice.contact_id.to_string().as_str())
        || !snapshot_exists
    {
        snapshot_recipient(&transaction, invoice.id, invoice.contact_id)?;
    }

    transaction.execute(
        "DELETE FROM invoice_lines WHERE invoice_id = ?1",
        params![invoice.id.to_string()],
    )?;
    insert_lines(&transaction, invoice)?;
    transaction.commit()?;
    Ok(())
}

/// Reference of the stock booking of one invoice position.
pub fn booking_reference(number: &str, position: usize) -> String {
    format!("Rechnung {number} Pos {}", position + 1)
}

/// Reference of the stock return of one cancelled invoice position.
pub fn return_reference(number: &str, position: usize) -> String {
    format!("Storno Rechnung {number} Pos {}", position + 1)
}

/// Whether the stock journal already holds a row with this reference.
fn journal_has(conn: &Connection, reference: &str) -> CoreResult<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM stock_journal_entries WHERE reference = ?1)",
        params![reference],
        |row| row.get(0),
    )?)
}

/// Releases and posts an invoice: books every linked position out of the warehouse, once.
///
/// The booking is per position and idempotent: a second click finds the reference in the stock
/// journal and books nothing again, while a position that was not booked yet (for example after an
/// interrupted run) is still picked up. A paid or cancelled invoice cannot be posted.
pub fn post(conn: &Connection, id: Uuid, now: i64) -> CoreResult<()> {
    let invoice = find(conn, id)?.ok_or_else(|| CoreError::NotFound(id.to_string()))?;
    if matches!(
        invoice.status,
        InvoiceStatus::Paid | InvoiceStatus::Cancelled
    ) {
        return Err(CoreError::Validation("invoice_not_postable".to_string()));
    }
    for (position, line) in invoice.lines.iter().enumerate() {
        let Some(product_id) = line.product_id else {
            continue;
        };
        let units = line.quantity_milli / 1_000;
        if units <= 0 {
            continue;
        }
        let reference = booking_reference(&invoice.number, position);
        if journal_has(conn, &reference)? {
            continue;
        }
        let entry = StockJournalEntry {
            id: Uuid::new_v4(),
            product_id,
            product_name: None,
            product_sku: None,
            quantity: units,
            source_location: StockLocation::Warehouse,
            dest_location: StockLocation::Customers,
            reference,
            notes: Some(format!("Auslieferung zu Rechnung {}", invoice.number)),
            created_at: now,
        };
        stock_journal::insert(conn, &entry)?;
    }
    set_status(conn, id, InvoiceStatus::Sent)
}

/// Cancels an invoice and returns the stock of every booked position to the warehouse, once.
///
/// Only a position that was booked by [`post`] is returned; a draft that was never posted has no
/// booking, so a cancellation moves no stock. Repeating the cancel finds the return reference and
/// books nothing again.
pub fn cancel(conn: &Connection, id: Uuid, now: i64) -> CoreResult<()> {
    let invoice = find(conn, id)?.ok_or_else(|| CoreError::NotFound(id.to_string()))?;
    if invoice.status == InvoiceStatus::Cancelled {
        return Ok(());
    }
    for (position, line) in invoice.lines.iter().enumerate() {
        let Some(product_id) = line.product_id else {
            continue;
        };
        let units = line.quantity_milli / 1_000;
        if units <= 0 {
            continue;
        }
        if !journal_has(conn, &booking_reference(&invoice.number, position))? {
            continue;
        }
        let reference = return_reference(&invoice.number, position);
        if journal_has(conn, &reference)? {
            continue;
        }
        let entry = StockJournalEntry {
            id: Uuid::new_v4(),
            product_id,
            product_name: None,
            product_sku: None,
            quantity: units,
            source_location: StockLocation::Customers,
            dest_location: StockLocation::Warehouse,
            reference,
            notes: Some(format!("Rückbuchung der Rechnung {}", invoice.number)),
            created_at: now,
        };
        stock_journal::insert(conn, &entry)?;
    }
    set_status(conn, id, InvoiceStatus::Cancelled)
}

pub fn set_status(conn: &Connection, id: Uuid, status: InvoiceStatus) -> CoreResult<()> {
    let changed = conn.execute(
        "UPDATE invoices SET status = ?2 WHERE id = ?1",
        params![id.to_string(), status.as_str()],
    )?;
    if changed == 0 {
        return Err(CoreError::NotFound(id.to_string()));
    }
    Ok(())
}

/// Records the payment of an invoice and marks it paid in the same transaction.
pub fn record_payment(conn: &Connection, payment: &InvoicePayment) -> CoreResult<()> {
    let transaction = conn.unchecked_transaction()?;
    let changed = transaction.execute(
        "UPDATE invoices SET status = ?2 WHERE id = ?1",
        params![payment.invoice_id.to_string(), InvoiceStatus::Paid.as_str()],
    )?;
    if changed == 0 {
        return Err(CoreError::NotFound(payment.invoice_id.to_string()));
    }

    transaction.execute(
        "INSERT INTO invoice_payments (invoice_id, paid_at, method, reference, tse_signature)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(invoice_id) DO UPDATE SET paid_at = excluded.paid_at,
            method = excluded.method, reference = excluded.reference,
            tse_signature = excluded.tse_signature",
        params![
            payment.invoice_id.to_string(),
            payment.paid_at,
            payment.method.as_str(),
            payment.reference,
            payment.tse_signature,
        ],
    )?;
    transaction.commit()?;
    Ok(())
}

/// Payment recorded for an invoice, if any.
pub fn payment(conn: &Connection, id: Uuid) -> CoreResult<Option<InvoicePayment>> {
    let row = conn
        .query_row(
            "SELECT invoice_id, paid_at, method, reference, tse_signature
             FROM invoice_payments WHERE invoice_id = ?1",
            params![id.to_string()],
            |row| {
                let invoice_text: String = row.get("invoice_id")?;
                let method: String = row.get("method")?;
                Ok((
                    invoice_text,
                    row.get::<_, i64>("paid_at")?,
                    method,
                    row.get::<_, String>("reference")?,
                    row.get::<_, Option<String>>("tse_signature")?,
                ))
            },
        )
        .optional()?;

    let Some((invoice_text, paid_at, method, reference, tse_signature)) = row else {
        return Ok(None);
    };
    let invoice_id =
        Uuid::parse_str(&invoice_text).map_err(|_| CoreError::NotFound(invoice_text))?;
    Ok(Some(InvoicePayment {
        invoice_id,
        paid_at,
        method: PaymentMethod::from_storage(&method).unwrap_or(PaymentMethod::Transfer),
        reference,
        tse_signature,
    }))
}

/// Loads one invoice with its positions.
pub fn find(conn: &Connection, id: Uuid) -> CoreResult<Option<Invoice>> {
    let sql = format!("SELECT {COLUMNS} FROM invoices WHERE id = ?1");
    let Some(mut invoice) = conn
        .query_row(&sql, params![id.to_string()], map_row)
        .optional()?
    else {
        return Ok(None);
    };
    invoice.lines = lines_for(conn, invoice.id)?;
    Ok(Some(invoice))
}

/// Substring search over invoice numbers, notes and position descriptions.
///
/// This is the fallback of the FTS5 search: a term inside a longer token (for example `0001` in
/// `2026-0001`) is only found here.
pub fn search(conn: &Connection, query: &str) -> CoreResult<Vec<Invoice>> {
    let term = format!("%{}%", query.trim().to_lowercase());
    let sql = format!(
        "SELECT {COLUMNS} FROM invoices
         WHERE lower(coalesce(number, '') || ' ' || coalesce(note, '')) LIKE ?1
            OR EXISTS (SELECT 1 FROM invoice_lines l WHERE l.invoice_id = invoices.id
                       AND lower(l.description) LIKE ?1)
         ORDER BY issued_at DESC, number DESC"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(params![term], map_row)?;

    let mut invoices = Vec::new();
    for row in rows {
        let mut invoice = row?;
        invoice.lines = lines_for(conn, invoice.id)?;
        invoices.push(invoice);
    }
    Ok(invoices)
}

/// Loads all invoices with their positions.
pub fn list(conn: &Connection) -> CoreResult<Vec<Invoice>> {
    let sql = format!("SELECT {COLUMNS} FROM invoices ORDER BY issued_at DESC, number DESC");
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map([], map_row)?;

    let mut invoices = Vec::new();
    for row in rows {
        let mut invoice = row?;
        invoice.lines = lines_for(conn, invoice.id)?;
        invoices.push(invoice);
    }
    Ok(invoices)
}

/// Removes an invoice and its positions.
pub fn delete(conn: &Connection, id: Uuid) -> CoreResult<()> {
    let changed = conn.execute(
        "DELETE FROM invoices WHERE id = ?1",
        params![id.to_string()],
    )?;
    if changed == 0 {
        return Err(CoreError::NotFound(id.to_string()));
    }
    Ok(())
}

fn lines_for(conn: &Connection, invoice_id: Uuid) -> CoreResult<Vec<InvoiceLine>> {
    let mut statement = conn.prepare(
        "SELECT description, quantity_milli, unit_price_cents, tax_rate_bp, discount_bp, product_id
         FROM invoice_lines WHERE invoice_id = ?1 ORDER BY position",
    )?;
    let rows = statement.query_map(params![invoice_id.to_string()], |row| {
        Ok(InvoiceLine {
            description: row.get("description")?,
            quantity_milli: row.get("quantity_milli")?,
            unit_price: Money::from_cents(row.get("unit_price_cents")?),
            tax_rate_bp: row.get("tax_rate_bp")?,
            discount_bp: row.get("discount_bp")?,
            product_id: row
                .get::<_, Option<String>>("product_id")?
                .and_then(|value| Uuid::parse_str(&value).ok()),
        })
    })?;

    let mut lines = Vec::new();
    for row in rows {
        lines.push(row?);
    }
    Ok(lines)
}

fn map_row(row: &Row<'_>) -> rusqlite::Result<Invoice> {
    let id_text: String = row.get("id")?;
    let contact_text: String = row.get("contact_id")?;
    let status_text: String = row.get("status")?;

    Ok(Invoice {
        id: Uuid::parse_str(&id_text).map_err(|_| rusqlite::Error::InvalidQuery)?,
        number: row.get("number")?,
        contact_id: Uuid::parse_str(&contact_text).map_err(|_| rusqlite::Error::InvalidQuery)?,
        status: InvoiceStatus::from_storage(&status_text).unwrap_or(InvoiceStatus::Draft),
        issued_at: row.get("issued_at")?,
        due_at: row.get("due_at")?,
        currency_symbol: row.get("currency_symbol")?,
        note: row.get("note")?,
        subject: row.get("subject")?,
        sdi: InvoiceSdi {
            format: row.get("sdi_format")?,
            recipient_code: row.get("sdi_recipient_code")?,
            pec: row.get("sdi_pec")?,
            cig: row.get("sdi_cig")?,
            cup: row.get("sdi_cup")?,
            bollo_virtuale: row.get::<_, i64>("sdi_bollo_virtuale")? != 0,
        },
        tax_total_override_cents: row.get("tax_total_override_cents")?,
        channel: InvoiceChannel::from_storage(&row.get::<_, String>("channel")?),
        lines: Vec::new(),
    })
}
