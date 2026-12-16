//! Planned practice appointments of the therapy appointments tab.

use socdof_core::domain::therapy::{TherapyAppointment, TherapyAppointmentStatus, TherapyClient};
use socdof_core::money::Money;
use socdof_core::store::Store;
use uuid::Uuid;

const NOW: i64 = 1_767_225_600_000;

fn client(store: &Store) -> TherapyClient {
    let mut client = TherapyClient::new(NOW);
    client.name = "Anna Praxis".to_string();
    client.hourly_rate = Money::from_cents(9_000);
    store.insert_therapy_client(&client).expect("client");
    client
}

fn appointment(client_id: Uuid) -> TherapyAppointment {
    TherapyAppointment {
        id: Uuid::new_v4(),
        client_id,
        date: "2026-12-20".to_string(),
        time: "14:30".to_string(),
        status: TherapyAppointmentStatus::Scheduled,
        notes: "Praxisraum 1".to_string(),
        created_at: NOW,
        updated_at: NOW,
    }
}

#[test]
fn appointments_roundtrip_in_date_order() {
    let store = Store::open_in_memory().expect("store");
    let client = client(&store);
    let mut first = appointment(client.id);
    first.date = "2026-12-22".to_string();
    let mut second = appointment(client.id);
    second.date = "2026-12-20".to_string();
    second.status = TherapyAppointmentStatus::Attended;
    store.insert_therapy_appointment(&first).expect("first");
    store.insert_therapy_appointment(&second).expect("second");

    let loaded = store.therapy_appointments().expect("list");
    assert_eq!(loaded.len(), 2);
    assert_eq!(loaded[0].id, second.id);
    assert_eq!(loaded[1].id, first.id);
    assert_eq!(loaded[0].status, TherapyAppointmentStatus::Attended);
}

#[test]
fn appointments_are_updated_and_deleted() {
    let store = Store::open_in_memory().expect("store");
    let client = client(&store);
    let mut saved = appointment(client.id);
    store.insert_therapy_appointment(&saved).expect("insert");

    saved.status = TherapyAppointmentStatus::Cancelled;
    saved.notes = "Abgesagt".to_string();
    saved.updated_at = NOW + 1_000;
    store.update_therapy_appointment(&saved).expect("update");
    let loaded = store.therapy_appointments().expect("list");
    assert_eq!(loaded, vec![saved.clone()]);

    store.delete_therapy_appointment(saved.id).expect("delete");
    assert!(store.therapy_appointments().expect("empty").is_empty());
}

#[test]
fn invalid_appointments_are_rejected() {
    let store = Store::open_in_memory().expect("store");
    let client = client(&store);
    let mut bad = appointment(client.id);
    bad.date = "20.12.2026".to_string();
    assert!(store.insert_therapy_appointment(&bad).is_err());
    bad.date = "2026-12-20".to_string();
    bad.time = "ab:cd".to_string();
    assert!(store.insert_therapy_appointment(&bad).is_err());
}
