//! Offer persistence: positions, frozen recipients and the atomic offer → invoice conversion.

use rusqlite::{params, Connection, OptionalExtension, Row};
use uuid::Uuid;

use crate::domain::contact::{Contact, ContactKind};
use crate::domain::invoice::{Invoice, InvoiceLine};
use crate::domain::offer::{Offer, OfferStatus};
use crate::error::{CoreError, CoreResult};
use crate::money::Money;
use crate::store::{contacts, invoices};

const COLUMNS: &str = "id, number, contact_id, status, issued_at, valid_until, currency_symbol,
    subject, note, converted_invoice_id, converted_invoice_number";

/// Prefix of the offer series for one year (`ANG/2026/`).
pub fn number_prefix(year: i64) -> String {
    format!("ANG/{year:04}/")
}

/// Next free offer number, one past the highest stored number of the year.
pub fn next_number(conn: &Connection, now: i64) -> CoreResult<String> {
    let (year, _, _) = crate::date::civil_from_millis(now);
    let prefix = number_prefix(year);
    let mut statement = conn.prepare("SELECT number FROM offers WHERE number LIKE ?1")?;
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

/// Inserts an offer and all of its positions atomically.
pub fn insert(conn: &Connection, offer: &Offer) -> CoreResult<()> {
    let transaction = conn.unchecked_transaction()?;
    insert_rows(&transaction, offer)?;
    transaction.commit()?;
    Ok(())
}

/// Allocates the next offer number and stores the offer in one `BEGIN IMMEDIATE` transaction.
pub fn insert_numbered<F>(conn: &Connection, now: i64, build: F) -> CoreResult<Offer>
where
    F: FnOnce(String) -> Offer,
{
    conn.execute_batch("BEGIN IMMEDIATE")?;
    let result = (|| -> CoreResult<Offer> {
        let number = next_number(conn, now)?;
        let offer = build(number);
        offer.validate().map_err(CoreError::Validation)?;
        insert_rows(conn, &offer)?;
        Ok(offer)
    })();
    match result {
        Ok(offer) => match conn.execute_batch("COMMIT") {
            Ok(()) => Ok(offer),
            Err(error) => {
                let _ = conn.execute_batch("ROLLBACK");
                Err(error.into())
            }
        },
        Err(error) => {
            let _ = conn.execute_batch("ROLLBACK");
            Err(error)
        }
    }
}

fn insert_rows(conn: &Connection, offer: &Offer) -> CoreResult<()> {
    offer.validate().map_err(CoreError::Validation)?;

    conn.execute(
        "INSERT INTO offers (id, number, contact_id, status, issued_at, valid_until,
            currency_symbol, subject, note, converted_invoice_id, converted_invoice_number)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            offer.id.to_string(),
            offer.number,
            offer.contact_id.to_string(),
            offer.status.as_str(),
            offer.issued_at,
            offer.valid_until,
            offer.currency_symbol,
            offer.subject,
            offer.note,
            offer.converted_invoice_id.map(|id| id.to_string()),
            offer.converted_invoice_number,
        ],
    )?;

    snapshot_recipient(conn, offer.id, offer.contact_id)?;
    insert_lines(conn, offer)?;
    Ok(())
}

/// Copies the current contact details onto the offer so later contact edits stay out of old
/// documents.
fn snapshot_recipient(conn: &Connection, offer_id: Uuid, contact_id: Uuid) -> CoreResult<()> {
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
        "INSERT INTO offer_recipient_snapshots (offer_id, name, company_name, street, zip, city,
            country, email, phone, tax_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
         ON CONFLICT(offer_id) DO UPDATE SET
            name = excluded.name, company_name = excluded.company_name, street = excluded.street,
            zip = excluded.zip, city = excluded.city, country = excluded.country,
            email = excluded.email, phone = excluded.phone, tax_id = excluded.tax_id",
        params![
            offer_id.to_string(),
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

/// Recipient of one offer: the frozen snapshot when present, otherwise the live contact.
pub fn recipient(
    conn: &Connection,
    offer_id: Uuid,
    contact_id: Uuid,
) -> CoreResult<Option<Contact>> {
    let row = conn
        .query_row(
            "SELECT name, company_name, street, zip, city, country, email, phone, tax_id
             FROM offer_recipient_snapshots WHERE offer_id = ?1",
            params![offer_id.to_string()],
            |row| contact_from_snapshot(contact_id, row),
        )
        .optional()?;
    if row.is_some() {
        return Ok(row);
    }
    contacts::find(conn, contact_id)
}

/// Frozen recipients of all offers, keyed by offer id.
pub fn recipients(conn: &Connection) -> CoreResult<std::collections::HashMap<Uuid, Contact>> {
    let mut statement = conn.prepare(
        "SELECT s.offer_id, o.contact_id, s.name, s.company_name, s.street, s.zip, s.city,
                s.country, s.email, s.phone, s.tax_id
         FROM offer_recipient_snapshots s
         JOIN offers o ON o.id = s.offer_id",
    )?;
    let rows = statement.query_map([], |row| {
        let offer_text: String = row.get(0)?;
        let contact_text: String = row.get(1)?;
        let offer_id = Uuid::parse_str(&offer_text).map_err(|_| rusqlite::Error::InvalidQuery)?;
        let contact_id =
            Uuid::parse_str(&contact_text).map_err(|_| rusqlite::Error::InvalidQuery)?;
        let contact = contact_from_snapshot(contact_id, row)?;
        Ok((offer_id, contact))
    })?;
    let mut map = std::collections::HashMap::new();
    for row in rows {
        let (offer_id, contact) = row?;
        map.insert(offer_id, contact);
    }
    Ok(map)
}

fn insert_lines(conn: &Connection, offer: &Offer) -> CoreResult<()> {
    for (position, line) in offer.lines.iter().enumerate() {
        conn.execute(
            "INSERT INTO offer_lines (offer_id, position, description, quantity_milli,
                unit_price_cents, tax_rate_bp, discount_bp, product_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                offer.id.to_string(),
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

/// Replaces a draft offer header and all of its positions in one transaction.
///
/// A converted offer cannot be edited again; the update is rejected with
/// `offer_already_converted`.
pub fn update(conn: &Connection, offer: &Offer) -> CoreResult<()> {
    offer.validate().map_err(CoreError::Validation)?;

    let transaction = conn.unchecked_transaction()?;
    let previous: Option<(String, String)> = transaction
        .query_row(
            "SELECT contact_id, status FROM offers WHERE id = ?1",
            params![offer.id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((previous_contact, previous_status)) = previous else {
        return Err(CoreError::NotFound(offer.id.to_string()));
    };
    if OfferStatus::from_storage(&previous_status) == Some(OfferStatus::Converted) {
        return Err(CoreError::Validation("offer_already_converted".to_string()));
    }

    transaction.execute(
        "UPDATE offers SET number = ?2, contact_id = ?3, issued_at = ?4, valid_until = ?5,
            currency_symbol = ?6, subject = ?7, note = ?8 WHERE id = ?1",
        params![
            offer.id.to_string(),
            offer.number,
            offer.contact_id.to_string(),
            offer.issued_at,
            offer.valid_until,
            offer.currency_symbol,
            offer.subject,
            offer.note,
        ],
    )?;

    // A recipient change freezes the new contact; editing other fields keeps the frozen details.
    let snapshot_exists: bool = transaction.query_row(
        "SELECT EXISTS(SELECT 1 FROM offer_recipient_snapshots WHERE offer_id = ?1)",
        params![offer.id.to_string()],
        |row| row.get(0),
    )?;
    if previous_contact.as_str() != offer.contact_id.to_string().as_str() || !snapshot_exists {
        snapshot_recipient(&transaction, offer.id, offer.contact_id)?;
    }

    transaction.execute(
        "DELETE FROM offer_lines WHERE offer_id = ?1",
        params![offer.id.to_string()],
    )?;
    insert_lines(&transaction, offer)?;
    transaction.commit()?;
    Ok(())
}

/// Loads one offer with its positions.
pub fn find(conn: &Connection, id: Uuid) -> CoreResult<Option<Offer>> {
    let sql = format!("SELECT {COLUMNS} FROM offers WHERE id = ?1");
    let offer = conn
        .query_row(&sql, params![id.to_string()], map_row)
        .optional()?;
    match offer {
        Some(mut offer) => {
            offer.lines = lines_for(conn, offer.id)?;
            Ok(Some(offer))
        }
        None => Ok(None),
    }
}

/// All offers, newest first.
pub fn list(conn: &Connection) -> CoreResult<Vec<Offer>> {
    let sql = format!("SELECT {COLUMNS} FROM offers ORDER BY issued_at DESC, number DESC");
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map([], map_row)?;
    let mut offers = Vec::new();
    for row in rows {
        let mut offer = row?;
        offer.lines = lines_for(conn, offer.id)?;
        offers.push(offer);
    }
    Ok(offers)
}

/// Removes an offer and its positions.
pub fn delete(conn: &Connection, id: Uuid) -> CoreResult<()> {
    let changed = conn.execute("DELETE FROM offers WHERE id = ?1", params![id.to_string()])?;
    if changed == 0 {
        return Err(CoreError::NotFound(id.to_string()));
    }
    Ok(())
}

fn lines_for(conn: &Connection, offer_id: Uuid) -> CoreResult<Vec<InvoiceLine>> {
    let mut statement = conn.prepare(
        "SELECT description, quantity_milli, unit_price_cents, tax_rate_bp, discount_bp, product_id
         FROM offer_lines WHERE offer_id = ?1 ORDER BY position",
    )?;
    let rows = statement.query_map(params![offer_id.to_string()], |row| {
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

fn map_row(row: &Row<'_>) -> rusqlite::Result<Offer> {
    let id_text: String = row.get("id")?;
    let contact_text: String = row.get("contact_id")?;
    let status_text: String = row.get("status")?;
    let converted_text: Option<String> = row.get("converted_invoice_id")?;

    Ok(Offer {
        id: Uuid::parse_str(&id_text).map_err(|_| rusqlite::Error::InvalidQuery)?,
        number: row.get("number")?,
        contact_id: Uuid::parse_str(&contact_text).map_err(|_| rusqlite::Error::InvalidQuery)?,
        status: OfferStatus::from_storage(&status_text).unwrap_or(OfferStatus::Draft),
        issued_at: row.get("issued_at")?,
        valid_until: row.get("valid_until")?,
        currency_symbol: row.get("currency_symbol")?,
        subject: row.get("subject")?,
        note: row.get("note")?,
        converted_invoice_id: converted_text.and_then(|value| Uuid::parse_str(&value).ok()),
        converted_invoice_number: row.get("converted_invoice_number")?,
        lines: Vec::new(),
    })
}

/// Copies the offer's frozen recipient onto the new invoice.
fn copy_recipient_snapshot(conn: &Connection, offer_id: Uuid, invoice_id: Uuid) -> CoreResult<()> {
    conn.execute(
        "DELETE FROM invoice_recipient_snapshots WHERE invoice_id = ?1
         AND EXISTS (SELECT 1 FROM offer_recipient_snapshots WHERE offer_id = ?2)",
        params![invoice_id.to_string(), offer_id.to_string()],
    )?;
    conn.execute(
        "INSERT INTO invoice_recipient_snapshots (invoice_id, name, company_name, street, zip,
            city, country, email, phone, tax_id)
         SELECT ?1, name, company_name, street, zip, city, country, email, phone, tax_id
         FROM offer_recipient_snapshots WHERE offer_id = ?2",
        params![invoice_id.to_string(), offer_id.to_string()],
    )?;
    Ok(())
}

/// Creates a new invoice from the offer in one transaction and marks the offer converted.
///
/// The invoice takes the next number of the invoice series. Its recipient snapshot is copied from
/// the offer snapshot, so later contact edits never change the converted invoice. An empty or
/// already converted offer is rejected and nothing is written.
pub fn convert(conn: &Connection, offer_id: Uuid, now: i64) -> CoreResult<Invoice> {
    // 14 days payment term, matching the invoice form default.
    const DUE_DAYS: i64 = 14;

    let transaction = conn.unchecked_transaction()?;
    let offer =
        find(&transaction, offer_id)?.ok_or_else(|| CoreError::NotFound(offer_id.to_string()))?;
    offer.validate_conversion().map_err(CoreError::Validation)?;

    let number = invoices::next_number(&transaction, now)?;
    let invoice = offer.converted_invoice(number, now, DUE_DAYS);
    invoice.validate().map_err(CoreError::Validation)?;
    invoices::insert_rows(&transaction, &invoice)?;
    copy_recipient_snapshot(&transaction, offer.id, invoice.id)?;

    let changed = transaction.execute(
        "UPDATE offers SET status = 'converted', converted_invoice_id = ?2,
            converted_invoice_number = ?3
         WHERE id = ?1 AND status = 'draft'",
        params![offer.id.to_string(), invoice.id.to_string(), invoice.number,],
    )?;
    if changed == 0 {
        return Err(CoreError::Validation("offer_already_converted".to_string()));
    }
    transaction.commit()?;
    Ok(invoice)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::invoice::InvoiceStatus;
    use crate::domain::offer::OfferStatus;
    use crate::store::Store;

    const NOW: i64 = 1_797_926_400_000;

    fn store_with_contact() -> (Store, Uuid) {
        let store = Store::open_in_memory().expect("store");
        let mut contact = Contact::new(ContactKind::Company, NOW);
        contact.name = Some("Muster GmbH".to_string());
        contact.street = Some("Hauptstraße 1".to_string());
        contact.zip = Some("10115".to_string());
        contact.city = Some("Berlin".to_string());
        store.insert_contact(&contact).expect("contact");
        (store, contact.id)
    }

    fn sample_offer(contact_id: Uuid) -> Offer {
        Offer {
            id: Uuid::new_v4(),
            number: "ANG/2026/0001".to_string(),
            contact_id,
            status: OfferStatus::Draft,
            issued_at: NOW,
            valid_until: NOW + 30 * 86_400_000,
            currency_symbol: "€".to_string(),
            subject: Some("Beratungspaket".to_string()),
            note: Some("Gültig 30 Tage".to_string()),
            converted_invoice_id: None,
            converted_invoice_number: None,
            lines: vec![InvoiceLine {
                description: "Beratung".to_string(),
                quantity_milli: 2_000,
                unit_price: Money::from_cents(10_000),
                tax_rate_bp: 1900,
                discount_bp: 500,
                product_id: None,
            }],
        }
    }

    #[test]
    fn converts_an_offer_into_the_next_invoice_and_marks_it_once() {
        let (store, contact_id) = store_with_contact();
        let offer = sample_offer(contact_id);
        store.insert_offer(&offer).expect("insert");

        let invoice = store.convert_offer(offer.id, NOW).expect("convert");
        assert_eq!(invoice.number, "INV/2026/0001");
        assert_eq!(invoice.status, InvoiceStatus::Draft);
        assert_eq!(invoice.contact_id, contact_id);
        assert_eq!(invoice.lines, offer.lines);
        assert_eq!(invoice.subject, offer.subject);
        assert_eq!(invoice.note, offer.note);
        assert_eq!(invoice.total_gross(), offer.total_gross());
        assert_eq!(
            store.find_invoice(invoice.id).expect("find").unwrap(),
            invoice
        );

        let stored = store.find_offer(offer.id).expect("find").unwrap();
        assert_eq!(stored.number, "ANG/2026/0001");
        assert_eq!(stored.status, OfferStatus::Converted);
        assert_eq!(stored.converted_invoice_id, Some(invoice.id));
        assert_eq!(
            stored.converted_invoice_number.as_deref(),
            Some("INV/2026/0001")
        );

        // The next offer gets the next number of the invoice series.
        let second = store
            .insert_offer_numbered(NOW, |number| Offer {
                id: Uuid::new_v4(),
                number,
                ..sample_offer(contact_id)
            })
            .expect("numbered");
        assert_eq!(second.number, "ANG/2026/0002");
        let next = store.convert_offer(second.id, NOW).expect("second convert");
        assert_eq!(next.number, "INV/2026/0002");
    }

    #[test]
    fn keeps_the_frozen_offer_recipient_after_a_contact_edit() {
        let (store, contact_id) = store_with_contact();
        let offer = sample_offer(contact_id);
        store.insert_offer(&offer).expect("insert");

        let mut contact = store.find_contact(contact_id).expect("find").unwrap();
        contact.name = Some("Neuer Name AG".to_string());
        contact.street = Some("Neue Straße 9".to_string());
        contact.city = Some("Hamburg".to_string());
        store.update_contact(&contact).expect("update");

        let invoice = store.convert_offer(offer.id, NOW).expect("convert");
        let snapshot = store
            .invoice_recipient(&invoice)
            .expect("recipient")
            .expect("snapshot");
        assert_eq!(snapshot.name.as_deref(), Some("Muster GmbH"));
        assert_eq!(snapshot.street.as_deref(), Some("Hauptstraße 1"));
        assert_eq!(snapshot.city.as_deref(), Some("Berlin"));

        let offer_snapshot = store
            .offer_recipient(&offer)
            .expect("recipient")
            .expect("snapshot");
        assert_eq!(offer_snapshot.name.as_deref(), Some("Muster GmbH"));
        let recipients = store.offer_recipients().expect("recipients");
        assert_eq!(
            recipients
                .get(&offer.id)
                .and_then(|contact| contact.name.as_deref()),
            Some("Muster GmbH")
        );
    }

    #[test]
    fn rejects_empty_and_already_converted_offers_without_writing() {
        let (store, contact_id) = store_with_contact();
        let empty = Offer {
            number: "ANG/2026/0000".to_string(),
            lines: Vec::new(),
            ..sample_offer(contact_id)
        };
        store.insert_offer(&empty).expect("insert empty");
        let error = store.convert_offer(empty.id, NOW).unwrap_err();
        assert!(matches!(error, CoreError::Validation(code) if code == "offer_lines_required"));
        assert_eq!(store.list_invoices().expect("invoices").len(), 0);
        assert_eq!(
            store.find_offer(empty.id).expect("find").unwrap().status,
            OfferStatus::Draft
        );

        let offer = sample_offer(contact_id);
        store.insert_offer(&offer).expect("insert");
        store.convert_offer(offer.id, NOW).expect("first convert");
        let error = store.convert_offer(offer.id, NOW).unwrap_err();
        assert!(matches!(error, CoreError::Validation(code) if code == "offer_already_converted"));
        assert_eq!(store.list_invoices().expect("invoices").len(), 1);

        let mut converted = store.find_offer(offer.id).expect("find").unwrap();
        converted.note = Some("Geändert".to_string());
        let error = store.update_offer(&converted).unwrap_err();
        assert!(matches!(error, CoreError::Validation(code) if code == "offer_already_converted"));
    }
}
