//! Recurring appointment schedules: a stored appointment template that creates calendar
//! appointments on a fixed weekly, monthly, quarterly or yearly cadence.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::appointment::{Appointment, AppointmentCategory, AppointmentStatus};
use crate::domain::recurring_invoice::add_months_clamped;

/// Cadence of a recurring appointment schedule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecurringAppointmentInterval {
    /// Every week.
    Weekly,
    /// Every month.
    Monthly,
    /// Every three months.
    Quarterly,
    /// Every twelve months.
    Yearly,
}

impl RecurringAppointmentInterval {
    /// Stable storage representation.
    pub fn as_str(self) -> &'static str {
        match self {
            RecurringAppointmentInterval::Weekly => "weekly",
            RecurringAppointmentInterval::Monthly => "monthly",
            RecurringAppointmentInterval::Quarterly => "quarterly",
            RecurringAppointmentInterval::Yearly => "yearly",
        }
    }

    /// Parses the storage representation.
    pub fn from_storage(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "weekly" => Some(RecurringAppointmentInterval::Weekly),
            "monthly" => Some(RecurringAppointmentInterval::Monthly),
            "quarterly" => Some(RecurringAppointmentInterval::Quarterly),
            "yearly" => Some(RecurringAppointmentInterval::Yearly),
            _ => None,
        }
    }

    /// Catalogue key of the interval label.
    pub fn label_key(self) -> &'static str {
        match self {
            RecurringAppointmentInterval::Weekly => "recurring_interval_weekly",
            RecurringAppointmentInterval::Monthly => "recurring_interval_monthly",
            RecurringAppointmentInterval::Quarterly => "recurring_interval_quarterly",
            RecurringAppointmentInterval::Yearly => "recurring_interval_yearly",
        }
    }

    /// All intervals in display order.
    pub fn all() -> [Self; 4] {
        [
            RecurringAppointmentInterval::Weekly,
            RecurringAppointmentInterval::Monthly,
            RecurringAppointmentInterval::Quarterly,
            RecurringAppointmentInterval::Yearly,
        ]
    }
}

/// A stored recurring appointment schedule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecurringAppointment {
    /// Stable identifier.
    pub id: Uuid,
    /// Display name of the series.
    pub name: String,
    /// Appointment the schedule was copied from, when still known.
    pub template_appointment_id: Option<Uuid>,
    /// Customer or supplier copied from the template appointment.
    pub contact_id: Option<Uuid>,
    /// Title copied from the template appointment.
    pub title: String,
    /// Room, address or link copied from the template appointment.
    pub location: Option<String>,
    /// Free text notes copied from the template appointment.
    pub notes: Option<String>,
    /// Colour-coded kind copied from the template appointment.
    #[serde(default)]
    pub category: AppointmentCategory,
    /// Whether generated appointments fill whole days.
    pub all_day: bool,
    /// Lifecycle state of generated appointments.
    pub status: AppointmentStatus,
    /// Length of one generated appointment in milliseconds.
    pub duration_ms: i64,
    /// Cadence of the series.
    pub interval: RecurringAppointmentInterval,
    /// Start of the next generated appointment in milliseconds since the Unix epoch.
    pub next_run_at: i64,
    /// Whether due runs create appointments.
    pub active: bool,
    /// Time of the last run in milliseconds since the Unix epoch.
    pub last_run_at: Option<i64>,
    /// Last appointment created by this schedule.
    pub last_appointment_id: Option<Uuid>,
    /// Creation time in milliseconds since the Unix epoch.
    pub created_at: i64,
}

impl RecurringAppointment {
    /// Validates the schedule before it is stored or used to create an appointment.
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("recurring_appointment_name_required".to_string());
        }
        if self.title.trim().is_empty() {
            return Err("recurring_appointment_title_required".to_string());
        }
        if self.next_run_at <= 0 {
            return Err("recurring_appointment_start_required".to_string());
        }
        if self.duration_ms <= 0 {
            return Err("recurring_appointment_duration_invalid".to_string());
        }
        Ok(())
    }

    /// Builds a new appointment starting at `starts_at`. Creation and update time are the run
    /// time, so the calendar history shows when the series produced the entry.
    pub fn appointment_at(&self, starts_at: i64, now: i64) -> Appointment {
        Appointment {
            id: Uuid::new_v4(),
            contact_id: self.contact_id,
            title: self.title.clone(),
            location: self.location.clone(),
            notes: self.notes.clone(),
            category: self.category,
            all_day: self.all_day,
            status: self.status,
            starts_at,
            ends_at: starts_at + self.duration_ms,
            created_at: now,
            updated_at: now,
        }
    }

    /// Next start one period after `from`, keeping the day and time of day when possible.
    pub fn advance_from(&self, from: i64) -> i64 {
        const DAY_MS: i64 = 86_400_000;
        match self.interval {
            RecurringAppointmentInterval::Weekly => from + 7 * DAY_MS,
            RecurringAppointmentInterval::Monthly => add_months_clamped(from, 1),
            RecurringAppointmentInterval::Quarterly => add_months_clamped(from, 3),
            RecurringAppointmentInterval::Yearly => add_months_clamped(from, 12),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date;

    fn sample() -> RecurringAppointment {
        RecurringAppointment {
            id: Uuid::new_v4(),
            name: "Wöchentliches Team-Meeting".to_string(),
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
            next_run_at: date::days_from_civil(2026, 1, 15) * 86_400_000 + 9 * 3_600_000,
            active: true,
            last_run_at: None,
            last_appointment_id: None,
            created_at: 0,
        }
    }

    #[test]
    fn roundtrips_intervals_and_labels() {
        for interval in RecurringAppointmentInterval::all() {
            assert_eq!(
                RecurringAppointmentInterval::from_storage(interval.as_str()),
                Some(interval)
            );
            assert!(interval.label_key().starts_with("recurring_interval_"));
        }
        assert_eq!(RecurringAppointmentInterval::all().len(), 4);
    }

    #[test]
    fn builds_an_appointment_from_the_schedule() {
        let schedule = sample();
        let starts_at = schedule.next_run_at;
        let appointment = schedule.appointment_at(starts_at, 42);
        assert_eq!(appointment.title, "Team-Meeting");
        assert_eq!(appointment.location.as_deref(), Some("Raum 2"));
        assert_eq!(appointment.category, AppointmentCategory::Meeting);
        assert_eq!(appointment.status, AppointmentStatus::Scheduled);
        assert_eq!(appointment.starts_at, starts_at);
        assert_eq!(appointment.ends_at, starts_at + 60 * 60 * 1_000);
        assert_eq!(appointment.duration_minutes(), 60);
        assert_eq!(appointment.created_at, 42);
        assert_eq!(appointment.validate(), Ok(()));
    }

    #[test]
    fn advances_weekly_and_clamps_monthly_month_end() {
        let mut schedule = sample();
        assert_eq!(
            date::civil_from_millis(schedule.advance_from(schedule.next_run_at)),
            (2026, 1, 22)
        );
        schedule.interval = RecurringAppointmentInterval::Monthly;
        let jan31 = date::days_from_civil(2026, 1, 31) * 86_400_000 + 14 * 3_600_000;
        assert_eq!(
            date::civil_from_millis(schedule.advance_from(jan31)),
            (2026, 2, 28)
        );
        assert_eq!(
            schedule.advance_from(jan31).rem_euclid(86_400_000),
            14 * 3_600_000
        );
        schedule.interval = RecurringAppointmentInterval::Quarterly;
        let quarterly = schedule.advance_from(date::days_from_civil(2026, 1, 15) * 86_400_000);
        assert_eq!(date::civil_from_millis(quarterly), (2026, 4, 15));
        schedule.interval = RecurringAppointmentInterval::Yearly;
        let yearly = schedule.advance_from(date::days_from_civil(2026, 1, 15) * 86_400_000);
        assert_eq!(date::civil_from_millis(yearly), (2027, 1, 15));
    }

    #[test]
    fn validates_required_fields() {
        let mut schedule = sample();
        assert_eq!(schedule.validate(), Ok(()));
        schedule.name = " ".to_string();
        assert_eq!(
            schedule.validate(),
            Err("recurring_appointment_name_required".to_string())
        );
        let mut schedule = sample();
        schedule.title.clear();
        assert_eq!(
            schedule.validate(),
            Err("recurring_appointment_title_required".to_string())
        );
        let mut schedule = sample();
        schedule.next_run_at = 0;
        assert_eq!(
            schedule.validate(),
            Err("recurring_appointment_start_required".to_string())
        );
        let mut schedule = sample();
        schedule.duration_ms = 0;
        assert_eq!(
            schedule.validate(),
            Err("recurring_appointment_duration_invalid".to_string())
        );
    }
}
