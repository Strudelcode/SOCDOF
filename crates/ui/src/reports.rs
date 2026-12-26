//! Reports module screen: revenue, payments and tracked time per period.
//!
//! The screen is a thin view over [`Store::report`]: the core gathers the invoices of the period with
//! their contact names and totals, adds the tracked minutes of the same range and returns a
//! [`socdof_core::store::reports::Report`]. Nothing is recomputed here, so the figures of the report
//! cannot drift from the invoices, the payments or the time entries.
//!
//! The period is a filter over the same report, the per-state totals show where the revenue stands,
//! and the table lists the invoices of the period. Every visible string comes from the catalogue and
//! all painting uses the design tokens.

use egui::{
    Align2, Color32, Context, FontId, Id, Pos2, Rect, RichText, Sense, Shape, Stroke, Vec2,
};
use socdof_core::domain::settings::Language;
use socdof_core::money::Money;
use socdof_core::store::reports::{status_index, MonthlyFlow, Report, YearFlow, STATUS_ORDER};
use socdof_core::store::Store;

use crate::components::{badge, button, button_with_id, card, ButtonVariant, Tone};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::theme::Theme;
use crate::tokens::{with_alpha, FONT_SMALL, FONT_TITLE};

/// Fixed timestamp of the sample report, shared with the other module fixtures.
pub const SAMPLE_NOW_MS: i64 = crate::contacts::SAMPLE_NOW_MS;

/// Milliseconds of one day.
const DAY_MS: i64 = 86_400_000;

/// Supported period lengths in days, in button order.
const PERIOD_DAYS: [i64; 4] = [7, 30, 90, 365];

/// Catalogue keys of the period buttons, in [`PERIOD_DAYS`] order.
const PERIOD_KEYS: [&str; 4] = [
    "reports_period_7",
    "reports_period_30",
    "reports_period_90",
    "reports_period_365",
];

/// Catalogue keys of the five invoice states, in [`STATUS_ORDER`] order.
const STATUS_KEYS: [&str; 5] = [
    "reports_status_draft",
    "reports_status_sent",
    "reports_status_paid",
    "reports_status_overdue",
    "reports_status_cancelled",
];

/// Currency symbol of the report; SOCDOF bills in euro.
pub const CURRENCY: &str = "€";

/// State of the reports screen.
#[derive(Debug, Clone, Default)]
pub struct ReportsState {
    /// Index into [`PERIOD_DAYS`]; the default is the last 30 days.
    pub period: usize,
    /// Report of the selected period.
    pub report: Option<Report>,
    /// Catalogue key of the load error.
    pub error: Option<&'static str>,
    /// Catalogue key of the last export message.
    pub status: Option<&'static str>,
    /// Set when the back button was activated.
    pub back: bool,
    /// Fixed clock for deterministic renders; `None` follows the frame clock.
    pub pinned_now: Option<i64>,
    /// Calendar year of the monthly flow chart; `0` selects the current year on first refresh.
    pub year: i64,
    /// Monthly income/expense series of [`ReportsState::year`].
    pub flow: Option<YearFlow>,
    /// Month selected with click or arrow keys in the flow chart, index `0..12`.
    pub selected_month: Option<usize>,
    loaded: Option<(usize, i64)>,
    loaded_flow: Option<(i64, i64)>,
}

impl ReportsState {
    /// Creates the screen with the 30 day period selected.
    pub fn new() -> Self {
        Self {
            period: 1,
            ..Self::default()
        }
    }

    /// Length of the selected period in days.
    pub fn days(&self) -> i64 {
        PERIOD_DAYS[self.period.min(PERIOD_DAYS.len() - 1)]
    }

    /// Half-open range of the selected period, ending at `now`.
    pub fn span(&self, now: i64) -> (i64, i64) {
        (now - self.days() * DAY_MS, now + 1)
    }

    /// Reloads the report and the monthly flow when the period, the year or the day changed.
    pub fn refresh(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let now = self.pinned_now.unwrap_or(now);
        let day = now.div_euclid(DAY_MS);
        if self.year == 0 {
            self.year = socdof_core::date::civil_from_millis(now).0;
        }
        if self.loaded != Some((self.period, day)) || self.report.is_none() {
            let (from, to) = self.span(now);
            self.report = Some(store.report(from, to)?);
            self.loaded = Some((self.period, day));
        }
        if self.loaded_flow != Some((self.year, day)) || self.flow.is_none() {
            self.flow = Some(store.year_flow(self.year)?);
            self.loaded_flow = Some((self.year, day));
        }
        Ok(())
    }

    /// Selects a year for the flow chart; the next [`ReportsState::refresh`] loads its series.
    pub fn select_year(&mut self, year: i64) {
        let year = year.clamp(1, 9999);
        if self.year != year {
            self.year = year;
            self.selected_month = None;
            self.loaded_flow = None;
        }
    }

    /// Steps the flow chart year by `delta` years.
    pub fn step_year(&mut self, delta: i64) {
        self.select_year(self.year.saturating_add(delta));
    }

    /// Selects another period; the next [`ReportsState::refresh`] reloads the report.
    pub fn select_period(&mut self, period: usize) {
        if period < PERIOD_DAYS.len() {
            self.period = period;
            self.loaded = None;
        }
    }

    /// Reloads the module state before it is shown, as the desktop does when an app is launched.
    pub fn reset_for_open(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        self.period = 1;
        self.back = false;
        self.error = None;
        self.status = None;
        self.year = 0;
        self.flow = None;
        self.selected_month = None;
        self.loaded = None;
        self.loaded_flow = None;
        self.refresh(store, now)
    }
}

/// Formats a timestamp as `dd.mm.yyyy` without depending on the platform locale.
pub fn format_date(millis: i64) -> String {
    let (year, month, day) = civil_from_days(millis.div_euclid(DAY_MS));
    format!("{day:02}.{month:02}.{year}")
}

/// Converts days since the Unix epoch into a Gregorian date (Howard Hinnant's algorithm).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = (z - era * 146_097) as u64;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era as i64 + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_index + 2) / 5 + 1) as u32;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

/// Tracked minutes as decimal hours in the separator of the interface language.
fn format_hours(texts: &UiTexts, minutes: i64) -> String {
    let hours = format!("{:.2}", minutes as f64 / 60.0);
    let hours = if texts.language() == Language::En {
        hours
    } else {
        hours.replace('.', ",")
    };
    format!("{hours} h")
}

fn money(value: Money) -> String {
    value.format_localized(CURRENCY)
}

/// Renders the reports screen into the context.
/// Renders reports in the full application work area.
pub fn reports(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ReportsState,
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
            reports_window(ctx, true, ui, theme, texts, focus, state, store, now);
        });
}
/// Renders reports inside one native desktop child window.
#[allow(clippy::too_many_arguments)]
pub fn reports_window(
    ctx: &Context,
    active: bool,
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ReportsState,
    store: &Store,
    now: i64,
) {
    if active && ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        state.back = true;
    }

    if state.refresh(store, now).is_err() {
        state.error = Some("reports_error_load");
    }

    egui::ScrollArea::vertical().show(ui, |ui| body(ui, theme, texts, focus, state, now));
}

fn body(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ReportsState,
    now: i64,
) {
    #[cfg(not(feature = "dialogs"))]
    let _ = now;
    let subtitle = format!(
        "{} {} {}",
        texts.get("reports_period_label"),
        state.days(),
        texts.get("reports_period_unit")
    );
    crate::chrome::module_header(
        ui,
        theme,
        texts,
        focus,
        crate::chrome::ModuleHeader {
            app: crate::chrome::app_chrome("reports"),
            title: texts.get("reports_title"),
            subtitle: &subtitle,
            status: None,
        },
        &mut state.back,
    );
    ui.add_space(8.0);
    if let Some(key) = state.error {
        badge(ui, theme, texts.get(key), Tone::Danger);
        ui.add_space(6.0);
    }

    let mut chosen = None;
    ui.horizontal_wrapped(|ui| {
        for (index, key) in PERIOD_KEYS.iter().enumerate() {
            let variant = if index == state.period {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            };
            if button(ui, theme, focus, texts.get(key), variant).activated {
                chosen = Some(index);
            }
        }
    });
    if let Some(index) = chosen {
        state.select_period(index);
    }

    if let Some(key) = state.status {
        badge(ui, theme, texts.get(key), Tone::Success);
        ui.add_space(6.0);
    }

    let Some(report) = state.report.clone() else {
        ui.add_space(12.0);
        let mut reload = false;
        card(ui, theme, |ui| {
            if crate::components::empty_state_action(
                ui,
                theme,
                focus,
                texts.get("reports_empty_title"),
                texts.get("reports_empty_hint"),
                texts.get("reports_reload"),
            )
            .activated
            {
                reload = true;
            }
        });
        if reload {
            state.select_period(state.period);
        }
        return;
    };

    let mut export_csv = false;
    let mut export_pdf = false;
    ui.horizontal_wrapped(|ui| {
        if button(
            ui,
            theme,
            focus,
            texts.get("reports_export_csv"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            export_csv = true;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("reports_export_pdf"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            export_pdf = true;
        }
    });

    if export_csv || export_pdf {
        #[cfg(feature = "dialogs")]
        {
            let (extension, filter) = if export_csv {
                ("csv", "CSV")
            } else {
                ("pdf", "PDF")
            };
            let (year, month, day) = socdof_core::date::civil_from_millis(now);
            let filename = format!("bericht_{year:04}-{month:02}-{day:02}.{extension}");
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name(&filename)
                .add_filter(filter, &[extension])
                .save_file()
            {
                let bytes: Vec<u8> = if export_csv {
                    report.to_csv().into_bytes()
                } else {
                    report.to_pdf(texts.get("reports_title"))
                };
                match std::fs::write(path, bytes) {
                    Ok(()) => {
                        state.status = Some("reports_exported");
                        state.error = None;
                    }
                    Err(_) => {
                        state.error = Some("reports_error_save");
                        state.status = None;
                    }
                }
            }
        }
        #[cfg(not(feature = "dialogs"))]
        {
            state.error = Some("reports_error_picker");
        }
    }

    ui.add_space(12.0);
    flow_card(ui, theme, texts, focus, state, now);

    ui.add_space(12.0);
    // Width-aware rows: four fixed columns squeezed the money values into single characters at
    // 432 px, so the shared helper lays them out two per row there.
    let kpis: Vec<(String, String)> = vec![
        (
            texts.get("reports_kpi_invoices").to_string(),
            report.summary.invoices.to_string(),
        ),
        (
            texts.get("reports_kpi_gross").to_string(),
            money(report.summary.gross),
        ),
        (
            texts.get("reports_kpi_paid").to_string(),
            money(report.summary.paid),
        ),
        (
            texts.get("reports_kpi_open").to_string(),
            money(report.summary.open),
        ),
        (
            texts.get("reports_kpi_net").to_string(),
            money(report.summary.net),
        ),
        (
            texts.get("reports_kpi_tax").to_string(),
            money(report.summary.tax),
        ),
        (
            texts.get("reports_kpi_hours").to_string(),
            // The reference prints tracked time with the locale decimal separator; the German,
            // French and Spanish interface writes `0,00 h`, the English one `0.00 h`.
            format_hours(texts, report.summary.minutes),
        ),
    ];
    crate::components::kpi_cards(ui, theme, &kpis);

    ui.add_space(12.0);
    card(ui, theme, |ui| {
        ui.label(
            RichText::new(texts.get("reports_states_title"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.add_space(8.0);
        let gross = report.summary.gross.cents().max(0);
        for (index, status) in STATUS_ORDER.iter().enumerate() {
            let total = report.status_totals[status_index(*status)];
            let ratio = if gross > 0 {
                (total.cents() as f32 / gross as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(texts.get(STATUS_KEYS[index]))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.label(RichText::new(money(total)).size(FONT_SMALL));
            });
            let progress = crate::motion::appear(
                ui.ctx(),
                egui::Id::new(("reports-status-bar", index)),
                crate::motion::CHART_SECONDS,
            );
            crate::components::animated_bar(ui, theme, ratio, progress, 8.0);
            ui.add_space(6.0);
        }
    });

    ui.add_space(12.0);
    card(ui, theme, |ui| {
        ui.label(
            RichText::new(texts.get("reports_table_title"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.add_space(8.0);
        if report.rows.is_empty() {
            ui.label(
                RichText::new(texts.get("reports_no_rows"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            return;
        }
        // Five columns with a status badge do not fit the phone panel: the invoice number and
        // the gross amount lead, the contact, date and status follow on a second line.
        if ui.available_width() < crate::components::FORM_STACK_WIDTH {
            for row in &report.rows {
                ui.label(RichText::new(format!("{} · {}", row.number, money(row.gross))).strong());
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!("{} · {}", row.contact, format_date(row.issued_at)))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                    badge(
                        ui,
                        theme,
                        texts.get(STATUS_KEYS[status_index(row.status)]),
                        match row.status {
                            socdof_core::domain::invoice::InvoiceStatus::Paid => Tone::Success,
                            socdof_core::domain::invoice::InvoiceStatus::Overdue => Tone::Danger,
                            _ => Tone::Accent,
                        },
                    );
                });
                ui.add_space(6.0);
            }
            return;
        }
        // A grid shrinks to its widest cell, which left the table in a narrow column next to the
        // full-width status card. The fixed fractions span the card like the invoice journal.
        let gap = 16.0;
        let widths = crate::components::table_columns(
            ui.available_width(),
            &[0.18, 0.28, 0.16, 0.20, 0.18],
            gap,
        );
        ui.spacing_mut().item_spacing.x = gap;
        ui.horizontal(|ui| {
            for (key, width) in [
                "reports_col_number",
                "reports_col_contact",
                "reports_col_date",
                "reports_col_status",
                "reports_col_gross",
            ]
            .into_iter()
            .zip(widths.iter())
            {
                crate::components::table_cell(ui, *width, |ui| {
                    ui.label(
                        RichText::new(texts.get(key))
                            .size(FONT_SMALL)
                            .strong()
                            .color(theme.palette.text_muted),
                    );
                });
            }
        });
        ui.add_space(4.0);
        for row in &report.rows {
            ui.horizontal(|ui| {
                crate::components::table_cell(ui, widths[0], |ui| {
                    ui.label(&row.number);
                });
                crate::components::table_cell(ui, widths[1], |ui| {
                    ui.label(&row.contact);
                });
                crate::components::table_cell(ui, widths[2], |ui| {
                    ui.label(format_date(row.issued_at));
                });
                crate::components::table_cell(ui, widths[3], |ui| {
                    badge(
                        ui,
                        theme,
                        texts.get(STATUS_KEYS[status_index(row.status)]),
                        match row.status {
                            socdof_core::domain::invoice::InvoiceStatus::Paid => Tone::Success,
                            socdof_core::domain::invoice::InvoiceStatus::Overdue => Tone::Danger,
                            _ => Tone::Accent,
                        },
                    );
                });
                crate::components::table_cell(ui, widths[4], |ui| {
                    let text = money(row.gross);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(text);
                    });
                });
            });
        }
    });
}

/// Draws the yearly flow card: year selector, KPI line, chart, legend and month table.
fn flow_card(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ReportsState,
    now: i64,
) {
    let flow = state.flow.clone();
    let year = state.year;
    let mut selected = state.selected_month;
    let mut next_year: Option<i64> = None;

    card(ui, theme, |ui| {
        ui.label(
            RichText::new(texts.get("reports_flow_title"))
                .size(FONT_TITLE)
                .strong(),
        );
        ui.label(
            RichText::new(texts.get("reports_flow_subtitle"))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
        ui.add_space(8.0);

        ui.horizontal_wrapped(|ui| {
            let prev = button_with_id(
                ui,
                theme,
                focus,
                Id::new("reports-year-prev"),
                "‹",
                ButtonVariant::Secondary,
            )
            .on_hover_text(texts.get("reports_year_prev"));
            crate::parity::record("reports", "year-prev", prev.response.rect);
            if prev.activated {
                next_year = Some(year.saturating_sub(1));
            }

            let mut years: Vec<i64> = (year - 2..=year + 1).collect();
            if !years.contains(&year) {
                years.push(year);
                years.sort_unstable();
            }
            let mut picked = year;
            let combo = egui::ComboBox::from_id_source("reports-year-select")
                .selected_text(RichText::new(year.to_string()))
                .show_ui(ui, |ui| {
                    for option in &years {
                        ui.selectable_value(&mut picked, *option, option.to_string());
                    }
                });
            crate::parity::record("reports", "year-select", combo.response.rect);
            if picked != year {
                next_year = Some(picked);
            }

            let next = button_with_id(
                ui,
                theme,
                focus,
                Id::new("reports-year-next"),
                "›",
                ButtonVariant::Secondary,
            )
            .on_hover_text(texts.get("reports_year_next"));
            crate::parity::record("reports", "year-next", next.response.rect);
            if next.activated {
                next_year = Some(year.saturating_add(1));
            }
        });

        let Some(flow) = flow else {
            return;
        };
        if !flow.has_data() {
            ui.add_space(8.0);
            let mut reset_year = false;
            let empty = ui.scope(|ui| {
                if crate::components::empty_state_action(
                    ui,
                    theme,
                    focus,
                    texts.get("reports_flow_empty_title"),
                    texts.get("reports_flow_empty_hint"),
                    texts.get("reports_flow_this_year"),
                )
                .activated
                {
                    reset_year = true;
                }
            });
            crate::parity::record("reports", "flow-empty", empty.response.rect);
            if reset_year {
                let current = socdof_core::date::civil_from_millis(now).0;
                state.select_year(current);
            }
            return;
        }

        ui.add_space(8.0);
        let month_names = texts.month_names();
        let best = flow.best_month().map_or_else(
            || "–".to_string(),
            |(index, _)| month_names[index].to_string(),
        );
        let kpis: Vec<(String, String)> = vec![
            (
                texts.get("reports_kpi_income").to_string(),
                money(flow.total_income),
            ),
            (
                texts.get("reports_kpi_expense").to_string(),
                money(flow.total_expense),
            ),
            (
                texts.get("reports_kpi_balance").to_string(),
                money(flow.balance()),
            ),
            (texts.get("reports_kpi_best_month").to_string(), best),
        ];
        crate::components::kpi_cards(ui, theme, &kpis);
        ui.add_space(8.0);

        flow_legend(ui, theme, texts);
        ui.add_space(4.0);
        flow_chart(ui, theme, texts, &flow, &mut selected);
        ui.add_space(6.0);

        flow_table(ui, theme, texts, &flow);
    });

    state.selected_month = selected;
    if let Some(year) = next_year {
        state.select_year(year);
        // The new year is loaded in the next frame; make sure it is painted without another input.
        ui.ctx().request_repaint();
    }
}

fn optional_money(value: Option<Money>) -> String {
    value.map_or_else(|| "–".to_string(), money)
}

/// Legends sample for the flow chart: solid circle for income, dashed square for expenses.
fn flow_legend(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts) {
    let income = theme.accent.base;
    let expense = theme.palette.warning;
    ui.horizontal_wrapped(|ui| {
        legend_item(ui, texts.get("reports_flow_income"), income, false, true);
        legend_item(ui, texts.get("reports_flow_expense"), expense, true, false);
    });
}

fn legend_item(ui: &mut egui::Ui, label: &str, color: Color32, dashed: bool, circle: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(30.0, 14.0), Sense::hover());
    let painter = ui.painter_at(rect);
    let y = rect.center().y;
    let start = Pos2::new(rect.left() + 2.0, y);
    let end = Pos2::new(rect.right() - 2.0, y);
    let stroke = Stroke::new(2.2_f32, color);
    if dashed {
        dashed_line(&painter, start, end, stroke);
    } else {
        painter.line_segment([start, end], stroke);
    }
    let center = Pos2::new(rect.center().x, y);
    if circle {
        painter.add(Shape::circle_filled(center, 3.4, color));
    } else {
        painter.add(diamond(center, 3.8, color));
    }
    ui.label(RichText::new(label).size(FONT_SMALL));
}

fn dashed_line(painter: &egui::Painter, from: Pos2, to: Pos2, stroke: Stroke) {
    let delta = to - from;
    let length = delta.length();
    if length <= f32::EPSILON {
        return;
    }
    let unit = delta / length;
    let mut offset = 0.0;
    while offset < length {
        let end = (offset + 7.0).min(length);
        painter.line_segment([from + unit * offset, from + unit * end], stroke);
        offset += 12.0;
    }
}

fn diamond(center: Pos2, radius: f32, color: Color32) -> Shape {
    Shape::convex_polygon(
        vec![
            Pos2::new(center.x, center.y - radius),
            Pos2::new(center.x + radius, center.y),
            Pos2::new(center.x, center.y + radius),
            Pos2::new(center.x - radius, center.y),
        ],
        color,
        Stroke::NONE,
    )
}

/// Rounds the axis maximum up to 1, 2, 5 or 10 times a power of ten.
fn nice_ceiling(cents: i64) -> i64 {
    if cents <= 0 {
        return 1;
    }
    let magnitude = 10_i64.pow((cents as f64).log10().floor().max(0.0) as u32);
    let normalized = cents as f64 / magnitude as f64;
    let nice = if normalized <= 1.0 {
        1.0
    } else if normalized <= 2.0 {
        2.0
    } else if normalized <= 5.0 {
        5.0
    } else {
        10.0
    };
    ((nice * magnitude as f64).round() as i64).max(1)
}

/// Runs of consecutive months that have a value, split at gaps so lines never bridge a gap.
fn runs(flow: &YearFlow, pick: impl Fn(&MonthlyFlow) -> Option<Money>) -> Vec<Vec<(usize, i64)>> {
    let mut runs: Vec<Vec<(usize, i64)>> = Vec::new();
    for (index, month) in flow.months.iter().enumerate() {
        if let Some(value) = pick(month) {
            match runs.last_mut() {
                Some(run) if run.last().is_some_and(|(last, _)| *last + 1 == index) => {
                    run.push((index, value.cents()));
                }
                _ => runs.push(vec![(index, value.cents())]),
            }
        }
    }
    runs
}

/// Draws the chart with axes, hover callout, keyboard month selection and reveal animation.
fn flow_chart(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    flow: &YearFlow,
    selected: &mut Option<usize>,
) {
    let width = ui.available_width().max(220.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 236.0), Sense::click());
    crate::parity::record("reports", "flow-chart", rect);

    let plot = Rect::from_min_max(
        Pos2::new(rect.left() + 78.0, rect.top() + 8.0),
        Pos2::new(rect.right() - 10.0, rect.bottom() - 26.0),
    );
    let slot = plot.width() / 12.0;
    let month_at =
        |x: f32| -> usize { (((x - plot.left()) / slot).floor() as i32).clamp(0, 11) as usize };
    let hovered = response
        .hover_pos()
        .filter(|pos| pos.x >= plot.left() && pos.x <= plot.right() && plot.top() <= pos.y + 26.0)
        .map(|pos| month_at(pos.x));
    if response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            if pos.x >= plot.left() && pos.x <= plot.right() && pos.y <= rect.bottom() {
                *selected = Some(month_at(pos.x));
            }
        }
        response.request_focus();
    }
    if response.has_focus() {
        let left = ui.input(|input| input.key_pressed(egui::Key::ArrowLeft));
        let right = ui.input(|input| input.key_pressed(egui::Key::ArrowRight));
        if left || right {
            let current = match *selected {
                Some(index) => index as i32 + i32::from(right) - i32::from(left),
                None => {
                    if right {
                        0
                    } else {
                        11
                    }
                }
            };
            *selected = Some(current.clamp(0, 11) as usize);
        }
    }
    let active = hovered.or(*selected);

    let painter = ui.painter_at(rect);
    let muted = theme.palette.text_muted;
    let line_color = with_alpha(muted, 38);
    let max_cents = flow
        .months
        .iter()
        .flat_map(|month| [month.income, month.expense])
        .flatten()
        .map(|value| value.cents())
        .max()
        .unwrap_or(0)
        .max(1);
    let top_cents = nice_ceiling(max_cents);
    let y_of =
        |cents: i64| -> f32 { plot.bottom() - (cents as f32 / top_cents as f32) * plot.height() };
    let x_of = |index: usize| -> f32 { plot.left() + (index as f32 + 0.5) * slot };

    // Horizontal grid, y labels and zero baseline.
    for step in 0..=4 {
        let cents = top_cents * step / 4;
        let y = y_of(cents);
        painter.line_segment(
            [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
            Stroke::new(1.0_f32, line_color),
        );
        painter.text(
            Pos2::new(plot.left() - 8.0, y),
            Align2::RIGHT_CENTER,
            money(Money::from_cents(cents)),
            FontId::proportional(10.0),
            muted,
        );
    }
    painter.line_segment(
        [
            Pos2::new(plot.left(), plot.top()),
            Pos2::new(plot.left(), plot.bottom()),
        ],
        Stroke::new(1.0_f32, with_alpha(theme.palette.border, 80)),
    );

    // Month names on the x axis.
    let month_names = texts.month_names();
    let full_names = width >= 700.0;
    for (index, name) in month_names.iter().enumerate() {
        let x = x_of(index);
        painter.line_segment(
            [
                Pos2::new(x, plot.bottom()),
                Pos2::new(x, plot.bottom() + 4.0),
            ],
            Stroke::new(1.0_f32, with_alpha(theme.palette.border, 80)),
        );
        let label = if full_names {
            (*name).to_string()
        } else {
            name.chars().take(3).collect()
        };
        painter.text(
            Pos2::new(x, plot.bottom() + 8.0),
            Align2::CENTER_TOP,
            label,
            FontId::proportional(10.0),
            muted,
        );
    }

    let income = theme.accent.base;
    let expense = theme.palette.warning;
    let progress = crate::motion::appear(
        ui.ctx(),
        Id::new(("reports-flow-chart", flow.year)),
        crate::motion::CHART_SECONDS,
    );
    let reveal = Rect::from_min_max(
        plot.left_top(),
        Pos2::new(plot.left() + plot.width() * progress, plot.bottom()),
    );
    let series = painter.with_clip_rect(reveal);

    for (pick, color, dashed) in [
        (
            (|month: &MonthlyFlow| month.income) as fn(&MonthlyFlow) -> Option<Money>,
            income,
            false,
        ),
        (
            (|month: &MonthlyFlow| month.expense) as fn(&MonthlyFlow) -> Option<Money>,
            expense,
            true,
        ),
    ] {
        let area = with_alpha(color, 16);
        let stroke = Stroke::new(2.2_f32, color);
        for run in runs(flow, pick) {
            for pair in run.windows(2) {
                let (first, second) = (pair[0], pair[1]);
                let p0 = Pos2::new(x_of(first.0), y_of(first.1));
                let p1 = Pos2::new(x_of(second.0), y_of(second.1));
                series.add(Shape::convex_polygon(
                    vec![
                        p0,
                        p1,
                        Pos2::new(p1.x, plot.bottom()),
                        Pos2::new(p0.x, plot.bottom()),
                    ],
                    area,
                    Stroke::NONE,
                ));
                if dashed {
                    dashed_line(&series, p0, p1, stroke);
                } else {
                    series.line_segment([p0, p1], stroke);
                }
            }
            for (index, cents) in &run {
                let center = Pos2::new(x_of(*index), y_of(*cents));
                if dashed {
                    series.add(diamond(center, 3.8, color));
                } else {
                    series.add(Shape::circle_filled(center, 3.4, color));
                }
            }
        }
    }

    // Active month: vertical guide, enlarged markers and value callout.
    let mut callout_rect = None;
    if let Some(index) = active {
        let month = &flow.months[index];
        let x = x_of(index);
        painter.line_segment(
            [Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())],
            Stroke::new(1.0_f32, with_alpha(muted, 55)),
        );
        for (value, color, is_expense) in [
            (month.income, income, false),
            (month.expense, expense, true),
        ] {
            if let Some(value) = value {
                let center = Pos2::new(x, y_of(value.cents()));
                if is_expense {
                    painter.add(diamond(center, 4.8, color));
                } else {
                    painter.add(Shape::circle_filled(center, 4.6, color));
                }
            }
        }

        let lines = [
            format!("{} {}", month_names[index], flow.year),
            format!(
                "{}: {}",
                texts.get("reports_flow_income"),
                optional_money(month.income)
            ),
            format!(
                "{}: {}",
                texts.get("reports_flow_expense"),
                optional_money(month.expense)
            ),
        ];
        let box_width = 210.0_f32.min(plot.width() - 4.0);
        let box_height = 60.0_f32;
        let left = if x + 10.0 + box_width <= plot.right() {
            x + 10.0
        } else {
            (x - 10.0 - box_width).max(plot.left() + 2.0)
        };
        let box_rect = Rect::from_min_size(
            Pos2::new(left, plot.top() + 4.0),
            Vec2::new(box_width, box_height),
        );
        painter.rect_filled(box_rect, 4.0, theme.palette.surface);
        painter.rect_stroke(
            box_rect,
            egui::Rounding::same(4.0_f32),
            Stroke::new(1.0_f32, theme.palette.border),
        );
        for (line_index, line) in lines.iter().enumerate() {
            let color = if line_index == 0 {
                theme.palette.text
            } else {
                theme.palette.text_muted
            };
            painter.text(
                Pos2::new(
                    box_rect.left() + 8.0,
                    box_rect.top() + 7.0 + line_index as f32 * 15.0,
                ),
                Align2::LEFT_TOP,
                line,
                FontId::proportional(10.5),
                color,
            );
        }
        callout_rect = Some(box_rect);
    }
    if let Some(callout) = callout_rect {
        crate::parity::record("reports", "flow-callout", callout);
    }

    let readout = match active {
        Some(index) => {
            let month = &flow.months[index];
            format!(
                "{} {} · {} {} · {} {} · {} {}",
                month_names[index],
                flow.year,
                texts.get("reports_flow_income"),
                optional_money(month.income),
                texts.get("reports_flow_expense"),
                optional_money(month.expense),
                texts.get("reports_flow_balance"),
                optional_money(month.balance()),
            )
        }
        None => texts.get("reports_flow_hint").to_string(),
    };
    ui.label(
        RichText::new(readout)
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
    );
}

/// Table with the same twelve values as the chart, including gaps as a dash.
fn flow_table(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, flow: &YearFlow) {
    ui.label(
        RichText::new(texts.get("reports_flow_table_title"))
            .size(FONT_SMALL)
            .strong()
            .color(theme.palette.text_muted),
    );
    ui.add_space(4.0);
    let month_names = texts.month_names();
    let table =
        ui.scope(|ui| {
            egui::Grid::new(("reports-flow-table", flow.year))
                .num_columns(4)
                .striped(true)
                .spacing([14.0, 5.0])
                .show(ui, |ui| {
                    for key in [
                        "reports_col_month",
                        "reports_flow_income",
                        "reports_flow_expense",
                        "reports_flow_balance",
                    ] {
                        ui.label(
                            RichText::new(texts.get(key))
                                .size(FONT_SMALL)
                                .strong()
                                .color(theme.palette.text_muted),
                        );
                    }
                    ui.end_row();
                    for (index, month) in flow.months.iter().enumerate() {
                        ui.label(RichText::new(month_names[index]).size(FONT_SMALL));
                        for value in [month.income, month.expense, month.balance()] {
                            let text = optional_money(value);
                            ui.label(RichText::new(text).size(FONT_SMALL).color(
                                if value.is_some() {
                                    theme.palette.text
                                } else {
                                    theme.palette.text_muted
                                },
                            ));
                        }
                        ui.end_row();
                    }
                });
        });
    crate::parity::record("reports", "flow-table", table.response.rect);
}

/// Seeds nothing: the report reads the invoices and time entries that already exist.
///
/// The gallery seeds invoices through [`crate::invoices::seed_invoices`], so the module shows real
/// data there without a second sample set.
pub fn seed_sample() {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Appearance;
    use socdof_core::domain::settings::Language;

    fn render(state: &mut ReportsState, store: &Store) -> String {
        let ctx = crate::theme::headless_context();
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        let theme = Theme::new(Appearance::Light, "indigo");
        let mut focus = FocusState::default();
        let mut output = None;
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::Vec2::new(900.0, 1400.0),
                )),
                ..Default::default()
            };
            output = Some(ctx.run(input, |ctx| {
                reports(ctx, &theme, &texts, &mut focus, state, store, SAMPLE_NOW_MS);
            }));
        }
        crate::snapshot::signature(&output.expect("reports frame")).join("\n")
    }

    #[test]
    fn formats_dates_without_a_locale() {
        assert_eq!(format_date(0), "01.01.1970");
        assert_eq!(format_date(86_399_999), "01.01.1970");
        assert_eq!(format_date(1_760_000_000_000), "09.10.2025");
    }

    #[test]
    fn switches_periods_and_reloads() {
        let store = Store::open_in_memory().expect("store");
        let mut state = ReportsState::new();
        state.refresh(&store, SAMPLE_NOW_MS).expect("report");
        assert_eq!(state.days(), 30);
        let (from, to) = state.span(SAMPLE_NOW_MS);
        assert_eq!(to - from, 30 * DAY_MS + 1);

        state.select_period(3);
        assert_eq!(state.days(), 365);
        state.refresh(&store, SAMPLE_NOW_MS).expect("report");
        let report = state.report.as_ref().expect("report");
        assert_eq!(report.to - report.from, 365 * DAY_MS + 1);
    }

    #[test]
    fn reports_the_seeded_invoices() {
        let store = Store::open_in_memory().expect("store");
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        crate::invoices::seed_invoices(&store, &texts).expect("seed invoices");

        let mut state = ReportsState::new();
        state.refresh(&store, SAMPLE_NOW_MS).expect("report");
        let report = state.report.as_ref().expect("report");
        assert!(report.summary.invoices > 0);
        assert!(report.summary.gross.cents() > 0);

        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("reports_title")));
        assert!(painted.contains(texts.get("reports_kpi_gross")));
        assert!(painted.contains(texts.get("reports_col_number")));
        // Seeded invoices have no accounting bookings; the flow card shows its empty state.
        assert!(painted.contains(texts.get("reports_flow_empty_title")));
    }

    fn flow_booking(
        store: &Store,
        year: i64,
        month: u32,
        day: u32,
        kind: socdof_core::domain::accounting::JournalKind,
        cents: i64,
    ) {
        use socdof_core::domain::accounting::{BookingChannel, JournalEntry};
        let booked_at =
            socdof_core::date::start_of_month_ms(year, month) + (day as i64 - 1) * DAY_MS;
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
    fn flow_series_has_twelve_months_gaps_kpis_and_best_month() {
        use socdof_core::domain::accounting::JournalKind;
        let store = Store::open_in_memory().expect("store");
        flow_booking(&store, 2026, 1, 10, JournalKind::Income, 100_000);
        flow_booking(&store, 2026, 1, 12, JournalKind::Expense, 40_000);
        flow_booking(&store, 2026, 3, 5, JournalKind::Income, 50_000);
        flow_booking(&store, 2026, 12, 31, JournalKind::Expense, 10_000);

        let mut state = ReportsState::new();
        state.select_year(2026);
        state.refresh(&store, SAMPLE_NOW_MS).expect("report");
        let flow = state.flow.as_ref().expect("flow");
        assert_eq!(flow.year, 2026);
        assert_eq!(flow.months.len(), 12);
        // February is a gap; March has income and a real zero expense.
        assert_eq!(flow.months[1].income, None);
        assert_eq!(flow.months[1].expense, None);
        assert_eq!(flow.months[2].income, Some(Money::from_cents(50_000)));
        assert_eq!(flow.months[2].expense, Some(Money::ZERO));
        assert_eq!(flow.total_income, Money::from_cents(150_000));
        assert_eq!(flow.total_expense, Money::from_cents(50_000));
        assert_eq!(flow.balance(), Money::from_cents(100_000));
        assert_eq!(flow.best_month(), Some((0, Money::from_cents(60_000))));

        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("reports_flow_title")));
        assert!(painted.contains(texts.get("reports_kpi_income")));
        assert!(painted.contains(texts.get("reports_kpi_expense")));
        assert!(painted.contains(texts.get("reports_kpi_balance")));
        assert!(painted.contains(texts.get("reports_kpi_best_month")));
        assert!(painted.contains(texts.get("reports_flow_table_title")));
        assert!(painted.contains("1.500,00 €"));
        assert!(painted.contains("1.000,00 €"));
        assert!(painted.contains("März"));
        assert!(painted.contains("–"));
    }

    #[test]
    fn switches_flow_years_and_reloads_the_series() {
        use socdof_core::domain::accounting::JournalKind;
        let store = Store::open_in_memory().expect("store");
        flow_booking(&store, 2026, 5, 4, JournalKind::Income, 80_000);
        flow_booking(&store, 2025, 11, 4, JournalKind::Income, 20_000);

        let mut state = ReportsState::new();
        state.refresh(&store, SAMPLE_NOW_MS).expect("report");
        assert_eq!(state.year, 2026);
        assert_eq!(
            state.flow.as_ref().expect("flow").total_income,
            Money::from_cents(80_000)
        );

        state.step_year(-1);
        state.refresh(&store, SAMPLE_NOW_MS).expect("report");
        assert_eq!(state.year, 2025);
        assert_eq!(
            state.flow.as_ref().expect("flow").total_income,
            Money::from_cents(20_000)
        );

        state.select_year(2024);
        state.refresh(&store, SAMPLE_NOW_MS).expect("report");
        assert_eq!(state.year, 2024);
        assert!(!state.flow.as_ref().expect("flow").has_data());

        state.step_year(-1);
        state.refresh(&store, SAMPLE_NOW_MS).expect("report");
        assert_eq!(state.year, 2023);
        state.select_year(2026);
        state.refresh(&store, SAMPLE_NOW_MS).expect("report");
        assert_eq!(
            state.flow.as_ref().expect("flow").months[4].income,
            Some(Money::from_cents(80_000))
        );
        state.select_year(2025);
        state.refresh(&store, SAMPLE_NOW_MS).expect("report");
        assert!(state.flow.as_ref().expect("flow").months[10].has_data());
    }

    #[test]
    fn empty_flow_year_shows_a_hint_instead_of_a_chart() {
        use socdof_core::domain::accounting::JournalKind;
        let store = Store::open_in_memory().expect("store");
        flow_booking(&store, 2025, 2, 2, JournalKind::Income, 10_000);
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        let mut state = ReportsState::new();
        state.refresh(&store, SAMPLE_NOW_MS).expect("report");
        assert_eq!(state.year, 2026);

        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("reports_flow_empty_title")));
        assert!(painted.contains(texts.get("reports_flow_empty_hint")));
        assert!(!painted.contains(texts.get("reports_flow_table_title")));
        assert!(!painted.contains(texts.get("reports_kpi_income")));
    }
}
