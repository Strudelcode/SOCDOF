//! Accounting module screen: journal, cash book, journal BWA, cross-module business report and CSV export.
//!
//! The screen works on the core store and the core accounting aggregate:
//! [`Store::journal_entries_between`]/[`Store::search_journal_entries`] load the entries,
//! [`Store::insert_journal_entry`], [`Store::update_journal_entry`] and
//! [`Store::delete_journal_entry`] write them, while
//! [`socdof_core::domain::accounting::summarize`] builds the BWA,
//! [`socdof_core::domain::accounting::cash_book`] the running cash balance,
//! [`socdof_core::domain::accounting_report::build_business_accounting_report`] the legacy-style
//! invoice/POS/purchase report and [`socdof_core::domain::accounting::export_csv`] the journal
//! export. No business logic lives in the screen.
//!
//! Views are list (journal, cash book or BWA), detail and form. Every control registers in the
//! shared [`FocusState`], every visible string comes from the catalogue and all painting uses the
//! design tokens.

use egui::{Context, RichText};
use socdof_core::date;
use socdof_core::domain::accounting::{
    cash_book, export_csv, summarize, BookingChannel, JournalEntry, JournalKind,
};
use socdof_core::domain::accounting_report::{
    build_business_accounting_report, export_business_accounting_csv, BusinessAccountingReport,
    ReportRange,
};
use socdof_core::domain::invoice::InvoiceStatus;
use socdof_core::domain::tax_advisor_ledger::{
    build_tax_advisor_transactions, build_yearly_ledger, export_monthly_ledger_csv,
    export_tax_advisor_excel_xml, MonthlyLedgerData,
};
use socdof_core::money::Money;
use socdof_core::store::Store;
use uuid::Uuid;

use crate::components::{
    badge, button, card, empty_state, modal, search_field_reserved, tabs, toolbar, ButtonVariant,
    Tone,
};
use crate::controls::{select, text_field, PopupState};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::theme::Theme;
use crate::tokens::{FONT_SMALL, FONT_TITLE};

/// Fixed timestamp of the sample entries, shared with the other module fixtures.
pub const SAMPLE_NOW_MS: i64 = crate::dashboard::SAMPLE_NOW_MS;

/// Length of one day in milliseconds.
const DAY_MS: i64 = 24 * 60 * 60 * 1_000;

/// Date period used by the Accounting module, including its legacy custom range.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AccountingPeriod {
    /// Every stored document.
    #[default]
    All,
    /// Current UTC calendar day.
    Today,
    /// Current calendar month.
    Month,
    /// Current calendar quarter.
    Quarter,
    /// Current calendar year.
    Year,
    /// User-selected inclusive date range.
    Custom,
}

impl AccountingPeriod {
    /// Periods in display order.
    pub const ALL: [AccountingPeriod; 6] = [
        AccountingPeriod::All,
        AccountingPeriod::Today,
        AccountingPeriod::Month,
        AccountingPeriod::Quarter,
        AccountingPeriod::Year,
        AccountingPeriod::Custom,
    ];

    /// Position in the period tab bar.
    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|period| *period == self)
            .unwrap_or(0)
    }

    /// Period from a tab position, falling back to all documents.
    pub fn from_index(index: usize) -> Self {
        Self::ALL
            .get(index)
            .copied()
            .unwrap_or(AccountingPeriod::All)
    }

    /// Catalogue key of the period label.
    pub fn label_key(self) -> &'static str {
        match self {
            AccountingPeriod::All => "dashboard_period_all",
            AccountingPeriod::Today => "accounting_period_today",
            AccountingPeriod::Month => "dashboard_period_month",
            AccountingPeriod::Quarter => "dashboard_period_quarter",
            AccountingPeriod::Year => "dashboard_period_year",
            AccountingPeriod::Custom => "accounting_period_custom",
        }
    }

    /// Stable period token used by the legacy Accounting CSV and its filename.
    pub fn legacy_token(self) -> &'static str {
        match self {
            AccountingPeriod::All => "all",
            AccountingPeriod::Today => "today",
            AccountingPeriod::Month => "current_month",
            AccountingPeriod::Quarter => "current_quarter",
            AccountingPeriod::Year => "current_year",
            AccountingPeriod::Custom => "custom",
        }
    }

    /// Half-open UTC timestamp range for the selected period in the given time zone.
    pub fn range(self, now: i64, custom_from: &str, custom_to: &str) -> Option<(i64, i64)> {
        self.range_in_timezone(now, custom_from, custom_to, "UTC")
    }

    /// Half-open UTC timestamp range for the selected period in the given time zone.
    pub fn range_in_timezone(
        self,
        now: i64,
        custom_from: &str,
        custom_to: &str,
        timezone: &str,
    ) -> Option<(i64, i64)> {
        let local_now = date::local_millis(now, timezone);
        let (year, month, _) = date::civil_from_millis(local_now);
        match self {
            AccountingPeriod::All => Some((i64::MIN, i64::MAX)),
            AccountingPeriod::Today => {
                let local_day = local_now.div_euclid(DAY_MS);
                day_range_in_timezone(local_day, local_day.checked_add(1)?, timezone)
            }
            AccountingPeriod::Month => {
                let start = date::days_from_civil(year, month, 1);
                let (next_year, next_month) = if month == 12 {
                    (year.checked_add(1)?, 1)
                } else {
                    (year, month + 1)
                };
                day_range_in_timezone(
                    start,
                    date::days_from_civil(next_year, next_month, 1),
                    timezone,
                )
            }
            AccountingPeriod::Quarter => {
                let first_month = (month - 1) / 3 * 3 + 1;
                let start = date::days_from_civil(year, first_month, 1);
                let (next_year, next_month) = if first_month == 10 {
                    (year.checked_add(1)?, 1)
                } else {
                    (year, first_month + 3)
                };
                day_range_in_timezone(
                    start,
                    date::days_from_civil(next_year, next_month, 1),
                    timezone,
                )
            }
            AccountingPeriod::Year => day_range_in_timezone(
                date::days_from_civil(year, 1, 1),
                date::days_from_civil(year.checked_add(1)?, 1, 1),
                timezone,
            ),
            AccountingPeriod::Custom => {
                let from_day = parse_date_start(custom_from)?.div_euclid(DAY_MS);
                let to_day = parse_date_start(custom_to)?
                    .div_euclid(DAY_MS)
                    .checked_add(1)?;
                (from_day < to_day).then(|| day_range_in_timezone(from_day, to_day, timezone))?
            }
        }
    }
}

fn day_range_in_timezone(start_day: i64, end_day: i64, timezone: &str) -> Option<(i64, i64)> {
    let from = date::local_day_start_utc_ms(start_day, timezone)?;
    let to = date::local_day_start_utc_ms(end_day, timezone)?;
    (from < to).then_some((from, to))
}

fn safe_file_component(value: &str) -> String {
    let cleaned = value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_') {
                character
            } else {
                '_'
            }
        })
        .collect::<String>();
    if cleaned.trim_matches('_').is_empty() {
        "Praxis".to_string()
    } else {
        cleaned
    }
}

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

fn parse_date_start(value: &str) -> Option<i64> {
    let value = value.trim();
    if value.len() != 10 {
        return None;
    }
    let iso = format!("{value}T00:00:00Z");
    date::parse_iso8601(&iso)
}

/// Section of the accounting screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AccountingTab {
    /// All journal entries.
    #[default]
    Journal,
    /// Cash bookings with a running balance.
    CashBook,
    /// Revenue and expenses grouped by account.
    Bwa,
    /// Cross-module BWA, VAT, open receivables and POS close.
    BusinessReport,
    /// VAT advance return breakdown.
    VatReturn,
    /// Open customer receivables.
    OpenItems,
    /// POS daily close / Z report.
    ZReport,
}

impl AccountingTab {
    /// Position in the tab bar.
    pub fn index(self) -> usize {
        match self {
            AccountingTab::Journal => 0,
            AccountingTab::CashBook => 1,
            AccountingTab::Bwa => 2,
            AccountingTab::BusinessReport => 3,
            AccountingTab::VatReturn => 4,
            AccountingTab::OpenItems => 5,
            AccountingTab::ZReport => 6,
        }
    }

    /// Tab from a bar position, falling back to the journal.
    pub fn from_index(index: usize) -> Self {
        match index {
            1 => AccountingTab::CashBook,
            2 => AccountingTab::Bwa,
            3 => AccountingTab::BusinessReport,
            4 => AccountingTab::VatReturn,
            5 => AccountingTab::OpenItems,
            6 => AccountingTab::ZReport,
            _ => AccountingTab::Journal,
        }
    }

    /// Catalogue key of the tab label.
    pub fn label_key(self) -> &'static str {
        match self {
            AccountingTab::Journal => "accounting_tab_journal",
            AccountingTab::CashBook => "accounting_tab_cash",
            AccountingTab::Bwa => "accounting_tab_bwa",
            AccountingTab::BusinessReport => "accounting_tab_business",
            AccountingTab::VatReturn => "accounting_tab_ustva",
            AccountingTab::OpenItems => "accounting_tab_open_items",
            AccountingTab::ZReport => "accounting_tab_z_report",
        }
    }
}

/// View currently shown by the accounting screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AccountingView {
    /// Journal, cash book or BWA.
    #[default]
    List,
    /// Detail of the selected entry.
    Detail,
    /// Create or edit form.
    Form,
}

impl AccountingView {
    /// Catalogue key of the view title.
    pub fn title_key(self) -> &'static str {
        match self {
            AccountingView::List => "accounting_title",
            AccountingView::Detail => "accounting_detail_title",
            AccountingView::Form => "accounting_form_title",
        }
    }
}

/// Editable values of one journal entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountingDraft {
    /// Description of the booking.
    pub description: String,
    /// Account booked on.
    pub account: String,
    /// Counter account.
    pub counter_account: String,
    /// Net amount as entered.
    pub amount: String,
    /// Tax rate in percent as entered.
    pub tax_rate: String,
    /// Optional reference.
    pub reference: String,
    /// Revenue or expense.
    pub kind: JournalKind,
    /// Bank or cash.
    pub channel: BookingChannel,
}

impl Default for AccountingDraft {
    fn default() -> Self {
        Self {
            description: String::new(),
            account: String::new(),
            counter_account: String::new(),
            amount: String::new(),
            tax_rate: "19".to_string(),
            reference: String::new(),
            kind: JournalKind::Income,
            channel: BookingChannel::Bank,
        }
    }
}

impl AccountingDraft {
    /// Fills the draft from a stored entry.
    pub fn from_entry(entry: &JournalEntry) -> Self {
        Self {
            description: entry.description.clone(),
            account: entry.account.clone(),
            counter_account: entry.counter_account.clone(),
            amount: entry.amount.to_decimal_string(),
            tax_rate: format!("{}", entry.tax_rate_bp as f64 / 100.0),
            reference: entry.reference.clone().unwrap_or_default(),
            kind: entry.kind,
            channel: entry.channel,
        }
    }

    /// Builds the entry to store; `base` keeps id, booking time and creation time when editing.
    pub fn to_entry(
        &self,
        base: Option<&JournalEntry>,
        now: i64,
    ) -> Result<JournalEntry, &'static str> {
        if self.description.trim().is_empty() {
            return Err("accounting_error_description");
        }
        if self.account.trim().is_empty() {
            return Err("accounting_error_account");
        }
        if self.counter_account.trim().is_empty() {
            return Err("accounting_error_counter");
        }
        let amount = Money::parse(&self.amount).ok_or("accounting_error_amount")?;
        if amount.cents() <= 0 {
            return Err("accounting_error_amount");
        }
        let tax_rate_bp = parse_percent_bp(&self.tax_rate).ok_or("accounting_error_tax")?;

        let mut entry = match base {
            Some(entry) => entry.clone(),
            None => JournalEntry::new(now),
        };
        entry.description = self.description.trim().to_string();
        entry.account = self.account.trim().to_string();
        entry.counter_account = self.counter_account.trim().to_string();
        entry.amount = amount;
        entry.tax_rate_bp = tax_rate_bp;
        entry.reference = non_empty(&self.reference);
        entry.kind = self.kind;
        entry.channel = self.channel;
        entry.updated_at = now;

        Ok(entry)
    }
}

fn non_empty(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn parse_percent_bp(input: &str) -> Option<i64> {
    let basis_points = Money::parse_scaled_decimal(input, 2)?;
    (0..=10_000).contains(&basis_points).then_some(basis_points)
}

fn format_date(ms: i64) -> String {
    let (year, month, day) = date::civil_from_millis(ms);
    format!("{day:02}.{month:02}.{year}")
}

fn money(amount: Money) -> String {
    amount.format_localized("€")
}

fn money_in_currency(amount: Money, currency: &str) -> String {
    amount.format_localized(currency)
}

fn kind_key(kind: JournalKind) -> &'static str {
    match kind {
        JournalKind::Income => "accounting_kind_income",
        JournalKind::Expense => "accounting_kind_expense",
    }
}

fn channel_key(channel: BookingChannel) -> &'static str {
    match channel {
        BookingChannel::Bank => "accounting_channel_bank",
        BookingChannel::Cash => "accounting_channel_cash",
    }
}

fn kind_tone(kind: JournalKind) -> Tone {
    match kind {
        JournalKind::Income => Tone::Success,
        JournalKind::Expense => Tone::Warning,
    }
}

/// State of the accounting screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountingState {
    /// Selected section.
    pub tab: AccountingTab,
    /// Selected period.
    pub period: AccountingPeriod,
    /// Custom range start (`YYYY-MM-DD`).
    pub custom_from: String,
    /// Custom range end (`YYYY-MM-DD`, inclusive).
    pub custom_to: String,
    /// Search text; empty lists every entry of the period.
    pub query: String,
    /// Entries of the loaded period and query.
    pub entries: Vec<JournalEntry>,
    /// Cross-module invoice, purchase and POS aggregates for the legacy Accounting dashboard.
    pub business_report: BusinessAccountingReport,
    /// Company name used in the business report export.
    pub company_name: String,
    /// Company currency used by the cross-module report.
    pub currency_symbol: String,
    /// Time zone used for accounting date filters and export dates.
    pub company_timezone: String,
    /// Date format used by the company clock preferences.
    pub company_date_format: String,
    /// Selected calendar year used for the monthly tax-advisor ledger.
    pub tax_advisor_year: i32,
    /// Dropdown state of the ledger year selector.
    pub tax_advisor_year_popup: PopupState,
    /// Owner or company name printed on the tax-advisor workbook.
    pub tax_advisor_owner: String,
    /// Language used for the tax-advisor workbook labels.
    pub tax_advisor_language: String,
    /// Twelve monthly cash/bank ledgers for the current year.
    pub tax_advisor_months: Vec<MonthlyLedgerData>,
    /// Set when the twelve-sheet Excel export is requested.
    pub tax_advisor_export: bool,
    /// Selected month for the single-month CSV export.
    pub tax_advisor_month_index: usize,
    /// Popup state of the monthly CSV selector.
    pub tax_advisor_month_popup: PopupState,
    /// Set when the selected month CSV export is requested.
    pub tax_advisor_month_csv_export: bool,
    /// Whether the opening cash/bank balance editor is open.
    pub tax_advisor_carryover_open: bool,
    /// Editable opening cash balance.
    pub tax_advisor_cash_input: String,
    /// Editable opening bank balance.
    pub tax_advisor_bank_input: String,
    /// Selected entry, shown by the detail view.
    pub selected: Option<Uuid>,
    /// Current view.
    pub view: AccountingView,
    /// Editable values of the form.
    pub draft: AccountingDraft,
    /// Dropdown state of the kind select.
    pub kind_popup: PopupState,
    /// Dropdown state of the channel select.
    pub channel_popup: PopupState,
    /// Whether the delete confirmation is open.
    pub confirm_delete: bool,
    /// Set when the export button was activated.
    pub export: bool,
    /// Catalogue key of the validation or storage error.
    pub error: Option<&'static str>,
    /// Catalogue key of the last success message.
    pub status: Option<&'static str>,
    /// Set when the back button was activated.
    pub back: bool,
    loaded_query: String,
    loaded_period: AccountingPeriod,
    loaded_tax_advisor_year: i32,
    reload: bool,
}

impl Default for AccountingState {
    fn default() -> Self {
        Self {
            tab: AccountingTab::Journal,
            period: AccountingPeriod::All,
            custom_from: String::new(),
            custom_to: String::new(),
            query: String::new(),
            entries: Vec::new(),
            business_report: BusinessAccountingReport::default(),
            company_name: String::new(),
            currency_symbol: "€".to_string(),
            company_timezone: "Europe/Berlin".to_string(),
            company_date_format: "DD.MM.YYYY".to_string(),
            tax_advisor_year: 0,
            tax_advisor_year_popup: PopupState::default(),
            tax_advisor_owner: String::new(),
            tax_advisor_language: "de".to_string(),
            tax_advisor_months: Vec::new(),
            tax_advisor_export: false,
            tax_advisor_month_index: 0,
            tax_advisor_month_popup: PopupState::default(),
            tax_advisor_month_csv_export: false,
            tax_advisor_carryover_open: false,
            tax_advisor_cash_input: "0.00".to_string(),
            tax_advisor_bank_input: "0.00".to_string(),
            selected: None,
            view: AccountingView::List,
            draft: AccountingDraft::default(),
            kind_popup: PopupState::default(),
            channel_popup: PopupState::default(),
            confirm_delete: false,
            export: false,
            error: None,
            status: None,
            back: false,
            loaded_query: String::new(),
            loaded_period: AccountingPeriod::All,
            loaded_tax_advisor_year: 0,
            reload: true,
        }
    }
}

impl AccountingState {
    /// Creates an empty screen; the first [`AccountingState::refresh`] loads the entries.
    pub fn new() -> Self {
        Self::default()
    }

    /// Marks journal and cross-module document aggregates stale before the screen is reopened.
    pub fn invalidate(&mut self) {
        self.reload = true;
    }

    /// Reloads the entries when the period, the query or a write changed them.
    pub fn refresh(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        if !self.reload
            && self.loaded_period == self.period
            && self.loaded_query == self.query
            && self.loaded_tax_advisor_year == self.tax_advisor_year
        {
            return Ok(());
        }

        let company = store.company_profile()?;
        let Some((from, to)) = self.period.range_in_timezone(
            now,
            &self.custom_from,
            &self.custom_to,
            &company.timezone,
        ) else {
            self.entries.clear();
            self.business_report = BusinessAccountingReport::default();
            self.error = Some("accounting_error_period");
            return Ok(());
        };
        let mut entries = store.journal_entries_between(from, to)?;
        let term = self.query.trim().to_lowercase();
        if !term.is_empty() {
            entries.retain(|entry| {
                entry.description.to_lowercase().contains(&term)
                    || entry.account.to_lowercase().contains(&term)
                    || entry.counter_account.to_lowercase().contains(&term)
                    || entry
                        .reference
                        .as_deref()
                        .is_some_and(|reference| reference.to_lowercase().contains(&term))
            });
        }

        self.entries = entries;

        self.company_name = company.name.clone();
        self.currency_symbol = if company.currency.trim().is_empty() {
            "€".to_string()
        } else {
            company.currency.clone()
        };
        self.company_timezone = company.timezone.clone();
        self.company_date_format = company.date_format.clone();
        self.tax_advisor_owner = if company.bank_account_holder.trim().is_empty() {
            company.name.clone()
        } else {
            company.bank_account_holder.clone()
        };
        self.tax_advisor_language = company.language.as_str().to_string();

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
        let billing_items = store.list_billing_items()?;
        let therapy_trips = store.therapy_trips()?;
        let ledger_transactions = build_tax_advisor_transactions(
            &invoices,
            &payments,
            &purchases,
            &pos_orders,
            &journal_entries,
            &billing_items,
            &therapy_trips,
        );
        let (current_year, _, _) = date::civil_from_millis(now);
        let current_year = i32::try_from(current_year).unwrap_or(1970);
        if self.tax_advisor_year == 0 {
            self.tax_advisor_year = current_year;
        }
        let ledger_year = self.tax_advisor_year;
        let month_names = ledger_month_names(company.language.as_str());
        let carryover_key = format!("tax_advisor_ledger_initial_carryover_{ledger_year}");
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
        self.tax_advisor_cash_input = Money::from_cents(initial_cash).to_decimal_string();
        self.tax_advisor_bank_input = Money::from_cents(initial_bank).to_decimal_string();
        self.tax_advisor_months = build_yearly_ledger(
            ledger_year,
            &ledger_transactions,
            &month_names,
            Money::from_cents(initial_cash),
            Money::from_cents(initial_bank),
        );
        self.business_report = build_business_accounting_report(
            &invoices,
            &purchases,
            &pos_orders,
            ReportRange {
                from: Some(from),
                to: Some(to),
            },
            now,
        );

        self.error = None;
        self.loaded_query = self.query.clone();
        self.loaded_period = self.period;
        self.loaded_tax_advisor_year = self.tax_advisor_year;
        self.reload = false;
        Ok(())
    }

    /// Selected entry, if it is still part of the loaded list.
    pub fn current(&self) -> Option<&JournalEntry> {
        self.selected
            .and_then(|id| self.entries.iter().find(|entry| entry.id == id))
    }

    /// Opens the detail view of an entry.
    pub fn select(&mut self, id: Uuid) {
        self.selected = Some(id);
        self.view = AccountingView::Detail;
    }

    /// Opens an empty form.
    pub fn start_new(&mut self) {
        self.selected = None;
        self.draft = AccountingDraft::default();
        self.error = None;
        self.status = None;
        self.view = AccountingView::Form;
    }

    /// Opens the form with the selected entry.
    pub fn start_edit(&mut self) {
        let Some(entry) = self.current() else {
            return;
        };
        self.draft = AccountingDraft::from_entry(entry);
        self.error = None;
        self.status = None;
        self.view = AccountingView::Form;
    }

    /// Leaves the form without writing.
    pub fn cancel_edit(&mut self) {
        self.error = None;
        self.view = if self.selected.is_some() {
            AccountingView::Detail
        } else {
            AccountingView::List
        };
    }

    /// Validates and stores the draft.
    ///
    /// Validation failures set [`AccountingState::error`] and return `Ok(())`; storage errors are
    /// returned so the caller can report them.
    pub fn save(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let base = self.current().cloned();
        let entry = match self.draft.to_entry(base.as_ref(), now) {
            Ok(entry) => entry,
            Err(key) => {
                self.error = Some(key);
                self.status = None;
                return Ok(());
            }
        };

        if let Err(code) = entry.validate() {
            self.error = Some(validation_key(&code));
            self.status = None;
            return Ok(());
        }

        if base.is_some() {
            store.update_journal_entry(&entry)?;
        } else {
            store.insert_journal_entry(&entry)?;
        }

        self.selected = Some(entry.id);
        self.view = AccountingView::Detail;
        self.error = None;
        self.status = Some("accounting_saved");
        self.reload = true;
        self.refresh(store, now)?;
        Ok(())
    }

    /// Deletes the selected entry after the caller confirmed it.
    pub fn delete_selected(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let Some(id) = self.selected else {
            return Ok(());
        };

        store.delete_journal_entry(id)?;
        self.selected = None;
        self.view = AccountingView::List;
        self.confirm_delete = false;
        self.error = None;
        self.status = Some("accounting_deleted");
        self.reload = true;
        self.refresh(store, now)?;
        Ok(())
    }
}

fn validation_key(code: &str) -> &'static str {
    match code {
        "description_required" => "accounting_error_description",
        "account_required" => "accounting_error_account",
        "counter_account_required" => "accounting_error_counter",
        "amount_not_positive" => "accounting_error_amount",
        "tax_rate_out_of_range" => "accounting_error_tax",
        _ => "accounting_error_save",
    }
}

#[allow(clippy::too_many_arguments)]
fn sample_entry(
    description: String,
    account: String,
    counter_account: String,
    amount_cents: i64,
    tax_rate_bp: i64,
    kind: JournalKind,
    channel: BookingChannel,
    booked_at: i64,
) -> JournalEntry {
    let mut entry = JournalEntry::new(booked_at);
    entry.description = description;
    entry.account = account;
    entry.counter_account = counter_account;
    entry.amount = Money::from_cents(amount_cents);
    entry.tax_rate_bp = tax_rate_bp;
    entry.kind = kind;
    entry.channel = channel;
    entry
}

/// Seeds four deterministic journal entries for the gallery and the golden snapshots.
///
/// The function is a no-op when the store already has entries, so it never overwrites data.
pub fn seed_accounting(store: &Store, texts: &UiTexts) -> socdof_core::CoreResult<()> {
    if store.journal_entry_count()? > 0 {
        return Ok(());
    }

    let revenue = texts.get("accounting_sample_account_revenue").to_string();
    let material = texts.get("accounting_sample_account_material").to_string();
    let rent = texts.get("accounting_sample_account_rent").to_string();
    let bank = texts.get("accounting_sample_account_bank").to_string();
    let cash = texts.get("accounting_sample_account_cash").to_string();

    store.insert_journal_entry(&sample_entry(
        texts.get("accounting_sample_income").to_string(),
        revenue.clone(),
        bank.clone(),
        21_250,
        1900,
        JournalKind::Income,
        BookingChannel::Bank,
        SAMPLE_NOW_MS - 5 * DAY_MS,
    ))?;
    store.insert_journal_entry(&sample_entry(
        texts.get("accounting_sample_material").to_string(),
        material,
        bank,
        4_500,
        1900,
        JournalKind::Expense,
        BookingChannel::Bank,
        SAMPLE_NOW_MS - 4 * DAY_MS,
    ))?;
    store.insert_journal_entry(&sample_entry(
        texts.get("accounting_sample_cash_income").to_string(),
        revenue,
        cash.clone(),
        8_000,
        700,
        JournalKind::Income,
        BookingChannel::Cash,
        SAMPLE_NOW_MS - 2 * DAY_MS,
    ))?;
    store.insert_journal_entry(&sample_entry(
        texts.get("accounting_sample_rent").to_string(),
        rent,
        cash,
        3_000,
        0,
        JournalKind::Expense,
        BookingChannel::Cash,
        SAMPLE_NOW_MS - DAY_MS,
    ))?;

    Ok(())
}

fn screen_header(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AccountingState,
    title: &str,
    subtitle: &str,
) {
    crate::chrome::module_header(
        ui,
        theme,
        texts,
        focus,
        crate::chrome::ModuleHeader {
            app: crate::chrome::app_chrome("accounting"),
            title,
            subtitle,
            status: None,
        },
        &mut state.back,
    );
}

fn messages(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &AccountingState) {
    if let Some(key) = state.status {
        badge(ui, theme, texts.get(key), Tone::Success);
    }
    if let Some(key) = state.error {
        badge(ui, theme, texts.get(key), Tone::Danger);
    }
}

/// Renders the accounting screen into the context.
/// Renders the accounting screen into the context.
pub fn accounting(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AccountingState,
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
            accounting_window(ctx, true, ui, theme, texts, focus, state, store, now);
        });
}

/// Renders the complete accounting workflow inside a native desktop window.
#[allow(clippy::too_many_arguments)]
pub fn accounting_window(
    ctx: &Context,
    active: bool,
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AccountingState,
    store: &Store,
    now: i64,
) {
    if active && !state.confirm_delete && ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        match state.view {
            AccountingView::List => state.back = true,
            AccountingView::Detail => state.view = AccountingView::List,
            AccountingView::Form => state.cancel_edit(),
        }
    }

    if state.refresh(store, now).is_err() {
        state.error = Some("accounting_error_load");
    }

    egui::ScrollArea::vertical().show(ui, |ui| match state.view {
        AccountingView::List => list_view(ui, theme, texts, focus, state, now),
        AccountingView::Detail => detail_view(ui, theme, texts, focus, state),
        AccountingView::Form => form_view(ui, theme, texts, focus, state, store, now),
    });

    if state.tax_advisor_month_csv_export {
        if let Some(month) = state
            .tax_advisor_months
            .get(state.tax_advisor_month_index.min(11))
        {
            let csv = export_monthly_ledger_csv(month, &state.tax_advisor_owner);
            let safe_owner = safe_file_component(&state.tax_advisor_owner);
            let filename = format!(
                "Kassenbuch_{}_{}_{}_{}.csv",
                safe_owner,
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
                        state.status = Some("accounting_saved");
                        state.error = None;
                    }
                    Err(_) => {
                        state.error = Some("accounting_error_save");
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
                        state.status = Some("accounting_saved");
                        state.error = None;
                    } else {
                        state.error = Some("accounting_error_save");
                        state.status = None;
                    }
                }
            }
            #[cfg(all(not(target_arch = "wasm32"), not(feature = "dialogs")))]
            {
                let _ = filename;
                ctx.output_mut(|output| output.copied_text = csv);
                state.error = None;
                state.status = Some("accounting_exported");
            }
        }
        state.tax_advisor_month_csv_export = false;
    }

    if state.tax_advisor_export {
        let workbook = export_tax_advisor_excel_xml(
            state.tax_advisor_year,
            &state.tax_advisor_owner,
            &state.currency_symbol,
            &state.tax_advisor_language,
            &state.tax_advisor_months,
        );
        let safe_owner = state
            .tax_advisor_owner
            .chars()
            .map(|character| {
                if character.is_ascii_alphanumeric() || matches!(character, '-' | '_') {
                    character
                } else {
                    '_'
                }
            })
            .collect::<String>();
        let owner = if safe_owner.trim_matches('_').is_empty() {
            "Praxis".to_string()
        } else {
            safe_owner
        };
        let filename = format!("Ein_und_Ausgaben_{}_{}.xls", owner, state.tax_advisor_year);
        #[cfg(target_arch = "wasm32")]
        {
            match crate::file_save::save_document_typed(
                &filename,
                workbook.as_bytes(),
                "application/vnd.ms-excel;charset=utf-8",
            ) {
                Ok(_) => {
                    state.status = Some("accounting_saved");
                    state.error = None;
                }
                Err(_) => {
                    state.error = Some("accounting_error_save");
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
                    state.status = Some("accounting_saved");
                    state.error = None;
                } else {
                    state.error = Some("accounting_error_save");
                    state.status = None;
                }
            }
        }
        #[cfg(all(not(target_arch = "wasm32"), not(feature = "dialogs")))]
        {
            let _ = filename;
            ctx.output_mut(|output| output.copied_text = workbook);
            state.error = None;
            state.status = Some("accounting_exported");
        }
        state.tax_advisor_export = false;
    }

    if state.export {
        let csv = if state.tab == AccountingTab::BusinessReport {
            export_business_accounting_csv(
                &state.business_report,
                texts.get("accounting_title"),
                &state.company_name,
                state.period.legacy_token(),
                &format!(
                    "{} {}",
                    date::format_date_style(
                        now,
                        &state.company_date_format,
                        &state.company_timezone,
                    ),
                    date::format_time(now, true, &state.company_timezone),
                ),
                &state.currency_symbol,
            )
        } else {
            export_csv(&state.entries)
        };
        #[cfg(any(feature = "dialogs", target_arch = "wasm32"))]
        {
            let (year, month, day) = date::civil_from_millis(now);
            let filename = if state.tab == AccountingTab::BusinessReport {
                format!(
                    "Accounting_{}_{year:04}-{month:02}-{day:02}.csv",
                    state.period.legacy_token()
                )
            } else {
                format!("buchhaltung_buchungen_{year:04}-{month:02}-{day:02}.csv")
            };
            #[cfg(target_arch = "wasm32")]
            {
                match crate::file_save::save_document_typed(
                    &filename,
                    csv.as_bytes(),
                    "text/csv;charset=utf-8",
                ) {
                    Ok(_) => {
                        state.status = Some("accounting_saved");
                        state.error = None;
                    }
                    Err(_) => {
                        state.error = Some("accounting_error_save");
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
                    if std::fs::write(path, csv).is_ok() {
                        state.status = Some("accounting_saved");
                        state.error = None;
                    } else {
                        state.error = Some("accounting_error_save");
                        state.status = None;
                    }
                }
            }
        }
        #[cfg(all(not(feature = "dialogs"), not(target_arch = "wasm32")))]
        {
            ctx.output_mut(|output| output.copied_text = csv);
            state.error = None;
            state.status = Some("accounting_exported");
        }
        state.export = false;
    }

    let mut open = state.confirm_delete;
    let mut confirm = false;
    {
        let focus = &mut *focus;
        modal(
            ctx,
            theme,
            &mut open,
            texts.get("accounting_delete_title"),
            |ui| {
                ui.label(texts.get("accounting_delete_body"));
                ui.add_space(12.0);
                let mut close = false;
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("accounting_delete_confirm"),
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
                        texts.get("accounting_delete_cancel"),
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

    let mut carryover_open = state.tax_advisor_carryover_open;
    let mut save_carryover = false;
    {
        let focus = &mut *focus;
        modal(
            ctx,
            theme,
            &mut carryover_open,
            texts.get("accounting_tax_advisor_opening_title"),
            |ui| {
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut state.tax_advisor_cash_input,
                    texts.get("accounting_tax_advisor_cash_start"),
                    "0.00",
                    None,
                );
                text_field(
                    ui,
                    theme,
                    focus,
                    &mut state.tax_advisor_bank_input,
                    texts.get("accounting_tax_advisor_bank_start"),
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
                        texts.get("accounting_save"),
                        ButtonVariant::Primary,
                    )
                    .activated
                    {
                        save_carryover = true;
                        close = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("accounting_cancel"),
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
    state.tax_advisor_carryover_open = carryover_open;

    if save_carryover {
        let cash = Money::parse(&state.tax_advisor_cash_input);
        let bank = Money::parse(&state.tax_advisor_bank_input);
        match (cash, bank) {
            (Some(cash), Some(bank)) if cash.cents() >= 0 && bank.cents() >= 0 => {
                let key = format!(
                    "tax_advisor_ledger_initial_carryover_{}",
                    state.tax_advisor_year
                );
                let value = serde_json::json!({
                    (concat!("cash", "_cents")): cash.cents(),
                    (concat!("bank", "_cents")): bank.cents()
                });
                if store.put_setting(&key, &value).is_ok() {
                    state.invalidate();
                    if state.refresh(store, now).is_ok() {
                        state.status = Some("accounting_saved");
                        state.error = None;
                    } else {
                        state.error = Some("accounting_error_save");
                    }
                } else {
                    state.error = Some("accounting_error_save");
                }
            }
            _ => state.error = Some("accounting_tax_advisor_balance_invalid"),
        }
    }

    if confirm && state.delete_selected(store, now).is_err() {
        state.error = Some("accounting_error_delete");
    }
}

fn list_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AccountingState,
    now: i64,
) {
    let subtitle = format!(
        "{} · {}",
        texts.count("count_bookings", state.entries.len()),
        texts.get("accounting_subtitle"),
    );
    screen_header(
        ui,
        theme,
        texts,
        focus,
        state,
        texts.get("accounting_title"),
        &subtitle,
    );
    ui.add_space(8.0);
    messages(ui, theme, texts, state);
    ui.add_space(6.0);

    let mut period_index = state.period.index();
    let period_labels: Vec<&str> = AccountingPeriod::ALL
        .iter()
        .map(|period| texts.get(period.label_key()))
        .collect();
    if tabs(ui, theme, focus, &period_labels, &mut period_index) {
        state.period = AccountingPeriod::from_index(period_index);
        if state.period == AccountingPeriod::Custom {
            let today = date::format_iso8601(now)[..10].to_string();
            if state.custom_from.is_empty() {
                state.custom_from = today.clone();
            }
            if state.custom_to.is_empty() {
                state.custom_to = today;
            }
        }
        state.reload = true;
    }
    if state.period == AccountingPeriod::Custom {
        // `available_width` can report the content width inside a vertical scroll area; the clip
        // rectangle is the width the user actually sees.
        let field_width = ui.available_width().min(ui.clip_rect().width());
        if field_width < crate::components::FORM_STACK_WIDTH {
            let from_changed = text_field(
                ui,
                theme,
                focus,
                &mut state.custom_from,
                texts.get("accounting_period_from"),
                "YYYY-MM-DD",
                None,
            )
            .response
            .changed();
            ui.add_space(4.0);
            let to_changed = text_field(
                ui,
                theme,
                focus,
                &mut state.custom_to,
                texts.get("accounting_period_to"),
                "YYYY-MM-DD",
                None,
            )
            .response
            .changed();
            if from_changed || to_changed {
                state.reload = true;
            }
        } else {
            ui.horizontal_wrapped(|ui| {
                let from_changed = text_field(
                    ui,
                    theme,
                    focus,
                    &mut state.custom_from,
                    texts.get("accounting_period_from"),
                    "YYYY-MM-DD",
                    None,
                )
                .response
                .changed();
                let to_changed = text_field(
                    ui,
                    theme,
                    focus,
                    &mut state.custom_to,
                    texts.get("accounting_period_to"),
                    "YYYY-MM-DD",
                    None,
                )
                .response
                .changed();
                if from_changed || to_changed {
                    state.reload = true;
                }
            });
        }
    }
    ui.add_space(4.0);
    let mut tab_index = state.tab.index();
    let tab_labels: Vec<&str> = [
        AccountingTab::Journal,
        AccountingTab::CashBook,
        AccountingTab::Bwa,
        AccountingTab::BusinessReport,
        AccountingTab::VatReturn,
        AccountingTab::OpenItems,
        AccountingTab::ZReport,
    ]
    .iter()
    .map(|tab| texts.get(tab.label_key()))
    .collect();
    if tabs(ui, theme, focus, &tab_labels, &mut tab_index) {
        state.tab = AccountingTab::from_index(tab_index);
    }
    ui.add_space(8.0);

    let mut new_entry = false;
    toolbar(
        ui,
        focus,
        280.0,
        |ui, focus, reserve| {
            if matches!(
                state.tab,
                AccountingTab::Journal | AccountingTab::CashBook | AccountingTab::Bwa
            ) {
                search_field_reserved(
                    ui,
                    theme,
                    focus,
                    &mut state.query,
                    texts.get("accounting_search"),
                    reserve,
                );
            }
        },
        |ui, focus| {
            if matches!(
                state.tab,
                AccountingTab::Journal | AccountingTab::CashBook | AccountingTab::Bwa
            ) && button(
                ui,
                theme,
                focus,
                texts.get("accounting_new"),
                ButtonVariant::Primary,
            )
            .activated
            {
                new_entry = true;
            }
            if state.tab == AccountingTab::BusinessReport {
                let (current_year, _, _) = date::civil_from_millis(now);
                let current_year = i32::try_from(current_year).unwrap_or(1970);
                let year_values: Vec<String> = (current_year - 5..=current_year + 1)
                    .map(|year| year.to_string())
                    .collect();
                let year_labels: Vec<&str> = year_values.iter().map(String::as_str).collect();
                ui.label(texts.get("accounting_tax_advisor_year"));
                let mut year_index = state
                    .tax_advisor_year
                    .saturating_sub(current_year - 5)
                    .clamp(0, 6) as usize;
                if select(
                    ui,
                    theme,
                    focus,
                    &mut state.tax_advisor_year_popup,
                    "accounting-tax-advisor-year",
                    &mut year_index,
                    &year_labels,
                ) {
                    state.tax_advisor_year = current_year - 5 + year_index as i32;
                    state.reload = true;
                }

                let month_labels: Vec<&str> = state
                    .tax_advisor_months
                    .iter()
                    .map(|month| month.month_name.as_str())
                    .collect();
                let mut month_index = state.tax_advisor_month_index.min(11);
                if select(
                    ui,
                    theme,
                    focus,
                    &mut state.tax_advisor_month_popup,
                    "accounting-tax-advisor-month",
                    &mut month_index,
                    &month_labels,
                ) {
                    state.tax_advisor_month_index = month_index;
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("accounting_tax_advisor_csv_month"),
                    ButtonVariant::Secondary,
                )
                .activated
                {
                    state.tax_advisor_month_csv_export = true;
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("accounting_tax_advisor_opening_balance"),
                    ButtonVariant::Secondary,
                )
                .activated
                {
                    state.tax_advisor_carryover_open = true;
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("accounting_tax_advisor_export"),
                    ButtonVariant::Primary,
                )
                .activated
                {
                    state.tax_advisor_export = true;
                }
            }
            if matches!(
                state.tab,
                AccountingTab::Journal
                    | AccountingTab::CashBook
                    | AccountingTab::Bwa
                    | AccountingTab::BusinessReport
            ) && button(
                ui,
                theme,
                focus,
                texts.get("accounting_export"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                state.export = true;
            }
        },
    );
    if new_entry {
        state.start_new();
    }

    ui.add_space(12.0);
    if state.view != AccountingView::List {
        return;
    }
    match state.tab {
        AccountingTab::Journal => journal_table(ui, theme, texts, focus, state),
        AccountingTab::CashBook => cash_book_view(ui, theme, texts, state),
        AccountingTab::Bwa => bwa_view(ui, theme, texts, state),
        AccountingTab::BusinessReport => business_report_view(ui, theme, texts, state),
        AccountingTab::VatReturn => vat_return_view(ui, theme, texts, state),
        AccountingTab::OpenItems => open_items_view(ui, theme, texts, state),
        AccountingTab::ZReport => z_report_view(ui, theme, texts, state),
    }
}

fn journal_table(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AccountingState,
) {
    if state.entries.is_empty() {
        card(ui, theme, |ui| {
            let searching = !state.query.trim().is_empty();
            if searching {
                empty_state(
                    ui,
                    theme,
                    texts.get("accounting_no_results"),
                    texts.get("accounting_no_results_hint"),
                );
            } else {
                empty_state(
                    ui,
                    theme,
                    texts.get("accounting_empty_title"),
                    texts.get("accounting_empty_hint"),
                );
            }
        });
        return;
    }

    let mut chosen = None;
    let stacked = ui.available_width() < crate::components::FORM_STACK_WIDTH;
    card(ui, theme, |ui| {
        if stacked {
            for entry in &state.entries {
                ui.horizontal_wrapped(|ui| {
                    ui.label(format_date(entry.booked_at));
                    ui.label(&entry.account);
                    ui.label("→");
                    ui.label(&entry.counter_account);
                    ui.label(money(entry.amount));
                    badge(
                        ui,
                        theme,
                        texts.get(kind_key(entry.kind)),
                        kind_tone(entry.kind),
                    );
                });
                if button(ui, theme, focus, &entry.description, ButtonVariant::Ghost).activated {
                    chosen = Some(entry.id);
                }
                ui.add_space(4.0);
            }
            return;
        }
        // The journal fills the window like the invoice journal; a plain grid shrank to its
        // content and left the right half of the page empty.
        let gap = 16.0;
        let widths = crate::components::table_columns(
            ui.available_width(),
            &[0.13, 0.30, 0.17, 0.17, 0.13, 0.10],
            gap,
        );
        ui.spacing_mut().item_spacing.x = gap;
        ui.horizontal(|ui| {
            for (index, key) in [
                "accounting_col_date",
                "accounting_col_description",
                "accounting_col_account",
                "accounting_col_counter",
                "accounting_col_net",
                "accounting_col_kind",
            ]
            .into_iter()
            .enumerate()
            {
                crate::components::table_cell(ui, widths[index], |ui| {
                    ui.label(
                        RichText::new(texts.get(key))
                            .size(FONT_SMALL)
                            .strong()
                            .color(theme.palette.text_muted),
                    );
                });
            }
        });
        ui.separator();
        for entry in &state.entries {
            ui.horizontal(|ui| {
                crate::components::table_cell(ui, widths[0], |ui| {
                    ui.label(format_date(entry.booked_at));
                });
                crate::components::table_cell(ui, widths[1], |ui| {
                    if button(ui, theme, focus, &entry.description, ButtonVariant::Ghost).activated
                    {
                        chosen = Some(entry.id);
                    }
                });
                crate::components::table_cell(ui, widths[2], |ui| {
                    ui.label(&entry.account);
                });
                crate::components::table_cell(ui, widths[3], |ui| {
                    ui.label(&entry.counter_account);
                });
                crate::components::table_cell(ui, widths[4], |ui| {
                    ui.label(money(entry.amount));
                });
                crate::components::table_cell(ui, widths[5], |ui| {
                    badge(
                        ui,
                        theme,
                        texts.get(kind_key(entry.kind)),
                        kind_tone(entry.kind),
                    );
                });
            });
        }
    });
    if let Some(id) = chosen {
        state.select(id);
    }
}

fn cash_book_view(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &mut AccountingState) {
    let book = cash_book(&state.entries);
    if book.is_empty() {
        card(ui, theme, |ui| {
            empty_state(
                ui,
                theme,
                texts.get("accounting_cash_empty"),
                texts.get("accounting_cash_empty_hint"),
            );
        });
        return;
    }

    card(ui, theme, |ui| {
        ui.label(RichText::new(texts.get("accounting_cash_title")).strong());
        ui.add_space(6.0);
        egui::Grid::new("socdof-cash-book")
            .num_columns(4)
            .spacing(egui::vec2(16.0, 6.0))
            .show(ui, |ui| {
                for key in [
                    "accounting_col_date",
                    "accounting_col_description",
                    "accounting_col_gross",
                    "accounting_cash_balance",
                ] {
                    ui.label(
                        RichText::new(texts.get(key))
                            .size(FONT_SMALL)
                            .strong()
                            .color(theme.palette.text_muted),
                    );
                }
                ui.end_row();
                for row in &book {
                    ui.label(format_date(row.entry.booked_at));
                    ui.label(&row.entry.description);
                    ui.label(money(row.entry.signed_gross()));
                    ui.label(RichText::new(money(row.balance)).strong());
                    ui.end_row();
                }
            });
        if let Some(last) = book.last() {
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "{}: {}",
                    texts.get("accounting_cash_balance"),
                    money(last.balance)
                ))
                .strong(),
            );
        }
    });
}

fn bwa_view(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &AccountingState) {
    let summary = summarize(&state.entries);
    let report = &state.business_report;
    card(ui, theme, |ui| {
        ui.label(RichText::new(texts.get("accounting_bwa_title")).strong());
        ui.add_space(8.0);
        for (label, value, tone) in [
            ("accounting_revenue", report.revenue_net, Tone::Success),
            ("accounting_expense", report.purchase_net, Tone::Warning),
            (
                "accounting_result",
                report.operating_profit_net,
                Tone::Accent,
            ),
            (
                "accounting_tax_balance",
                report.vat_liability,
                Tone::Neutral,
            ),
        ] {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(texts.get(label))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                badge(
                    ui,
                    theme,
                    &money_in_currency(value, &state.currency_symbol),
                    tone,
                );
            });
        }
    });
    ui.add_space(10.0);
    if summary.rows.is_empty() {
        card(ui, theme, |ui| {
            empty_state(
                ui,
                theme,
                texts.get("accounting_bwa_empty"),
                texts.get("accounting_empty_hint"),
            );
        });
        return;
    }

    card(ui, theme, |ui| {
        ui.label(RichText::new(texts.get("accounting_tab_business")).strong());
        ui.add_space(6.0);
        for (label, value, tone) in [
            ("accounting_revenue", summary.revenue_net, Tone::Success),
            ("accounting_expense", summary.expense_net, Tone::Warning),
            ("accounting_result", summary.result(), Tone::Accent),
            (
                "accounting_tax_balance",
                summary.tax_balance(),
                Tone::Neutral,
            ),
        ] {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(texts.get(label))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                badge(ui, theme, &money(value), tone);
            });
        }
    });

    ui.add_space(12.0);
    card(ui, theme, |ui| {
        egui::Grid::new("socdof-bwa-table")
            .num_columns(4)
            .spacing(egui::vec2(16.0, 6.0))
            .show(ui, |ui| {
                for key in [
                    "accounting_col_account",
                    "accounting_revenue",
                    "accounting_expense",
                    "accounting_result",
                ] {
                    ui.label(
                        RichText::new(texts.get(key))
                            .size(FONT_SMALL)
                            .strong()
                            .color(theme.palette.text_muted),
                    );
                }
                ui.end_row();
                for row in &summary.rows {
                    ui.label(&row.account);
                    ui.label(money(row.revenue));
                    ui.label(money(row.expense));
                    ui.label(money(row.result()));
                    ui.end_row();
                }
            });
    });
}

fn business_report_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    state: &AccountingState,
) {
    let report = &state.business_report;

    card(ui, theme, |ui| {
        ui.label(RichText::new(texts.get("accounting_bwa_title")).strong());
        ui.add_space(8.0);
        for (label, value, tone) in [
            ("accounting_revenue", report.revenue_net, Tone::Success),
            ("accounting_expense", report.purchase_net, Tone::Warning),
            (
                "accounting_result",
                report.operating_profit_net,
                Tone::Accent,
            ),
            (
                "accounting_tax_balance",
                report.vat_liability,
                Tone::Neutral,
            ),
        ] {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(texts.get(label))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                badge(
                    ui,
                    theme,
                    &money_in_currency(value, &state.currency_symbol),
                    tone,
                );
            });
        }
    });

    ui.add_space(10.0);
    card(ui, theme, |ui| {
        ui.label(RichText::new(texts.get("accounting_business_vat")).strong());
        ui.add_space(6.0);
        if ui.available_width() < crate::components::FORM_STACK_WIDTH {
            vat_breakdown_stacked(ui, theme, texts, state, report);
            return;
        }
        egui::Grid::new("socdof-business-vat")
            .num_columns(3)
            .spacing(egui::vec2(16.0, 6.0))
            .show(ui, |ui| {
                for label in [
                    "accounting_business_tax_rate",
                    "accounting_business_taxable_basis",
                    "accounting_business_vat_amount",
                ] {
                    ui.label(
                        RichText::new(texts.get(label))
                            .size(FONT_SMALL)
                            .strong()
                            .color(theme.palette.text_muted),
                    );
                }
                ui.end_row();
                for (rate, bucket) in [("7 %", report.vat_7), ("19 %", report.vat_19)] {
                    ui.label(rate);
                    ui.label(money_in_currency(bucket.net, &state.currency_symbol));
                    ui.label(money_in_currency(bucket.tax, &state.currency_symbol));
                    ui.end_row();
                }
                ui.label(RichText::new(texts.get("accounting_business_output_vat")).strong());
                ui.label(money_in_currency(
                    report.revenue_net,
                    &state.currency_symbol,
                ));
                ui.label(money_in_currency(report.output_vat, &state.currency_symbol));
                ui.end_row();
                ui.label(texts.get("accounting_business_input_vat"));
                ui.label(money_in_currency(
                    report.purchase_net,
                    &state.currency_symbol,
                ));
                ui.label(money_in_currency(
                    report.purchase_tax,
                    &state.currency_symbol,
                ));
                ui.end_row();
                ui.label(RichText::new(texts.get("accounting_tax_balance")).strong());
                ui.label("-");
                ui.label(
                    RichText::new(money_in_currency(
                        report.vat_liability,
                        &state.currency_symbol,
                    ))
                    .strong(),
                );
                ui.end_row();
            });
    });

    ui.add_space(10.0);
    card(ui, theme, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(texts.get("accounting_business_open_items")).strong());
            badge(
                ui,
                theme,
                &format!(
                    "{} · {}",
                    report.open_receivables.len(),
                    money_in_currency(report.open_receivables_total, &state.currency_symbol)
                ),
                if report.open_receivables.is_empty() {
                    Tone::Success
                } else {
                    Tone::Warning
                },
            );
        });
        if report.open_receivables.is_empty() {
            empty_state(
                ui,
                theme,
                texts.get("accounting_no_results"),
                texts.get("accounting_empty_hint"),
            );
        } else {
            ui.add_space(6.0);
            egui::Grid::new("socdof-business-open-items")
                .num_columns(3)
                .spacing(egui::vec2(16.0, 6.0))
                .show(ui, |ui| {
                    for label in [
                        "accounting_col_date",
                        "accounting_col_description",
                        "accounting_col_gross",
                    ] {
                        ui.label(
                            RichText::new(texts.get(label))
                                .size(FONT_SMALL)
                                .strong()
                                .color(theme.palette.text_muted),
                        );
                    }
                    ui.end_row();
                    for item in &report.open_receivables {
                        ui.horizontal(|ui| {
                            ui.label(format_date(item.due_at));
                            if item.overdue {
                                badge(
                                    ui,
                                    theme,
                                    texts.get("accounting_business_overdue"),
                                    Tone::Warning,
                                );
                            }
                        });
                        ui.label(&item.number);
                        ui.label(
                            RichText::new(money_in_currency(item.amount, &state.currency_symbol))
                                .strong(),
                        );
                        ui.end_row();
                    }
                });
        }
    });

    ui.add_space(10.0);
    card(ui, theme, |ui| {
        ui.label(RichText::new(texts.get("accounting_business_pos_close")).strong());
        ui.add_space(6.0);
        for (label, value) in [
            ("pos_payment_cash", report.z_report.cash),
            ("pos_payment_card", report.z_report.card),
            ("pos_payment_nfc", report.z_report.nfc),
            ("pos_payment_other", report.z_report.other),
            ("pos_total_gross", report.z_report.gross),
        ] {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(texts.get(label))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.label(RichText::new(money_in_currency(value, &state.currency_symbol)).strong());
            });
        }
        ui.label(
            RichText::new(format!(
                "{}: {}",
                texts.get("accounting_business_receipts"),
                report.z_report.receipts
            ))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
        );
    });
}

/// Stacked variant of the VAT breakdown for narrow panels.
///
/// The three-column grid put "Zu versteuernde Bemessungsgrundlage" next to two amounts and reached
/// 550 px on the phone; here each figure gets its own wrapped line.
fn vat_breakdown_stacked(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    state: &AccountingState,
    report: &BusinessAccountingReport,
) {
    let basis = texts.get("accounting_business_taxable_basis");
    let vat = texts.get("accounting_business_vat_amount");
    for (rate, bucket) in [("7 %", report.vat_7), ("19 %", report.vat_19)] {
        ui.label(RichText::new(rate).strong());
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(basis)
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            ui.label(money_in_currency(bucket.net, &state.currency_symbol));
            ui.label(
                RichText::new(vat)
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            ui.label(money_in_currency(bucket.tax, &state.currency_symbol));
        });
        ui.add_space(4.0);
    }
    for (label, net, tax) in [
        (
            "accounting_business_output_vat",
            report.revenue_net,
            report.output_vat,
        ),
        (
            "accounting_business_input_vat",
            report.purchase_net,
            report.purchase_tax,
        ),
    ] {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(texts.get(label))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            ui.label(money_in_currency(net, &state.currency_symbol));
            ui.label(money_in_currency(tax, &state.currency_symbol));
        });
    }
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(texts.get("accounting_tax_balance")).strong());
        ui.label(
            RichText::new(money_in_currency(
                report.vat_liability,
                &state.currency_symbol,
            ))
            .strong(),
        );
    });
}

fn vat_return_view(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &AccountingState) {
    let report = &state.business_report;
    card(ui, theme, |ui| {
        ui.label(RichText::new(texts.get("accounting_business_vat")).strong());
        ui.add_space(8.0);
        if ui.available_width() < crate::components::FORM_STACK_WIDTH {
            vat_breakdown_stacked(ui, theme, texts, state, report);
            return;
        }
        egui::Grid::new("socdof-accounting-vat-return")
            .num_columns(3)
            .spacing(egui::vec2(18.0, 8.0))
            .show(ui, |ui| {
                for label in [
                    "accounting_business_tax_rate",
                    "accounting_business_taxable_basis",
                    "accounting_business_vat_amount",
                ] {
                    ui.label(
                        RichText::new(texts.get(label))
                            .size(FONT_SMALL)
                            .strong()
                            .color(theme.palette.text_muted),
                    );
                }
                ui.end_row();
                for (rate, bucket) in [("7 %", report.vat_7), ("19 %", report.vat_19)] {
                    ui.label(rate);
                    ui.label(money_in_currency(bucket.net, &state.currency_symbol));
                    ui.label(money_in_currency(bucket.tax, &state.currency_symbol));
                    ui.end_row();
                }
                ui.label(RichText::new(texts.get("accounting_business_output_vat")).strong());
                ui.label(money_in_currency(
                    report.revenue_net,
                    &state.currency_symbol,
                ));
                ui.label(money_in_currency(report.output_vat, &state.currency_symbol));
                ui.end_row();
                ui.label(texts.get("accounting_business_input_vat"));
                ui.label(money_in_currency(
                    report.purchase_net,
                    &state.currency_symbol,
                ));
                ui.label(money_in_currency(
                    report.purchase_tax,
                    &state.currency_symbol,
                ));
                ui.end_row();
                ui.label(RichText::new(texts.get("accounting_tax_balance")).strong());
                ui.label("-");
                ui.label(
                    RichText::new(money_in_currency(
                        report.vat_liability,
                        &state.currency_symbol,
                    ))
                    .strong(),
                );
                ui.end_row();
            });
    });
}

fn open_items_view(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &AccountingState) {
    let report = &state.business_report;
    card(ui, theme, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(texts.get("accounting_business_open_items")).strong());
            badge(
                ui,
                theme,
                &format!(
                    "{} · {}",
                    report.open_receivables.len(),
                    money_in_currency(report.open_receivables_total, &state.currency_symbol)
                ),
                if report.open_receivables.is_empty() {
                    Tone::Success
                } else {
                    Tone::Warning
                },
            );
        });
        if report.open_receivables.is_empty() {
            empty_state(
                ui,
                theme,
                texts.get("accounting_no_results"),
                texts.get("accounting_empty_hint"),
            );
        } else {
            ui.add_space(8.0);
            egui::Grid::new("socdof-accounting-open-items")
                .num_columns(3)
                .spacing(egui::vec2(18.0, 8.0))
                .show(ui, |ui| {
                    for label in [
                        "accounting_col_date",
                        "accounting_col_description",
                        "accounting_col_gross",
                    ] {
                        ui.label(
                            RichText::new(texts.get(label))
                                .size(FONT_SMALL)
                                .strong()
                                .color(theme.palette.text_muted),
                        );
                    }
                    ui.end_row();
                    for item in &report.open_receivables {
                        ui.horizontal(|ui| {
                            ui.label(format_date(item.due_at));
                            if item.overdue {
                                badge(
                                    ui,
                                    theme,
                                    texts.get("accounting_business_overdue"),
                                    Tone::Warning,
                                );
                            }
                        });
                        ui.label(&item.number);
                        ui.label(
                            RichText::new(money_in_currency(item.amount, &state.currency_symbol))
                                .strong(),
                        );
                        ui.end_row();
                    }
                });
        }
    });
}

fn z_report_view(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &AccountingState) {
    let report = &state.business_report;
    card(ui, theme, |ui| {
        ui.label(RichText::new(texts.get("accounting_business_pos_close")).strong());
        ui.add_space(8.0);
        for (label, value) in [
            ("pos_payment_cash", report.z_report.cash),
            ("pos_payment_card", report.z_report.card),
            ("pos_payment_nfc", report.z_report.nfc),
            ("pos_payment_other", report.z_report.other),
            ("pos_total_gross", report.z_report.gross),
        ] {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(texts.get(label))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.label(RichText::new(money_in_currency(value, &state.currency_symbol)).strong());
            });
        }
        ui.label(
            RichText::new(format!(
                "{}: {}",
                texts.get("accounting_business_receipts"),
                report.z_report.receipts
            ))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
        );
    });
}

fn detail_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut AccountingState,
) {
    let Some(entry) = state.current().cloned() else {
        state.view = AccountingView::List;
        return;
    };

    screen_header(
        ui,
        theme,
        texts,
        focus,
        state,
        texts.get("accounting_detail_title"),
        &entry.description,
    );
    ui.add_space(8.0);
    messages(ui, theme, texts, state);
    ui.add_space(6.0);

    card(ui, theme, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(&entry.description).size(FONT_TITLE).strong());
            badge(
                ui,
                theme,
                texts.get(kind_key(entry.kind)),
                kind_tone(entry.kind),
            );
            badge(
                ui,
                theme,
                texts.get(channel_key(entry.channel)),
                Tone::Neutral,
            );
        });
        ui.add_space(8.0);
        for (label, value) in [
            ("accounting_booked", format_date(entry.booked_at)),
            ("accounting_account", entry.account.clone()),
            ("accounting_counter", entry.counter_account.clone()),
            ("accounting_amount", money(entry.amount)),
            ("accounting_tax", money(entry.tax())),
            ("accounting_col_gross", money(entry.gross())),
            (
                "accounting_reference",
                entry.reference.clone().unwrap_or_default(),
            ),
        ] {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(texts.get(label))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.label(value);
            });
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
            texts.get("accounting_edit"),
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
            texts.get("accounting_delete"),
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
            texts.get("accounting_back"),
            ButtonVariant::Ghost,
        )
        .activated
        {
            state.view = AccountingView::List;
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
    state: &mut AccountingState,
    store: &Store,
    now: i64,
) {
    let editing = state.selected.is_some();
    let title = if editing {
        texts.get("accounting_edit_title")
    } else {
        texts.get("accounting_new_title")
    };
    let subtitle = texts.get("accounting_subtitle").to_string();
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
            &mut state.draft.description,
            texts.get("accounting_description"),
            texts.get("accounting_description_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.account,
            texts.get("accounting_account"),
            texts.get("accounting_account_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.counter_account,
            texts.get("accounting_counter"),
            texts.get("accounting_counter_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.amount,
            texts.get("accounting_amount"),
            texts.get("accounting_amount_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.tax_rate,
            texts.get("accounting_tax"),
            texts.get("accounting_tax_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.reference,
            texts.get("accounting_reference"),
            texts.get("accounting_reference_hint"),
            None,
        );
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(texts.get("accounting_kind"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            let mut kind_index = match state.draft.kind {
                JournalKind::Income => 0,
                JournalKind::Expense => 1,
            };
            let labels = [
                texts.get("accounting_kind_income"),
                texts.get("accounting_kind_expense"),
            ];
            if select(
                ui,
                theme,
                focus,
                &mut state.kind_popup,
                "accounting-kind",
                &mut kind_index,
                &labels,
            ) {
                state.draft.kind = if kind_index == 1 {
                    JournalKind::Expense
                } else {
                    JournalKind::Income
                };
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(texts.get("accounting_channel"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            let mut channel_index = match state.draft.channel {
                BookingChannel::Bank => 0,
                BookingChannel::Cash => 1,
            };
            let labels = [
                texts.get("accounting_channel_bank"),
                texts.get("accounting_channel_cash"),
            ];
            if select(
                ui,
                theme,
                focus,
                &mut state.channel_popup,
                "accounting-channel",
                &mut channel_index,
                &labels,
            ) {
                state.draft.channel = if channel_index == 1 {
                    BookingChannel::Cash
                } else {
                    BookingChannel::Bank
                };
            }
        });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("accounting_save"),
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
                texts.get("accounting_cancel"),
                ButtonVariant::Ghost,
            )
            .activated
            {
                cancel = true;
            }
        });
    });

    if save && state.save(store, now).is_err() {
        state.error = Some("accounting_error_save");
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

    #[test]
    fn accounting_period_legacy_tokens_match_the_typescript_values() {
        assert_eq!(AccountingPeriod::All.legacy_token(), "all");
        assert_eq!(AccountingPeriod::Today.legacy_token(), "today");
        assert_eq!(AccountingPeriod::Month.legacy_token(), "current_month");
        assert_eq!(AccountingPeriod::Quarter.legacy_token(), "current_quarter");
        assert_eq!(AccountingPeriod::Year.legacy_token(), "current_year");
        assert_eq!(AccountingPeriod::Custom.legacy_token(), "custom");
    }

    fn seeded() -> (Store, AccountingState, UiTexts) {
        let store = Store::open_in_memory().expect("store");
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        seed_accounting(&store, &texts).expect("seed");
        let mut state = AccountingState::new();
        state.refresh(&store, SAMPLE_NOW_MS).expect("refresh");
        (store, state, texts)
    }

    fn render(state: &mut AccountingState, store: &Store) -> String {
        let ctx = crate::theme::headless_context();
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        let theme = Theme::new(Appearance::Light, "indigo");
        let mut focus = FocusState::default();
        let mut output = None;
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::Vec2::new(1000.0, 1600.0),
                )),
                ..Default::default()
            };
            output = Some(ctx.run(input, |ctx| {
                accounting(ctx, &theme, &texts, &mut focus, state, store, SAMPLE_NOW_MS);
            }));
        }
        crate::snapshot::signature(&output.expect("accounting frame")).join("\n")
    }

    #[test]
    fn creates_edits_and_deletes_an_entry() {
        let store = Store::open_in_memory().expect("store");
        let mut state = AccountingState::new();
        state.refresh(&store, SAMPLE_NOW_MS).expect("refresh");
        state.start_new();
        state.draft.description = "Rechnung".to_string();
        state.draft.account = "Erlöse".to_string();
        state.draft.counter_account = "Bank".to_string();
        state.draft.amount = "100".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("insert");

        assert!(state.error.is_none());
        assert_eq!(state.view, AccountingView::Detail);
        let entry = store.list_journal_entries().expect("list")[0].clone();
        assert_eq!(entry.amount, Money::from_cents(10_000));
        assert_eq!(entry.kind, JournalKind::Income);

        state.start_edit();
        state.draft.amount = "120".to_string();
        state.draft.kind = JournalKind::Expense;
        state.save(&store, SAMPLE_NOW_MS + 1).expect("update");
        let stored = store
            .find_journal_entry(entry.id)
            .expect("find")
            .expect("present");
        assert_eq!(stored.amount, Money::from_cents(12_000));
        assert_eq!(stored.kind, JournalKind::Expense);

        state
            .delete_selected(&store, SAMPLE_NOW_MS + 2)
            .expect("delete");
        assert_eq!(store.journal_entry_count().expect("count"), 0);
        assert_eq!(state.view, AccountingView::List);
    }

    #[test]
    fn rejects_invalid_entries() {
        let store = Store::open_in_memory().expect("store");
        let mut state = AccountingState::new();
        state.start_new();
        state.draft.description = "Miete".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("validation ok");
        assert_eq!(state.error, Some("accounting_error_account"));
        assert_eq!(store.journal_entry_count().expect("count"), 0);

        state.draft.account = "Miete".to_string();
        state.draft.counter_account = "Bank".to_string();
        state.draft.amount = "0".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("validation ok");
        assert_eq!(state.error, Some("accounting_error_amount"));
        assert_eq!(store.journal_entry_count().expect("count"), 0);
    }

    #[test]
    fn filters_by_period_and_query() {
        let (store, mut state, _texts) = seeded();
        assert_eq!(state.entries.len(), 4);

        state.query = "Barverkauf".to_string();
        state.refresh(&store, SAMPLE_NOW_MS).expect("search");
        assert_eq!(state.entries.len(), 1);

        state.query.clear();
        state.period = AccountingPeriod::Month;
        state.refresh(&store, SAMPLE_NOW_MS).expect("period");
        assert_eq!(state.entries.len(), 4);
    }

    #[test]
    fn cash_book_and_bwa_use_the_core_aggregates() {
        let (_store, state, _texts) = seeded();
        let book = cash_book(&state.entries);
        assert_eq!(book.len(), 2);
        assert_eq!(book.last().unwrap().balance, Money::from_cents(5_560));

        let summary = summarize(&state.entries);
        assert_eq!(summary.revenue_net, Money::from_cents(29_250));
        assert_eq!(summary.expense_net, Money::from_cents(7_500));
        assert_eq!(summary.result(), Money::from_cents(21_750));
    }

    #[test]
    fn renders_the_journal_the_cash_book_and_the_bwa() {
        let (store, mut state, texts) = seeded();

        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("accounting_title")));
        assert!(painted.contains(texts.get("accounting_sample_income")));
        assert!(painted.contains(texts.get("accounting_kind_income")));

        state.tab = AccountingTab::CashBook;
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("accounting_cash_title")));
        assert!(painted.contains(texts.get("accounting_sample_rent")));

        state.tab = AccountingTab::Bwa;
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("accounting_tab_business")));
        assert!(painted.contains(texts.get("accounting_sample_account_revenue")));
        assert!(painted.contains(texts.get("accounting_result")));

        state.tab = AccountingTab::BusinessReport;
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("accounting_bwa_title")));
        assert!(painted.contains(texts.get("accounting_business_pos_close")));
        assert!(painted.contains(texts.get("accounting_business_open_items")));
    }

    #[test]
    fn renders_the_detail_and_the_form_with_totals() {
        let (store, mut state, texts) = seeded();
        let id = state.entries[0].id;
        state.select(id);
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("accounting_edit")));
        assert!(painted.contains(texts.get("accounting_col_gross")));

        state.start_edit();
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("accounting_save")));
        assert!(painted.contains(texts.get("accounting_channel")));
    }

    #[test]
    fn seeding_is_idempotent_and_exports_csv() {
        let (store, state, texts) = seeded();
        seed_accounting(&store, &texts).expect("second seed");
        assert_eq!(store.journal_entry_count().expect("count"), 4);

        let csv = export_csv(&state.entries);
        assert!(csv.starts_with("booked_at,description,account,counter_account"));
        assert!(csv.contains(texts.get("accounting_sample_income")));
        assert_eq!(csv.lines().count(), 5);
    }

    #[test]
    fn business_report_refreshes_from_persisted_invoices_purchases_and_pos() {
        use socdof_core::domain::billing::{BillingItem, BillingKind};
        use socdof_core::domain::contact::{Contact, ContactKind, ContactType};
        use socdof_core::domain::invoice::{Invoice, InvoiceLine, InvoiceStatus};
        use socdof_core::domain::payment::{InvoicePayment, PaymentMethod as InvoicePaymentMethod};
        use socdof_core::domain::pos::{PaymentMethod, PosOrder, PosOrderLine};
        use socdof_core::domain::purchase::{
            PurchaseOrder, PurchaseOrderLine, PurchaseOrderStatus,
        };

        let store = Store::open_in_memory().expect("store");
        let now = SAMPLE_NOW_MS;
        let mut company = store.company_profile().expect("company profile");
        company.name = "Accounting GmbH".to_string();
        company.currency = "$".to_string();
        store
            .save_company_profile(&company)
            .expect("save company profile");
        let mut state = AccountingState::new();
        state.refresh(&store, now).expect("initial refresh");
        let mut contact = Contact::new(ContactKind::Person, now);
        contact.name = Some("Accounting Customer".to_string());
        contact.contact_type = ContactType::Both;
        store.insert_contact(&contact).expect("contact");

        let invoice = Invoice {
            id: Uuid::new_v4(),
            number: "2026-REPORT-001".to_string(),
            contact_id: contact.id,
            status: InvoiceStatus::Sent,
            issued_at: now,
            due_at: now + DAY_MS,
            currency_symbol: "€".to_string(),
            note: None,
            tax_total_override_cents: None,
            subject: None,
            sdi: Default::default(),
            channel: Default::default(),
            lines: vec![InvoiceLine {
                description: "Service".to_string(),
                quantity_milli: 1_000,
                unit_price: Money::from_cents(10_000),
                tax_rate_bp: 1_900,
                discount_bp: 0,
                product_id: None,
            }],
        };
        store.insert_invoice(&invoice).expect("invoice");

        let paid_invoice = Invoice {
            id: Uuid::new_v4(),
            number: "2026-REPORT-002".to_string(),
            contact_id: contact.id,
            status: InvoiceStatus::Paid,
            issued_at: now - DAY_MS,
            due_at: now,
            currency_symbol: "€".to_string(),
            note: None,
            tax_total_override_cents: None,
            subject: None,
            sdi: Default::default(),
            channel: Default::default(),
            lines: vec![InvoiceLine {
                description: "Paid service".to_string(),
                quantity_milli: 1_000,
                unit_price: Money::from_cents(4_000),
                tax_rate_bp: 1_900,
                discount_bp: 0,
                product_id: None,
            }],
        };
        store.insert_invoice(&paid_invoice).expect("paid invoice");
        store
            .record_invoice_payment(&InvoicePayment::new(
                paid_invoice.id,
                InvoicePaymentMethod::Cash,
                now,
                "cash receipt".to_string(),
            ))
            .expect("record payment");

        let linked_invoice = Invoice {
            id: Uuid::new_v4(),
            number: "2026-REPORT-003".to_string(),
            contact_id: contact.id,
            status: InvoiceStatus::Paid,
            issued_at: now,
            due_at: now,
            currency_symbol: "€".to_string(),
            note: None,
            tax_total_override_cents: None,
            subject: None,
            sdi: Default::default(),
            channel: Default::default(),
            lines: vec![InvoiceLine {
                description: "Linked service".to_string(),
                quantity_milli: 1_000,
                unit_price: Money::from_cents(2_000),
                tax_rate_bp: 1_900,
                discount_bp: 0,
                product_id: None,
            }],
        };
        store
            .insert_invoice(&linked_invoice)
            .expect("linked invoice");
        store
            .record_invoice_payment(&InvoicePayment::new(
                linked_invoice.id,
                InvoicePaymentMethod::Card,
                now,
                "card receipt".to_string(),
            ))
            .expect("record linked invoice payment");

        let purchase = PurchaseOrder {
            id: Uuid::new_v4(),
            number: "PUR-REPORT-001".to_string(),
            vendor_id: contact.id,
            status: PurchaseOrderStatus::Received,
            order_date: now,
            expected_at: None,
            currency_symbol: "€".to_string(),
            note: None,
            lines: vec![PurchaseOrderLine {
                product_id: None,
                description: "Supplies".to_string(),
                quantity_milli: 1_000,
                unit_cost: Money::from_cents(2_000),
                tax_rate_bp: 1_900,
            }],
            legacy_id: None,
            created_at: now,
            updated_at: now,
        };
        store.insert_purchase_order(&purchase).expect("purchase");

        let pos = PosOrder {
            id: Uuid::new_v4(),
            receipt_number: "POS-REPORT-001".to_string(),
            contact_id: None,
            payment_method: PaymentMethod::Nfc,
            paid_at: now,
            currency_symbol: "€".to_string(),
            note: None,
            tax_total_override_cents: None,
            cash_given: None,
            discount_bp: 0,
            lines: vec![PosOrderLine {
                product_id: None,
                description: "Coffee".to_string(),
                quantity_milli: 1_000,
                unit_price: Money::from_cents(5_000),
                tax_rate_bp: 700,
            }],
            legacy_id: None,
        };
        store.insert_pos_order(&pos, &[]).expect("POS receipt");

        let mut journal = JournalEntry::new(now);
        journal.description = "Manual cash entry".to_string();
        journal.account = "Kassa".to_string();
        journal.counter_account = "Erlöse".to_string();
        journal.amount = Money::from_cents(1_000);
        journal.tax_rate_bp = 0;
        journal.kind = JournalKind::Income;
        journal.channel = BookingChannel::Cash;
        store
            .insert_journal_entry(&journal)
            .expect("manual journal entry");

        let billing = BillingItem {
            id: Uuid::new_v4(),
            contact_id: contact.id,
            invoice_id: None,
            kind: BillingKind::TherapySession,
            code: "THERAPY".to_string(),
            description: "Praxis consultation".to_string(),
            service_date: now,
            quantity_milli: 1_000,
            unit_price: Money::from_cents(1_000),
            tax_rate_bp: 0,
            created_at: now,
            updated_at: now,
        };
        store
            .insert_billing_item(&billing)
            .expect("practice billing");

        let linked_billing = BillingItem {
            id: Uuid::new_v4(),
            contact_id: contact.id,
            invoice_id: Some(linked_invoice.id),
            kind: BillingKind::Service,
            code: "LINKED".to_string(),
            description: "Linked practice service".to_string(),
            service_date: now,
            quantity_milli: 1_000,
            unit_price: Money::from_cents(2_380),
            tax_rate_bp: 0,
            created_at: now,
            updated_at: now,
        };
        store
            .insert_billing_item(&linked_billing)
            .expect("linked practice billing");

        state.invalidate();
        state.refresh(&store, now).expect("refresh business report");
        assert_eq!(state.company_name, "Accounting GmbH");
        assert_eq!(state.currency_symbol, "$");
        assert_eq!(state.business_report.invoice_net.cents(), 16_000);
        assert_eq!(state.business_report.purchase_net.cents(), 2_000);
        assert_eq!(state.business_report.pos_net.cents(), 5_000);
        assert_eq!(state.business_report.open_receivables.len(), 1);
        assert_eq!(state.business_report.z_report.nfc.cents(), 5_350);
        let month = &state.tax_advisor_months[date::civil_from_millis(now).1 as usize - 1];
        assert_eq!(month.income_cash.cents(), 5_760);
        assert_eq!(month.income_bank.cents(), 20_630);
        assert_eq!(month.expense_bank.cents(), 2_380);
        assert!(month
            .transactions
            .iter()
            .any(|transaction| transaction.description == "Rechnung 2026-REPORT-002"));
        assert!(month
            .transactions
            .iter()
            .any(|transaction| transaction.description == "Manual cash entry"));
        assert!(month
            .transactions
            .iter()
            .any(|transaction| transaction.description == "Praxis-Honorar – Praxis consultation"));
        assert!(month.transactions.iter().any(
            |transaction| transaction.description == "Praxis-Honorar – Linked practice service"
        ));
        assert!(!month
            .transactions
            .iter()
            .any(|transaction| transaction.description == "Rechnung 2026-REPORT-003"));
        assert!(month
            .transactions
            .iter()
            .any(|transaction| transaction.description == "Rechnung 2026-REPORT-001"));
    }

    #[test]
    fn tax_advisor_ledger_can_load_a_previous_year() {
        let store = Store::open_in_memory().expect("store");
        store
            .put_setting(
                "tax_advisor_ledger_initial_carryover_2025",
                &serde_json::json!({
                    (concat!("cash", "_cents")): 2_500,
                    (concat!("bank", "_cents")): 7_500
                }),
            )
            .expect("save prior-year opening balances");
        let mut state = AccountingState::new();
        state.tax_advisor_year = 2025;
        state
            .refresh(&store, SAMPLE_NOW_MS)
            .expect("refresh prior year");
        assert_eq!(state.tax_advisor_year, 2025);
        assert_eq!(state.tax_advisor_months[0].year, 2025);
        assert_eq!(
            state.tax_advisor_months[0].carry_over_total().cents(),
            10_000
        );
    }

    #[test]
    fn tax_advisor_opening_balances_load_from_persistent_settings() {
        let store = Store::open_in_memory().expect("store");
        let (year, _, _) = date::civil_from_millis(SAMPLE_NOW_MS);
        store
            .put_setting(
                &format!("tax_advisor_ledger_initial_carryover_{year}"),
                &serde_json::json!({
                    (concat!("cash", "_cents")): 12_345,
                    (concat!("bank", "_cents")): 67_890
                }),
            )
            .expect("save opening balances");
        let mut state = AccountingState::new();
        state.refresh(&store, SAMPLE_NOW_MS).expect("refresh");
        let month = &state.tax_advisor_months[0];
        assert_eq!(month.carry_over_cash.cents(), 12_345);
        assert_eq!(month.carry_over_bank.cents(), 67_890);
        assert_eq!(state.tax_advisor_cash_input, "123.45");
        assert_eq!(state.tax_advisor_bank_input, "678.90");
    }

    #[test]
    fn accounting_tabs_expose_the_legacy_vat_open_items_and_z_report_views() {
        let tabs = [
            AccountingTab::Journal,
            AccountingTab::CashBook,
            AccountingTab::Bwa,
            AccountingTab::BusinessReport,
            AccountingTab::VatReturn,
            AccountingTab::OpenItems,
            AccountingTab::ZReport,
        ];
        for (index, tab) in tabs.into_iter().enumerate() {
            assert_eq!(tab.index(), index);
            assert_eq!(AccountingTab::from_index(index), tab);
            assert!(!tab.label_key().is_empty());
        }
        assert_eq!(AccountingTab::from_index(99), AccountingTab::Journal);
    }

    #[test]
    fn accounting_periods_cover_today_and_custom_inclusive_dates() {
        let now = date::days_from_civil(2026, 11, 13) * DAY_MS + 14 * 60 * 60 * 1_000;
        let today_start = date::days_from_civil(2026, 11, 13) * DAY_MS;
        assert_eq!(
            AccountingPeriod::Today.range(now, "", ""),
            Some((today_start, today_start + DAY_MS))
        );

        let from = date::days_from_civil(2026, 11, 1) * DAY_MS;
        let to_exclusive = date::days_from_civil(2026, 11, 4) * DAY_MS;
        assert_eq!(
            AccountingPeriod::Custom.range(now, "2026-11-01", "2026-11-03"),
            Some((from, to_exclusive))
        );
        assert!(AccountingPeriod::Custom
            .range(now, "2026-11-04", "2026-11-03")
            .is_none());
        assert!(AccountingPeriod::Custom
            .range(now, "2026-02-31", "2026-03-01")
            .is_none());
    }

    #[test]
    fn accounting_periods_use_company_timezone_and_daylight_saving_boundaries() {
        let march_29_utc = date::days_from_civil(2026, 3, 29) * DAY_MS;
        let now = march_29_utc + 12 * 60 * 60 * 1_000;
        let berlin_today = (
            date::days_from_civil(2026, 3, 28) * DAY_MS + 23 * 60 * 60 * 1_000,
            date::days_from_civil(2026, 3, 29) * DAY_MS + 22 * 60 * 60 * 1_000,
        );
        assert_eq!(
            AccountingPeriod::Today.range_in_timezone(now, "", "", "Europe/Berlin"),
            Some(berlin_today)
        );
        assert_eq!(
            AccountingPeriod::Custom.range_in_timezone(
                now,
                "2026-03-29",
                "2026-03-29",
                "Europe/Berlin"
            ),
            Some(berlin_today)
        );
        assert_eq!(
            AccountingPeriod::Month.range_in_timezone(now, "", "", "Europe/Berlin"),
            Some((
                date::days_from_civil(2026, 2, 28) * DAY_MS + 23 * 60 * 60 * 1_000,
                date::days_from_civil(2026, 3, 31) * DAY_MS + 22 * 60 * 60 * 1_000,
            ))
        );
    }

    #[test]
    fn parses_accounting_tax_rates_as_exact_basis_points() {
        assert_eq!(parse_percent_bp("19"), Some(1_900));
        assert_eq!(parse_percent_bp("19,5"), Some(1_950));
        assert_eq!(parse_percent_bp("0,01"), Some(1));
        assert_eq!(parse_percent_bp("100"), Some(10_000));
        assert_eq!(parse_percent_bp("100,01"), None);
        assert_eq!(parse_percent_bp("19,001"), None);
        assert_eq!(parse_percent_bp("1e2"), None);
        assert_eq!(parse_percent_bp("-1"), None);
    }
}
