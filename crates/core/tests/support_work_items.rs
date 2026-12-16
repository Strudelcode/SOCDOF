//! Service positions (work items) of a support ticket: persistence, completion and attachments.

use socdof_core::domain::support::{
    SupportTicket, SupportWorkAttachment, SupportWorkItem, TicketPriority, TicketStatus,
};
use socdof_core::store::Store;
use uuid::Uuid;

const NOW: i64 = 1_767_225_600_000;

fn ticket(store: &Store) -> SupportTicket {
    let ticket = SupportTicket {
        id: Uuid::new_v4(),
        contact_id: None,
        subject: "Drucker streikt".to_string(),
        description: "Kein Ausdruck aus der Kasse".to_string(),
        status: TicketStatus::Open,
        priority: TicketPriority::High,
        created_at: NOW,
        updated_at: NOW,
        closed_at: None,
    };
    store.insert_support_ticket(&ticket).expect("ticket");
    ticket
}

fn attachment(name: &str, data: &[u8]) -> SupportWorkAttachment {
    SupportWorkAttachment {
        id: Uuid::new_v4(),
        name: name.to_string(),
        mime: "application/pdf".to_string(),
        size_bytes: data.len() as i64,
        category: "pdf".to_string(),
        data: data.to_vec(),
        created_at: NOW,
    }
}

fn work_item(ticket_id: Uuid, title: &str, price_cents: i64) -> SupportWorkItem {
    SupportWorkItem {
        id: Uuid::new_v4(),
        ticket_id,
        title: title.to_string(),
        description: "Vor Ort geprüft".to_string(),
        price_cents,
        is_completed: false,
        completed_at: None,
        is_document_only: false,
        attachments: Vec::new(),
        created_at: NOW,
        updated_at: NOW,
    }
}

#[test]
fn work_items_round_trip_with_their_attachments_and_totals() {
    let store = Store::open_in_memory().expect("store");
    let ticket = ticket(&store);

    let mut first = work_item(ticket.id, "Anfahrt", 4_500);
    first
        .attachments
        .push(attachment("bericht.pdf", b"%PDF-1.4 test"));
    let second = work_item(ticket.id, "Ersatzteil", 12_900);
    store.insert_support_work_item(&first).expect("first");
    store.insert_support_work_item(&second).expect("second");

    let items = store.support_work_items(ticket.id).expect("items");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].title, "Anfahrt");
    assert_eq!(items[0].price_cents, 4_500);
    assert_eq!(items[0].attachments.len(), 1);
    assert_eq!(items[0].attachments[0].name, "bericht.pdf");
    assert_eq!(items[0].attachments[0].data, b"%PDF-1.4 test");
    assert_eq!(SupportWorkItem::total_cents(&items), 17_400);

    // Editing keeps the id and the attachments, and the new values come back from the store.
    let mut edited = items[0].clone();
    edited.title = "Anfahrt und Diagnose".to_string();
    edited.price_cents = 5_000;
    edited.is_document_only = true;
    store.update_support_work_item(&edited).expect("update");
    let items = store.support_work_items(ticket.id).expect("items");
    assert_eq!(items[0].title, "Anfahrt und Diagnose");
    assert_eq!(items[0].price_cents, 5_000);
    assert!(items[0].is_document_only);
    assert_eq!(items[0].attachments.len(), 1);
}

#[test]
fn completing_a_work_item_sets_and_clears_the_completion_time() {
    let store = Store::open_in_memory().expect("store");
    let ticket = ticket(&store);
    let item = work_item(ticket.id, "Software neu starten", 0);
    store.insert_support_work_item(&item).expect("item");

    store
        .set_support_work_item_completed(item.id, true, NOW + 60_000)
        .expect("done");
    let items = store.support_work_items(ticket.id).expect("items");
    assert!(items[0].is_completed);
    assert_eq!(items[0].completed_at, Some(NOW + 60_000));

    store
        .set_support_work_item_completed(item.id, false, NOW + 120_000)
        .expect("open");
    let items = store.support_work_items(ticket.id).expect("items");
    assert!(!items[0].is_completed);
    assert_eq!(items[0].completed_at, None);
}

#[test]
fn deleting_a_ticket_removes_its_work_items_and_attachments() {
    let store = Store::open_in_memory().expect("store");
    let ticket = ticket(&store);
    let mut item = work_item(ticket.id, "Beleg", 0);
    item.attachments.push(attachment("beleg.pdf", b"data"));
    store.insert_support_work_item(&item).expect("item");

    store.delete_support_ticket(ticket.id).expect("delete");
    assert!(store
        .support_work_items(ticket.id)
        .expect("items")
        .is_empty());
}

#[test]
fn a_work_item_needs_a_title_or_an_attachment_and_no_negative_price() {
    let store = Store::open_in_memory().expect("store");
    let ticket = ticket(&store);

    let mut item = work_item(ticket.id, "  ", 0);
    assert!(store
        .insert_support_work_item(&item)
        .unwrap_err()
        .to_string()
        .ends_with("work_item_title_required"));

    item.title = "Beleg".to_string();
    item.attachments.push(attachment("beleg.pdf", b"data"));
    store
        .insert_support_work_item(&item)
        .expect("attachment counts as content");

    let mut negative = work_item(ticket.id, "Rabatt", -1);
    negative.attachments.clear();
    assert!(store
        .insert_support_work_item(&negative)
        .unwrap_err()
        .to_string()
        .ends_with("work_item_price_invalid"));
}
