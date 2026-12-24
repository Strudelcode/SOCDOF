//! Contact history sums, trip links and the recipient snapshot taken when a document is created.

use socdof_core::domain::contact::{Contact, ContactKind};
use socdof_core::domain::contact_history::ContactHistoryKind;
use socdof_core::domain::fleet::{FleetTrip, FleetVehicle};
use socdof_core::domain::invoice::{Invoice, InvoiceLine, InvoiceStatus};
use socdof_core::domain::offer::{Offer, OfferStatus};
use socdof_core::money::Money;
use socdof_core::store::Store;
use uuid::Uuid;

/// 2026-12-01 00:00 UTC.
const NOW: i64 = 1_796_083_200_000;
const DAY: i64 = 86_400_000;

fn contact(store: &Store, name: &str) -> Contact {
    let mut contact = Contact::new(ContactKind::Company, NOW);
    contact.name = Some(name.to_string());
    contact.company_name = Some(name.to_string());
    contact.street = Some("Hauptstraße 1".to_string());
    contact.zip = Some("10115".to_string());
    contact.city = Some("Berlin".to_string());
    store.insert_contact(&contact).expect("contact");
    contact
}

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

fn invoice(contact: &Contact, number: &str, status: InvoiceStatus, day: i64) -> Invoice {
    Invoice {
        id: Uuid::new_v4(),
        number: number.to_string(),
        contact_id: contact.id,
        status,
        issued_at: NOW + day * DAY,
        due_at: NOW + (day + 14) * DAY,
        currency_symbol: "€".to_string(),
        note: None,
        subject: None,
        sdi: Default::default(),
        channel: Default::default(),
        tax_total_override_cents: None,
        lines: vec![line(10_000)],
    }
}

fn offer(contact: &Contact, number: &str, status: OfferStatus, day: i64) -> Offer {
    Offer {
        id: Uuid::new_v4(),
        number: number.to_string(),
        contact_id: contact.id,
        status,
        issued_at: NOW + day * DAY,
        valid_until: NOW + (day + 30) * DAY,
        currency_symbol: "€".to_string(),
        subject: None,
        note: None,
        converted_invoice_id: None,
        converted_invoice_number: None,
        lines: vec![line(10_000)],
    }
}

fn trip(contact_id: Option<Uuid>, vehicle_id: Uuid, date: &str, km: i64) -> FleetTrip {
    FleetTrip {
        id: Uuid::new_v4(),
        vehicle_id,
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
        contact_id,
        start_km: 1_000,
        end_km: 1_000 + km,
        distance_km: km,
        notes: String::new(),
        created_at: NOW,
    }
}

fn vehicle(contact_id: Option<Uuid>) -> FleetVehicle {
    FleetVehicle {
        id: Uuid::new_v4(),
        license_plate: "BZ 101".to_string(),
        make: "VW".to_string(),
        model: "Bus".to_string(),
        vehicle_type: "van".to_string(),
        fuel_type: "diesel".to_string(),
        vin: String::new(),
        current_odometer: 1_000,
        assigned_driver: "Ada".to_string(),
        contact_id,
        year: Some(2020),
        next_inspection_due: String::new(),
        notes: String::new(),
        status: "active".to_string(),
        created_at: NOW,
    }
}

#[test]
fn history_sums_paid_and_open_invoices_and_orders_entries_newest_first() {
    let store = Store::open_in_memory().expect("store");
    let customer = contact(&store, "Muster GmbH");
    let other = contact(&store, "Andere AG");

    store
        .insert_invoice(&invoice(&customer, "INV/2026/0001", InvoiceStatus::Paid, 1))
        .expect("invoice");
    store
        .insert_invoice(&invoice(&customer, "INV/2026/0002", InvoiceStatus::Sent, 2))
        .expect("invoice");
    store
        .insert_invoice(&invoice(
            &customer,
            "INV/2026/0003",
            InvoiceStatus::Overdue,
            3,
        ))
        .expect("invoice");
    store
        .insert_invoice(&invoice(
            &customer,
            "INV/2026/0004",
            InvoiceStatus::Draft,
            4,
        ))
        .expect("invoice");
    store
        .insert_invoice(&invoice(
            &customer,
            "INV/2026/0005",
            InvoiceStatus::Cancelled,
            5,
        ))
        .expect("invoice");
    store
        .insert_invoice(&invoice(&other, "INV/2026/0006", InvoiceStatus::Paid, 6))
        .expect("invoice");
    store
        .insert_offer(&offer(&customer, "ANG/2026/0001", OfferStatus::Draft, 6))
        .expect("offer");
    store
        .insert_offer(&offer(&other, "ANG/2026/0002", OfferStatus::Draft, 7))
        .expect("offer");

    let linked_vehicle = vehicle(Some(customer.id));
    let plain_vehicle = vehicle(None);
    store
        .insert_fleet_vehicle(&linked_vehicle)
        .expect("vehicle");
    store.insert_fleet_vehicle(&plain_vehicle).expect("vehicle");
    store
        .insert_fleet_trip(&trip(None, linked_vehicle.id, "2026-12-10", 100))
        .expect("trip");
    store
        .insert_fleet_trip(&trip(Some(customer.id), plain_vehicle.id, "2026-12-12", 50))
        .expect("trip");
    store
        .insert_fleet_trip(&trip(None, plain_vehicle.id, "2026-12-20", 10))
        .expect("trip");

    let history = store.contact_history(customer.id).expect("history");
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
        ]
    );
    let trips: Vec<_> = history
        .entries
        .iter()
        .filter(|entry| entry.kind == ContactHistoryKind::Trip)
        .collect();
    assert_eq!(
        trips.len(),
        2,
        "the unrelated trip is not part of the history"
    );
    assert_eq!(trips[0].amount_cents, 1_500, "30 cents per kilometre");
    assert_eq!(history.entries[0].search_text, "BZ 101");
    assert_eq!(
        history.last_activity_millis,
        Some(socdof_core::date::days_from_civil(2026, 12, 12) * DAY)
    );
}

#[test]
fn snapshot_freezes_recipient_when_invoice_and_offer_are_created() {
    let store = Store::open_in_memory().expect("store");
    let customer = contact(&store, "Muster GmbH");
    let invoice = invoice(&customer, "INV/2026/0001", InvoiceStatus::Draft, 1);
    let offer = offer(&customer, "ANG/2026/0001", OfferStatus::Draft, 1);
    store.insert_invoice(&invoice).expect("invoice");
    store.insert_offer(&offer).expect("offer");

    let mut edited = store.find_contact(customer.id).expect("find").unwrap();
    edited.name = Some("Neuer Name AG".to_string());
    edited.company_name = Some("Neuer Name AG".to_string());
    edited.street = Some("Neue Straße 9".to_string());
    edited.city = Some("Hamburg".to_string());
    store.update_contact(&edited).expect("update");

    let invoice_snapshot = store
        .invoice_recipient(&invoice)
        .expect("recipient")
        .expect("invoice snapshot at creation");
    assert_eq!(invoice_snapshot.name.as_deref(), Some("Muster GmbH"));
    assert_eq!(invoice_snapshot.street.as_deref(), Some("Hauptstraße 1"));
    assert_eq!(invoice_snapshot.city.as_deref(), Some("Berlin"));

    let offer_snapshot = store
        .offer_recipient(&offer)
        .expect("recipient")
        .expect("offer snapshot at creation");
    assert_eq!(offer_snapshot.name.as_deref(), Some("Muster GmbH"));
    assert_eq!(offer_snapshot.street.as_deref(), Some("Hauptstraße 1"));
    assert_eq!(offer_snapshot.city.as_deref(), Some("Berlin"));
}
