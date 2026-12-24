//! Contact history: invoices, offers and fleet trips of one contact.
//!
//! The history is derived from the stored documents and trips, newest first. A trip belongs to a
//! contact when the trip itself names the contact or when its vehicle does (the vehicle carries a
//! billing contact). The aggregates follow the contact detail of the reference: paid invoices count
//! as revenue, open invoices (sent or overdue) as open amounts.

use uuid::Uuid;

use crate::date::days_from_civil;
use crate::domain::fleet::{FleetTrip, FleetVehicle};
use crate::domain::invoice::{Invoice, InvoiceStatus};
use crate::domain::offer::{Offer, OfferStatus};

/// Milliseconds of one day, used to sort trip dates with document dates.
const DAY_MS: i64 = 86_400_000;

/// Kind of one history entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ContactHistoryKind {
    /// A customer invoice.
    Invoice,
    /// A customer offer.
    Offer,
    /// A fleet logbook trip.
    Trip,
}

impl ContactHistoryKind {
    /// Catalogue key of the type label.
    pub fn label_key(self) -> &'static str {
        match self {
            ContactHistoryKind::Invoice => "contacts_history_type_invoice",
            ContactHistoryKind::Offer => "contacts_history_type_offer",
            ContactHistoryKind::Trip => "contacts_history_type_trip",
        }
    }
}

/// One row of the contact history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactHistoryEntry {
    /// Document or trip kind.
    pub kind: ContactHistoryKind,
    /// Identifier of the invoice, offer or trip.
    pub id: Uuid,
    /// Invoice or offer number, or the licence plate of a trip.
    pub number: String,
    /// Date of the entry in milliseconds since the Unix epoch.
    pub date_millis: i64,
    /// Gross amount in cents; for trips the kilometre allowance.
    pub amount_cents: i64,
    /// Currency symbol of the amount.
    pub currency_symbol: String,
    /// Catalogue key of the status label.
    pub status_key: &'static str,
    /// Text the owning module list can search for to show this record.
    pub search_text: String,
}

/// Invoices, offers and trips of one contact with their aggregates.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContactHistory {
    /// Entries ordered newest first.
    pub entries: Vec<ContactHistoryEntry>,
    /// Gross sum of paid invoices in cents.
    pub total_revenue_cents: i64,
    /// Gross sum of sent and overdue invoices in cents.
    pub open_amount_cents: i64,
    /// Number of invoices of the contact.
    pub invoice_count: usize,
    /// Date of the newest entry in milliseconds since the Unix epoch.
    pub last_activity_millis: Option<i64>,
}

/// Catalogue key of the status label of an invoice.
pub fn invoice_status_key(status: InvoiceStatus) -> &'static str {
    match status {
        InvoiceStatus::Draft => "invoices_status_draft",
        InvoiceStatus::Sent => "invoices_status_sent",
        InvoiceStatus::Paid => "invoices_status_paid",
        InvoiceStatus::Overdue => "invoices_status_overdue",
        InvoiceStatus::Cancelled => "invoices_status_cancelled",
    }
}

/// Catalogue key of the status label of an offer.
pub fn offer_status_key(status: OfferStatus) -> &'static str {
    match status {
        OfferStatus::Draft => "offers_status_draft",
        OfferStatus::Converted => "offers_status_converted",
    }
}

/// Catalogue key of the purpose label of a trip.
pub fn trip_status_key(purpose: &str) -> &'static str {
    match purpose {
        "private" => "fleet_purpose_private",
        "commute" => "fleet_purpose_commute",
        _ => "fleet_purpose_business",
    }
}

/// Parses a `YYYY-MM-DD` date to milliseconds at UTC midnight.
fn iso_date_millis(date: &str) -> Option<i64> {
    let mut parts = date.trim().split('-');
    let year: i64 = parts.next()?.parse().ok()?;
    let month: u32 = parts.next()?.parse().ok()?;
    let day: u32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some(days_from_civil(year, month, day) * DAY_MS)
}

/// Builds the history of one contact from stored documents and trips.
pub fn build_contact_history(
    contact_id: Uuid,
    invoices: &[Invoice],
    offers: &[Offer],
    trips: &[FleetTrip],
    vehicles: &[FleetVehicle],
) -> ContactHistory {
    let mut history = ContactHistory::default();

    for invoice in invoices
        .iter()
        .filter(|invoice| invoice.contact_id == contact_id)
    {
        let gross = invoice.total_gross().cents();
        history.invoice_count += 1;
        match invoice.status {
            InvoiceStatus::Paid => history.total_revenue_cents += gross,
            InvoiceStatus::Sent | InvoiceStatus::Overdue => history.open_amount_cents += gross,
            InvoiceStatus::Draft | InvoiceStatus::Cancelled => {}
        }
        history.entries.push(ContactHistoryEntry {
            kind: ContactHistoryKind::Invoice,
            id: invoice.id,
            number: invoice.number.clone(),
            date_millis: invoice.issued_at,
            amount_cents: gross,
            currency_symbol: invoice.currency_symbol.clone(),
            status_key: invoice_status_key(invoice.status),
            search_text: invoice.number.clone(),
        });
    }

    for offer in offers.iter().filter(|offer| offer.contact_id == contact_id) {
        history.entries.push(ContactHistoryEntry {
            kind: ContactHistoryKind::Offer,
            id: offer.id,
            number: offer.number.clone(),
            date_millis: offer.issued_at,
            amount_cents: offer.total_gross().cents(),
            currency_symbol: offer.currency_symbol.clone(),
            status_key: offer_status_key(offer.status),
            search_text: offer.number.clone(),
        });
    }

    for trip in trips {
        let linked_directly = trip.contact_id == Some(contact_id);
        let linked_by_vehicle = vehicles
            .iter()
            .any(|vehicle| vehicle.id == trip.vehicle_id && vehicle.contact_id == Some(contact_id));
        if !linked_directly && !linked_by_vehicle {
            continue;
        }
        let plate = trip.vehicle_plate.trim();
        let reason = trip.reason.trim();
        let number = if !plate.is_empty() {
            plate.to_string()
        } else if !reason.is_empty() {
            reason.to_string()
        } else {
            "–".to_string()
        };
        let search_text = if !plate.is_empty() {
            plate.to_string()
        } else if !reason.is_empty() {
            reason.to_string()
        } else {
            trip.end_location.trim().to_string()
        };
        let date_millis = iso_date_millis(&trip.date).unwrap_or(trip.created_at);
        history.entries.push(ContactHistoryEntry {
            kind: ContactHistoryKind::Trip,
            id: trip.id,
            number,
            date_millis,
            amount_cents: trip.allowance_cents(),
            currency_symbol: "€".to_string(),
            status_key: trip_status_key(&trip.purpose),
            search_text,
        });
    }

    history.entries.sort_by(|a, b| {
        b.date_millis
            .cmp(&a.date_millis)
            .then_with(|| a.kind.cmp(&b.kind))
            .then_with(|| a.number.cmp(&b.number))
            .then_with(|| a.id.cmp(&b.id))
    });
    history.last_activity_millis = history.entries.first().map(|entry| entry.date_millis);
    history
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::fleet::{FleetTrip, FleetVehicle};
    use crate::domain::invoice::{Invoice, InvoiceLine, InvoiceStatus};
    use crate::domain::offer::{Offer, OfferStatus};
    use crate::money::Money;

    /// 2026-12-01 00:00 UTC, so document days and trip dates share one order.
    const NOW: i64 = 1_796_083_200_000;

    fn line(cents: i64) -> InvoiceLine {
        InvoiceLine {
            description: "Beratung".to_string(),
            quantity_milli: 1_000,
            unit_price: Money::from_cents(cents),
            tax_rate_bp: 1900,
            discount_bp: 0,
            product_id: None,
        }
    }

    fn invoice(id: Uuid, number: &str, contact: Uuid, status: InvoiceStatus, day: i64) -> Invoice {
        Invoice {
            id,
            number: number.to_string(),
            contact_id: contact,
            status,
            issued_at: NOW + day * DAY_MS,
            due_at: NOW + (day + 14) * DAY_MS,
            currency_symbol: "€".to_string(),
            note: None,
            subject: None,
            sdi: Default::default(),
            channel: Default::default(),
            tax_total_override_cents: None,
            lines: vec![line(10_000)],
        }
    }

    fn offer(id: Uuid, number: &str, contact: Uuid, status: OfferStatus, day: i64) -> Offer {
        Offer {
            id,
            number: number.to_string(),
            contact_id: contact,
            status,
            issued_at: NOW + day * DAY_MS,
            valid_until: NOW + (day + 30) * DAY_MS,
            currency_symbol: "€".to_string(),
            subject: None,
            note: None,
            converted_invoice_id: None,
            converted_invoice_number: None,
            lines: vec![line(10_000)],
        }
    }

    fn trip(id: Uuid, vehicle: Uuid, contact: Option<Uuid>, date: &str, km: i64) -> FleetTrip {
        FleetTrip {
            id,
            vehicle_id: vehicle,
            vehicle_plate: "BZ 101".to_string(),
            driver: "Ada".to_string(),
            date: date.to_string(),
            start_time: "08:00".to_string(),
            end_time: "09:00".to_string(),
            start_location: "Büro".to_string(),
            end_location: "Kunde".to_string(),
            purpose: "business".to_string(),
            reason: "Besuch".to_string(),
            customer_name: "Muster GmbH".to_string(),
            contact_id: contact,
            start_km: 1_000,
            end_km: 1_000 + km,
            distance_km: km,
            notes: String::new(),
            created_at: NOW,
        }
    }

    fn vehicle(id: Uuid, contact: Option<Uuid>) -> FleetVehicle {
        FleetVehicle {
            id,
            license_plate: "BZ 101".to_string(),
            make: "VW".to_string(),
            model: "Bus".to_string(),
            vehicle_type: "van".to_string(),
            fuel_type: "diesel".to_string(),
            vin: String::new(),
            current_odometer: 1_000,
            assigned_driver: "Ada".to_string(),
            contact_id: contact,
            year: Some(2020),
            next_inspection_due: String::new(),
            notes: String::new(),
            status: "active".to_string(),
            created_at: NOW,
        }
    }

    #[test]
    fn history_sums_paid_and_open_invoices_and_orders_entries_newest_first() {
        let contact = Uuid::new_v4();
        let other = Uuid::new_v4();
        let invoices = vec![
            invoice(
                Uuid::from_u128(1),
                "INV/2026/0001",
                contact,
                InvoiceStatus::Paid,
                1,
            ),
            invoice(
                Uuid::from_u128(2),
                "INV/2026/0002",
                contact,
                InvoiceStatus::Sent,
                2,
            ),
            invoice(
                Uuid::from_u128(3),
                "INV/2026/0003",
                contact,
                InvoiceStatus::Overdue,
                3,
            ),
            invoice(
                Uuid::from_u128(4),
                "INV/2026/0004",
                contact,
                InvoiceStatus::Draft,
                4,
            ),
            invoice(
                Uuid::from_u128(5),
                "INV/2026/0005",
                contact,
                InvoiceStatus::Cancelled,
                5,
            ),
            invoice(
                Uuid::from_u128(6),
                "INV/2026/0006",
                other,
                InvoiceStatus::Paid,
                6,
            ),
        ];
        let offers = vec![
            offer(
                Uuid::from_u128(7),
                "ANG/2026/0001",
                contact,
                OfferStatus::Draft,
                6,
            ),
            offer(
                Uuid::from_u128(8),
                "ANG/2026/0002",
                other,
                OfferStatus::Draft,
                7,
            ),
        ];
        let vehicle_contact = vehicle(Uuid::from_u128(9), Some(contact));
        let vehicle_plain = vehicle(Uuid::from_u128(10), None);
        let trips = vec![
            trip(
                Uuid::from_u128(11),
                vehicle_contact.id,
                None,
                "2026-12-10",
                100,
            ),
            trip(
                Uuid::from_u128(12),
                vehicle_plain.id,
                Some(contact),
                "2026-12-12",
                50,
            ),
            trip(
                Uuid::from_u128(13),
                vehicle_plain.id,
                None,
                "2026-12-20",
                10,
            ),
        ];

        let history = build_contact_history(
            contact,
            &invoices,
            &offers,
            &trips,
            &[vehicle_contact, vehicle_plain],
        );

        // 10_000 net + 19 % tax = 11_900 gross per document; trips pay 30 cents per kilometre.
        assert_eq!(history.total_revenue_cents, 11_900);
        assert_eq!(history.open_amount_cents, 23_800);
        assert_eq!(history.invoice_count, 5);
        assert_eq!(history.entries.len(), 8);
        let order: Vec<&str> = history
            .entries
            .iter()
            .map(|entry| entry.number.as_str())
            .collect();
        assert_eq!(
            order,
            vec![
                "BZ 101",
                "BZ 101",
                "ANG/2026/0001",
                "INV/2026/0005",
                "INV/2026/0004",
                "INV/2026/0003",
                "INV/2026/0002",
                "INV/2026/0001",
            ],
            "newest entry first"
        );
        assert_eq!(
            history.entries[0].date_millis,
            iso_date_millis("2026-12-12").unwrap()
        );
        assert_eq!(history.entries[0].status_key, "fleet_purpose_business");
        assert_eq!(history.entries[0].amount_cents, 1_500);
        assert_eq!(history.entries[0].search_text, "BZ 101");
        let trip_entries = history
            .entries
            .iter()
            .filter(|entry| entry.kind == ContactHistoryKind::Trip)
            .count();
        assert_eq!(
            trip_entries, 2,
            "the unrelated trip is not part of the history"
        );
        assert_eq!(
            history.last_activity_millis,
            Some(iso_date_millis("2026-12-12").unwrap())
        );
    }

    #[test]
    fn an_empty_history_has_zero_sums_and_no_last_activity() {
        let history = build_contact_history(Uuid::new_v4(), &[], &[], &[], &[]);
        assert!(history.entries.is_empty());
        assert_eq!(history.total_revenue_cents, 0);
        assert_eq!(history.open_amount_cents, 0);
        assert_eq!(history.invoice_count, 0);
        assert_eq!(history.last_activity_millis, None);
    }
}
