//! Persistence for recurring appointment schedules.

use rusqlite::{params, Connection, Row};
use uuid::Uuid;

use crate::domain::appointment::{AppointmentCategory, AppointmentStatus};
use crate::domain::recurring_appointment::{RecurringAppointment, RecurringAppointmentInterval};
use crate::error::{CoreError, CoreResult};

const COLUMNS: &str = "id, name, template_appointment_id, contact_id, title, location, notes,
    category, all_day, status, duration_ms, interval, next_run_at, active, last_run_at,
    last_appointment_id, created_at";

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

fn row_to_schedule(row: &Row<'_>) -> rusqlite::Result<RecurringAppointment> {
    let category_text: String = row.get("category")?;
    let category =
        AppointmentCategory::from_storage(&category_text).ok_or(rusqlite::Error::InvalidQuery)?;
    let status_text: String = row.get("status")?;
    let status =
        AppointmentStatus::from_storage(&status_text).ok_or(rusqlite::Error::InvalidQuery)?;
    let interval_text: String = row.get("interval")?;
    let interval = RecurringAppointmentInterval::from_storage(&interval_text)
        .ok_or(rusqlite::Error::InvalidQuery)?;
    Ok(RecurringAppointment {
        id: uuid_column(row, "id")?,
        name: row.get("name")?,
        template_appointment_id: optional_uuid(row, "template_appointment_id")?,
        contact_id: optional_uuid(row, "contact_id")?,
        title: row.get("title")?,
        location: row.get("location")?,
        notes: row.get("notes")?,
        category,
        all_day: row.get::<_, i64>("all_day")? != 0,
        status,
        duration_ms: row.get("duration_ms")?,
        interval,
        next_run_at: row.get("next_run_at")?,
        active: row.get::<_, i64>("active")? != 0,
        last_run_at: row.get("last_run_at")?,
        last_appointment_id: optional_uuid(row, "last_appointment_id")?,
        created_at: row.get("created_at")?,
    })
}

/// Inserts one recurring appointment schedule.
pub fn insert(conn: &Connection, schedule: &RecurringAppointment) -> CoreResult<()> {
    schedule.validate().map_err(CoreError::Validation)?;
    conn.execute(
        "INSERT INTO recurring_appointments (id, name, template_appointment_id, contact_id,
            title, location, notes, category, all_day, status, duration_ms, interval,
            next_run_at, active, last_run_at, last_appointment_id, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
        params![
            schedule.id.to_string(),
            schedule.name,
            schedule.template_appointment_id.map(|id| id.to_string()),
            schedule.contact_id.map(|id| id.to_string()),
            schedule.title,
            schedule.location,
            schedule.notes,
            schedule.category.as_str(),
            if schedule.all_day { 1_i64 } else { 0_i64 },
            schedule.status.as_str(),
            schedule.duration_ms,
            schedule.interval.as_str(),
            schedule.next_run_at,
            if schedule.active { 1_i64 } else { 0_i64 },
            schedule.last_run_at,
            schedule.last_appointment_id.map(|id| id.to_string()),
            schedule.created_at,
        ],
    )?;
    Ok(())
}

/// Updates one recurring appointment schedule.
pub fn update(conn: &Connection, schedule: &RecurringAppointment) -> CoreResult<()> {
    schedule.validate().map_err(CoreError::Validation)?;
    let changed = conn.execute(
        "UPDATE recurring_appointments SET name = ?2, template_appointment_id = ?3,
            contact_id = ?4, title = ?5, location = ?6, notes = ?7, category = ?8,
            all_day = ?9, status = ?10, duration_ms = ?11, interval = ?12, next_run_at = ?13,
            active = ?14, last_run_at = ?15, last_appointment_id = ?16
         WHERE id = ?1",
        params![
            schedule.id.to_string(),
            schedule.name,
            schedule.template_appointment_id.map(|id| id.to_string()),
            schedule.contact_id.map(|id| id.to_string()),
            schedule.title,
            schedule.location,
            schedule.notes,
            schedule.category.as_str(),
            if schedule.all_day { 1_i64 } else { 0_i64 },
            schedule.status.as_str(),
            schedule.duration_ms,
            schedule.interval.as_str(),
            schedule.next_run_at,
            if schedule.active { 1_i64 } else { 0_i64 },
            schedule.last_run_at,
            schedule.last_appointment_id.map(|id| id.to_string()),
        ],
    )?;
    if changed == 0 {
        return Err(CoreError::NotFound(format!(
            "recurring_appointment {}",
            schedule.id
        )));
    }
    Ok(())
}

/// Deletes one recurring appointment schedule.
pub fn delete(conn: &Connection, id: Uuid) -> CoreResult<()> {
    conn.execute(
        "DELETE FROM recurring_appointments WHERE id = ?1",
        params![id.to_string()],
    )?;
    Ok(())
}

/// Lists all schedules ordered by next run start.
pub fn list(conn: &Connection) -> CoreResult<Vec<RecurringAppointment>> {
    let mut statement = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM recurring_appointments ORDER BY next_run_at ASC, created_at ASC"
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
    use crate::domain::appointment::Appointment;
    use crate::store::Store;

    fn schedule(next_run_at: i64) -> RecurringAppointment {
        RecurringAppointment {
            id: Uuid::new_v4(),
            name: "Team-Meeting wöchentlich".to_string(),
            template_appointment_id: None,
            contact_id: None,
            title: "Team-Meeting".to_string(),
            location: Some("Raum 2".to_string()),
            notes: Some("Agenda im Wiki".to_string()),
            category: AppointmentCategory::Meeting,
            all_day: false,
            status: AppointmentStatus::Scheduled,
            duration_ms: 60 * 60 * 1_000,
            interval: RecurringAppointmentInterval::Weekly,
            next_run_at,
            active: true,
            last_run_at: None,
            last_appointment_id: None,
            created_at: 0,
        }
    }

    #[test]
    fn stores_updates_lists_and_deletes_schedules() {
        let store = Store::open_in_memory().expect("store");
        let mut entry = schedule(100);
        store.insert_recurring_appointment(&entry).expect("insert");
        let listed = store.recurring_appointments().expect("list");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].name, "Team-Meeting wöchentlich");
        assert_eq!(listed[0].location.as_deref(), Some("Raum 2"));
        assert_eq!(listed[0].interval, RecurringAppointmentInterval::Weekly);
        assert_eq!(listed[0].duration_ms, 3_600_000);

        entry.name = "Team-Meeting neu".to_string();
        entry.active = false;
        entry.interval = RecurringAppointmentInterval::Monthly;
        store.update_recurring_appointment(&entry).expect("update");
        let listed = store.recurring_appointments().expect("list");
        assert_eq!(listed[0].name, "Team-Meeting neu");
        assert!(!listed[0].active);
        assert_eq!(listed[0].interval, RecurringAppointmentInterval::Monthly);

        store
            .delete_recurring_appointment(entry.id)
            .expect("delete");
        assert!(store.recurring_appointments().expect("list").is_empty());
    }

    #[test]
    fn run_due_creates_one_appointment_per_elapsed_period_and_advances_the_schedule() {
        let store = Store::open_in_memory().expect("store");
        let start = date::days_from_civil(2026, 1, 15) * 86_400_000 + 9 * 3_600_000;
        let now = date::days_from_civil(2026, 1, 29) * 86_400_000 + 12 * 3_600_000;
        let entry = schedule(start);
        store.insert_recurring_appointment(&entry).expect("insert");

        let created = store.run_recurring_appointments_due(now).expect("run");
        assert_eq!(created.len(), 3);
        assert_eq!(created[0].starts_at, start);
        assert_eq!(created[1].starts_at, start + 7 * 86_400_000);
        assert_eq!(created[2].starts_at, start + 14 * 86_400_000);
        for appointment in &created {
            assert_eq!(appointment.title, "Team-Meeting");
            assert_eq!(appointment.ends_at - appointment.starts_at, 3_600_000);
            assert_eq!(appointment.category, AppointmentCategory::Meeting);
            assert_eq!(appointment.contact_id, None);
            assert_eq!(appointment.validate(), Ok(()));
        }
        let listed = store.recurring_appointments().expect("list");
        assert_eq!(date::civil_from_millis(listed[0].next_run_at), (2026, 2, 5));
        assert_eq!(listed[0].next_run_at.rem_euclid(86_400_000), 9 * 3_600_000);
        assert_eq!(listed[0].last_appointment_id, Some(created[2].id));
        assert_eq!(listed[0].last_run_at, Some(now));
        assert_eq!(store.list_appointments().expect("appointments").len(), 3);

        let again = store
            .run_recurring_appointments_due(now)
            .expect("run again");
        assert!(again.is_empty());
    }

    #[test]
    fn paused_schedules_do_not_run() {
        let store = Store::open_in_memory().expect("store");
        let mut entry = schedule(86_400_000);
        entry.active = false;
        store.insert_recurring_appointment(&entry).expect("insert");
        assert!(store
            .run_recurring_appointments_due(86_400_000)
            .expect("run")
            .is_empty());
        assert!(store.list_appointments().expect("appointments").is_empty());
    }

    #[test]
    fn run_now_creates_an_appointment_and_moves_the_plan_forward() {
        let store = Store::open_in_memory().expect("store");
        let start = date::days_from_civil(2026, 1, 15) * 86_400_000 + 9 * 3_600_000;
        let now = date::days_from_civil(2026, 1, 10) * 86_400_000 + 11 * 3_600_000;
        let entry = schedule(start);
        store.insert_recurring_appointment(&entry).expect("insert");

        let appointment = store
            .run_recurring_appointment_now(entry.id, now)
            .expect("run now");
        assert_eq!(appointment.starts_at, now);
        assert_eq!(appointment.ends_at, now + 3_600_000);
        let listed = store.recurring_appointments().expect("list");
        assert_eq!(listed[0].last_appointment_id, Some(appointment.id));
        assert_eq!(listed[0].last_run_at, Some(now));
        let expected = date::days_from_civil(2026, 1, 22) * 86_400_000 + 9 * 3_600_000;
        assert_eq!(listed[0].next_run_at, expected);
    }

    #[test]
    fn conflicting_timed_occurrence_is_skipped_but_schedule_advances() {
        let store = Store::open_in_memory().expect("store");
        let start = date::days_from_civil(2026, 1, 15) * 86_400_000 + 9 * 3_600_000;
        let entry = schedule(start);
        store.insert_recurring_appointment(&entry).expect("insert");
        store
            .insert_appointment(&Appointment {
                id: Uuid::new_v4(),
                contact_id: None,
                title: "Bestehender Termin".to_string(),
                location: None,
                notes: None,
                category: AppointmentCategory::Customer,
                all_day: false,
                status: AppointmentStatus::Confirmed,
                starts_at: start,
                ends_at: start + 30 * 60 * 1_000,
                created_at: 0,
                updated_at: 0,
            })
            .expect("existing");

        let now = date::days_from_civil(2026, 1, 15) * 86_400_000 + 12 * 3_600_000;
        let created = store.run_recurring_appointments_due(now).expect("run");
        assert!(created.is_empty());
        let listed = store.recurring_appointments().expect("list");
        assert_eq!(
            date::civil_from_millis(listed[0].next_run_at),
            (2026, 1, 22)
        );
        assert_eq!(listed[0].last_run_at, Some(now));
        assert_eq!(listed[0].last_appointment_id, None);
        assert_eq!(store.list_appointments().expect("appointments").len(), 1);
    }

    #[test]
    fn manual_run_rejects_a_conflicting_slot_without_touching_the_schedule() {
        let store = Store::open_in_memory().expect("store");
        let start = date::days_from_civil(2026, 1, 15) * 86_400_000 + 9 * 3_600_000;
        let entry = schedule(start);
        store.insert_recurring_appointment(&entry).expect("insert");
        let now = date::days_from_civil(2026, 1, 10) * 86_400_000 + 11 * 3_600_000;
        store
            .insert_appointment(&Appointment {
                id: Uuid::new_v4(),
                contact_id: None,
                title: "Bestehender Termin".to_string(),
                location: None,
                notes: None,
                category: AppointmentCategory::Customer,
                all_day: false,
                status: AppointmentStatus::Confirmed,
                starts_at: now,
                ends_at: now + 30 * 60 * 1_000,
                created_at: 0,
                updated_at: 0,
            })
            .expect("existing");

        match store.run_recurring_appointment_now(entry.id, now) {
            Err(CoreError::Validation(code)) => assert_eq!(code, "appointments_error_conflict"),
            other => panic!("expected conflict, got {other:?}"),
        }
        assert_eq!(store.list_appointments().expect("appointments").len(), 1);
        let listed = store.recurring_appointments().expect("list");
        assert_eq!(listed[0].next_run_at, start);
        assert_eq!(listed[0].last_appointment_id, None);
    }
}
