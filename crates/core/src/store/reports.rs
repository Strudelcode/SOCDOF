//! Reporting over invoices and tracked working time.
//!
//! A report is a pure value: [`load`] gathers the invoices of a period with their contact names and
//! totals, adds the tracked minutes of the same period from the support time entries, and returns a
//! [`Report`]. All arithmetic happens here in the core, so the screen only formats what it gets and
//! the numbers of the report cannot drift from the invoices or the time entries.

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::domain::accounting::JournalKind;
use crate::domain::invoice::InvoiceStatus;
use crate::error::CoreResult;
use crate::money::Money;
use crate::store::{contacts, invoices, journal, support};

/// One invoice of the report table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportRow {
    /// Human readable invoice number.
    pub number: String,
    /// Display name of the billed contact.
    pub contact: String,
    /// Lifecycle state of the invoice.
    pub status: InvoiceStatus,
    /// Issue date in milliseconds since the Unix epoch.
    pub issued_at: i64,
    /// Net total over all positions.
    pub net: Money,
    /// Tax total over all positions.
    pub tax: Money,
    /// Gross total over all positions.
    pub gross: Money,
}

/// Totals of one reporting period.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ReportSummary {
    /// Number of invoices in the period.
    pub invoices: i64,
    /// Sum of the net totals.
    pub net: Money,
    /// Sum of the tax totals.
    pub tax: Money,
    /// Sum of the gross totals.
    pub gross: Money,
    /// Share of the gross total that is already paid.
    pub paid: Money,
    /// Share of the gross total that is sent or overdue.
    pub open: Money,
    /// Tracked working minutes in the period.
    pub minutes: i64,
}

/// A complete report for one half-open period `[from, to)`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    /// Start of the period in milliseconds since the Unix epoch.
    pub from: i64,
    /// End of the period in milliseconds since the Unix epoch.
    pub to: i64,
    /// Invoices of the period, oldest first.
    pub rows: Vec<ReportRow>,
    /// Totals of the period.
    pub summary: ReportSummary,
    /// Gross total per invoice state, in [`InvoiceStatus::ALL`] order.
    pub status_totals: [Money; 5],
}

impl Report {
    /// CSV of the report table and the period totals.
    ///
    /// The columns match the other exports of the suite (`;` separated, English snake_case
    /// headers), and the money values are decimal strings without a currency symbol, so the file
    /// opens in every spreadsheet without a locale guess.
    pub fn to_csv(&self) -> String {
        let mut text = String::from("number;contact;status;issued_at;net;tax;gross;minutes\n");
        for row in &self.rows {
            let (year, month, day) = crate::date::civil_from_millis(row.issued_at);
            text.push_str(&format!(
                "{};{};{};{year:04}-{month:02}-{day:02};{};{};{};\n",
                csv_field(&row.number),
                csv_field(&row.contact),
                row.status.as_str(),
                decimal(row.net.cents()),
                decimal(row.tax.cents()),
                decimal(row.gross.cents()),
            ));
        }
        text.push_str(&format!(
            "summary;;;;{};{};{};{}\n",
            decimal(self.summary.net.cents()),
            decimal(self.summary.tax.cents()),
            decimal(self.summary.gross.cents()),
            self.summary.minutes,
        ));
        text
    }

    /// A4 PDF with the period totals and the invoice table.
    pub fn to_pdf(&self, title: &str) -> Vec<u8> {
        use crate::pdf::writer::Document;

        let mut document = Document::new(title);
        let mut distance = 25.0_f64;
        line(&mut document, &mut distance, title, 14.0, true);
        line(
            &mut document,
            &mut distance,
            &format!(
                "{} - {}",
                iso_date(self.from),
                iso_date(self.to.saturating_sub(1))
            ),
            9.0,
            false,
        );
        distance += 2.0;
        line(
            &mut document,
            &mut distance,
            &format!(
                "invoices: {}  net: {}  tax: {}  gross: {}  paid: {}  open: {}  hours: {:.2}",
                self.summary.invoices,
                decimal(self.summary.net.cents()),
                decimal(self.summary.tax.cents()),
                decimal(self.summary.gross.cents()),
                decimal(self.summary.paid.cents()),
                decimal(self.summary.open.cents()),
                self.summary.minutes as f64 / 60.0,
            ),
            9.0,
            false,
        );
        distance += 4.0;
        line(
            &mut document,
            &mut distance,
            "number   contact   status   date   net   tax   gross",
            8.0,
            true,
        );
        for row in &self.rows {
            let text = format!(
                "{}   {}   {}   {}   {}   {}   {}",
                row.number,
                row.contact,
                row.status.as_str(),
                iso_date(row.issued_at),
                decimal(row.net.cents()),
                decimal(row.tax.cents()),
                decimal(row.gross.cents()),
            );
            line(&mut document, &mut distance, &text, 8.0, false);
        }
        document.to_bytes()
    }
}

/// Number of months in a yearly flow series.
pub const MONTH_COUNT: usize = 12;

/// Income and expenses of one calendar month.
///
/// Both values are `None` when the month has no journal entry at all. A month with bookings shows
/// `Some(0)` for a direction without bookings, so a real zero stays distinguishable from a gap.
/// The values are the net journal amounts, matching the accounting summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonthlyFlow {
    /// Calendar month, `1` (January) to `12` (December).
    pub month: u32,
    /// Net income booked in the month, or `None` for a month without bookings.
    pub income: Option<Money>,
    /// Net expenses booked in the month, or `None` for a month without bookings.
    pub expense: Option<Money>,
}

impl MonthlyFlow {
    /// Whether the month has at least one booking.
    pub fn has_data(&self) -> bool {
        self.income.is_some() || self.expense.is_some()
    }

    /// Income minus expenses, or `None` for a month without bookings.
    pub fn balance(&self) -> Option<Money> {
        Some(Money::from_cents(
            self.income?.cents() - self.expense?.cents(),
        ))
    }
}

/// Yearly flow series over the twelve calendar months of one year.
///
/// `months` always has [`MONTH_COUNT`] entries in calendar order. Totals only add months with
/// bookings, and [`YearFlow::best_month`] picks the month with the highest balance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct YearFlow {
    /// Calendar year of the series.
    pub year: i64,
    /// Twelve months, January to December.
    pub months: Vec<MonthlyFlow>,
    /// Sum of the net income of all months with bookings.
    pub total_income: Money,
    /// Sum of the net expenses of all months with bookings.
    pub total_expense: Money,
}

impl YearFlow {
    /// Income minus expenses over the year.
    pub fn balance(&self) -> Money {
        Money::from_cents(self.total_income.cents() - self.total_expense.cents())
    }

    /// Whether any month of the year has a booking.
    pub fn has_data(&self) -> bool {
        self.months.iter().any(MonthlyFlow::has_data)
    }

    /// Month with the highest balance as `(index, balance)`, earliest month on a tie.
    pub fn best_month(&self) -> Option<(usize, Money)> {
        let mut best: Option<(usize, Money)> = None;
        for (index, month) in self.months.iter().enumerate() {
            let Some(balance) = month.balance() else {
                continue;
            };
            if best.map_or(true, |(_, current)| balance.cents() > current.cents()) {
                best = Some((index, balance));
            }
        }
        best
    }
}

/// Gathers the twelve monthly flow points of `year` from the accounting journal.
///
/// The range is the half-open UTC year `[January 1, next January 1)`. Income and expense entries
/// are summed as positive net amounts per month; months without entries stay gaps.
pub fn load_year(conn: &Connection, year: i64) -> CoreResult<YearFlow> {
    let from = crate::date::start_of_month_ms(year, 1);
    let to = crate::date::start_of_month_ms(year.saturating_add(1), 1);
    let mut buckets: [Option<(i64, i64)>; MONTH_COUNT] = [None; MONTH_COUNT];

    for entry in journal::between(conn, from, to)? {
        let (entry_year, month, _) = crate::date::civil_from_millis(entry.booked_at);
        if entry_year != year || month == 0 || month as usize > MONTH_COUNT {
            continue;
        }
        let slot = buckets[month as usize - 1].get_or_insert((0, 0));
        match entry.kind {
            JournalKind::Income => slot.0 += entry.amount.cents(),
            JournalKind::Expense => slot.1 += entry.amount.cents(),
        }
    }

    let mut total_income = Money::ZERO;
    let mut total_expense = Money::ZERO;
    let months = buckets
        .iter()
        .enumerate()
        .map(|(index, bucket)| {
            let (income, expense) = match bucket {
                Some((income, expense)) => {
                    let income = Money::from_cents(*income);
                    let expense = Money::from_cents(*expense);
                    total_income = total_income + income;
                    total_expense = total_expense + expense;
                    (Some(income), Some(expense))
                }
                None => (None, None),
            };
            MonthlyFlow {
                month: index as u32 + 1,
                income,
                expense,
            }
        })
        .collect();

    Ok(YearFlow {
        year,
        months,
        total_income,
        total_expense,
    })
}

/// One text line of the report PDF, with a page break before the footer margin.
fn line(
    document: &mut crate::pdf::writer::Document,
    distance: &mut f64,
    text: &str,
    size: f64,
    bold: bool,
) {
    use crate::pdf::writer::mm;
    if *distance > 275.0 {
        document.new_page();
        *distance = 25.0;
    }
    let page = document.page_mut();
    let y = mm(297.0 - *distance);
    if bold {
        page.text_bold(mm(20.0), y, size, text);
    } else {
        page.text(mm(20.0), y, size, text);
    }
    *distance += 6.0;
}

fn iso_date(millis: i64) -> String {
    let (year, month, day) = crate::date::civil_from_millis(millis);
    format!("{year:04}-{month:02}-{day:02}")
}

fn decimal(cents: i64) -> String {
    format!("{:.2}", cents as f64 / 100.0)
}

/// Quotes a CSV field when it contains the separator, a quote or a line break.
fn csv_field(value: &str) -> String {
    if value.contains(';') || value.contains('"') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

/// Every invoice state in report order, used for the per-state totals.
pub const STATUS_ORDER: [InvoiceStatus; 5] = [
    InvoiceStatus::Draft,
    InvoiceStatus::Sent,
    InvoiceStatus::Paid,
    InvoiceStatus::Overdue,
    InvoiceStatus::Cancelled,
];

/// Position of a state in [`STATUS_ORDER`].
pub fn status_index(status: InvoiceStatus) -> usize {
    STATUS_ORDER
        .iter()
        .position(|candidate| *candidate == status)
        .unwrap_or(0)
}

/// Gathers the report of the half-open period `[from, to)`.
pub fn load(conn: &Connection, from: i64, to: i64) -> CoreResult<Report> {
    let mut rows = Vec::new();
    for invoice in invoices::list(conn)? {
        if invoice.issued_at < from || invoice.issued_at >= to {
            continue;
        }
        let contact = contacts::find(conn, invoice.contact_id)?
            .map(|contact| contact.display_name())
            .unwrap_or_default();
        let net = invoice.total_net();
        let tax = invoice.total_tax();
        let gross = invoice.total_gross();
        rows.push(ReportRow {
            number: invoice.number,
            contact,
            status: invoice.status,
            issued_at: invoice.issued_at,
            net,
            tax,
            gross,
        });
    }
    rows.sort_by(|left, right| {
        left.issued_at
            .cmp(&right.issued_at)
            .then_with(|| left.number.cmp(&right.number))
    });

    let minutes = support::list_time_entries_between(conn, from, to)?
        .into_iter()
        .map(|entry| entry.minutes)
        .sum();

    Ok(Report {
        from,
        to,
        summary: summarize(&rows, minutes),
        status_totals: status_totals(&rows),
        rows,
    })
}

/// Adds up a table of invoices and the tracked minutes of the same period.
pub fn summarize(rows: &[ReportRow], minutes: i64) -> ReportSummary {
    let mut summary = ReportSummary {
        invoices: rows.len() as i64,
        minutes,
        ..ReportSummary::default()
    };

    for row in rows {
        summary.net = summary.net + row.net;
        summary.tax = summary.tax + row.tax;
        summary.gross = summary.gross + row.gross;
        match row.status {
            InvoiceStatus::Paid => summary.paid = summary.paid + row.gross,
            InvoiceStatus::Sent | InvoiceStatus::Overdue => summary.open = summary.open + row.gross,
            InvoiceStatus::Draft | InvoiceStatus::Cancelled => {}
        }
    }

    summary
}

/// Gross total per invoice state, in [`InvoiceStatus::ALL`] order.
pub fn status_totals(rows: &[ReportRow]) -> [Money; 5] {
    let mut totals = [Money::ZERO; 5];
    for row in rows {
        totals[status_index(row.status)] = totals[status_index(row.status)] + row.gross;
    }
    totals
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;

    const NOW: i64 = 1_760_000_000_000;
    const DAY: i64 = 86_400_000;

    fn row(status: InvoiceStatus, cents: i64) -> ReportRow {
        ReportRow {
            number: "RE-1".to_string(),
            contact: "Muster GmbH".to_string(),
            status,
            issued_at: NOW,
            net: Money::from_cents(cents),
            tax: Money::ZERO,
            gross: Money::from_cents(cents),
        }
    }

    #[test]
    fn summarize_splits_paid_open_and_ignored_states() {
        let rows = vec![
            row(InvoiceStatus::Paid, 100_000),
            row(InvoiceStatus::Sent, 60_000),
            row(InvoiceStatus::Overdue, 10_000),
            row(InvoiceStatus::Draft, 30_000),
            row(InvoiceStatus::Cancelled, 5_000),
        ];

        let summary = summarize(&rows, 45);
        assert_eq!(summary.invoices, 5);
        assert_eq!(summary.gross, Money::from_cents(205_000));
        assert_eq!(summary.paid, Money::from_cents(100_000));
        assert_eq!(summary.open, Money::from_cents(70_000));
        assert_eq!(summary.minutes, 45);

        let totals = status_totals(&rows);
        assert_eq!(totals[0], Money::from_cents(30_000));
        assert_eq!(totals[2], Money::from_cents(100_000));
        assert_eq!(totals[3], Money::from_cents(10_000));
    }

    #[test]
    fn an_empty_period_reports_zero() {
        let store = Store::open_in_memory().expect("store");
        let report = store.report(NOW, NOW + DAY).expect("report");
        assert!(report.rows.is_empty());
        assert_eq!(report.summary, ReportSummary::default());
        assert_eq!(report.status_totals, [Money::ZERO; 5]);
    }

    #[test]
    fn exports_the_report_as_csv_and_pdf() {
        let rows = vec![row(InvoiceStatus::Paid, 100_000)];
        let report = Report {
            from: NOW,
            to: NOW + DAY,
            summary: summarize(&rows, 90),
            status_totals: status_totals(&rows),
            rows,
        };

        let csv = report.to_csv();
        assert!(csv.starts_with("number;contact;status;issued_at;net;tax;gross;minutes\n"));
        assert!(csv.contains("RE-1;Muster GmbH;paid;"));
        assert!(csv.contains("1000.00"));
        assert!(csv.contains("summary;;;;"));
        assert!(csv.contains("90"));

        let pdf = report.to_pdf("Report");
        assert!(pdf.starts_with(b"%PDF"), "the export must be a PDF file");
    }

    #[test]
    fn status_index_covers_every_state() {
        let mut seen = [false; 5];
        for status in STATUS_ORDER {
            seen[status_index(status)] = true;
        }
        assert!(seen.iter().all(|flag| *flag));
    }

    fn booking(store: &Store, year: i64, month: u32, day: u32, kind: JournalKind, cents: i64) {
        use crate::domain::accounting::{BookingChannel, JournalEntry};
        let booked_at = crate::date::start_of_month_ms(year, month) + (day as i64 - 1) * DAY;
        let mut entry = JournalEntry::new(booked_at);
        entry.description = "Buchung".to_string();
        entry.account = "Erlöse".to_string();
        entry.counter_account = "Bank".to_string();
        entry.amount = Money::from_cents(cents);
        entry.tax_rate_bp = 1900;
        entry.kind = kind;
        entry.channel = BookingChannel::Bank;
        store.insert_journal_entry(&entry).expect("booking");
    }

    #[test]
    fn year_flow_builds_twelve_months_with_gaps_and_totals() {
        let store = Store::open_in_memory().expect("store");
        booking(&store, 2026, 1, 10, JournalKind::Income, 100_000);
        booking(&store, 2026, 1, 12, JournalKind::Expense, 40_000);
        booking(&store, 2026, 3, 5, JournalKind::Income, 50_000);
        booking(&store, 2026, 12, 31, JournalKind::Expense, 10_000);

        let flow = store.year_flow(2026).expect("year flow");
        assert_eq!(flow.year, 2026);
        assert_eq!(flow.months.len(), MONTH_COUNT);
        assert_eq!(flow.months[0].month, 1);
        assert_eq!(flow.months[11].month, 12);

        assert_eq!(flow.months[0].income, Some(Money::from_cents(100_000)));
        assert_eq!(flow.months[0].expense, Some(Money::from_cents(40_000)));
        assert_eq!(flow.months[0].balance(), Some(Money::from_cents(60_000)));
        // February has no booking at all: a gap, not a zero.
        assert_eq!(flow.months[1].income, None);
        assert_eq!(flow.months[1].expense, None);
        assert!(!flow.months[1].has_data());
        // March only has income; the expense side is a real zero.
        assert_eq!(flow.months[2].income, Some(Money::from_cents(50_000)));
        assert_eq!(flow.months[2].expense, Some(Money::ZERO));
        assert!(flow.months[11].has_data());

        assert_eq!(flow.total_income, Money::from_cents(150_000));
        assert_eq!(flow.total_expense, Money::from_cents(50_000));
        assert_eq!(flow.balance(), Money::from_cents(100_000));
        // January has the highest balance (600 vs 500); a month without bookings never wins.
        assert_eq!(flow.best_month(), Some((0, Money::from_cents(60_000))));
        assert!(flow.has_data());
    }

    #[test]
    fn year_flow_keeps_years_apart_and_reports_empty_years() {
        let store = Store::open_in_memory().expect("store");
        booking(&store, 2026, 1, 2, JournalKind::Income, 90_000);
        booking(&store, 2026, 12, 31, JournalKind::Income, 10_000);
        booking(&store, 2025, 12, 31, JournalKind::Income, 77_000);
        booking(&store, 2027, 1, 1, JournalKind::Expense, 33_000);

        let flow_2026 = store.year_flow(2026).expect("flow 2026");
        assert_eq!(flow_2026.total_income, Money::from_cents(100_000));
        assert_eq!(flow_2026.total_expense, Money::ZERO);
        assert_eq!(flow_2026.balance(), Money::from_cents(100_000));
        assert_eq!(flow_2026.months[0].income, Some(Money::from_cents(90_000)));
        assert_eq!(flow_2026.months[11].income, Some(Money::from_cents(10_000)));

        let flow_2025 = store.year_flow(2025).expect("flow 2025");
        assert_eq!(flow_2025.total_income, Money::from_cents(77_000));
        assert_eq!(flow_2025.total_expense, Money::ZERO);
        assert!(flow_2025.months[..11].iter().all(|month| !month.has_data()));
        assert_eq!(
            flow_2025.best_month(),
            Some((11, Money::from_cents(77_000)))
        );

        let empty = store.year_flow(2024).expect("flow 2024");
        assert_eq!(empty.months.len(), MONTH_COUNT);
        assert!(!empty.has_data());
        assert_eq!(empty.total_income, Money::ZERO);
        assert_eq!(empty.total_expense, Money::ZERO);
        assert_eq!(empty.balance(), Money::ZERO);
        assert_eq!(empty.best_month(), None);
        assert!(empty
            .months
            .iter()
            .all(|month| month.income.is_none() && month.expense.is_none()));
    }

    #[test]
    fn year_flow_picks_the_least_negative_month_when_every_month_loses() {
        let store = Store::open_in_memory().expect("store");
        booking(&store, 2026, 2, 3, JournalKind::Expense, 50_000);
        booking(&store, 2026, 4, 3, JournalKind::Expense, 20_000);
        let flow = store.year_flow(2026).expect("flow");
        assert_eq!(flow.balance(), Money::from_cents(-70_000));
        assert_eq!(flow.best_month(), Some((3, Money::from_cents(-20_000))));
    }
}
