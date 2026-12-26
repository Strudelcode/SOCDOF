//! Therapy practice screen: clients, sessions and their billing link.
//!
//! The screen works on the core store: clients and sessions live in the schema v8 tables, the
//! amounts come from [`socdof_core::domain::therapy::summarize`] and
//! [`socdof_core::domain::therapy::session_amount`], and validation stays in the domain, so the
//! screen only maps the returned snake_case code to a catalogue key.
//!
//! Views are overview, list, detail, form, mileage and appointments. The overview is the practice
//! dashboard with key figures, upcoming appointments and recent sessions; the detail view is the
//! practice day-to-day surface: it shows the key figures of the client, the session history with
//! the amount of every session, and books new sessions. Linking puts every still open session of
//! the client on one invoice by number.

use egui::{Context, RichText, Vec2};
use socdof_core::document_layout;
use socdof_core::domain::accounting::{BookingChannel, JournalEntry, JournalKind};
use socdof_core::domain::contact::{Contact, ContactKind};
use socdof_core::domain::invoice::{Invoice, InvoiceLine, InvoiceStatus};
use socdof_core::domain::tax_advisor_ledger::{
    build_tax_advisor_transactions, build_yearly_ledger, export_monthly_ledger_csv,
    export_tax_advisor_excel_xml, LedgerChannel, LedgerTransaction, MonthlyLedgerData,
};
use socdof_core::domain::therapy::{
    self, TherapyAppointment, TherapyAppointmentStatus, TherapyClient, TherapySession,
    TherapySummary, TherapyTrip,
};
use socdof_core::invoice_template;
use socdof_core::money::Money;
use socdof_core::store::Store;
use uuid::Uuid;

use crate::components::{
    badge, button, card, empty_state, modal, modal_foreground, search_field_reserved, toolbar,
    ButtonVariant, Tone,
};
use crate::controls::text_field;
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::invoice_actions::{self, DialogData, InvoiceActions};
use crate::reports::{format_date, CURRENCY};
use crate::theme::Theme;
use crate::tokens::{DIALOG_WIDTH_CONFIRM, DIALOG_WIDTH_FORM, FONT_SMALL, FONT_TITLE};

/// Fixed timestamp of the sample practice, shared with the other module fixtures.
pub const SAMPLE_NOW_MS: i64 = crate::contacts::SAMPLE_NOW_MS;

/// Milliseconds of one day.
const DAY_MS: i64 = 86_400_000;

/// View currently shown by the therapy screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TherapieView {
    /// Practice dashboard with key figures, upcoming appointments and recent sessions.
    #[default]
    Overview,
    /// Searchable client list.
    List,
    /// Client detail with the session history.
    Detail,
    /// Create or edit form.
    Form,
    /// Practice mileage logbook.
    Mileage,
    /// Planned practice appointments.
    Appointments,
    /// Tax-advisor cash and bank ledger.
    Ledger,
}

/// Editable values of one client.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientDraft {
    /// Display name.
    pub name: String,
    /// Email address.
    pub email: String,
    /// Phone number.
    pub phone: String,
    /// Hourly rate as typed.
    pub hourly_rate: String,
    /// Rate per kilometre as typed.
    pub kilometer_rate: String,
    /// Free notes.
    pub notes: String,
    /// Whether the client is still treated.
    pub active: bool,
}

impl ClientDraft {
    /// Fills the draft from a stored client.
    pub fn from_client(client: &TherapyClient) -> Self {
        Self {
            name: client.name.clone(),
            email: client.email.clone(),
            phone: client.phone.clone(),
            hourly_rate: client.hourly_rate.to_decimal_string(),
            kilometer_rate: client.kilometer_rate.to_decimal_string(),
            notes: client.notes.clone(),
            active: client.active,
        }
    }

    /// Builds the client to store; `base` keeps the id and creation time when editing.
    pub fn to_client(&self, base: Option<&TherapyClient>, now: i64) -> TherapyClient {
        let mut client = match base {
            Some(client) => client.clone(),
            None => TherapyClient::new(now),
        };
        client.name = self.name.trim().to_string();
        client.email = self.email.trim().to_string();
        client.phone = self.phone.trim().to_string();
        client.hourly_rate = Money::parse(&self.hourly_rate).unwrap_or(Money::ZERO);
        client.kilometer_rate = Money::parse(&self.kilometer_rate).unwrap_or(Money::ZERO);
        client.notes = self.notes.trim().to_string();
        client.active = self.active;
        client.updated_at = now;
        client
    }
}

/// State of the tax-advisor cash and bank ledger inside the practice screen.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TherapyLedgerState {
    /// Selected calendar year; zero picks the current year on first load.
    pub year: i32,
    /// Selected zero-based month.
    pub month_index: usize,
    /// Owner or practice name printed in exports.
    pub owner: String,
    /// Language used for workbook labels.
    pub language: String,
    /// Currency symbol used in amounts.
    pub currency: String,
    /// Twelve monthly ledgers of the selected year.
    pub months: Vec<MonthlyLedgerData>,
    /// Search text of the monthly transaction table.
    pub query: String,
    /// Channel filter: 0 all, 1 cash, 2 bank.
    pub method_filter: u8,
    /// Whether the opening balance dialog is open.
    pub carryover_open: bool,
    /// Editable opening cash balance.
    pub cash_input: String,
    /// Editable opening bank balance.
    pub bank_input: String,
    /// Whether the manual booking dialog is open.
    pub entry_open: bool,
    /// Date of the manual booking as YYYY-MM-DD.
    pub entry_date: String,
    /// Description of the manual booking.
    pub entry_description: String,
    /// Gross amount of the manual booking as typed.
    pub entry_amount: String,
    /// True for income, false for expense.
    pub entry_income: bool,
    /// True for cash, false for bank.
    pub entry_cash: bool,
    /// Set when the monthly CSV export is requested.
    pub csv_export: bool,
    /// Set when the yearly Excel export is requested.
    pub excel_export: bool,
    /// Set when the monthly PDF export is requested.
    pub pdf_export: bool,
    /// Journal entries loaded with the ledger; manual rows use them for editing.
    pub journal_entries: Vec<JournalEntry>,
    /// Journal entry being edited, or `None` for a new booking.
    pub editing_entry: Option<Uuid>,
    /// Journal entry awaiting delete confirmation.
    pub delete_entry: Option<Uuid>,
    /// Editable issuer name shown in exports and the print sheet.
    pub issuer_input: String,
    /// Whether the issuer dialog is open.
    pub issuer_open: bool,
    /// Whether the clean monthly print sheet is open.
    pub print_preview: bool,
    loaded_year: i32,
    reload: bool,
}

/// State of the therapy screen.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TherapieState {
    /// Search text; empty lists every client.
    pub query: String,
    /// Clients matching the last loaded query.
    pub clients: Vec<TherapyClient>,
    /// Selected client, shown by the detail view.
    pub selected: Option<Uuid>,
    /// Current view.
    pub view: TherapieView,
    /// Editable values of the client form.
    pub draft: ClientDraft,
    /// Sessions of the selected client, newest first.
    pub sessions: Vec<TherapySession>,
    /// Existing invoices attached to this client's sessions.
    pub linked_invoices: Vec<Invoice>,
    /// Invoice currently shown in the shared print dialog.
    pub print_invoice_id: Option<Uuid>,
    /// State of the shared invoice print dialog.
    pub invoice_actions: InvoiceActions,
    /// Persisted practice mileage trips, newest first.
    pub trips: Vec<TherapyTrip>,
    /// Search query for the mileage logbook.
    pub trip_query: String,
    /// Optional client linked to the mileage trip.
    pub trip_client_id: Option<Uuid>,
    /// Date of the mileage trip.
    pub trip_date: String,
    /// Starting point of the mileage trip.
    pub trip_departure: String,
    /// Destination of the mileage trip.
    pub trip_destination: String,
    /// Purpose of the mileage trip.
    pub trip_purpose: String,
    /// Odometer start value in kilometres.
    pub trip_start_km: String,
    /// Odometer end value in kilometres.
    pub trip_end_km: String,
    /// Individually selected reimbursement rate in currency per kilometre.
    pub trip_rate: String,
    /// Existing trip being edited.
    pub editing_trip: Option<Uuid>,
    /// Date of the session as an ISO date.
    pub session_date: String,
    /// Start time of the session as HH:MM.
    pub session_time: String,
    /// Minutes of the session being booked, as typed.
    pub session_minutes: String,
    /// Driven kilometres of the session being booked, as typed.
    pub session_kilometers: String,
    /// Notes of the session being booked or edited.
    pub session_notes: String,
    /// Existing open session being edited, if any.
    pub editing_session: Option<Uuid>,
    session_defaults_initialized: bool,
    /// Invoice number typed to bill the open sessions.
    pub invoice_number: String,
    /// Whether the delete confirmation is open.
    pub confirm_delete: bool,
    /// Unbilled session awaiting explicit deletion confirmation.
    pub session_to_delete: Option<Uuid>,
    /// Trip awaiting explicit deletion confirmation.
    pub trip_to_delete: Option<Uuid>,
    /// All practice sessions, newest first, for the dashboard.
    pub all_sessions: Vec<TherapySession>,
    /// All practice appointments, earliest first.
    pub appointments: Vec<TherapyAppointment>,
    /// Search text of the appointments tab.
    pub appointment_query: String,
    /// Status filter of the appointments tab; empty shows every status.
    pub appointment_filter: String,
    /// Whether the appointment editor dialog is open.
    pub appointment_dialog_open: bool,
    /// Existing appointment being edited.
    pub editing_appointment: Option<Uuid>,
    /// Client of the appointment being booked.
    pub appointment_client_id: Option<Uuid>,
    /// Date of the appointment being booked as YYYY-MM-DD.
    pub appointment_date: String,
    /// Start time of the appointment being booked as HH:MM.
    pub appointment_time: String,
    /// Status of the appointment being booked.
    pub appointment_status: TherapyAppointmentStatus,
    /// Notes of the appointment being booked.
    pub appointment_notes: String,
    /// Appointment awaiting explicit deletion confirmation.
    pub appointment_to_delete: Option<Uuid>,
    /// Catalogue key of the validation or storage error.
    pub error: Option<&'static str>,
    /// Catalogue key of the last success message.
    pub status: Option<&'static str>,
    /// State of the tax-advisor ledger tab.
    pub ledger: TherapyLedgerState,
    /// Set when the back button was activated.
    pub back: bool,
    loaded_query: String,
    reload: bool,
}

impl TherapieState {
    /// Creates an empty screen; the first [`TherapieState::refresh`] loads the client list.
    pub fn new() -> Self {
        Self {
            reload: true,
            ..Self::default()
        }
    }

    /// Reloads the client list when the query changed or a write invalidated it.
    pub fn refresh(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        if !self.reload && self.loaded_query == self.query {
            return Ok(());
        }

        let mut clients = store.list_therapy_clients()?;
        let needle = self.query.trim().to_lowercase();
        if !needle.is_empty() {
            clients.retain(|client| {
                client.name.to_lowercase().contains(&needle)
                    || client.email.to_lowercase().contains(&needle)
            });
        }
        self.clients = clients;
        self.trips = store.therapy_trips()?;
        self.appointments = store.therapy_appointments()?;
        self.all_sessions = store.therapy_all_sessions()?;
        self.loaded_query = self.query.clone();
        self.reload = false;
        self.load_sessions(store)?;
        Ok(())
    }

    /// Reloads the sessions of the selected client.
    fn load_sessions(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        self.sessions = match self.selected {
            Some(id) => store.therapy_sessions_for_client(id)?,
            None => Vec::new(),
        };
        self.linked_invoices = store
            .list_invoices()?
            .into_iter()
            .filter(|invoice| {
                self.sessions
                    .iter()
                    .any(|session| session.invoice_id == Some(invoice.id))
            })
            .collect();
        self.linked_invoices
            .sort_by_key(|invoice| (invoice.issued_at, invoice.number.clone()));
        Ok(())
    }

    /// Opens the shared print dialog only for an invoice linked to this client's sessions.
    fn open_linked_invoice_print(&mut self, invoice_id: Uuid) {
        let Some(invoice) = self
            .linked_invoices
            .iter()
            .find(|invoice| invoice.id == invoice_id)
        else {
            self.error = Some("therapie_error_invoice");
            return;
        };
        self.invoice_actions.open_print(invoice);
        self.print_invoice_id = Some(invoice_id);
    }

    /// Selected client, if it is still part of the loaded list.
    pub fn current(&self) -> Option<&TherapyClient> {
        self.selected
            .and_then(|id| self.clients.iter().find(|client| client.id == id))
    }

    /// Key figures of the selected client.
    pub fn summary(&self) -> TherapySummary {
        match self.current() {
            Some(client) => therapy::summarize(&self.sessions, client),
            None => TherapySummary::default(),
        }
    }

    /// Opens the detail view of a client.
    pub fn select(&mut self, store: &Store, id: Uuid) -> socdof_core::CoreResult<()> {
        self.cancel_session_edit();
        self.selected = Some(id);
        self.view = TherapieView::Detail;
        self.error = None;
        self.status = None;
        self.reload = true;
        self.load_sessions(store)
    }

    /// Opens an empty form.
    pub fn start_new(&mut self) {
        self.selected = None;
        self.draft = ClientDraft {
            active: true,
            ..ClientDraft::default()
        };
        self.error = None;
        self.status = None;
        self.view = TherapieView::Form;
    }

    /// Opens the form with the selected client.
    pub fn start_edit(&mut self) {
        let Some(client) = self.current() else {
            return;
        };
        self.draft = ClientDraft::from_client(client);
        self.error = None;
        self.status = None;
        self.view = TherapieView::Form;
    }

    /// Leaves the form without writing.
    pub fn cancel_edit(&mut self) {
        self.error = None;
        self.view = if self.selected.is_some() {
            TherapieView::Detail
        } else {
            TherapieView::List
        };
    }

    /// Validates and stores the client draft.
    pub fn save(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let base = self.current().cloned();
        let client = self.draft.to_client(base.as_ref(), now);

        if let Err(code) = client.validate() {
            self.error = Some(validation_key(&code));
            self.status = None;
            return Ok(());
        }

        if base.is_some() {
            store.update_therapy_client(&client)?;
        } else {
            store.insert_therapy_client(&client)?;
        }

        self.selected = Some(client.id);
        self.view = TherapieView::Detail;
        self.error = None;
        self.status = Some("therapie_saved");
        self.reload = true;
        self.refresh(store)?;
        Ok(())
    }

    /// Deletes the selected client after the caller confirmed it.
    pub fn delete_selected(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        let Some(id) = self.selected else {
            return Ok(());
        };

        store.delete_therapy_client(id)?;
        self.selected = None;
        self.view = TherapieView::List;
        self.confirm_delete = false;
        self.sessions.clear();
        self.error = None;
        self.status = Some("therapie_deleted");
        self.reload = true;
        self.refresh(store)?;
        Ok(())
    }

    /// Opens the practice dashboard.
    pub fn open_overview(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        self.cancel_appointment_edit();
        self.view = TherapieView::Overview;
        self.error = None;
        self.status = None;
        self.reload = true;
        self.refresh(store)
    }

    /// Opens the client list.
    pub fn open_clients(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        self.cancel_appointment_edit();
        self.selected = None;
        self.view = TherapieView::List;
        self.error = None;
        self.status = None;
        self.reload = true;
        self.refresh(store)
    }

    /// Opens the appointments tab.
    pub fn open_appointments(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        self.cancel_appointment_edit();
        self.view = TherapieView::Appointments;
        self.error = None;
        self.status = None;
        self.reload = true;
        self.refresh(store)
    }

    /// Opens the practice mileage logbook.
    pub fn open_mileage(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        self.trips = store.therapy_trips()?;
        self.clear_trip_draft();
        self.view = TherapieView::Mileage;
        self.error = None;
        self.status = None;
        Ok(())
    }

    /// Opens the tax-advisor cash and bank ledger tab.
    pub fn open_ledger(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        self.trips = store.therapy_trips()?;
        self.ledger.reload = true;
        self.view = TherapieView::Ledger;
        self.error = None;
        self.status = None;
        self.refresh_ledger(store, now)
    }

    /// Reloads the ledger when the year changed or a booking was written.
    pub fn refresh_ledger(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        if !self.ledger.reload && self.ledger.loaded_year == self.ledger.year {
            return Ok(());
        }
        let company = store.company_profile()?;
        let default_owner = if company.bank_account_holder.trim().is_empty() {
            company.name.clone()
        } else {
            company.bank_account_holder.clone()
        };
        let saved_owner = store
            .get_setting("tax_advisor_ledger_owner")?
            .and_then(|value| value.as_str().map(str::to_string))
            .filter(|value| !value.trim().is_empty());
        self.ledger.owner = saved_owner.unwrap_or(default_owner);
        if !self.ledger.issuer_open {
            self.ledger.issuer_input = self.ledger.owner.clone();
        }
        self.ledger.language = company.language.as_str().to_string();
        self.ledger.currency = if company.currency.trim().is_empty() {
            "€".to_string()
        } else {
            company.currency.clone()
        };

        let invoices = store.list_invoices()?;
        let purchases = store.list_purchase_orders()?;
        let pos_orders = store.list_pos_orders()?;
        let mut payments = Vec::new();
        for invoice in invoices
            .iter()
            .filter(|invoice| invoice.status == InvoiceStatus::Paid)
        {
            if let Some(payment) = store.invoice_payment(invoice.id)? {
                payments.push(payment);
            }
        }
        let journal_entries = store.list_journal_entries()?;
        self.ledger.journal_entries = journal_entries.clone();
        let billing_items = store.list_billing_items()?;
        let therapy_trips = store.therapy_trips()?;
        let transactions = build_tax_advisor_transactions(
            &invoices,
            &payments,
            &purchases,
            &pos_orders,
            &journal_entries,
            &billing_items,
            &therapy_trips,
        );

        let (current_year, _, _) = socdof_core::date::civil_from_millis(now);
        let current_year = i32::try_from(current_year).unwrap_or(1970);
        if self.ledger.year == 0 {
            self.ledger.year = current_year;
        }
        let year = self.ledger.year;
        let carryover_key = format!("tax_advisor_ledger_initial_carryover_{year}");
        let carryover = store.get_setting(&carryover_key)?;
        let initial_cash = carryover
            .as_ref()
            .and_then(|value| value.get(concat!("cash", "_cents")))
            .and_then(serde_json::Value::as_i64)
            .unwrap_or(0);
        let initial_bank = carryover
            .as_ref()
            .and_then(|value| value.get(concat!("bank", "_cents")))
            .and_then(serde_json::Value::as_i64)
            .unwrap_or(0);
        self.ledger.cash_input = Money::from_cents(initial_cash).to_decimal_string();
        self.ledger.bank_input = Money::from_cents(initial_bank).to_decimal_string();
        let month_names = ledger_month_names(&self.ledger.language);
        self.ledger.months = build_yearly_ledger(
            year,
            &transactions,
            &month_names,
            Money::from_cents(initial_cash),
            Money::from_cents(initial_bank),
        );
        self.ledger.month_index = self.ledger.month_index.min(11);
        self.ledger.loaded_year = year;
        self.ledger.reload = false;
        Ok(())
    }

    /// Switches the ledger to another year and reloads it.
    pub fn set_ledger_year(
        &mut self,
        store: &Store,
        now: i64,
        year: i32,
    ) -> socdof_core::CoreResult<()> {
        self.ledger.year = year;
        self.ledger.reload = true;
        self.refresh_ledger(store, now)?;
        self.ledger.carryover_open = false;
        Ok(())
    }

    /// Saves the opening cash and bank balances; returns `false` for invalid input.
    pub fn save_ledger_carryover(
        &mut self,
        store: &Store,
        now: i64,
    ) -> socdof_core::CoreResult<bool> {
        let cash = Money::parse(&self.ledger.cash_input);
        let bank = Money::parse(&self.ledger.bank_input);
        let (Some(cash), Some(bank)) = (cash, bank) else {
            self.error = Some("therapie_ledger_error_balance");
            self.status = None;
            return Ok(false);
        };
        if cash.cents() < 0 || bank.cents() < 0 {
            self.error = Some("therapie_ledger_error_balance");
            self.status = None;
            return Ok(false);
        }
        let key = format!("tax_advisor_ledger_initial_carryover_{}", self.ledger.year);
        let value = serde_json::json!({
            "cash_cents": cash.cents(),
            "bank_cents": bank.cents()
        });
        store.put_setting(&key, &value)?;
        self.ledger.reload = true;
        self.refresh_ledger(store, now)?;
        self.error = None;
        self.status = Some("therapie_ledger_saved");
        Ok(true)
    }

    /// Validates and stores a manual cash or bank booking as a journal entry.
    pub fn save_ledger_entry(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<bool> {
        self.error = None;
        self.status = None;
        let date_text = self.ledger.entry_date.trim();
        let timestamp = (date_text.len() == 10)
            .then(|| socdof_core::date::parse_iso8601(&format!("{date_text}T00:00:00Z")))
            .flatten();
        if timestamp.is_none() {
            self.error = Some("therapie_ledger_error_date");
            return Ok(false);
        }
        if self.ledger.entry_description.trim().is_empty() {
            self.error = Some("therapie_ledger_error_description");
            return Ok(false);
        }
        let Some(amount) = Money::parse(&self.ledger.entry_amount) else {
            self.error = Some("therapie_ledger_error_amount");
            return Ok(false);
        };
        if amount.cents() <= 0 {
            self.error = Some("therapie_ledger_error_amount");
            return Ok(false);
        }
        let editing = self.ledger.editing_entry;
        let mut entry = match editing {
            Some(id) => match store.find_journal_entry(id)? {
                Some(existing) => existing,
                None => {
                    self.error = Some("therapie_ledger_error_delete");
                    return Ok(false);
                }
            },
            None => JournalEntry::new(now),
        };
        entry.booked_at = timestamp.unwrap_or(now);
        entry.description = self.ledger.entry_description.trim().to_string();
        entry.account = "Praxis".to_string();
        entry.counter_account = if self.ledger.entry_cash {
            "Kasse".to_string()
        } else {
            "Bank".to_string()
        };
        entry.amount = amount;
        entry.tax_rate_bp = 0;
        entry.kind = if self.ledger.entry_income {
            JournalKind::Income
        } else {
            JournalKind::Expense
        };
        entry.channel = if self.ledger.entry_cash {
            BookingChannel::Cash
        } else {
            BookingChannel::Bank
        };
        entry.updated_at = now;
        if let Err(code) = entry.validate() {
            self.error = Some(match code.as_str() {
                "description_required" => "therapie_ledger_error_description",
                _ => "therapie_ledger_error_amount",
            });
            return Ok(false);
        }
        if editing.is_some() {
            store.update_journal_entry(&entry)?;
        } else {
            store.insert_journal_entry(&entry)?;
        }
        self.ledger.reload = true;
        self.refresh_ledger(store, now)?;
        self.ledger.entry_description.clear();
        self.ledger.entry_amount.clear();
        self.ledger.editing_entry = None;
        self.ledger.entry_open = false;
        self.error = None;
        self.status = Some(if editing.is_some() {
            "therapie_ledger_entry_updated"
        } else {
            "therapie_ledger_entry_saved"
        });
        Ok(true)
    }

    /// Loads one manual journal booking into the ledger dialog.
    pub fn edit_ledger_entry(&mut self, id: Uuid) {
        let Some(entry) = self
            .ledger
            .journal_entries
            .iter()
            .find(|entry| entry.id == id)
        else {
            return;
        };
        self.ledger.editing_entry = Some(id);
        self.ledger.entry_date =
            socdof_core::date::format_iso8601(entry.booked_at)[..10].to_string();
        self.ledger.entry_description = entry.description.clone();
        self.ledger.entry_amount = entry.gross().to_decimal_string();
        self.ledger.entry_income = entry.kind == JournalKind::Income;
        self.ledger.entry_cash = entry.channel == BookingChannel::Cash;
        self.ledger.entry_open = true;
        self.error = None;
        self.status = None;
    }

    /// Opens an empty manual booking dialog for the current month and day.
    fn start_new_ledger_entry(&mut self, now: i64) {
        if self.ledger.entry_date.trim().is_empty() {
            self.ledger.entry_date = socdof_core::date::format_iso8601(now)
                .split('T')
                .next()
                .unwrap_or("2026-01-01")
                .to_string();
        }
        self.ledger.editing_entry = None;
        self.ledger.entry_description.clear();
        self.ledger.entry_amount.clear();
        self.ledger.entry_open = true;
        self.error = None;
    }

    /// Deletes a confirmed manual journal booking and reloads the ledger.
    pub fn delete_ledger_entry(
        &mut self,
        store: &Store,
        now: i64,
        id: Uuid,
    ) -> socdof_core::CoreResult<()> {
        self.ledger.delete_entry = None;
        if !self
            .ledger
            .journal_entries
            .iter()
            .any(|entry| entry.id == id)
        {
            self.error = Some("therapie_ledger_error_delete");
            self.status = None;
            return Ok(());
        }
        if let Err(error) = store.delete_journal_entry(id) {
            self.error = Some("therapie_ledger_error_delete");
            self.status = None;
            return Err(error);
        }
        self.ledger.reload = true;
        self.refresh_ledger(store, now)?;
        if self.ledger.editing_entry == Some(id) {
            self.ledger.editing_entry = None;
            self.ledger.entry_open = false;
        }
        self.error = None;
        self.status = Some("therapie_ledger_entry_deleted");
        Ok(())
    }

    /// Saves the issuer name used by exports and the print sheet.
    pub fn save_ledger_issuer(&mut self, store: &Store) -> socdof_core::CoreResult<bool> {
        let name = self.ledger.issuer_input.trim().to_string();
        if name.is_empty() {
            self.error = Some("therapie_ledger_error_issuer");
            self.status = None;
            return Ok(false);
        }
        store.put_setting("tax_advisor_ledger_owner", &serde_json::json!(name))?;
        self.ledger.owner = name;
        self.ledger.issuer_input = self.ledger.owner.clone();
        self.ledger.issuer_open = false;
        self.error = None;
        self.status = Some("therapie_ledger_issuer_saved");
        Ok(true)
    }

    /// Clears the mileage editor without changing stored records.
    pub fn clear_trip_draft(&mut self) {
        self.editing_trip = None;
        self.trip_client_id = None;
        self.trip_date = socdof_core::date::format_iso8601(socdof_core::now_millis())
            .split('T')
            .next()
            .unwrap_or("2026-01-01")
            .to_string();
        self.trip_departure = "Praxis".to_string();
        self.trip_destination.clear();
        self.trip_purpose = "Hausbesuch / Kliententermin".to_string();
        let previous_end = self
            .trips
            .first()
            .map(|trip| trip.end_km_milli)
            .unwrap_or(0);
        self.trip_start_km = format!("{:.3}", previous_end as f64 / 1000.0)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string();
        self.trip_end_km = format!("{:.3}", (previous_end + 15_000) as f64 / 1000.0)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string();
        self.trip_rate = "0,30".to_string();
    }

    /// Loads one persisted trip into the mileage editor.
    pub fn edit_trip(&mut self, id: Uuid) {
        let Some(trip) = self.trips.iter().find(|trip| trip.id == id) else {
            return;
        };
        self.editing_trip = Some(id);
        self.trip_client_id = trip.client_id;
        self.trip_date = trip.date.clone();
        self.trip_departure = trip.departure.clone();
        self.trip_destination = trip.destination.clone();
        self.trip_purpose = trip.purpose.clone();
        self.trip_start_km = format!("{:.3}", trip.start_km_milli as f64 / 1000.0)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string();
        self.trip_end_km = format!("{:.3}", trip.end_km_milli as f64 / 1000.0)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string();
        self.trip_rate = format!("{:.2}", trip.rate_cents_per_km as f64 / 100.0);
        self.trip_rate = self.trip_rate.replace('.', ",");
        self.error = None;
        self.status = None;
    }

    /// Validates and persists the current mileage trip.
    pub fn save_trip(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        let start = parse_kilometers(&self.trip_start_km);
        let end = parse_kilometers(&self.trip_end_km);
        let rate = parse_rate_cents_per_km(&self.trip_rate);
        let (Some(start_km_milli), Some(end_km_milli), Some(rate_cents_per_km)) =
            (start, end, rate)
        else {
            self.error = Some("therapie_trip_values_invalid");
            self.status = None;
            return Ok(());
        };
        let existing = self
            .editing_trip
            .and_then(|id| self.trips.iter().find(|trip| trip.id == id).cloned());
        let trip = TherapyTrip {
            id: existing
                .as_ref()
                .map(|trip| trip.id)
                .unwrap_or_else(Uuid::new_v4),
            client_id: self.trip_client_id,
            date: self.trip_date.trim().to_string(),
            departure: self.trip_departure.trim().to_string(),
            destination: self.trip_destination.trim().to_string(),
            purpose: self.trip_purpose.trim().to_string(),
            start_km_milli,
            end_km_milli,
            rate_cents_per_km,
        };
        if let Err(code) = trip.validate() {
            self.error = Some(match code.as_str() {
                "trip_date_invalid" => "therapie_trip_date_invalid",
                "trip_route_required" => "therapie_trip_route_required",
                _ => "therapie_trip_values_invalid",
            });
            self.status = None;
            return Ok(());
        }
        if existing.is_some() {
            store.update_therapy_trip(&trip)?;
        } else {
            store.insert_therapy_trip(&trip)?;
        }
        self.trips = store.therapy_trips()?;
        self.clear_trip_draft();
        self.error = None;
        self.status = Some("therapie_trip_saved");
        Ok(())
    }

    /// Name of a practice client, falling back to the translated placeholder.
    pub fn client_name(&self, texts: &UiTexts, client_id: Uuid) -> String {
        self.clients
            .iter()
            .find(|client| client.id == client_id)
            .map(|client| client.name.clone())
            .unwrap_or_else(|| texts.get("therapie_appointments_unknown").to_string())
    }

    /// Appointments matching the search text and the status filter, earliest first.
    pub fn filtered_appointments(&self, texts: &UiTexts) -> Vec<TherapyAppointment> {
        let needle = self.appointment_query.trim().to_lowercase();
        self.appointments
            .iter()
            .filter(|appointment| {
                (self.appointment_filter.is_empty()
                    || appointment.status.as_str() == self.appointment_filter)
                    && (needle.is_empty()
                        || appointment.notes.to_lowercase().contains(&needle)
                        || self
                            .client_name(texts, appointment.client_id)
                            .to_lowercase()
                            .contains(&needle))
            })
            .cloned()
            .collect()
    }

    /// Catalogue key of an appointment status badge.
    pub fn appointment_status_key(status: TherapyAppointmentStatus) -> &'static str {
        match status {
            TherapyAppointmentStatus::Scheduled => "therapie_appointment_scheduled",
            TherapyAppointmentStatus::Attended => "therapie_appointment_attended",
            TherapyAppointmentStatus::Cancelled => "therapie_appointment_cancelled",
            TherapyAppointmentStatus::Missed => "therapie_appointment_missed",
        }
    }

    /// Opens the appointment editor for a new appointment.
    pub fn start_appointment(&mut self, now: i64) {
        self.editing_appointment = None;
        self.appointment_client_id = self.selected.or_else(|| self.clients.first().map(|c| c.id));
        let timestamp = socdof_core::date::format_iso8601(now);
        self.appointment_date = timestamp
            .split_once('T')
            .map_or(timestamp.as_str(), |(date, _)| date)
            .to_string();
        self.appointment_time = "14:00".to_string();
        self.appointment_status = TherapyAppointmentStatus::Scheduled;
        self.appointment_notes.clear();
        self.appointment_dialog_open = true;
        self.error = None;
        self.status = None;
    }

    /// Opens the appointment editor for an existing appointment.
    pub fn edit_appointment(&mut self, id: Uuid) {
        let Some(appointment) = self.appointments.iter().find(|a| a.id == id) else {
            return;
        };
        self.editing_appointment = Some(id);
        self.appointment_client_id = Some(appointment.client_id);
        self.appointment_date = appointment.date.clone();
        self.appointment_time = appointment.time.clone();
        self.appointment_status = appointment.status;
        self.appointment_notes = appointment.notes.clone();
        self.appointment_dialog_open = true;
        self.error = None;
        self.status = None;
    }

    /// Leaves the appointment editor without writing.
    pub fn cancel_appointment_edit(&mut self) {
        self.editing_appointment = None;
        self.appointment_dialog_open = false;
        self.appointment_to_delete = None;
        self.error = None;
    }

    /// Validates and persists the appointment draft.
    pub fn save_appointment(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let Some(client_id) = self.appointment_client_id else {
            self.error = Some("therapie_error_name");
            self.status = None;
            return Ok(());
        };
        if self.clients.iter().all(|client| client.id != client_id) {
            self.error = Some("therapie_error_name");
            self.status = None;
            return Ok(());
        }
        let existing = self
            .editing_appointment
            .and_then(|id| self.appointments.iter().find(|a| a.id == id).cloned());
        let appointment = TherapyAppointment {
            id: existing.as_ref().map(|a| a.id).unwrap_or_else(Uuid::new_v4),
            client_id,
            date: self.appointment_date.trim().to_string(),
            time: self.appointment_time.trim().to_string(),
            status: self.appointment_status,
            notes: self.appointment_notes.trim().to_string(),
            created_at: existing.as_ref().map(|a| a.created_at).unwrap_or(now),
            updated_at: now,
        };
        if let Err(code) = appointment.validate() {
            self.error = Some(match code.as_str() {
                "appointment_time_invalid" => "therapie_appointment_time_invalid",
                _ => "therapie_appointment_date_invalid",
            });
            self.status = None;
            return Ok(());
        }
        if existing.is_some() {
            store.update_therapy_appointment(&appointment)?;
        } else {
            store.insert_therapy_appointment(&appointment)?;
        }
        self.appointments = store.therapy_appointments()?;
        self.editing_appointment = None;
        self.appointment_dialog_open = false;
        self.error = None;
        self.status = Some("therapie_appointment_saved");
        Ok(())
    }

    /// Deletes one practice appointment.
    pub fn delete_appointment(&mut self, store: &Store, id: Uuid) -> socdof_core::CoreResult<()> {
        store.delete_therapy_appointment(id)?;
        self.appointments = store.therapy_appointments()?;
        if self.editing_appointment == Some(id) {
            self.cancel_appointment_edit();
        }
        self.appointment_to_delete = None;
        self.status = Some("therapie_appointment_deleted");
        self.error = None;
        Ok(())
    }

    /// Deletes one practice mileage trip.
    pub fn delete_trip(&mut self, store: &Store, id: Uuid) -> socdof_core::CoreResult<()> {
        store.delete_therapy_trip(id)?;
        self.trips = store.therapy_trips()?;
        if self.editing_trip == Some(id) {
            self.clear_trip_draft();
        }
        self.status = Some("therapie_trip_deleted");
        self.error = None;
        Ok(())
    }

    /// Starts editing an unbilled session.
    pub fn start_edit_session(&mut self, id: Uuid) {
        self.cancel_session_edit();
        let Some(session) = self.sessions.iter().find(|session| session.id == id) else {
            return;
        };
        if session.is_billed() {
            self.error = Some("therapie_error_session_billed");
            return;
        }
        let timestamp = socdof_core::date::format_iso8601(session.started_at);
        let (date, time) = timestamp
            .split_once('T')
            .unwrap_or((&timestamp, "00:00:00.000Z"));
        self.session_date = date.to_string();
        self.session_time = time.get(..5).unwrap_or("00:00").to_string();
        self.session_minutes = session.minutes.to_string();
        self.session_kilometers = format!("{:.3}", session.kilometers())
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string();
        self.session_notes = session.notes.clone();
        self.editing_session = Some(id);
        self.session_defaults_initialized = true;
        self.error = None;
        self.status = None;
    }

    fn prepare_new_session(&mut self, now: i64) {
        if self.session_defaults_initialized || self.editing_session.is_some() {
            return;
        }
        let timestamp = socdof_core::date::format_iso8601(now);
        let date = timestamp
            .split_once('T')
            .map_or(timestamp.as_str(), |(date, _)| date);
        self.session_date = date.to_string();
        self.session_time = "10:00".to_string();
        self.session_minutes = "60".to_string();
        self.session_kilometers = "0".to_string();
        self.session_defaults_initialized = true;
    }

    /// Leaves the session editor without writing.
    pub fn cancel_session_edit(&mut self) {
        self.editing_session = None;
        self.session_defaults_initialized = false;
        self.session_date.clear();
        self.session_time.clear();
        self.session_minutes.clear();
        self.session_kilometers.clear();
        self.session_notes.clear();
        self.error = None;
    }

    /// Saves a new session or updates the currently edited unbilled session.
    pub fn add_session(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let Some(client_id) = self.selected else {
            return Ok(());
        };
        if let Some(id) = self.editing_session {
            let Some(session) = self.sessions.iter().find(|session| session.id == id) else {
                self.error = Some("therapie_error_session");
                self.status = None;
                return Ok(());
            };
            if session.is_billed() || session.client_id != client_id {
                self.error = Some("therapie_error_session_billed");
                self.status = None;
                return Ok(());
            }
        }
        let minutes = match self.session_minutes.trim().parse::<i64>() {
            Ok(minutes) if minutes > 0 => minutes,
            _ => {
                self.error = Some("therapie_error_minutes");
                self.status = None;
                return Ok(());
            }
        };
        let kilometers_milli = match parse_kilometers(&self.session_kilometers) {
            Some(value) => value,
            None => {
                self.error = Some("therapie_error_kilometers");
                self.status = None;
                return Ok(());
            }
        };

        let date = self.session_date.trim();
        let time = if self.session_time.trim().is_empty() {
            "00:00"
        } else {
            self.session_time.trim()
        };
        if date.is_empty()
            || time.len() != 5
            || !time.as_bytes().get(2).is_some_and(|byte| *byte == b':')
        {
            self.error = Some("therapie_error_date");
            self.status = None;
            return Ok(());
        }
        let started_at = match socdof_core::date::parse_iso8601(&format!("{date}T{time}:00Z")) {
            Some(value) => value,
            None => {
                self.error = Some("therapie_error_date");
                self.status = None;
                return Ok(());
            }
        };

        let mut session = if let Some(id) = self.editing_session {
            let Some(existing) = self
                .sessions
                .iter()
                .find(|session| session.id == id)
                .cloned()
            else {
                self.error = Some("therapie_error_session");
                return Ok(());
            };
            if existing.is_billed() || existing.client_id != client_id {
                self.error = Some("therapie_error_session_billed");
                return Ok(());
            }
            existing
        } else {
            TherapySession::new(client_id, now)
        };
        session.started_at = started_at;
        session.minutes = minutes;
        session.kilometers_milli = kilometers_milli;
        session.notes = self.session_notes.trim().to_string();
        session.updated_at = now;

        if let Err(code) = session.validate() {
            self.error = Some(validation_key(&code));
            self.status = None;
            return Ok(());
        }

        if self.editing_session.is_some() {
            store.update_therapy_session(&session)?;
            self.status = Some("therapie_session_updated");
        } else {
            store.insert_therapy_session(&session)?;
            self.status = Some("therapie_session_saved");
        }
        self.editing_session = None;
        self.session_defaults_initialized = false;
        self.session_date.clear();
        self.session_time.clear();
        self.session_minutes.clear();
        self.session_kilometers.clear();
        self.session_notes.clear();
        self.error = None;
        self.load_sessions(store)?;
        Ok(())
    }

    /// Removes one session.
    pub fn delete_session(&mut self, store: &Store, id: Uuid) -> socdof_core::CoreResult<()> {
        let Some(session) = self.sessions.iter().find(|session| session.id == id) else {
            return Ok(());
        };
        if session.is_billed() {
            self.error = Some("therapie_error_session_billed");
            return Ok(());
        }
        store.delete_therapy_session(id)?;
        self.status = Some("therapie_session_deleted");
        self.error = None;
        self.load_sessions(store)?;
        Ok(())
    }

    /// Opens the delete confirmation for an existing unbilled session.
    pub fn request_session_delete(&mut self, id: Uuid) {
        if self
            .sessions
            .iter()
            .any(|session| session.id == id && !session.is_billed())
        {
            self.session_to_delete = Some(id);
        }
    }

    /// Closes the pending session delete confirmation without changing the stored session.
    pub fn cancel_session_delete(&mut self) {
        self.session_to_delete = None;
    }

    /// Deletes the pending session after the caller confirmed the modal.
    pub fn confirm_session_delete(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        if let Some(id) = self.session_to_delete.take() {
            self.delete_session(store, id)?;
        }
        Ok(())
    }

    /// Puts every open session of the client on the invoice with the typed number.
    pub fn link_invoice(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let Some(client_id) = self.selected else {
            return Ok(());
        };
        let number = self.invoice_number.trim();
        if number.is_empty() {
            self.error = Some("therapie_error_invoice");
            self.status = None;
            return Ok(());
        }

        let invoice = store
            .list_invoices()?
            .into_iter()
            .find(|invoice| invoice.number.as_str() == number);
        let Some(invoice) = invoice else {
            self.error = Some("therapie_error_invoice");
            self.status = None;
            return Ok(());
        };

        let linked = store.link_therapy_sessions(client_id, invoice.id, now)?;
        self.load_sessions(store)?;
        if linked == 0 {
            self.error = Some("therapie_error_nothing_open");
            self.status = None;
        } else {
            self.error = None;
            self.status = Some("therapie_linked");
            self.invoice_number.clear();
        }
        Ok(())
    }

    /// Creates one draft invoice for every open session of the client and links them to it.
    ///
    /// The reference billing tab calls this the collective invoice: one document with one line per
    /// open session, so a month of treatment is billed in one step instead of one invoice per
    /// session. A missing contact is created from the client data, because an invoice needs one.
    pub fn create_collective_invoice(
        &mut self,
        store: &Store,
        now: i64,
    ) -> socdof_core::CoreResult<Option<Uuid>> {
        let Some(client) = self.current().cloned() else {
            return Ok(None);
        };
        let open: Vec<TherapySession> = self
            .sessions
            .iter()
            .filter(|session| !session.is_billed())
            .cloned()
            .collect();
        if open.is_empty() {
            self.error = Some("therapie_error_nothing_open");
            self.status = None;
            return Ok(None);
        }

        let contacts = store.list_contacts()?;
        let contact = contacts
            .iter()
            .find(|contact| {
                contact.display_name() == client.name
                    || (!client.email.trim().is_empty()
                        && contact.email.as_deref() == Some(client.email.trim()))
            })
            .cloned();
        let contact = match contact {
            Some(contact) => contact,
            None => {
                let mut contact = Contact::new(ContactKind::Person, now);
                contact.name = Some(client.name.clone());
                contact.email = (!client.email.trim().is_empty()).then(|| client.email.clone());
                contact.phone = (!client.phone.trim().is_empty()).then(|| client.phone.clone());
                store.insert_contact(&contact)?;
                contact
            }
        };

        let count = store.invoice_count().unwrap_or(0) + 1;
        let invoice_id = Uuid::new_v4();
        let lines = open
            .iter()
            .map(|session| InvoiceLine {
                description: format!(
                    "{} · {}",
                    format_date(session.started_at),
                    if session.notes.trim().is_empty() {
                        client.name.as_str()
                    } else {
                        session.notes.trim()
                    }
                ),
                quantity_milli: 1_000,
                unit_price: therapy::session_amount(session, &client),
                tax_rate_bp: 0,
                discount_bp: 0,
                product_id: None,
            })
            .collect();
        let invoice = Invoice {
            id: invoice_id,
            number: format!("PRAXIS-{count:04}"),
            contact_id: contact.id,
            status: InvoiceStatus::Draft,
            issued_at: now,
            due_at: now + 14 * DAY_MS,
            currency_symbol: CURRENCY.to_string(),
            note: Some(client.name.clone()),
            tax_total_override_cents: None,
            subject: Some(client.name.clone()),
            sdi: Default::default(),
            channel: Default::default(),
            lines,
        };
        store.insert_invoice(&invoice)?;
        store.link_therapy_sessions(client.id, invoice.id, now)?;
        self.load_sessions(store)?;
        self.error = None;
        self.status = Some("therapie_collective_created");
        Ok(Some(invoice_id))
    }

    /// Reloads the module state before it is shown, as the desktop does when an app is launched.
    pub fn reset_for_open(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        self.back = false;
        self.error = None;
        self.status = None;
        self.confirm_delete = false;
        self.session_to_delete = None;
        self.trip_to_delete = None;
        self.cancel_session_edit();
        self.cancel_appointment_edit();
        self.view = TherapieView::Overview;
        self.selected = None;
        self.sessions.clear();
        self.linked_invoices.clear();
        self.print_invoice_id = None;
        self.invoice_actions.action = None;
        self.reload = true;
        self.refresh(store)
    }
}

/// Parses typed kilometres into thousandths; empty input counts as no travel.
fn parse_kilometers(input: &str) -> Option<i64> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Some(0);
    }
    let kilometers_milli = Money::parse_scaled_decimal(trimmed, 3)?;
    (kilometers_milli >= 0).then_some(kilometers_milli)
}

fn parse_rate_cents_per_km(input: &str) -> Option<i64> {
    let rate_cents = Money::parse_scaled_decimal(input, 2)?;
    (rate_cents >= 0).then_some(rate_cents)
}

fn validation_key(code: &str) -> &'static str {
    match code {
        "rate_invalid" => "therapie_error_rate",
        "minutes_invalid" => "therapie_error_minutes",
        "kilometers_invalid" => "therapie_error_kilometers",
        _ => "therapie_error_name",
    }
}

fn money(value: Money) -> String {
    value.format_localized(CURRENCY)
}

/// Read-only decimal with the German comma, like the money formatter.
fn decimal(value: f64, digits: usize) -> String {
    format!("{value:.digits$}").replace('.', ",")
}

/// Seeds two clients and four sessions for the gallery and the golden snapshots.
///
/// The function is a no-op when the store already has clients, so it never overwrites data.
pub fn seed_sample(store: &Store, texts: &UiTexts) -> socdof_core::CoreResult<()> {
    if !store.list_therapy_clients()?.is_empty() {
        return Ok(());
    }

    let mut first = TherapyClient::new(SAMPLE_NOW_MS - 20 * DAY_MS);
    first.name = texts.get("therapie_sample_client_one").to_string();
    first.email = "muster@praxis.example".to_string();
    first.phone = "+39 0471 000 010".to_string();
    first.hourly_rate = Money::from_cents(9_000);
    first.kilometer_rate = Money::from_cents(60);
    first.notes = texts.get("therapie_sample_notes_one").to_string();
    store.insert_therapy_client(&first)?;

    let mut session = TherapySession::new(first.id, SAMPLE_NOW_MS - 6 * DAY_MS);
    session.minutes = 60;
    session.kilometers_milli = 12_000;
    session.notes = texts.get("therapie_sample_session_one").to_string();
    store.insert_therapy_session(&session)?;

    let mut billed = TherapySession::new(first.id, SAMPLE_NOW_MS - 13 * DAY_MS);
    billed.minutes = 45;
    billed.kilometers_milli = 8_000;
    billed.notes = texts.get("therapie_sample_session_two").to_string();
    billed.invoice_id = Some(Uuid::new_v4());
    store.insert_therapy_session(&billed)?;

    let mut second = TherapyClient::new(SAMPLE_NOW_MS - 9 * DAY_MS);
    second.name = texts.get("therapie_sample_client_two").to_string();
    second.email = "zweit@praxis.example".to_string();
    second.hourly_rate = Money::from_cents(8_000);
    second.kilometer_rate = Money::from_cents(55);
    store.insert_therapy_client(&second)?;

    let mut third = TherapySession::new(second.id, SAMPLE_NOW_MS - 2 * DAY_MS);
    third.minutes = 30;
    third.kilometers_milli = 5_500;
    third.notes = texts.get("therapie_sample_session_three").to_string();
    store.insert_therapy_session(&third)?;

    let mut appointment = TherapyAppointment::new(first.id, SAMPLE_NOW_MS - DAY_MS);
    appointment.date = "2026-12-20".to_string();
    appointment.time = "14:00".to_string();
    store.insert_therapy_appointment(&appointment)?;

    Ok(())
}

fn screen_header(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut TherapieState,
    title: &str,
    subtitle: &str,
) {
    crate::chrome::module_header(
        ui,
        theme,
        texts,
        focus,
        crate::chrome::ModuleHeader {
            app: crate::chrome::app_chrome("therapy"),
            title,
            subtitle,
            status: None,
        },
        &mut state.back,
    );
}

fn messages(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &TherapieState) {
    if let Some(key) = state.status {
        badge(ui, theme, texts.get(key), Tone::Success);
    }
    if let Some(key) = state.error {
        badge(ui, theme, texts.get(key), Tone::Danger);
    }
}

fn kpi(ui: &mut egui::Ui, theme: &Theme, label: &str, value: &str) {
    card(ui, theme, |ui| {
        // In a phone column the card shrank to the width of its value and left the rest of the
        // panel empty; the minimum keeps it as wide as the column.
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new(label)
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
        ui.add_space(4.0);
        ui.label(RichText::new(value).size(FONT_TITLE).strong());
    });
}

/// Top-level tabs of the practice module, mirroring `TherapyPracticeModule.tsx`.
fn tabs(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut TherapieState,
    store: &Store,
) {
    let current = state.view;
    let mut switch = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (view, key) in [
            (TherapieView::Overview, "therapie_tab_overview"),
            (TherapieView::List, "therapie_tab_clients"),
            (TherapieView::Appointments, "therapie_tab_appointments"),
            (TherapieView::Mileage, "therapie_tab_mileage"),
            (TherapieView::Ledger, "therapie_tab_ledger"),
        ] {
            let variant = if current == view {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Ghost
            };
            if button(ui, theme, focus, texts.get(key), variant).activated {
                switch = Some(view);
            }
        }
    });
    let result = match switch {
        Some(TherapieView::Overview) => state.open_overview(store),
        Some(TherapieView::List) => state.open_clients(store),
        Some(TherapieView::Appointments) => state.open_appointments(store),
        Some(TherapieView::Mileage) => state.open_mileage(store),
        Some(TherapieView::Ledger) => state.open_ledger(store, socdof_core::now_millis()),
        _ => return,
    };
    if result.is_err() {
        state.error = Some("therapie_error_load");
    }
}

/// Practice dashboard: key figures, upcoming appointments and recent sessions.
#[allow(clippy::too_many_arguments)]
fn overview_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut TherapieState,
    store: &Store,
    now: i64,
) {
    screen_header(
        ui,
        theme,
        texts,
        focus,
        state,
        texts.get("therapie_dashboard_title"),
        texts.get("therapie_dashboard_subtitle"),
    );
    ui.add_space(8.0);
    messages(ui, theme, texts, state);
    tabs(ui, theme, texts, focus, state, store);
    ui.add_space(8.0);

    let mut new_client = false;
    let mut new_appointment = false;
    card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new(texts.get("therapie_dashboard_title"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.label(
            RichText::new(texts.get("therapie_dashboard_subtitle"))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("therapie_dashboard_new_client"),
                ButtonVariant::Primary,
            )
            .activated
            {
                new_client = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("therapie_dashboard_new_appointment"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                new_appointment = true;
            }
        });
    });
    if new_client {
        state.start_new();
        return;
    }
    if new_appointment {
        state.start_appointment(now);
    }
    ui.add_space(12.0);

    let mut minutes = 0_i64;
    let mut open = Money::ZERO;
    let mut billed = Money::ZERO;
    for session in &state.all_sessions {
        minutes += session.minutes.max(0);
        if let Some(client) = state.clients.iter().find(|c| c.id == session.client_id) {
            let amount = therapy::session_amount(session, client);
            if session.is_billed() {
                billed = billed + amount;
            } else {
                open = open + amount;
            }
        }
    }
    let kpis = [
        ("therapie_kpi_clients", state.clients.len().to_string()),
        (
            "therapie_kpi_sessions",
            state.all_sessions.len().to_string(),
        ),
        (
            "therapie_kpi_hours",
            format!("{} h", decimal(minutes as f64 / 60.0, 1)),
        ),
        ("therapie_kpi_open", money(open)),
        ("therapie_kpi_billed", money(billed)),
    ];
    if ui.available_width() < crate::components::FORM_STACK_WIDTH {
        // Like `grid-cols-2` in TherapyDashboard.tsx: two cards per row on the phone.
        for row in kpis.chunks(2) {
            ui.columns(2, |columns| {
                for (index, (label, value)) in row.iter().enumerate() {
                    kpi(&mut columns[index], theme, texts.get(label), value);
                }
            });
            ui.add_space(6.0);
        }
    } else {
        ui.columns(kpis.len(), |columns| {
            for (index, (label, value)) in kpis.iter().enumerate() {
                kpi(&mut columns[index], theme, texts.get(label), value);
            }
        });
    }
    ui.add_space(12.0);

    let upcoming: Vec<_> = state
        .appointments
        .iter()
        .filter(|appointment| appointment.status == TherapyAppointmentStatus::Scheduled)
        .take(5)
        .cloned()
        .collect();
    let mut chosen = None;
    card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new(texts.get("therapie_dashboard_upcoming"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.add_space(6.0);
        if upcoming.is_empty() {
            ui.label(
                RichText::new(texts.get("therapie_dashboard_empty_upcoming"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
        }
        for appointment in &upcoming {
            ui.horizontal_wrapped(|ui| {
                if button(
                    ui,
                    theme,
                    focus,
                    &state.client_name(texts, appointment.client_id),
                    ButtonVariant::Ghost,
                )
                .activated
                {
                    chosen = Some(appointment.client_id);
                }
                let mut when = appointment.date.clone();
                if !appointment.time.trim().is_empty() {
                    when.push_str(" · ");
                    when.push_str(appointment.time.trim());
                }
                ui.label(
                    RichText::new(when)
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            });
            if !appointment.notes.trim().is_empty() {
                ui.label(
                    RichText::new(appointment.notes.trim())
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            }
            ui.add_space(4.0);
        }
    });
    if let Some(id) = chosen.filter(|id| state.clients.iter().any(|client| client.id == *id)) {
        if state.select(store, id).is_err() {
            state.error = Some("therapie_error_load");
        }
        return;
    }
    ui.add_space(12.0);

    card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new(texts.get("therapie_dashboard_recent"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.add_space(6.0);
        if state.all_sessions.is_empty() {
            ui.label(
                RichText::new(texts.get("therapie_dashboard_empty_recent"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            return;
        }
        egui::Grid::new("socdof-therapie-recent")
            .num_columns(4)
            .spacing(egui::vec2(16.0, 8.0))
            .show(ui, |ui| {
                for key in [
                    "therapie_col_date",
                    "therapie_appointments_client",
                    "therapie_col_minutes",
                    "therapie_col_amount",
                ] {
                    ui.label(
                        RichText::new(texts.get(key))
                            .size(FONT_SMALL)
                            .strong()
                            .color(theme.palette.text_muted),
                    );
                }
                ui.end_row();
                for session in state.all_sessions.iter().take(5) {
                    ui.label(format_date(session.started_at));
                    ui.label(state.client_name(texts, session.client_id));
                    ui.label(format!("{} min", session.minutes.max(0)));
                    match state.clients.iter().find(|c| c.id == session.client_id) {
                        Some(client) => ui.label(money(therapy::session_amount(session, client))),
                        None => ui.label("—"),
                    };
                    ui.end_row();
                }
            });
    });
}

/// Planned practice appointments with search, status filter and an editor dialog.
#[allow(clippy::too_many_lines)]
fn ledger_month_names(language: &str) -> Vec<String> {
    let names = match language {
        "en" => [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ],
        "fr" => [
            "Janvier",
            "Février",
            "Mars",
            "Avril",
            "Mai",
            "Juin",
            "Juillet",
            "Août",
            "Septembre",
            "Octobre",
            "Novembre",
            "Décembre",
        ],
        "es" => [
            "Enero",
            "Febrero",
            "Marzo",
            "Abril",
            "Mayo",
            "Junio",
            "Julio",
            "Agosto",
            "Septiembre",
            "Octubre",
            "Noviembre",
            "Diciembre",
        ],
        _ => [
            "Januar",
            "Februar",
            "März",
            "April",
            "Mai",
            "Juni",
            "Juli",
            "August",
            "September",
            "Oktober",
            "November",
            "Dezember",
        ],
    };
    names.iter().map(|name| (*name).to_string()).collect()
}

fn safe_file_component(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_') {
                character
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('_');
    if trimmed.is_empty() {
        "Praxis".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Tax-advisor cash and bank ledger: monthly balances, filters, manual bookings and exports.
#[allow(clippy::too_many_arguments)]
/// Clean monthly sheet for printing: no tabs, toolbar, search or filter controls.
fn ledger_print_view(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &TherapieState) {
    let year = state.ledger.year;
    let month_index = state.ledger.month_index.min(11);
    let month = state.ledger.months.get(month_index);
    let month_label = month
        .map(|month| format!("{} {}", month.month_name, month.year))
        .unwrap_or_else(|| year.to_string());
    let currency = state.ledger.currency.clone();
    let money = |value: Money| value.format_localized(&currency);
    ui.add_space(8.0);
    card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new(texts.get("therapie_ledger_print_title"))
                .size(22.0)
                .strong()
                .color(theme.palette.text),
        );
        ui.add_space(10.0);
        ui.label(
            RichText::new(format!(
                "{}: {}",
                texts.get("therapie_ledger_print_issuer"),
                state.ledger.owner
            ))
            .strong(),
        );
        ui.label(
            RichText::new(format!(
                "{}: {}",
                texts.get("therapie_ledger_print_period"),
                month_label
            ))
            .strong(),
        );
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(10.0);
        if let Some(month) = month {
            egui::Grid::new("socdof-therapy-tax-ledger-print-summary")
                .num_columns(2)
                .spacing(egui::vec2(32.0, 6.0))
                .show(ui, |ui| {
                    for (label_key, value) in [
                        ("therapie_ledger_carryover", month.carry_over_total()),
                        ("therapie_ledger_income", month.total_income()),
                        ("therapie_ledger_expense", month.total_expense()),
                        ("therapie_ledger_balance", month.current_balance_total()),
                    ] {
                        ui.label(texts.get(label_key));
                        ui.label(RichText::new(money(value)).strong());
                        ui.end_row();
                    }
                    ui.label(texts.get("therapie_ledger_channel_cash"));
                    ui.label(money(month.current_balance_cash));
                    ui.end_row();
                    ui.label(texts.get("therapie_ledger_channel_bank"));
                    ui.label(money(month.current_balance_bank));
                    ui.end_row();
                });
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(8.0);
            if month.transactions.is_empty() {
                ui.label(texts.get("therapie_ledger_print_empty"));
            } else {
                egui::Grid::new("socdof-therapy-tax-ledger-print")
                    .num_columns(5)
                    .spacing(egui::vec2(16.0, 8.0))
                    .show(ui, |ui| {
                        for key in [
                            "therapie_ledger_col_date",
                            "therapie_ledger_col_description",
                            "therapie_ledger_col_type",
                            "therapie_ledger_col_income",
                            "therapie_ledger_col_expense",
                        ] {
                            ui.label(
                                RichText::new(texts.get(key))
                                    .size(FONT_SMALL)
                                    .strong()
                                    .color(theme.palette.text_muted),
                            );
                        }
                        ui.end_row();
                        for transaction in &month.transactions {
                            let is_income = transaction.kind
                                == socdof_core::domain::tax_advisor_ledger::LedgerKind::Income;
                            ui.label(transaction.date.clone());
                            ui.label(transaction.description.clone());
                            ui.label(texts.get(match transaction.channel {
                                LedgerChannel::Cash => "therapie_ledger_channel_cash",
                                LedgerChannel::Bank => "therapie_ledger_channel_bank",
                            }));
                            ui.label(if is_income {
                                money(transaction.amount)
                            } else {
                                "–".to_string()
                            });
                            ui.label(if is_income {
                                "–".to_string()
                            } else {
                                money(transaction.amount)
                            });
                            ui.end_row();
                        }
                    });
            }
        }
        ui.add_space(12.0);
        ui.separator();
        ui.add_space(6.0);
        ui.label(
            RichText::new(texts.get("therapie_ledger_print_footer"))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
    });
    ui.add_space(6.0);
    ui.label(
        RichText::new(texts.get("therapie_ledger_print_hint"))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
    );
}

fn ledger_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut TherapieState,
    store: &Store,
    now: i64,
) {
    if state.ledger.print_preview {
        ledger_print_view(ui, theme, texts, state);
        return;
    }
    screen_header(
        ui,
        theme,
        texts,
        focus,
        state,
        texts.get("therapie_ledger_title"),
        texts.get("therapie_ledger_subtitle"),
    );
    ui.add_space(8.0);
    messages(ui, theme, texts, state);
    tabs(ui, theme, texts, focus, state, store);
    ui.add_space(8.0);

    let year = state.ledger.year;
    let month_index = state.ledger.month_index.min(11);
    let month_label = state
        .ledger
        .months
        .get(month_index)
        .map(|month| format!("{} {}", month.month_name, month.year))
        .unwrap_or_else(|| year.to_string());

    let mut year_delta = 0_i32;
    let mut month_delta = 0_i32;
    let mut open_carryover = false;
    let mut open_entry = false;
    let mut csv_export = false;
    let mut excel_export = false;
    let mut open_issuer = false;
    let mut open_print = false;
    let mut pdf_export = false;
    card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new(texts.get("therapie_ledger_title"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.label(
            RichText::new(texts.get("therapie_ledger_subtitle"))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if button(ui, theme, focus, "‹", ButtonVariant::Secondary).activated {
                year_delta = -1;
            }
            ui.label(RichText::new(year.to_string()).strong());
            if button(ui, theme, focus, "›", ButtonVariant::Secondary).activated {
                year_delta = 1;
            }
            ui.add_space(8.0);
            if button(ui, theme, focus, "‹", ButtonVariant::Secondary).activated {
                month_delta = -1;
            }
            ui.label(RichText::new(month_label).strong());
            if button(ui, theme, focus, "›", ButtonVariant::Secondary).activated {
                month_delta = 1;
            }
        });
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("therapie_ledger_opening_balance"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                open_carryover = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("therapie_ledger_new_entry"),
                ButtonVariant::Primary,
            )
            .activated
            {
                open_entry = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("therapie_ledger_csv_month"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                csv_export = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("therapie_ledger_export"),
                ButtonVariant::Primary,
            )
            .activated
            {
                excel_export = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("therapie_ledger_pdf"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                pdf_export = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("therapie_ledger_print"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                open_print = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("therapie_ledger_issuer_button"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                open_issuer = true;
            }
        });
    });

    if year_delta != 0 {
        let target = year + year_delta;
        if state.set_ledger_year(store, now, target).is_err() {
            state.error = Some("therapie_error_load");
        }
    }
    if month_delta != 0 {
        let mut next = state.ledger.month_index as i32 + month_delta;
        let mut year_shift = 0;
        if next < 0 {
            next = 11;
            year_shift = -1;
        } else if next > 11 {
            next = 0;
            year_shift = 1;
        }
        if year_shift != 0
            && state
                .set_ledger_year(store, now, state.ledger.year + year_shift)
                .is_err()
        {
            state.error = Some("therapie_error_load");
        }
        state.ledger.month_index = next.clamp(0, 11) as usize;
    }
    if open_carryover {
        state.ledger.carryover_open = true;
    }
    if open_entry {
        state.start_new_ledger_entry(now);
    }
    if open_issuer {
        state.ledger.issuer_input = state.ledger.owner.clone();
        state.ledger.issuer_open = true;
        state.error = None;
    }
    if pdf_export {
        state.ledger.pdf_export = true;
    }
    if open_print {
        state.ledger.print_preview = true;
        state.ledger.query.clear();
        state.ledger.method_filter = 0;
        state.error = None;
        state.status = None;
    }
    ui.add_space(10.0);

    let month = state
        .ledger
        .months
        .get(state.ledger.month_index.min(11))
        .cloned();
    let currency = state.ledger.currency.clone();
    let money = |value: Money| value.format_localized(&currency);
    if let Some(month) = month.as_ref() {
        let summary = [
            ("therapie_ledger_carryover", month.carry_over_total()),
            ("therapie_ledger_income", month.total_income()),
            ("therapie_ledger_expense", month.total_expense()),
            ("therapie_ledger_balance", month.current_balance_total()),
        ];
        if ui.available_width() < crate::components::FORM_STACK_WIDTH {
            for row in summary.chunks(2) {
                ui.columns(2, |columns| {
                    for (index, (label, value)) in row.iter().enumerate() {
                        kpi(&mut columns[index], theme, texts.get(label), &money(*value));
                    }
                });
                ui.add_space(6.0);
            }
        } else {
            ui.columns(summary.len(), |columns| {
                for (index, (label, value)) in summary.iter().enumerate() {
                    kpi(&mut columns[index], theme, texts.get(label), &money(*value));
                }
            });
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!(
                "{}: {} · {}: {}",
                texts.get("therapie_ledger_cash"),
                money(month.current_balance_cash),
                texts.get("therapie_ledger_bank"),
                money(month.current_balance_bank)
            ))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
        );
        ui.add_space(10.0);

        card(ui, theme, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                search_field_reserved(
                    ui,
                    theme,
                    focus,
                    &mut state.ledger.query,
                    texts.get("therapie_ledger_search"),
                    220.0,
                );
                for (value, key) in [
                    (0_u8, "therapie_ledger_filter_all"),
                    (1, "therapie_ledger_filter_cash"),
                    (2, "therapie_ledger_filter_bank"),
                ] {
                    let variant = if state.ledger.method_filter == value {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    };
                    if button(ui, theme, focus, texts.get(key), variant).activated {
                        state.ledger.method_filter = value;
                    }
                }
            });
            ui.add_space(8.0);
            let needle = state.ledger.query.trim().to_lowercase();
            let rows: Vec<&LedgerTransaction> = month
                .transactions
                .iter()
                .filter(|transaction| {
                    let wanted_channel = match state.ledger.method_filter {
                        1 => Some(LedgerChannel::Cash),
                        2 => Some(LedgerChannel::Bank),
                        _ => None,
                    };
                    let channel_ok =
                        wanted_channel.map_or(true, |channel| channel == transaction.channel);
                    let search_ok = needle.is_empty()
                        || transaction.description.to_lowercase().contains(&needle);
                    channel_ok && search_ok
                })
                .collect();
            if rows.is_empty() {
                if state.ledger.query.trim().is_empty() && state.ledger.method_filter == 0 {
                    if crate::components::empty_state_action(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_ledger_empty"),
                        texts.get("therapie_ledger_empty_hint"),
                        texts.get("therapie_ledger_new_entry"),
                    )
                    .activated
                    {
                        state.start_new_ledger_entry(now);
                    }
                } else if crate::components::empty_state_action(
                    ui,
                    theme,
                    focus,
                    texts.get("therapie_ledger_no_match"),
                    texts.get("therapie_ledger_empty_hint"),
                    texts.get("empty_reset_filter"),
                )
                .activated
                {
                    state.ledger.query.clear();
                    state.ledger.method_filter = 0;
                }
            } else {
                egui::Grid::new("socdof-therapy-tax-ledger")
                    .num_columns(5)
                    .spacing(egui::vec2(16.0, 8.0))
                    .show(ui, |ui| {
                        for key in [
                            "therapie_ledger_col_date",
                            "therapie_ledger_col_description",
                            "therapie_ledger_col_type",
                            "therapie_ledger_col_income",
                            "therapie_ledger_col_expense",
                        ] {
                            ui.label(
                                RichText::new(texts.get(key))
                                    .size(FONT_SMALL)
                                    .strong()
                                    .color(theme.palette.text_muted),
                            );
                        }
                        ui.end_row();
                        for transaction in &rows {
                            ui.label(transaction.date.clone());
                            ui.label(transaction.description.clone());
                            ui.label(texts.get(match transaction.channel {
                                LedgerChannel::Cash => "therapie_ledger_channel_cash",
                                LedgerChannel::Bank => "therapie_ledger_channel_bank",
                            }));
                            let is_income = transaction.kind
                                == socdof_core::domain::tax_advisor_ledger::LedgerKind::Income;
                            ui.label(if is_income {
                                money(transaction.amount)
                            } else {
                                "–".to_string()
                            });
                            ui.label(if is_income {
                                "–".to_string()
                            } else {
                                money(transaction.amount)
                            });
                            ui.end_row();
                        }
                    });
            }
        });
        let manual: Vec<(Uuid, LedgerTransaction)> = month
            .transactions
            .iter()
            .filter_map(|transaction| transaction.journal_id.map(|id| (id, transaction.clone())))
            .collect();
        if !manual.is_empty() {
            ui.add_space(10.0);
            let mut edit_id = None;
            let mut delete_id = None;
            card(ui, theme, |ui| {
                ui.label(
                    RichText::new(texts.get("therapie_ledger_manual_title"))
                        .size(FONT_SMALL)
                        .strong()
                        .color(theme.palette.text_muted),
                );
                ui.add_space(4.0);
                for (id, transaction) in &manual {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(format!(
                            "{} · {} · {}",
                            transaction.date,
                            transaction.description,
                            money(transaction.amount)
                        )));
                        if button(
                            ui,
                            theme,
                            focus,
                            texts.get("therapie_ledger_edit"),
                            ButtonVariant::Secondary,
                        )
                        .activated
                        {
                            edit_id = Some(*id);
                        }
                        if button(
                            ui,
                            theme,
                            focus,
                            texts.get("therapie_ledger_delete"),
                            ButtonVariant::Ghost,
                        )
                        .activated
                        {
                            delete_id = Some(*id);
                        }
                    });
                }
            });
            if let Some(id) = edit_id {
                state.edit_ledger_entry(id);
            } else if let Some(id) = delete_id {
                state.ledger.delete_entry = Some(id);
                state.error = None;
                state.status = None;
            }
        }
    } else if crate::components::empty_state_action(
        ui,
        theme,
        focus,
        texts.get("therapie_ledger_empty"),
        texts.get("therapie_ledger_empty_hint"),
        texts.get("therapie_ledger_new_entry"),
    )
    .activated
    {
        state.start_new_ledger_entry(now);
    }

    // Opening balance dialog.
    let mut carryover_open = state.ledger.carryover_open;
    let mut save_carryover = false;
    {
        modal_foreground(
            ui.ctx(),
            theme,
            &mut carryover_open,
            texts.get("therapie_ledger_opening_title"),
            DIALOG_WIDTH_CONFIRM,
            |ui| {
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut state.ledger.cash_input,
                    texts.get("therapie_ledger_cash_start"),
                    "0.00",
                    None,
                );
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut state.ledger.bank_input,
                    texts.get("therapie_ledger_bank_start"),
                    "0.00",
                    None,
                );
                ui.add_space(10.0);
                let mut close = false;
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_save"),
                        ButtonVariant::Primary,
                    )
                    .activated
                    {
                        save_carryover = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_cancel"),
                        ButtonVariant::Ghost,
                    )
                    .activated
                    {
                        close = true;
                    }
                });
                close
            },
        );
    }
    if save_carryover {
        match state.save_ledger_carryover(store, now) {
            Ok(true) => state.ledger.carryover_open = false,
            Ok(false) => state.ledger.carryover_open = true,
            Err(_) => {
                state.error = Some("therapie_ledger_error_save");
                state.ledger.carryover_open = true;
            }
        }
    } else {
        state.ledger.carryover_open = carryover_open;
    }

    // Manual booking dialog.
    let mut entry_open = state.ledger.entry_open;
    let mut save_entry = false;
    let entry_title = if state.ledger.editing_entry.is_some() {
        texts.get("therapie_ledger_edit_title")
    } else {
        texts.get("therapie_ledger_entry_title")
    };
    {
        modal_foreground(
            ui.ctx(),
            theme,
            &mut entry_open,
            entry_title,
            DIALOG_WIDTH_FORM,
            |ui| {
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut state.ledger.entry_date,
                    texts.get("therapie_ledger_date"),
                    "YYYY-MM-DD",
                    None,
                );
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut state.ledger.entry_description,
                    texts.get("therapie_ledger_description"),
                    texts.get("therapie_ledger_description"),
                    None,
                );
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut state.ledger.entry_amount,
                    texts.get("therapie_ledger_amount"),
                    "0.00",
                    None,
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(texts.get("therapie_ledger_kind"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.horizontal_wrapped(|ui| {
                    for (income, key) in [
                        (true, "therapie_ledger_kind_income"),
                        (false, "therapie_ledger_kind_expense"),
                    ] {
                        let variant = if state.ledger.entry_income == income {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        };
                        if button(ui, theme, focus, texts.get(key), variant).activated {
                            state.ledger.entry_income = income;
                        }
                    }
                });
                ui.label(
                    RichText::new(texts.get("therapie_ledger_channel"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.horizontal_wrapped(|ui| {
                    for (cash, key) in [
                        (true, "therapie_ledger_channel_cash"),
                        (false, "therapie_ledger_channel_bank"),
                    ] {
                        let variant = if state.ledger.entry_cash == cash {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        };
                        if button(ui, theme, focus, texts.get(key), variant).activated {
                            state.ledger.entry_cash = cash;
                        }
                    }
                });
                if let Some(key) = state.error {
                    ui.add_space(6.0);
                    badge(ui, theme, texts.get(key), Tone::Danger);
                }
                ui.add_space(10.0);
                let mut close = false;
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_save"),
                        ButtonVariant::Primary,
                    )
                    .activated
                    {
                        save_entry = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_cancel"),
                        ButtonVariant::Ghost,
                    )
                    .activated
                    {
                        close = true;
                    }
                });
                close
            },
        );
    }
    if save_entry {
        match state.save_ledger_entry(store, now) {
            Ok(true) => state.ledger.entry_open = false,
            Ok(false) => state.ledger.entry_open = true,
            Err(_) => {
                state.error = Some("therapie_ledger_error_save");
                state.ledger.entry_open = true;
            }
        }
    } else {
        state.ledger.entry_open = entry_open;
        if !entry_open {
            state.ledger.editing_entry = None;
        }
    }

    // Delete confirmation for a manual booking.
    let mut delete_open = state.ledger.delete_entry.is_some();
    let mut confirm_delete = false;
    {
        modal_foreground(
            ui.ctx(),
            theme,
            &mut delete_open,
            texts.get("therapie_ledger_delete_title"),
            DIALOG_WIDTH_CONFIRM,
            |ui| {
                ui.label(texts.get("therapie_ledger_delete_body"));
                ui.add_space(10.0);
                let mut close = false;
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_ledger_delete"),
                        ButtonVariant::Danger,
                    )
                    .activated
                    {
                        confirm_delete = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_cancel"),
                        ButtonVariant::Ghost,
                    )
                    .activated
                    {
                        close = true;
                    }
                });
                close
            },
        );
    }
    if confirm_delete {
        if let Some(id) = state.ledger.delete_entry {
            if state.delete_ledger_entry(store, now, id).is_err() {
                state.error = Some("therapie_ledger_error_delete");
                state.status = None;
            }
        }
    } else if !delete_open {
        state.ledger.delete_entry = None;
    }

    // Issuer name dialog.
    let mut issuer_open = state.ledger.issuer_open;
    let mut save_issuer = false;
    {
        modal_foreground(
            ui.ctx(),
            theme,
            &mut issuer_open,
            texts.get("therapie_ledger_issuer_title"),
            DIALOG_WIDTH_CONFIRM,
            |ui| {
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut state.ledger.issuer_input,
                    texts.get("therapie_ledger_issuer_field"),
                    texts.get("therapie_ledger_issuer_field"),
                    None,
                );
                if let Some(key) = state.error {
                    ui.add_space(6.0);
                    badge(ui, theme, texts.get(key), Tone::Danger);
                }
                ui.add_space(10.0);
                let mut close = false;
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_save"),
                        ButtonVariant::Primary,
                    )
                    .activated
                    {
                        save_issuer = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_cancel"),
                        ButtonVariant::Ghost,
                    )
                    .activated
                    {
                        close = true;
                    }
                });
                close
            },
        );
    }
    if save_issuer {
        match state.save_ledger_issuer(store) {
            Ok(true) => state.ledger.issuer_open = false,
            Ok(false) => state.ledger.issuer_open = true,
            Err(_) => {
                state.error = Some("therapie_ledger_error_save");
                state.ledger.issuer_open = true;
            }
        }
    } else {
        state.ledger.issuer_open = issuer_open;
        if state.ledger.issuer_open && state.error.is_some() && !save_issuer {
            // Keep a prior validation message only while the dialog stays open.
        } else if !state.ledger.issuer_open {
            state.ledger.issuer_input = state.ledger.owner.clone();
        }
    }

    // Exports keep the same filenames and payloads as the accounting ledger.
    if csv_export {
        state.ledger.csv_export = true;
    }
    if excel_export {
        state.ledger.excel_export = true;
    }
    if state.ledger.csv_export {
        if let Some(month) = state.ledger.months.get(state.ledger.month_index.min(11)) {
            let csv = export_monthly_ledger_csv(month, &state.ledger.owner);
            let filename = format!(
                "Kassenbuch_{}_{}_{}_{}.csv",
                safe_file_component(&state.ledger.owner),
                month.year,
                month.month + 1,
                safe_file_component(&month.month_name)
            );
            #[cfg(target_arch = "wasm32")]
            {
                match crate::file_save::save_document_typed(
                    &filename,
                    csv.as_bytes(),
                    "text/csv;charset=utf-8",
                ) {
                    Ok(_) => {
                        state.status = Some("therapie_ledger_saved");
                        state.error = None;
                    }
                    Err(_) => {
                        state.error = Some("therapie_ledger_error_save");
                        state.status = None;
                    }
                }
            }
            #[cfg(all(not(target_arch = "wasm32"), feature = "dialogs"))]
            {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(&filename)
                    .add_filter("CSV", &["csv"])
                    .save_file()
                {
                    if std::fs::write(path, csv.as_bytes()).is_ok() {
                        state.status = Some("therapie_ledger_saved");
                        state.error = None;
                    } else {
                        state.error = Some("therapie_ledger_error_save");
                        state.status = None;
                    }
                }
            }
            #[cfg(all(not(target_arch = "wasm32"), not(feature = "dialogs")))]
            {
                let _ = filename;
                ui.ctx().output_mut(|output| output.copied_text = csv);
                state.error = None;
                state.status = Some("therapie_ledger_saved");
            }
        }
        state.ledger.csv_export = false;
    }
    if state.ledger.excel_export {
        let workbook = export_tax_advisor_excel_xml(
            state.ledger.year,
            &state.ledger.owner,
            &state.ledger.currency,
            &state.ledger.language,
            &state.ledger.months,
        );
        let filename = format!(
            "Ein_und_Ausgaben_{}_{}.xls",
            safe_file_component(&state.ledger.owner),
            state.ledger.year
        );
        #[cfg(target_arch = "wasm32")]
        {
            match crate::file_save::save_document_typed(
                &filename,
                workbook.as_bytes(),
                "application/vnd.ms-excel;charset=utf-8",
            ) {
                Ok(_) => {
                    state.status = Some("therapie_ledger_saved");
                    state.error = None;
                }
                Err(_) => {
                    state.error = Some("therapie_ledger_error_save");
                    state.status = None;
                }
            }
        }
        #[cfg(all(not(target_arch = "wasm32"), feature = "dialogs"))]
        {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name(&filename)
                .add_filter("Excel SpreadsheetML", &["xls"])
                .save_file()
            {
                if std::fs::write(path, workbook.as_bytes()).is_ok() {
                    state.status = Some("therapie_ledger_saved");
                    state.error = None;
                } else {
                    state.error = Some("therapie_ledger_error_save");
                    state.status = None;
                }
            }
        }
        #[cfg(all(not(target_arch = "wasm32"), not(feature = "dialogs")))]
        {
            let _ = filename;
            ui.ctx().output_mut(|output| output.copied_text = workbook);
            state.error = None;
            state.status = Some("therapie_ledger_saved");
        }
        state.ledger.excel_export = false;
    }
    if state.ledger.pdf_export {
        if let Some(month) = state.ledger.months.get(state.ledger.month_index.min(11)) {
            let pdf = crate::tax_ledger_print::print_pdf(
                texts,
                texts.get("therapie_ledger_title"),
                &state.ledger.owner,
                &state.ledger.currency,
                month,
            );
            let filename = format!(
                "Kassenbuch_{}_{}_{}_{}.pdf",
                safe_file_component(&state.ledger.owner),
                month.year,
                month.month + 1,
                safe_file_component(&month.month_name)
            );
            #[cfg(target_arch = "wasm32")]
            {
                match crate::file_save::save_document_typed(&filename, &pdf, "application/pdf") {
                    Ok(_) => {
                        state.status = Some("therapie_ledger_pdf_saved");
                        state.error = None;
                    }
                    Err(_) => {
                        state.error = Some("therapie_ledger_error_save");
                        state.status = None;
                    }
                }
            }
            #[cfg(all(not(target_arch = "wasm32"), feature = "dialogs"))]
            {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(&filename)
                    .add_filter("PDF", &["pdf"])
                    .save_file()
                {
                    if std::fs::write(path, &pdf).is_ok() {
                        state.status = Some("therapie_ledger_pdf_saved");
                        state.error = None;
                    } else {
                        state.error = Some("therapie_ledger_error_save");
                        state.status = None;
                    }
                }
            }
            #[cfg(all(not(target_arch = "wasm32"), not(feature = "dialogs")))]
            {
                let _ = (&filename, &pdf);
                state.error = Some("therapie_ledger_error_save");
                state.status = None;
            }
        }
        state.ledger.pdf_export = false;
    }
}

fn appointments_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut TherapieState,
    store: &Store,
    now: i64,
) {
    let subtitle = format!(
        "{} · {}",
        state.appointments.len(),
        texts.get("therapie_appointments_subtitle")
    );
    screen_header(
        ui,
        theme,
        texts,
        focus,
        state,
        texts.get("therapie_appointments_title"),
        &subtitle,
    );
    ui.add_space(8.0);
    messages(ui, theme, texts, state);
    tabs(ui, theme, texts, focus, state, store);
    ui.add_space(8.0);

    let mut create = false;
    toolbar(
        ui,
        focus,
        300.0,
        |ui, focus, reserve| {
            search_field_reserved(
                ui,
                theme,
                focus,
                &mut state.appointment_query,
                texts.get("therapie_appointments_search"),
                reserve,
            );
        },
        |ui, focus| {
            if button(
                ui,
                theme,
                focus,
                texts.get("therapie_appointments_new"),
                ButtonVariant::Primary,
            )
            .activated
            {
                create = true;
            }
        },
    );
    if create {
        state.start_appointment(now);
    }
    ui.add_space(8.0);

    ui.horizontal_wrapped(|ui| {
        let mut options = vec![(String::new(), texts.get("therapie_appointments_filter_all"))];
        for status in [
            TherapyAppointmentStatus::Scheduled,
            TherapyAppointmentStatus::Attended,
            TherapyAppointmentStatus::Cancelled,
            TherapyAppointmentStatus::Missed,
        ] {
            options.push((
                status.as_str().to_string(),
                texts.get(TherapieState::appointment_status_key(status)),
            ));
        }
        for (value, label) in options {
            let variant = if state.appointment_filter == value {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Ghost
            };
            if button(ui, theme, focus, label, variant).activated {
                state.appointment_filter = value;
            }
        }
    });
    ui.add_space(8.0);

    let appointments = state.filtered_appointments(texts);
    if appointments.is_empty() {
        card(ui, theme, |ui| {
            ui.set_min_width(ui.available_width());
            empty_state(
                ui,
                theme,
                texts.get("therapie_appointments_empty"),
                texts.get("therapie_appointments_empty_hint"),
            );
        });
        return;
    }
    let mut edit = None;
    let mut delete = None;
    let mut chosen = None;
    card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        for appointment in &appointments {
            ui.horizontal_wrapped(|ui| {
                if button(
                    ui,
                    theme,
                    focus,
                    &state.client_name(texts, appointment.client_id),
                    ButtonVariant::Ghost,
                )
                .activated
                {
                    chosen = Some(appointment.client_id);
                }
                let mut when = appointment.date.clone();
                if !appointment.time.trim().is_empty() {
                    when.push_str(" · ");
                    when.push_str(appointment.time.trim());
                }
                ui.label(
                    RichText::new(when)
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                let tone = match appointment.status {
                    TherapyAppointmentStatus::Attended => Tone::Success,
                    TherapyAppointmentStatus::Cancelled => Tone::Accent,
                    TherapyAppointmentStatus::Missed => Tone::Danger,
                    TherapyAppointmentStatus::Scheduled => Tone::Accent,
                };
                badge(
                    ui,
                    theme,
                    texts.get(TherapieState::appointment_status_key(appointment.status)),
                    tone,
                );
            });
            if !appointment.notes.trim().is_empty() {
                ui.label(
                    RichText::new(appointment.notes.trim())
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            }
            ui.horizontal(|ui| {
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("therapie_edit"),
                    ButtonVariant::Ghost,
                )
                .activated
                {
                    edit = Some(appointment.id);
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("therapie_session_delete"),
                    ButtonVariant::Ghost,
                )
                .activated
                {
                    delete = Some(appointment.id);
                }
            });
            ui.add_space(6.0);
        }
    });
    if let Some(id) = edit {
        state.edit_appointment(id);
    }
    if let Some(id) = delete {
        state.appointment_to_delete = Some(id);
    }
    if let Some(id) = chosen.filter(|id| state.clients.iter().any(|client| client.id == *id)) {
        if state.select(store, id).is_err() {
            state.error = Some("therapie_error_load");
        }
    }
}

/// Editor dialog for a planned practice appointment.
fn appointment_dialog(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut TherapieState,
    store: &Store,
    now: i64,
) {
    if !state.appointment_dialog_open {
        return;
    }
    let mut open = true;
    let mut save = false;
    {
        let focus = &mut *focus;
        modal(
            ctx,
            theme,
            &mut open,
            texts.get("therapie_appointments_title"),
            |ui| {
                ui.label(
                    RichText::new(texts.get("therapie_appointments_client"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                egui::ComboBox::from_id_source("therapy-appointment-client")
                    .selected_text(
                        state
                            .appointment_client_id
                            .and_then(|id| state.clients.iter().find(|client| client.id == id))
                            .map(|client| client.name.as_str())
                            .unwrap_or(texts.get("therapie_appointments_unknown")),
                    )
                    .show_ui(ui, |ui| {
                        for client in &state.clients {
                            ui.selectable_value(
                                &mut state.appointment_client_id,
                                Some(client.id),
                                &client.name,
                            );
                        }
                    });
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut state.appointment_date,
                    texts.get("therapie_appointments_date"),
                    "2026-12-20",
                    None,
                );
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut state.appointment_time,
                    texts.get("therapie_appointments_time"),
                    "14:00",
                    None,
                );
                ui.label(
                    RichText::new(texts.get("therapie_appointments_status"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                egui::ComboBox::from_id_source("therapy-appointment-status")
                    .selected_text(texts.get(TherapieState::appointment_status_key(
                        state.appointment_status,
                    )))
                    .show_ui(ui, |ui| {
                        for status in [
                            TherapyAppointmentStatus::Scheduled,
                            TherapyAppointmentStatus::Attended,
                            TherapyAppointmentStatus::Cancelled,
                            TherapyAppointmentStatus::Missed,
                        ] {
                            ui.selectable_value(
                                &mut state.appointment_status,
                                status,
                                texts.get(TherapieState::appointment_status_key(status)),
                            );
                        }
                    });
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut state.appointment_notes,
                    texts.get("therapie_appointments_notes"),
                    texts.get("therapie_appointments_notes_hint"),
                    None,
                );
                ui.add_space(12.0);
                let mut close = false;
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_appointments_save"),
                        ButtonVariant::Primary,
                    )
                    .activated
                    {
                        save = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_cancel"),
                        ButtonVariant::Secondary,
                    )
                    .activated
                    {
                        close = true;
                    }
                });
                close
            },
        );
    }
    if !open {
        state.cancel_appointment_edit();
        state.error = None;
        state.status = None;
        return;
    }
    if save && state.save_appointment(store, now).is_err() {
        state.error = Some("therapie_error_load");
    }
}

fn mileage_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut TherapieState,
    store: &Store,
) {
    let subtitle = format!(
        "{} · {}",
        state.trips.len(),
        texts.get("therapie_mileage_subtitle")
    );
    screen_header(
        ui,
        theme,
        texts,
        focus,
        state,
        texts.get("therapie_mileage_title"),
        &subtitle,
    );
    ui.add_space(8.0);
    messages(ui, theme, texts, state);
    tabs(ui, theme, texts, focus, state, store);
    ui.add_space(6.0);

    let total_km_milli: i64 = state.trips.iter().map(TherapyTrip::distance_km_milli).sum();
    let total_cents: i64 = state
        .trips
        .iter()
        .map(|trip| trip.reimbursement().cents())
        .sum();
    ui.columns(2, |columns| {
        kpi(
            &mut columns[0],
            theme,
            texts.get("therapie_mileage_total_distance"),
            &format!("{} km", decimal(total_km_milli as f64 / 1000.0, 1)),
        );
        kpi(
            &mut columns[1],
            theme,
            texts.get("therapie_mileage_total_reimbursement"),
            &money(Money::from_cents(total_cents)),
        );
    });
    ui.add_space(10.0);

    let mut save = false;
    let mut clear = false;
    card(ui, theme, |ui| {
        ui.label(RichText::new(texts.get("therapie_mileage_editor")).strong());
        text_field(
            ui,
            theme,
            focus,
            &mut state.trip_date,
            texts.get("therapie_trip_date"),
            "",
            None,
        );
        ui.label(
            RichText::new(texts.get("therapie_trip_client"))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
        egui::ComboBox::from_id_source("therapy-mileage-client")
            .selected_text(
                state
                    .trip_client_id
                    .and_then(|id| state.clients.iter().find(|client| client.id == id))
                    .map(|client| client.name.as_str())
                    .unwrap_or(texts.get("therapie_trip_no_client")),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut state.trip_client_id,
                    None,
                    texts.get("therapie_trip_no_client"),
                );
                for client in &state.clients {
                    ui.selectable_value(&mut state.trip_client_id, Some(client.id), &client.name);
                }
            });
        text_field(
            ui,
            theme,
            focus,
            &mut state.trip_departure,
            texts.get("therapie_trip_departure"),
            "",
            None,
        );
        text_field(
            ui,
            theme,
            focus,
            &mut state.trip_destination,
            texts.get("therapie_trip_destination"),
            "",
            None,
        );
        text_field(
            ui,
            theme,
            focus,
            &mut state.trip_purpose,
            texts.get("therapie_trip_purpose"),
            "",
            None,
        );
        text_field(
            ui,
            theme,
            focus,
            &mut state.trip_start_km,
            texts.get("therapie_trip_start_km"),
            "",
            None,
        );
        text_field(
            ui,
            theme,
            focus,
            &mut state.trip_end_km,
            texts.get("therapie_trip_end_km"),
            "",
            None,
        );
        text_field(
            ui,
            theme,
            focus,
            &mut state.trip_rate,
            texts.get("therapie_trip_rate"),
            "",
            None,
        );
        ui.horizontal(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("therapie_trip_save"),
                ButtonVariant::Primary,
            )
            .activated
            {
                save = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("therapie_trip_clear"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                clear = true;
            }
        });
    });
    if save && state.save_trip(store).is_err() {
        state.error = Some("therapie_error_load");
    }
    if clear {
        state.clear_trip_draft();
        state.error = None;
        state.status = None;
    }

    ui.add_space(12.0);
    card(ui, theme, |ui| {
        ui.label(RichText::new(texts.get("therapie_mileage_history")).strong());
        search_field_reserved(
            ui,
            theme,
            focus,
            &mut state.trip_query,
            texts.get("therapie_mileage_search"),
            240.0,
        );
        let needle = state.trip_query.trim().to_lowercase();
        let trips: Vec<_> = state
            .trips
            .iter()
            .filter(|trip| {
                needle.is_empty()
                    || trip.departure.to_lowercase().contains(&needle)
                    || trip.destination.to_lowercase().contains(&needle)
                    || trip.purpose.to_lowercase().contains(&needle)
                    || trip
                        .client_id
                        .and_then(|id| state.clients.iter().find(|client| client.id == id))
                        .is_some_and(|client| client.name.to_lowercase().contains(&needle))
            })
            .cloned()
            .collect();
        if trips.is_empty() {
            empty_state(
                ui,
                theme,
                texts.get("therapie_mileage_empty"),
                texts.get("therapie_mileage_empty_hint"),
            );
        } else {
            let mut edit = None;
            let mut delete = None;
            egui::Grid::new("socdof-therapy-mileage")
                .num_columns(8)
                .spacing(egui::vec2(12.0, 8.0))
                .show(ui, |ui| {
                    for key in [
                        "therapie_trip_date",
                        "therapie_trip_route",
                        "therapie_trip_purpose",
                        "therapie_trip_odometer",
                        "therapie_trip_distance",
                        "therapie_trip_rate",
                        "therapie_trip_amount",
                        "therapie_trip_actions",
                    ] {
                        ui.label(RichText::new(texts.get(key)).strong().size(FONT_SMALL));
                    }
                    ui.end_row();
                    for trip in &trips {
                        ui.label(&trip.date);
                        ui.label(format!("{} → {}", trip.departure, trip.destination));
                        ui.label(&trip.purpose);
                        ui.label(format!(
                            "{} → {}",
                            decimal(trip.start_km_milli as f64 / 1000.0, 1),
                            decimal(trip.end_km_milli as f64 / 1000.0, 1)
                        ));
                        ui.label(format!(
                            "{} km",
                            decimal(trip.distance_km_milli() as f64 / 1000.0, 1)
                        ));
                        ui.label(decimal(trip.rate_cents_per_km as f64 / 100.0, 2));
                        ui.label(money(trip.reimbursement()));
                        ui.horizontal(|ui| {
                            if button(
                                ui,
                                theme,
                                focus,
                                texts.get("therapie_edit"),
                                ButtonVariant::Ghost,
                            )
                            .activated
                            {
                                edit = Some(trip.id);
                            }
                            if button(
                                ui,
                                theme,
                                focus,
                                texts.get("therapie_session_delete"),
                                ButtonVariant::Ghost,
                            )
                            .activated
                            {
                                delete = Some(trip.id);
                            }
                        });
                        ui.end_row();
                    }
                });
            if let Some(id) = edit {
                state.edit_trip(id);
            }
            if let Some(id) = delete {
                state.trip_to_delete = Some(id);
            }
        }
    });
}

/// Renders the therapy screen into the context.
/// Renders the therapy screen into the context.
pub fn therapie(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut TherapieState,
    store: &Store,
    now: i64,
) {
    egui::CentralPanel::default()
        .frame(
            egui::Frame::none()
                .fill(theme.palette.background)
                .inner_margin(egui::Margin::same(24.0)),
        )
        .show(ctx, |ui| {
            therapie_window(ctx, true, ui, theme, texts, focus, state, store, now);
        });
}

/// Renders the complete therapy workflow inside a native desktop window.
#[allow(clippy::too_many_arguments)]
pub fn therapie_window(
    ctx: &Context,
    active: bool,
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut TherapieState,
    store: &Store,
    now: i64,
) {
    if active && !state.confirm_delete && ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        if state.view == TherapieView::Ledger
            && (state.ledger.entry_open
                || state.ledger.carryover_open
                || state.ledger.issuer_open
                || state.ledger.delete_entry.is_some()
                || state.ledger.print_preview)
        {
            state.ledger.entry_open = false;
            state.ledger.editing_entry = None;
            state.ledger.carryover_open = false;
            state.ledger.issuer_open = false;
            state.ledger.issuer_input = state.ledger.owner.clone();
            state.ledger.delete_entry = None;
            state.ledger.print_preview = false;
            state.error = None;
        } else {
            match state.view {
                TherapieView::Overview => state.back = true,
                TherapieView::List => state.view = TherapieView::Overview,
                TherapieView::Detail => state.view = TherapieView::List,
                TherapieView::Form => state.cancel_edit(),
                TherapieView::Mileage => state.view = TherapieView::Overview,
                TherapieView::Appointments => state.view = TherapieView::Overview,
                TherapieView::Ledger => state.view = TherapieView::Overview,
            }
        }
    }

    if state.refresh(store).is_err() {
        state.error = Some("therapie_error_load");
    }
    if state.view == TherapieView::Ledger && state.refresh_ledger(store, now).is_err() {
        state.error = Some("therapie_error_load");
    }

    egui::ScrollArea::vertical().show(ui, |ui| match state.view {
        TherapieView::Overview => overview_view(ui, theme, texts, focus, state, store, now),
        TherapieView::List => list_view(ui, theme, texts, focus, state, store),
        TherapieView::Detail => detail_view(ui, theme, texts, focus, state, store, now),
        TherapieView::Form => form_view(ui, theme, texts, focus, state, store, now),
        TherapieView::Mileage => mileage_view(ui, theme, texts, focus, state, store),
        TherapieView::Appointments => appointments_view(ui, theme, texts, focus, state, store, now),
        TherapieView::Ledger => ledger_view(ui, theme, texts, focus, state, store, now),
    });

    appointment_dialog(ctx, theme, texts, focus, state, store, now);

    let mut appointment_dialog_open = state.appointment_to_delete.is_some();
    let mut confirm_appointment_delete = false;
    {
        let focus = &mut *focus;
        modal(
            ctx,
            theme,
            &mut appointment_dialog_open,
            texts.get("therapie_appointments_delete_title"),
            |ui| {
                ui.label(texts.get("therapie_appointments_delete_body"));
                ui.add_space(12.0);
                let mut close = false;
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_delete_confirm"),
                        ButtonVariant::Danger,
                    )
                    .activated
                    {
                        confirm_appointment_delete = true;
                        close = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_delete_cancel"),
                        ButtonVariant::Secondary,
                    )
                    .activated
                    {
                        close = true;
                    }
                });
                close
            },
        );
    }
    if !appointment_dialog_open {
        state.appointment_to_delete = None;
    }
    if confirm_appointment_delete {
        if let Some(id) = state.appointment_to_delete.take() {
            if state.delete_appointment(store, id).is_err() {
                state.error = Some("therapie_error_delete");
            }
        }
    }

    linked_invoice_print_dialog(ctx, theme, texts, focus, state, store, now);

    let mut open = state.confirm_delete;
    let mut confirm = false;
    {
        let focus = &mut *focus;
        modal(
            ctx,
            theme,
            &mut open,
            texts.get("therapie_delete_title"),
            |ui| {
                ui.label(texts.get("therapie_delete_body"));
                ui.add_space(12.0);
                let mut close = false;
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_delete_confirm"),
                        ButtonVariant::Danger,
                    )
                    .activated
                    {
                        confirm = true;
                        close = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_delete_cancel"),
                        ButtonVariant::Secondary,
                    )
                    .activated
                    {
                        close = true;
                    }
                });
                close
            },
        );
    }
    state.confirm_delete = open;

    if confirm && state.delete_selected(store).is_err() {
        state.error = Some("therapie_error_delete");
    }

    fn linked_invoice_print_dialog(
        ctx: &Context,
        theme: &Theme,
        texts: &UiTexts,
        focus: &mut FocusState,
        state: &mut TherapieState,
        store: &Store,
        now: i64,
    ) {
        let Some(invoice_id) = state.print_invoice_id else {
            return;
        };
        let Some(invoice) = state
            .linked_invoices
            .iter()
            .find(|invoice| invoice.id == invoice_id)
            .cloned()
        else {
            state.print_invoice_id = None;
            state.invoice_actions.action = None;
            state.error = Some("therapie_error_invoice");
            return;
        };

        let company = match store.company_profile() {
            Ok(company) => company,
            Err(_) => {
                state.error = Some("therapie_error_load");
                return;
            }
        };
        let contact = match store.invoice_recipient(&invoice) {
            Ok(contact) => contact,
            Err(_) => {
                state.error = Some("therapie_error_load");
                return;
            }
        };
        let template = match invoice_template::active(store) {
            Ok(template) => template,
            Err(_) => {
                state.error = Some("therapie_error_load");
                return;
            }
        };
        let layout = match document_layout::load(store) {
            Ok(layout) => layout,
            Err(_) => {
                state.error = Some("therapie_error_load");
                return;
            }
        };
        let customer = contact
            .as_ref()
            .map_or_else(String::new, |contact| contact.display_name());
        let _ = invoice_actions::dialogs(
            ctx,
            theme,
            texts,
            focus,
            &mut state.invoice_actions,
            &DialogData {
                invoice: &invoice,
                customer: &customer,
                contact: contact.as_ref(),
                company: &company,
                store,
                now,
                template: &template,
                layout: &layout,
            },
        );
        if state.invoice_actions.action.is_none() {
            state.print_invoice_id = None;
        }
    }

    let mut session_dialog_open = state.session_to_delete.is_some();
    let mut confirm_session_delete = false;
    {
        let focus = &mut *focus;
        modal(
            ctx,
            theme,
            &mut session_dialog_open,
            texts.get("therapie_session_delete_title"),
            |ui| {
                ui.label(texts.get("therapie_session_delete_body"));
                ui.add_space(12.0);
                let mut close = false;
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_session_delete_confirm"),
                        ButtonVariant::Danger,
                    )
                    .activated
                    {
                        confirm_session_delete = true;
                        close = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_delete_cancel"),
                        ButtonVariant::Secondary,
                    )
                    .activated
                    {
                        close = true;
                    }
                });
                close
            },
        );
    }
    if confirm_session_delete {
        if state.confirm_session_delete(store).is_err() {
            state.error = Some("therapie_error_session");
        }
    } else if !session_dialog_open {
        state.cancel_session_delete();
    }

    let mut trip_dialog_open = state.trip_to_delete.is_some();
    let mut confirm_trip_delete = false;
    {
        let focus = &mut *focus;
        modal(
            ctx,
            theme,
            &mut trip_dialog_open,
            texts.get("therapie_trip_delete_title"),
            |ui| {
                ui.label(texts.get("therapie_trip_delete_body"));
                ui.add_space(12.0);
                let mut close = false;
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_trip_delete_confirm"),
                        ButtonVariant::Danger,
                    )
                    .activated
                    {
                        confirm_trip_delete = true;
                        close = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("therapie_delete_cancel"),
                        ButtonVariant::Secondary,
                    )
                    .activated
                    {
                        close = true;
                    }
                });
                close
            },
        );
    }
    if confirm_trip_delete {
        if let Some(id) = state.trip_to_delete.take() {
            if state.delete_trip(store, id).is_err() {
                state.error = Some("therapie_error_load");
            }
        }
    } else if !trip_dialog_open {
        state.trip_to_delete = None;
    }
}

fn list_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut TherapieState,
    store: &Store,
) {
    let subtitle = format!(
        "{} · {}",
        state.clients.len(),
        texts.get("therapie_subtitle")
    );
    screen_header(
        ui,
        theme,
        texts,
        focus,
        state,
        texts.get("therapie_title"),
        &subtitle,
    );
    ui.add_space(8.0);
    messages(ui, theme, texts, state);
    tabs(ui, theme, texts, focus, state, store);
    ui.add_space(6.0);

    let mut create = false;
    let mut open_mileage = false;
    toolbar(
        ui,
        focus,
        300.0,
        |ui, focus, reserve| {
            search_field_reserved(
                ui,
                theme,
                focus,
                &mut state.query,
                texts.get("therapie_search"),
                reserve,
            );
        },
        |ui, focus| {
            if button(
                ui,
                theme,
                focus,
                texts.get("therapie_mileage_open"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                open_mileage = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("therapie_new"),
                ButtonVariant::Primary,
            )
            .activated
            {
                create = true;
            }
        },
    );
    if open_mileage {
        let _ = state.open_mileage(store);
    }
    if create {
        state.start_new();
        return;
    }

    ui.add_space(12.0);
    if state.clients.is_empty() {
        let searching = !state.query.trim().is_empty();
        card(ui, theme, |ui| {
            let (title, hint) = if searching {
                ("therapie_no_results", "therapie_no_results_hint")
            } else {
                ("therapie_empty_title", "therapie_empty_hint")
            };
            empty_state(ui, theme, texts.get(title), texts.get(hint));
        });
        return;
    }

    let mut chosen = None;
    card(ui, theme, |ui| {
        if ui.available_width() < crate::components::FORM_STACK_WIDTH {
            // Four grid columns reached 373 px on a 360 px screen; each client becomes a block
            // that spans the card, so the list does not collapse into a narrow sliver.
            ui.set_min_width(ui.available_width());
            for client in &state.clients {
                let count = store.therapy_session_count(client.id).unwrap_or(0);
                if button(ui, theme, focus, &client.name, ButtonVariant::Ghost).activated {
                    chosen = Some(client.id);
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!("{count} · {}", texts.get("therapie_col_sessions")))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                    ui.label(
                        RichText::new(money(client.hourly_rate))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                    badge(
                        ui,
                        theme,
                        texts.get(if client.active {
                            "therapie_state_active"
                        } else {
                            "therapie_state_inactive"
                        }),
                        if client.active {
                            Tone::Success
                        } else {
                            Tone::Accent
                        },
                    );
                });
                ui.add_space(4.0);
            }
        } else {
            // A grid sizes itself to its columns, which left the client table as a small card in
            // the corner of the page; the table spans the panel like every other list.
            ui.set_min_width(ui.available_width());
            egui::Grid::new("socdof-therapie-table")
                .num_columns(4)
                .spacing(egui::vec2(16.0, 8.0))
                .show(ui, |ui| {
                    for key in [
                        "therapie_col_name",
                        "therapie_col_sessions",
                        "therapie_col_hourly",
                        "therapie_col_state",
                    ] {
                        ui.label(
                            RichText::new(texts.get(key))
                                .size(FONT_SMALL)
                                .strong()
                                .color(theme.palette.text_muted),
                        );
                    }
                    ui.end_row();
                    for client in &state.clients {
                        let count = store.therapy_session_count(client.id).unwrap_or(0);
                        if button(ui, theme, focus, &client.name, ButtonVariant::Ghost).activated {
                            chosen = Some(client.id);
                        }
                        ui.label(count.to_string());
                        ui.label(money(client.hourly_rate));
                        badge(
                            ui,
                            theme,
                            texts.get(if client.active {
                                "therapie_state_active"
                            } else {
                                "therapie_state_inactive"
                            }),
                            if client.active {
                                Tone::Success
                            } else {
                                Tone::Accent
                            },
                        );
                        ui.end_row();
                    }
                });
        }
    });

    if let Some(id) = chosen {
        if state.select(store, id).is_err() {
            state.error = Some("therapie_error_load");
        }
    }
}

fn detail_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut TherapieState,
    store: &Store,
    now: i64,
) {
    let Some(client) = state.current().cloned() else {
        state.view = TherapieView::List;
        return;
    };
    state.prepare_new_session(now);
    let summary = state.summary();
    let sessions = state.sessions.clone();

    let subtitle = format!(
        "{} · {}",
        money(client.hourly_rate),
        texts.get("therapie_per_hour")
    );
    screen_header(
        ui,
        theme,
        texts,
        focus,
        state,
        texts.get("therapie_detail_title"),
        &subtitle,
    );
    ui.add_space(8.0);
    messages(ui, theme, texts, state);
    ui.add_space(6.0);

    let kpis = [
        ("therapie_kpi_sessions", summary.sessions.to_string()),
        (
            "therapie_kpi_hours",
            format!("{} h", decimal(summary.minutes as f64 / 60.0, 2)),
        ),
        (
            "therapie_kpi_kilometers",
            format!(
                "{} km",
                decimal(summary.kilometers_milli as f64 / 1000.0, 1)
            ),
        ),
        ("therapie_kpi_open", money(summary.open)),
    ];
    if ui.available_width() < crate::components::FORM_STACK_WIDTH {
        for (label, value) in kpis {
            kpi(ui, theme, texts.get(label), &value);
            ui.add_space(6.0);
        }
    } else {
        ui.columns(4, |columns| {
            kpi(
                &mut columns[0],
                theme,
                texts.get("therapie_kpi_sessions"),
                &summary.sessions.to_string(),
            );
            kpi(
                &mut columns[1],
                theme,
                texts.get("therapie_kpi_hours"),
                &format!("{} h", decimal(summary.minutes as f64 / 60.0, 2)),
            );
            kpi(
                &mut columns[2],
                theme,
                texts.get("therapie_kpi_kilometers"),
                &format!(
                    "{} km",
                    decimal(summary.kilometers_milli as f64 / 1000.0, 1)
                ),
            );
            kpi(
                &mut columns[3],
                theme,
                texts.get("therapie_kpi_open"),
                &money(summary.open),
            );
        });
    }

    ui.add_space(12.0);
    card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(&client.name).size(FONT_TITLE).strong());
            badge(
                ui,
                theme,
                texts.get(if client.active {
                    "therapie_state_active"
                } else {
                    "therapie_state_inactive"
                }),
                if client.active {
                    Tone::Success
                } else {
                    Tone::Accent
                },
            );
            badge(
                ui,
                theme,
                &format!("{} {}", texts.get("therapie_billed"), money(summary.billed)),
                Tone::Accent,
            );
        });
        ui.add_space(6.0);
        for (label, value) in [
            ("therapie_email", client.email.as_str()),
            ("therapie_phone", client.phone.as_str()),
            ("therapie_kilometer_rate", ""),
            ("therapie_notes", client.notes.as_str()),
        ] {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(texts.get(label))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                if label == "therapie_kilometer_rate" {
                    ui.label(format!("{} / km", money(client.kilometer_rate)));
                } else {
                    ui.label(value);
                }
            });
        }
    });

    ui.add_space(12.0);
    card(ui, theme, |ui| {
        // The sessions grid widens the content of this card past the card edge, so the card width is
        // measured once here and every field row below is laid out inside that width.
        let form_width = ui.available_width();
        ui.label(
            RichText::new(texts.get("therapie_sessions_title"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.add_space(8.0);
        if sessions.is_empty() {
            ui.label(
                RichText::new(texts.get("therapie_sessions_empty"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
        } else {
            let mut remove = None;
            let mut edit_session = None;
            if ui.available_width() < crate::components::FORM_STACK_WIDTH {
                // Five session columns reached 643 px; each session becomes a block on the phone.
                for session in &sessions {
                    ui.label(RichText::new(format_date(session.started_at)).strong());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("{} min", session.minutes));
                        ui.label(format!("{} km", decimal(session.kilometers(), 1)));
                        ui.label(money(therapy::session_amount(session, &client)));
                        if session.is_billed() {
                            badge(ui, theme, texts.get("therapie_billed_badge"), Tone::Success);
                        } else if button(
                            ui,
                            theme,
                            focus,
                            texts.get("therapie_session_delete"),
                            ButtonVariant::Ghost,
                        )
                        .activated
                        {
                            remove = Some(session.id);
                        }
                    });
                    ui.label(&session.notes);
                    if !session.is_billed()
                        && button(
                            ui,
                            theme,
                            focus,
                            texts.get("therapie_edit"),
                            ButtonVariant::Ghost,
                        )
                        .activated
                    {
                        edit_session = Some(session.id);
                    }
                    ui.add_space(6.0);
                }
            } else {
                egui::Grid::new("socdof-therapie-sessions")
                    .num_columns(5)
                    .spacing(egui::vec2(16.0, 8.0))
                    .show(ui, |ui| {
                        for key in [
                            "therapie_col_date",
                            "therapie_col_minutes",
                            "therapie_col_kilometers",
                            "therapie_col_amount",
                            "therapie_col_notes",
                        ] {
                            ui.label(
                                RichText::new(texts.get(key))
                                    .size(FONT_SMALL)
                                    .strong()
                                    .color(theme.palette.text_muted),
                            );
                        }
                        ui.end_row();
                        // The note column takes the rest of the card width, so the action buttons of
                        // the row stay inside the card.
                        let note_width = (form_width - 430.0).max(120.0);
                        for session in &sessions {
                            ui.label(format_date(session.started_at));
                            ui.label(session.minutes.to_string());
                            ui.label(decimal(session.kilometers(), 1));
                            ui.horizontal(|ui| {
                                ui.label(money(therapy::session_amount(session, &client)));
                                if session.is_billed() {
                                    badge(
                                        ui,
                                        theme,
                                        texts.get("therapie_billed_badge"),
                                        Tone::Success,
                                    );
                                } else if button(
                                    ui,
                                    theme,
                                    focus,
                                    texts.get("therapie_session_delete"),
                                    ButtonVariant::Ghost,
                                )
                                .activated
                                {
                                    remove = Some(session.id);
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.allocate_ui_with_layout(
                                    Vec2::new(note_width, 18.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.add(egui::Label::new(&session.notes).wrap(true));
                                    },
                                );
                                if !session.is_billed()
                                    && button(
                                        ui,
                                        theme,
                                        focus,
                                        texts.get("therapie_edit"),
                                        ButtonVariant::Ghost,
                                    )
                                    .activated
                                {
                                    edit_session = Some(session.id);
                                }
                            });
                            ui.end_row();
                        }
                    });
            }

            if let Some(id) = edit_session {
                state.start_edit_session(id);
            }
            if let Some(id) = remove {
                state.request_session_delete(id);
            }
        }

        if !state.linked_invoices.is_empty() {
            ui.add_space(8.0);
            ui.separator();
            ui.label(
                RichText::new(texts.get("invoices_print_title"))
                    .size(FONT_SMALL)
                    .strong(),
            );
            let mut print_invoice = None;
            for invoice in &state.linked_invoices {
                ui.horizontal(|ui| {
                    ui.label(format!(
                        "{} · {} · {}",
                        invoice.number,
                        format_date(invoice.issued_at),
                        money(invoice.total_gross())
                    ));
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("invoices_print_button"),
                        ButtonVariant::Secondary,
                    )
                    .activated
                    {
                        print_invoice = Some(invoice.id);
                    }
                });
            }
            if let Some(invoice_id) = print_invoice {
                state.open_linked_invoice_print(invoice_id);
            }
        }

        ui.add_space(10.0);
        let mut add = false;
        if ui.available_width() < crate::components::FORM_STACK_WIDTH {
            // Two full-width date/time fields side by side grew the page to 454 px.
            text_field(
                ui,
                theme,
                focus,
                &mut state.session_date,
                texts.get("therapie_session_date"),
                "YYYY-MM-DD",
                None,
            );
            ui.add_space(4.0);
            text_field(
                ui,
                theme,
                focus,
                &mut state.session_time,
                texts.get("therapie_session_time"),
                "HH:MM",
                None,
            );
        } else {
            // Two equal columns: a `text_field` fills the width it is given, so the first field
            // in a plain row left the time field one character wide. The row is bound to the card
            // width measured above, because the session grid widens the available width.
            ui.allocate_ui_with_layout(
                Vec2::new(form_width, 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.columns(2, |columns| {
                        text_field(
                            &mut columns[0],
                            theme,
                            focus,
                            &mut state.session_date,
                            texts.get("therapie_session_date"),
                            "YYYY-MM-DD",
                            None,
                        );
                        text_field(
                            &mut columns[1],
                            theme,
                            focus,
                            &mut state.session_time,
                            texts.get("therapie_session_time"),
                            "HH:MM",
                            None,
                        );
                    })
                },
            );
        }
        text_field(
            ui,
            theme,
            focus,
            &mut state.session_minutes,
            texts.get("therapie_session_minutes"),
            texts.get("therapie_session_minutes_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.session_kilometers,
            texts.get("therapie_session_kilometers"),
            texts.get("therapie_session_kilometers_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.session_notes,
            texts.get("therapie_session_notes"),
            texts.get("therapie_session_notes_hint"),
            None,
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get(if state.editing_session.is_some() {
                    "therapie_session_update"
                } else {
                    "therapie_session_add"
                }),
                ButtonVariant::Primary,
            )
            .activated
            {
                add = true;
            }
            if state.editing_session.is_some()
                && button(
                    ui,
                    theme,
                    focus,
                    texts.get("therapie_cancel"),
                    ButtonVariant::Ghost,
                )
                .activated
            {
                state.cancel_session_edit();
            }
        });
        if add && state.add_session(store, now).is_err() {
            state.error = Some("therapie_error_session");
        }
    });

    ui.add_space(12.0);
    card(ui, theme, |ui| {
        ui.label(
            RichText::new(texts.get("therapie_billing_title"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(texts.get("therapie_billing_hint"))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
        ui.add_space(8.0);
        let mut link = false;
        text_field(
            ui,
            theme,
            focus,
            &mut state.invoice_number,
            texts.get("therapie_invoice_number"),
            texts.get("therapie_invoice_number_hint"),
            None,
        );
        ui.add_space(8.0);
        if button(
            ui,
            theme,
            focus,
            texts.get("therapie_link"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            link = true;
        }
        if link && state.link_invoice(store, now).is_err() {
            state.error = Some("therapie_error_invoice");
        }
        ui.add_space(8.0);
        if button(
            ui,
            theme,
            focus,
            texts.get("therapie_collective_invoice"),
            ButtonVariant::Primary,
        )
        .activated
            && state.create_collective_invoice(store, now).is_err()
        {
            state.error = Some("therapie_error_invoice");
        }
    });

    ui.add_space(12.0);
    let mut edit = false;
    let mut delete = false;
    ui.horizontal(|ui| {
        if button(
            ui,
            theme,
            focus,
            texts.get("therapie_edit"),
            ButtonVariant::Primary,
        )
        .activated
        {
            edit = true;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("therapie_delete"),
            ButtonVariant::Danger,
        )
        .activated
        {
            delete = true;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("therapie_back"),
            ButtonVariant::Ghost,
        )
        .activated
        {
            state.view = TherapieView::List;
        }
    });
    if edit {
        state.start_edit();
    }
    if delete {
        state.confirm_delete = true;
    }
}

fn form_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut TherapieState,
    store: &Store,
    now: i64,
) {
    let editing = state.selected.is_some();
    let title = if editing {
        texts.get("therapie_edit_title")
    } else {
        texts.get("therapie_new_title")
    };
    let subtitle = texts.get("therapie_subtitle").to_string();
    screen_header(ui, theme, texts, focus, state, title, &subtitle);
    ui.add_space(8.0);
    messages(ui, theme, texts, state);
    ui.add_space(6.0);

    let mut save = false;
    let mut cancel = false;
    card(ui, theme, |ui| {
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.name,
            texts.get("therapie_name"),
            texts.get("therapie_name_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.email,
            texts.get("therapie_email"),
            texts.get("therapie_email_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.phone,
            texts.get("therapie_phone"),
            texts.get("therapie_phone_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.hourly_rate,
            texts.get("therapie_hourly_rate"),
            texts.get("therapie_hourly_rate_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.kilometer_rate,
            texts.get("therapie_kilometer_rate"),
            texts.get("therapie_kilometer_rate_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.notes,
            texts.get("therapie_notes"),
            texts.get("therapie_notes_hint"),
            None,
        );
        if let Some(key) = state.error {
            ui.add_space(6.0);
            ui.label(
                RichText::new(texts.get(key))
                    .size(FONT_SMALL)
                    .color(theme.palette.danger),
            );
        }
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("therapie_save"),
                ButtonVariant::Primary,
            )
            .activated
            {
                save = true;
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("therapie_cancel"),
                ButtonVariant::Ghost,
            )
            .activated
            {
                cancel = true;
            }
        });
    });

    if save && state.save(store, now).is_err() {
        state.error = Some("therapie_error_save");
    }
    if cancel {
        state.cancel_edit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Appearance;
    use socdof_core::domain::settings::Language;

    fn seeded() -> (Store, TherapieState, UiTexts) {
        let store = Store::open_in_memory().expect("store");
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        seed_sample(&store, &texts).expect("seed");
        let mut state = TherapieState::new();
        state.refresh(&store).expect("refresh");
        (store, state, texts)
    }

    fn render(state: &mut TherapieState, store: &Store) -> String {
        let ctx = crate::theme::headless_context();
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        let theme = Theme::new(Appearance::Light, "indigo");
        let mut focus = FocusState::default();
        let mut output = None;
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::Vec2::new(900.0, 1600.0),
                )),
                ..Default::default()
            };
            output = Some(ctx.run(input, |ctx| {
                therapie(ctx, &theme, &texts, &mut focus, state, store, SAMPLE_NOW_MS);
            }));
        }
        crate::snapshot::signature(&output.expect("therapy frame")).join("\n")
    }

    #[test]
    fn creates_a_client_with_rates_and_sessions() {
        let store = Store::open_in_memory().expect("store");
        let mut state = TherapieState::new();
        state.start_new();
        state.draft.name = "Muster".to_string();
        state.draft.hourly_rate = "90,00".to_string();
        state.draft.kilometer_rate = "0,60".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("insert");

        assert_eq!(state.view, TherapieView::Detail);
        let client = state.current().expect("client").clone();
        assert_eq!(client.hourly_rate, Money::from_cents(9_000));

        state.prepare_new_session(SAMPLE_NOW_MS);
        state.session_minutes = "45".to_string();
        state.session_kilometers = "10,5".to_string();
        state.session_notes = "Erstgespräch".to_string();
        state.add_session(&store, SAMPLE_NOW_MS).expect("session");

        assert_eq!(state.sessions.len(), 1);
        assert_eq!(state.sessions[0].kilometers_milli, 10_500);
        let summary = state.summary();
        assert_eq!(summary.sessions, 1);
        assert_eq!(summary.minutes, 45);
        assert_eq!(summary.billed, Money::ZERO);
        assert!(summary.open.cents() > 0);
    }

    #[test]
    fn new_session_defaults_match_the_typescript_date_time_and_duration() {
        let (_, mut state, _texts) = seeded();
        state.prepare_new_session(SAMPLE_NOW_MS);
        let timestamp = socdof_core::date::format_iso8601(SAMPLE_NOW_MS);
        let date = timestamp
            .split_once('T')
            .map_or(timestamp.as_str(), |(date, _)| date);
        assert_eq!(state.session_date, date);
        assert_eq!(state.session_time, "10:00");
        assert_eq!(state.session_minutes, "60");
        assert_eq!(state.session_kilometers, "0");
    }

    #[test]
    fn rejects_a_client_without_a_name() {
        let store = Store::open_in_memory().expect("store");
        let mut state = TherapieState::new();
        state.start_new();
        state.draft.name = "   ".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("validated");

        assert_eq!(state.error, Some("therapie_error_name"));
        assert_eq!(state.view, TherapieView::Form);
        assert!(store.list_therapy_clients().expect("clients").is_empty());
    }

    #[test]
    fn edits_open_sessions_and_keeps_billed_sessions_locked() {
        let (store, mut state, _texts) = seeded();
        let client_id = state.clients[0].id;
        state.select(&store, client_id).expect("select");
        let open = state
            .sessions
            .iter()
            .find(|session| !session.is_billed())
            .expect("open session")
            .clone();

        state.start_edit_session(open.id);
        assert_eq!(state.editing_session, Some(open.id));
        state.session_date = "2026-11-12".to_string();
        state.session_time = "09:45".to_string();
        state.session_minutes = "75".to_string();
        state.session_kilometers = "14,25".to_string();
        state.session_notes = "Updated treatment note".to_string();
        state
            .add_session(&store, SAMPLE_NOW_MS + 1)
            .expect("update");

        let updated = store
            .therapy_sessions_for_client(client_id)
            .expect("sessions")
            .into_iter()
            .find(|session| session.id == open.id)
            .expect("updated session");
        assert_eq!(
            updated.started_at,
            socdof_core::date::parse_iso8601("2026-11-12T09:45:00Z").unwrap()
        );
        assert_eq!(updated.minutes, 75);
        assert_eq!(updated.kilometers_milli, 14_250);
        assert_eq!(updated.notes, "Updated treatment note");
        assert_eq!(updated.updated_at, SAMPLE_NOW_MS + 1);
        assert_eq!(state.editing_session, None);

        let mut billed = updated.clone();
        billed.id = Uuid::new_v4();
        billed.invoice_id = Some(Uuid::new_v4());
        state.sessions.push(billed.clone());
        state.start_edit_session(billed.id);
        assert_eq!(state.editing_session, None);
        assert_eq!(state.error, Some("therapie_error_session_billed"));

        state.editing_session = Some(billed.id);
        state.session_minutes = "30".to_string();
        state.session_kilometers = "0".to_string();
        state
            .add_session(&store, SAMPLE_NOW_MS + 2)
            .expect("billed sessions stay locked");
        assert_eq!(state.error, Some("therapie_error_session_billed"));
    }

    #[test]
    fn rejects_invalid_session_date_without_changing_the_saved_session() {
        let (store, mut state, _texts) = seeded();
        let client_id = state.clients[0].id;
        state.select(&store, client_id).expect("select");
        let session = state
            .sessions
            .iter()
            .find(|session| !session.is_billed())
            .expect("open")
            .clone();
        state.start_edit_session(session.id);
        state.session_date = "2026-02-31".to_string();
        state.session_time = "10:30".to_string();
        state.add_session(&store, SAMPLE_NOW_MS).expect("validate");
        assert_eq!(state.error, Some("therapie_error_date"));
        let saved = store
            .therapy_sessions_for_client(client_id)
            .expect("sessions")
            .into_iter()
            .find(|item| item.id == session.id)
            .unwrap();
        assert_eq!(saved.started_at, session.started_at);
    }

    #[test]
    fn rejects_invalid_session_input() {
        let (store, mut state, _texts) = seeded();
        let id = state.clients[0].id;
        state.select(&store, id).expect("select");

        state.session_minutes = "0".to_string();
        state.add_session(&store, SAMPLE_NOW_MS).expect("validated");
        assert_eq!(state.error, Some("therapie_error_minutes"));

        state.session_minutes = "30".to_string();
        state.session_kilometers = "abc".to_string();
        state.add_session(&store, SAMPLE_NOW_MS).expect("validated");
        assert_eq!(state.error, Some("therapie_error_kilometers"));
    }

    #[test]
    fn creates_one_collective_invoice_for_all_open_sessions() {
        let (store, mut state, _texts) = seeded();
        let client_id = state.clients[0].id;
        state.select(&store, client_id).expect("select");
        let open_count = state
            .sessions
            .iter()
            .filter(|session| !session.is_billed())
            .count();
        assert!(open_count > 0);

        let invoice_id = state
            .create_collective_invoice(&store, SAMPLE_NOW_MS)
            .expect("invoice")
            .expect("created");
        let invoice = store
            .list_invoices()
            .expect("invoices")
            .into_iter()
            .find(|invoice| invoice.id == invoice_id)
            .expect("stored invoice");
        assert_eq!(invoice.lines.len(), open_count);
        assert!(invoice.number.starts_with("PRAXIS-"));
        assert_eq!(state.status, Some("therapie_collective_created"));
        assert!(state.sessions.iter().all(|session| session.is_billed()));
        assert!(state
            .linked_invoices
            .iter()
            .any(|linked| linked.id == invoice_id));

        // A second click has nothing left to bill and reports it instead of writing an empty invoice.
        assert!(state
            .create_collective_invoice(&store, SAMPLE_NOW_MS)
            .expect("lookup")
            .is_none());
        assert_eq!(state.error, Some("therapie_error_nothing_open"));
    }

    #[test]
    fn links_the_open_sessions_to_an_invoice() {
        let (store, mut state, _texts) = seeded();
        let id = state.clients[0].id;
        state.select(&store, id).expect("select");

        let open = state.summary().open;
        assert!(open.cents() > 0);

        let invoice_id = uuid::Uuid::new_v4();
        let linked = store
            .link_therapy_sessions(id, invoice_id, SAMPLE_NOW_MS)
            .expect("link");
        assert!(linked > 0);

        state.select(&store, id).expect("reload");
        assert_eq!(state.summary().open, Money::ZERO);
        assert!(state.sessions.iter().all(|session| session.is_billed()));

        state.invoice_number = "gibt-es-nicht".to_string();
        state.link_invoice(&store, SAMPLE_NOW_MS).expect("lookup");
        assert_eq!(state.error, Some("therapie_error_invoice"));
    }

    #[test]
    fn linked_invoice_is_available_from_therapy_for_pdf_and_word_printing() {
        use socdof_core::domain::contact::{Contact, ContactKind};
        use socdof_core::domain::invoice::{Invoice, InvoiceLine, InvoiceStatus};

        let (store, mut state, _texts) = seeded();
        let client_id = state.clients[0].id;
        state.select(&store, client_id).expect("select client");

        let mut contact = Contact::new(ContactKind::Person, SAMPLE_NOW_MS);
        contact.first_name = Some("Therapy".to_string());
        contact.last_name = Some("Client".to_string());
        store.insert_contact(&contact).expect("insert contact");

        let invoice = Invoice {
            id: Uuid::new_v4(),
            number: "THERAPY-2026-001".to_string(),
            contact_id: contact.id,
            status: InvoiceStatus::Sent,
            issued_at: SAMPLE_NOW_MS,
            due_at: SAMPLE_NOW_MS + 14 * DAY_MS,
            currency_symbol: "€".to_string(),
            note: None,
            tax_total_override_cents: None,
            subject: None,
            sdi: Default::default(),
            channel: Default::default(),
            lines: vec![InvoiceLine {
                description: "Therapiesitzung".to_string(),
                quantity_milli: 1_000,
                unit_price: Money::from_cents(8_000),
                tax_rate_bp: 0,
                discount_bp: 0,
                product_id: None,
            }],
        };
        store.insert_invoice(&invoice).expect("insert invoice");
        store
            .link_therapy_sessions(client_id, invoice.id, SAMPLE_NOW_MS)
            .expect("link sessions");

        state.load_sessions(&store).expect("reload sessions");
        assert_eq!(state.linked_invoices, vec![invoice.clone()]);
        state.open_linked_invoice_print(invoice.id);
        assert_eq!(state.print_invoice_id, Some(invoice.id));
        assert_eq!(
            state.invoice_actions.action,
            Some(crate::invoice_actions::InvoiceAction::Print)
        );
        assert!(state.invoice_actions.path.ends_with(".pdf"));
        assert!(state.invoice_actions.docx_path.ends_with(".docx"));
    }

    #[test]
    fn deletes_a_client_with_its_sessions() {
        let (store, mut state, _texts) = seeded();
        let id = state.clients[0].id;
        state.select(&store, id).expect("select");
        assert!(store.therapy_session_count(id).expect("count") > 0);

        state.delete_selected(&store).expect("delete");
        assert_eq!(state.view, TherapieView::List);
        assert_eq!(store.therapy_session_count(id).expect("count"), 0);
    }

    #[test]
    fn requires_confirmation_before_deleting_an_unbilled_session() {
        let (store, mut state, texts) = seeded();
        let client_id = state.clients[0].id;
        state.select(&store, client_id).expect("select client");
        let session_id = state
            .sessions
            .iter()
            .find(|session| !session.is_billed())
            .expect("open session")
            .id;
        let original_count = store.therapy_session_count(client_id).expect("count");

        state.request_session_delete(session_id);
        assert_eq!(state.session_to_delete, Some(session_id));
        assert_eq!(
            store.therapy_session_count(client_id).expect("count"),
            original_count
        );
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("therapie_session_delete_title")));

        state.cancel_session_delete();
        assert_eq!(state.session_to_delete, None);
        assert_eq!(
            store.therapy_session_count(client_id).expect("count"),
            original_count
        );
        state.request_session_delete(session_id);
        state
            .confirm_session_delete(&store)
            .expect("confirm delete");
        assert_eq!(state.session_to_delete, None);
        assert_eq!(
            store.therapy_session_count(client_id).expect("count"),
            original_count - 1
        );
    }

    #[test]
    fn refuses_to_request_or_delete_a_billed_session() {
        let (store, mut state, _texts) = seeded();
        let client_id = state.clients[0].id;
        state.select(&store, client_id).expect("select client");
        let session_id = state
            .sessions
            .iter()
            .find(|session| !session.is_billed())
            .expect("open session")
            .id;
        store
            .link_therapy_sessions(client_id, Uuid::new_v4(), SAMPLE_NOW_MS)
            .expect("link session");
        state.select(&store, client_id).expect("reload client");

        state.request_session_delete(session_id);
        assert_eq!(state.session_to_delete, None);
        state
            .delete_session(&store, session_id)
            .expect("billed deletion is rejected");
        assert_eq!(state.error, Some("therapie_error_session_billed"));
        assert!(state
            .sessions
            .iter()
            .any(|session| session.id == session_id && session.is_billed()));
    }

    #[test]
    fn renders_the_dashboard_the_list_the_detail_and_the_form() {
        let (store, mut state, texts) = seeded();

        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("therapie_dashboard_title")));
        assert!(painted.contains(texts.get("therapie_dashboard_upcoming")));
        assert!(painted.contains(texts.get("therapie_sample_client_one")));

        state.open_appointments(&store).expect("open appointments");
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("therapie_appointments_title")));
        assert!(painted.contains(texts.get("therapie_appointments_new")));

        state.open_clients(&store).expect("open clients");
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("therapie_title")));
        assert!(painted.contains(texts.get("therapie_sample_client_one")));

        let id = state.clients[0].id;
        state.select(&store, id).expect("select");
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("therapie_sessions_title")));
        assert!(painted.contains(texts.get("therapie_kpi_open")));

        state.start_edit();
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("therapie_save")));
        assert!(painted.contains(texts.get("therapie_hourly_rate")));
    }

    #[test]
    fn mileage_screen_saves_edits_filters_and_deletes_custom_rate_trips() {
        let store = Store::open_in_memory().expect("store");
        let mut state = TherapieState::new();
        state.open_mileage(&store).expect("open mileage");
        state.trip_date = "2026-11-14".to_string();
        state.trip_departure = "Praxis".to_string();
        state.trip_destination = "Bozen".to_string();
        state.trip_purpose = "Hausbesuch".to_string();
        state.trip_start_km = "100".to_string();
        state.trip_end_km = "142".to_string();
        state.trip_rate = "0,38".to_string();
        state.save_trip(&store).expect("save trip");
        assert_eq!(state.trips.len(), 1);
        assert_eq!(state.trips[0].reimbursement(), Money::from_cents(1_596));

        let id = state.trips[0].id;
        state.edit_trip(id);
        state.trip_rate = "0,42".to_string();
        state.save_trip(&store).expect("update trip");
        assert_eq!(state.trips[0].reimbursement(), Money::from_cents(1_764));

        state.trip_query = "bozen".to_string();
        assert!(state
            .trips
            .iter()
            .any(|trip| trip.destination.to_lowercase().contains(&state.trip_query)));
        state.delete_trip(&store, id).expect("delete trip");
        assert!(state.trips.is_empty());
    }

    #[test]
    fn appointments_are_saved_filtered_and_deleted() {
        let (store, mut state, _texts) = seeded();
        assert_eq!(state.appointments.len(), 1);
        state.open_appointments(&store).expect("open appointments");
        assert_eq!(state.view, TherapieView::Appointments);

        state.start_appointment(SAMPLE_NOW_MS);
        assert!(state.appointment_dialog_open);
        state.appointment_date = "2026-12-22".to_string();
        state.appointment_time = "09:00".to_string();
        state.appointment_notes = "Nachgespräch".to_string();
        state
            .save_appointment(&store, SAMPLE_NOW_MS)
            .expect("save appointment");
        assert_eq!(state.appointments.len(), 2);
        assert_eq!(state.status, Some("therapie_appointment_saved"));

        state.appointment_query = "nachgespräch".to_string();
        let filtered = state.filtered_appointments(&UiTexts::embedded(Language::De).expect("de"));
        assert_eq!(filtered.len(), 1);
        state.appointment_query.clear();
        state.appointment_filter = TherapyAppointmentStatus::Attended.as_str().to_string();
        let filtered = state.filtered_appointments(&UiTexts::embedded(Language::De).expect("de"));
        assert!(filtered.is_empty());
        state.appointment_filter.clear();

        let id = state.appointments[0].id;
        state.edit_appointment(id);
        state.appointment_status = TherapyAppointmentStatus::Attended;
        state
            .save_appointment(&store, SAMPLE_NOW_MS)
            .expect("attend appointment");
        assert!(state
            .appointments
            .iter()
            .any(|a| a.id == id && a.status == TherapyAppointmentStatus::Attended));

        state
            .delete_appointment(&store, id)
            .expect("delete appointment");
        assert_eq!(state.appointments.len(), 1);
        assert_eq!(state.status, Some("therapie_appointment_deleted"));
    }

    #[test]
    fn invalid_appointments_keep_the_dialog_open() {
        let (store, mut state, _texts) = seeded();
        state.start_appointment(SAMPLE_NOW_MS);
        state.appointment_date = "20.12.2026".to_string();
        state
            .save_appointment(&store, SAMPLE_NOW_MS)
            .expect("validated");
        assert_eq!(state.error, Some("therapie_appointment_date_invalid"));
        assert!(state.appointment_dialog_open);
        assert_eq!(state.appointments.len(), 1);
    }

    #[test]
    fn seeding_is_idempotent() {
        let (store, _state, texts) = seeded();
        seed_sample(&store, &texts).expect("second seed");
        assert_eq!(store.list_therapy_clients().expect("clients").len(), 2);
    }

    #[test]
    fn tax_ledger_collects_trips_manual_bookings_and_opening_balances() {
        let store = Store::open_in_memory().expect("store");
        let mut state = TherapieState::new();
        state.open_mileage(&store).expect("open mileage");
        state.trip_date = "2026-11-14".to_string();
        state.trip_departure = "Praxis".to_string();
        state.trip_destination = "Bozen".to_string();
        state.trip_purpose = "Hausbesuch".to_string();
        state.trip_start_km = "100".to_string();
        state.trip_end_km = "142".to_string();
        state.trip_rate = "0,38".to_string();
        state.save_trip(&store).expect("save trip");

        state
            .open_ledger(&store, SAMPLE_NOW_MS)
            .expect("open ledger");
        assert_eq!(state.view, TherapieView::Ledger);
        assert_eq!(state.ledger.year, 2026);
        state.ledger.cash_input = "100,00".to_string();
        state.ledger.bank_input = "200,00".to_string();
        assert!(state
            .save_ledger_carryover(&store, SAMPLE_NOW_MS)
            .expect("carryover"));

        state.ledger.entry_date = "2026-11-15".to_string();
        state.ledger.entry_description = "Material Kasse".to_string();
        state.ledger.entry_amount = "25,00".to_string();
        state.ledger.entry_income = false;
        state.ledger.entry_cash = true;
        assert!(state
            .save_ledger_entry(&store, SAMPLE_NOW_MS)
            .expect("entry"));

        state.ledger.month_index = 10;
        let november = &state.ledger.months[10];
        assert_eq!(november.carry_over_cash, Money::from_cents(10_000));
        assert_eq!(november.carry_over_bank, Money::from_cents(20_000));
        assert_eq!(november.expense_bank, Money::from_cents(1_596));
        assert_eq!(november.expense_cash, Money::from_cents(2_500));
        assert_eq!(november.current_balance_cash, Money::from_cents(7_500));
        assert_eq!(november.current_balance_bank, Money::from_cents(18_404));
        assert!(november
            .transactions
            .iter()
            .any(|transaction| transaction.description.contains("Kilometergeld")));
        assert!(november
            .transactions
            .iter()
            .any(|transaction| transaction.description == "Material Kasse"));
        assert!(store
            .get_setting("tax_advisor_ledger_initial_carryover_2026")
            .expect("setting")
            .is_some());

        let painted = render(&mut state, &store);
        assert!(painted.contains("Material Kasse"));
        assert!(painted.contains("Steuerberater-Kassenbuch"));

        state
            .set_ledger_year(&store, SAMPLE_NOW_MS, 2025)
            .expect("previous year");
        assert_eq!(state.ledger.months[0].year, 2025);
        assert_eq!(state.ledger.months[10].expense_cash, Money::ZERO);
    }

    #[test]
    fn tax_ledger_rejects_invalid_bookings_and_keeps_the_dialog_open() {
        let store = Store::open_in_memory().expect("store");
        let mut state = TherapieState::new();
        state
            .open_ledger(&store, SAMPLE_NOW_MS)
            .expect("open ledger");
        state.ledger.entry_open = true;

        state.ledger.entry_date = "14.11.2026".to_string();
        state.ledger.entry_description = "Buchung".to_string();
        state.ledger.entry_amount = "10,00".to_string();
        assert!(!state
            .save_ledger_entry(&store, SAMPLE_NOW_MS)
            .expect("date"));
        assert_eq!(state.error, Some("therapie_ledger_error_date"));
        assert!(state.ledger.entry_open);
        assert!(store.list_journal_entries().expect("journal").is_empty());

        state.ledger.entry_date = "2026-11-14".to_string();
        state.ledger.entry_description = "  ".to_string();
        assert!(!state
            .save_ledger_entry(&store, SAMPLE_NOW_MS)
            .expect("description"));
        assert_eq!(state.error, Some("therapie_ledger_error_description"));

        state.ledger.entry_description = "Buchung".to_string();
        state.ledger.entry_amount = "0".to_string();
        assert!(!state
            .save_ledger_entry(&store, SAMPLE_NOW_MS)
            .expect("amount"));
        assert_eq!(state.error, Some("therapie_ledger_error_amount"));

        state.ledger.cash_input = "-1,00".to_string();
        state.ledger.bank_input = "0".to_string();
        assert!(!state
            .save_ledger_carryover(&store, SAMPLE_NOW_MS)
            .expect("carryover"));
        assert_eq!(state.error, Some("therapie_ledger_error_balance"));

        state.ledger.entry_amount = "10,00".to_string();
        assert!(state
            .save_ledger_entry(&store, SAMPLE_NOW_MS)
            .expect("save"));
        assert!(!state.ledger.entry_open);
        assert_eq!(state.status, Some("therapie_ledger_entry_saved"));
        assert_eq!(store.list_journal_entries().expect("journal").len(), 1);
    }

    #[test]
    fn tax_ledger_renders_empty_and_filtered_states() {
        let store = Store::open_in_memory().expect("store");
        let mut state = TherapieState::new();
        state
            .open_ledger(&store, SAMPLE_NOW_MS)
            .expect("open ledger");
        state.ledger.month_index = 10;
        let texts = UiTexts::embedded(Language::De).expect("de");
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("therapie_ledger_empty")));
        assert!(painted.contains(texts.get("therapie_ledger_empty_hint")));
        assert!(painted.contains(texts.get("therapie_ledger_csv_month")));

        state.ledger.entry_date = "2026-11-15".to_string();
        state.ledger.entry_description = "Kassenbuchung".to_string();
        state.ledger.entry_amount = "12,50".to_string();
        state.ledger.entry_income = true;
        state.ledger.entry_cash = true;
        assert!(state
            .save_ledger_entry(&store, SAMPLE_NOW_MS)
            .expect("save"));
        state.ledger.method_filter = 2;
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("therapie_ledger_no_match")));
        state.ledger.method_filter = 1;
        let painted = render(&mut state, &store);
        assert!(painted.contains("Kassenbuchung"));
    }

    #[test]
    fn tax_ledger_edits_and_deletes_manual_bookings_with_live_totals() {
        let store = Store::open_in_memory().expect("store");
        let mut state = TherapieState::new();
        state
            .open_ledger(&store, SAMPLE_NOW_MS)
            .expect("open ledger");
        state.ledger.month_index = 10;
        state.ledger.cash_input = "100,00".to_string();
        state.ledger.bank_input = "200,00".to_string();
        assert!(state
            .save_ledger_carryover(&store, SAMPLE_NOW_MS)
            .expect("carryover"));

        state.ledger.entry_date = "2026-11-15".to_string();
        state.ledger.entry_description = "Material Kasse".to_string();
        state.ledger.entry_amount = "25,00".to_string();
        state.ledger.entry_income = false;
        state.ledger.entry_cash = true;
        assert!(state
            .save_ledger_entry(&store, SAMPLE_NOW_MS)
            .expect("entry"));
        assert_eq!(state.status, Some("therapie_ledger_entry_saved"));
        let id = store.list_journal_entries().expect("journal")[0].id;
        let november = &state.ledger.months[10];
        assert_eq!(november.expense_cash, Money::from_cents(2_500));
        assert_eq!(november.current_balance_cash, Money::from_cents(7_500));
        assert!(november
            .transactions
            .iter()
            .any(|tx| tx.journal_id == Some(id) && tx.description == "Material Kasse"));

        state.edit_ledger_entry(id);
        assert!(state.ledger.entry_open);
        assert_eq!(state.ledger.editing_entry, Some(id));
        assert_eq!(state.ledger.entry_description, "Material Kasse");
        state.ledger.entry_description = "Material Bank".to_string();
        state.ledger.entry_amount = "40,00".to_string();
        state.ledger.entry_cash = false;
        assert!(state
            .save_ledger_entry(&store, SAMPLE_NOW_MS)
            .expect("update"));
        assert_eq!(state.status, Some("therapie_ledger_entry_updated"));
        assert_eq!(state.ledger.editing_entry, None);
        let journal = store.list_journal_entries().expect("journal");
        assert_eq!(journal.len(), 1);
        assert_eq!(journal[0].id, id);
        assert_eq!(journal[0].description, "Material Bank");
        let november = &state.ledger.months[10];
        assert_eq!(november.expense_cash, Money::ZERO);
        assert_eq!(november.expense_bank, Money::from_cents(4_000));
        assert_eq!(november.current_balance_cash, Money::from_cents(10_000));
        assert_eq!(november.current_balance_bank, Money::from_cents(16_000));
        let painted = render(&mut state, &store);
        assert!(painted.contains("Material Bank"));
        assert!(!painted.contains("Material Kasse"));

        state.ledger.delete_entry = Some(id);
        state
            .delete_ledger_entry(&store, SAMPLE_NOW_MS, id)
            .expect("delete");
        assert_eq!(state.ledger.delete_entry, None);
        assert_eq!(state.status, Some("therapie_ledger_entry_deleted"));
        assert!(store.list_journal_entries().expect("journal").is_empty());
        let november = &state.ledger.months[10];
        assert_eq!(november.expense_bank, Money::ZERO);
        assert_eq!(november.current_balance_bank, Money::from_cents(20_000));
        assert!(november.transactions.is_empty());
        let painted = render(&mut state, &store);
        assert!(!painted.contains("Material Bank"));
        assert!(painted.contains("Steuerberater-Kassenbuch"));
    }

    #[test]
    fn tax_ledger_issuer_persists_and_the_print_sheet_has_no_controls() {
        let store = Store::open_in_memory().expect("store");
        let mut state = TherapieState::new();
        state
            .open_ledger(&store, SAMPLE_NOW_MS)
            .expect("open ledger");
        state.ledger.month_index = 10;
        state.ledger.issuer_open = true;
        state.ledger.issuer_input = "   ".to_string();
        assert!(!state.save_ledger_issuer(&store).expect("empty issuer"));
        assert_eq!(state.error, Some("therapie_ledger_error_issuer"));
        assert!(state.ledger.issuer_open);

        state.ledger.issuer_input = "Praxis Nord".to_string();
        assert!(state.save_ledger_issuer(&store).expect("issuer"));
        assert_eq!(state.ledger.owner, "Praxis Nord");
        assert_eq!(state.status, Some("therapie_ledger_issuer_saved"));
        assert!(!state.ledger.issuer_open);
        assert_eq!(
            store
                .get_setting("tax_advisor_ledger_owner")
                .expect("setting")
                .and_then(|value| value.as_str().map(str::to_string)),
            Some("Praxis Nord".to_string())
        );

        state.ledger.entry_date = "2026-11-15".to_string();
        state.ledger.entry_description = "Druckposten".to_string();
        state.ledger.entry_amount = "19,50".to_string();
        state.ledger.entry_income = false;
        state.ledger.entry_cash = true;
        assert!(state
            .save_ledger_entry(&store, SAMPLE_NOW_MS)
            .expect("entry"));

        let mut reopened = TherapieState::new();
        reopened
            .open_ledger(&store, SAMPLE_NOW_MS)
            .expect("reopen ledger");
        assert_eq!(reopened.ledger.owner, "Praxis Nord");

        let texts = UiTexts::embedded(Language::De).expect("de");
        state.ledger.print_preview = true;
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("therapie_ledger_print_title")));
        assert!(painted.contains("Praxis Nord"));
        assert!(painted.contains("November 2026"));
        assert!(painted.contains("Druckposten"));
        assert!(painted.contains(texts.get("therapie_ledger_print_footer")));
        assert!(!painted.contains("therapie_ledger_balance"));
        for control in [
            "therapie_ledger_new_entry",
            "therapie_ledger_opening_balance",
            "therapie_ledger_csv_month",
            "therapie_ledger_export",
            "therapie_ledger_print",
            "therapie_ledger_filter_all",
            "therapie_ledger_manual_title",
        ] {
            assert!(
                !painted.contains(texts.get(control)),
                "print sheet must not contain {control}"
            );
        }

        let ctx = crate::theme::headless_context();
        let theme = Theme::new(Appearance::Light, "indigo");
        let mut focus = FocusState::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(900.0, 1600.0),
            )),
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            therapie(
                ctx,
                &theme,
                &texts,
                &mut focus,
                &mut state,
                &store,
                SAMPLE_NOW_MS,
            );
        });
        assert!(!state.ledger.print_preview);
        assert_eq!(state.view, TherapieView::Ledger);
    }

    #[test]
    fn tax_ledger_pdf_contains_the_clean_monthly_sheet() {
        let store = Store::open_in_memory().expect("store");
        let mut state = TherapieState::new();
        state
            .open_ledger(&store, SAMPLE_NOW_MS)
            .expect("open ledger");
        state.ledger.month_index = 10;
        state.ledger.cash_input = "100,00".to_string();
        state.ledger.bank_input = "200,00".to_string();
        assert!(state
            .save_ledger_carryover(&store, SAMPLE_NOW_MS)
            .expect("carryover"));
        state.ledger.entry_date = "2026-11-15".to_string();
        state.ledger.entry_description = "Material Bank".to_string();
        state.ledger.entry_amount = "40,00".to_string();
        state.ledger.entry_income = false;
        state.ledger.entry_cash = false;
        assert!(state
            .save_ledger_entry(&store, SAMPLE_NOW_MS)
            .expect("entry"));
        let texts = UiTexts::embedded(Language::De).expect("de");
        let november = &state.ledger.months[10];
        let pdf = crate::tax_ledger_print::print_pdf(
            &texts,
            texts.get("therapie_ledger_title"),
            "Praxis Nord",
            "€",
            november,
        );
        assert!(pdf.starts_with(b"%PDF-"));
        let body = String::from_utf8_lossy(&pdf);
        for expected in [
            "Steuerberater-Kassenbuch",
            "Praxis Nord",
            "November 2026",
            "Material Bank",
            "40,00",
            "Erstellt mit SOCDOF",
        ] {
            assert!(body.contains(expected), "PDF missing {expected}");
        }
        for forbidden in [
            "Neue Buchung",
            "Bearbeiten",
            "Anfangssaldo",
            "Drucken",
            "Manuelle Buchungen",
        ] {
            assert!(
                !body.contains(forbidden),
                "PDF must not contain {forbidden}"
            );
        }

        let empty = crate::tax_ledger_print::print_pdf(
            &texts,
            texts.get("therapie_ledger_title"),
            "Praxis Nord",
            "€",
            &state.ledger.months[0],
        );
        assert!(String::from_utf8_lossy(&empty).contains(texts.get("therapie_ledger_print_empty")));
    }

    #[test]
    fn escape_leaves_the_tax_ledger_tab() {
        let store = Store::open_in_memory().expect("store");
        let mut state = TherapieState::new();
        state
            .open_ledger(&store, SAMPLE_NOW_MS)
            .expect("open ledger");
        let ctx = crate::theme::headless_context();
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        let theme = Theme::new(Appearance::Light, "indigo");
        let mut focus = FocusState::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(900.0, 1600.0),
            )),
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            therapie(
                ctx,
                &theme,
                &texts,
                &mut focus,
                &mut state,
                &store,
                SAMPLE_NOW_MS,
            );
        });
        assert_eq!(state.view, TherapieView::Overview);
        assert!(!state.back);
    }

    #[test]
    fn parses_mileage_and_rates_as_exact_scaled_integers() {
        assert_eq!(parse_kilometers("100"), Some(100_000));
        assert_eq!(parse_kilometers("100,125"), Some(100_125));
        assert_eq!(parse_kilometers("100.1259"), None);
        assert_eq!(parse_kilometers(""), Some(0));
        assert_eq!(parse_kilometers("-1"), None);
        assert_eq!(parse_kilometers("1e3"), None);

        assert_eq!(parse_rate_cents_per_km("0,38"), Some(38));
        assert_eq!(parse_rate_cents_per_km("1.25"), Some(125));
        assert_eq!(parse_rate_cents_per_km("0.001"), None);
        assert_eq!(parse_rate_cents_per_km("-0,01"), None);
        assert_eq!(parse_rate_cents_per_km("1e2"), None);
    }
}
