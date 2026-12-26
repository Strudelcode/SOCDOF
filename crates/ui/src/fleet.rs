//! Native fleet management: vehicles, digital logbook, fuel receipts and analytics.

use egui::{Context, RichText};
use socdof_core::domain::contact::Contact;
use socdof_core::domain::fleet::csv_file_name;
use socdof_core::domain::fleet::{
    csv, metrics, FleetFuel, FleetTrip, FleetVehicle, COST_PER_KM_CENTS,
};
use socdof_core::domain::settings::Language;
use socdof_core::money::Money;
use socdof_core::store::Store;
use uuid::Uuid;

use crate::components::{badge, button_with_id, card, search_field_reserved, ButtonVariant, Tone};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::theme::Theme;
use crate::tokens::FONT_SMALL;

/// Main fleet view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FleetView {
    /// Digital logbook.
    #[default]
    Logbook,
    /// Vehicle register.
    Vehicles,
    /// Fuel and charging receipts.
    Fuel,
    /// Fleet analytics.
    Analytics,
}

/// Persistent state of the fleet app.
#[derive(Debug, Clone)]
pub struct FleetState {
    /// Registered vehicles.
    pub vehicles: Vec<FleetVehicle>,
    /// Logbook entries.
    pub trips: Vec<FleetTrip>,
    /// Fuel and charging receipts.
    pub fuel: Vec<FleetFuel>,
    /// Contacts selectable as billing contact of a vehicle or trip.
    pub contacts: Vec<Contact>,
    /// Selected vehicle for the vehicle register.
    pub selected_vehicle: Option<Uuid>,
    /// Selected tab.
    pub view: FleetView,
    /// Search text.
    pub query: String,
    /// Optional vehicle filter for the logbook and analytics.
    pub selected_vehicle_filter: Option<Uuid>,
    /// Purpose filter (`all`, `business`, `private`, `commute`).
    pub purpose_filter: String,
    /// Inclusive ISO start date filter.
    pub date_from: String,
    /// Inclusive ISO end date filter.
    pub date_to: String,
    /// Vehicle editor.
    pub vehicle_draft: Option<FleetVehicle>,
    /// Whether the vehicle draft is new.
    pub vehicle_is_new: bool,
    /// Trip editor.
    pub trip_draft: Option<FleetTrip>,
    /// Whether the trip draft is new.
    pub trip_is_new: bool,
    /// Fuel editor.
    pub fuel_draft: Option<FleetFuel>,
    /// Whether the fuel draft is new.
    pub fuel_is_new: bool,
    /// Pending delete confirmation (kind, id).
    pub confirm_delete: Option<(&'static str, Uuid)>,
    /// Last error.
    pub error: Option<String>,
    /// Last success message.
    pub status: Option<String>,
    /// Last CSV export handed to the host (name plus bytes), kept so tests and the UI can prove what
    /// left the app.
    pub last_export: Option<FleetExport>,
    /// Return to desktop.
    pub back: bool,
}

/// One logbook export, as handed to the desktop or the browser download.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FleetExport {
    /// Suggested file name including the `.csv` suffix.
    pub name: String,
    /// GoBD CSV body with the header row and one row per filtered trip.
    pub content: String,
}

impl Default for FleetState {
    fn default() -> Self {
        Self {
            vehicles: Vec::new(),
            trips: Vec::new(),
            fuel: Vec::new(),
            contacts: Vec::new(),
            selected_vehicle: None,
            view: FleetView::Logbook,
            query: String::new(),
            selected_vehicle_filter: None,
            purpose_filter: "all".to_string(),
            date_from: String::new(),
            date_to: String::new(),
            vehicle_draft: None,
            vehicle_is_new: false,
            trip_draft: None,
            trip_is_new: false,
            fuel_draft: None,
            fuel_is_new: false,
            confirm_delete: None,
            error: None,
            status: None,
            last_export: None,
            back: false,
        }
    }
}

impl FleetState {
    /// Creates an empty fleet state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reloads all fleet records from the persistent store.
    pub fn refresh(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        self.vehicles = store.fleet_vehicles()?;
        self.trips = store.fleet_trips()?;
        self.fuel = store.fleet_fuel()?;
        self.contacts = store.list_contacts()?;
        if self
            .selected_vehicle
            .is_some_and(|id| !self.vehicles.iter().any(|vehicle| vehicle.id == id))
        {
            self.selected_vehicle = None;
        }
        if self
            .selected_vehicle_filter
            .is_some_and(|id| !self.vehicles.iter().any(|vehicle| vehicle.id == id))
        {
            self.selected_vehicle_filter = None;
        }
        Ok(())
    }

    /// Resets transient state when the app is opened.
    pub fn reset_for_open(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        self.view = FleetView::Logbook;
        self.query.clear();
        self.selected_vehicle_filter = None;
        self.purpose_filter = "all".to_string();
        self.date_from.clear();
        self.date_to.clear();
        self.vehicle_draft = None;
        self.trip_draft = None;
        self.fuel_draft = None;
        self.confirm_delete = None;
        self.error = None;
        self.status = None;
        self.back = false;
        self.refresh(store)
    }

    /// Starts a vehicle form.
    pub fn start_vehicle(&mut self, now: i64) {
        self.vehicle_draft = Some(FleetVehicle {
            id: Uuid::new_v4(),
            license_plate: String::new(),
            make: String::new(),
            model: String::new(),
            vehicle_type: "car".to_string(),
            fuel_type: "diesel".to_string(),
            vin: String::new(),
            current_odometer: 0,
            assigned_driver: String::new(),
            contact_id: None,
            year: Some(socdof_core::date::civil_from_millis(now).0),
            next_inspection_due: String::new(),
            notes: String::new(),
            status: "active".to_string(),
            created_at: now,
        });
        self.vehicle_is_new = true;
        self.error = None;
    }

    /// Saves a validated vehicle.
    pub fn save_vehicle(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        let Some(mut vehicle) = self.vehicle_draft.clone() else {
            return Ok(());
        };
        vehicle.normalize();
        vehicle
            .validate()
            .map_err(socdof_core::CoreError::Validation)?;
        if self.vehicle_is_new {
            store.insert_fleet_vehicle(&vehicle)?;
        } else {
            store.update_fleet_vehicle(&vehicle)?;
        }
        self.selected_vehicle = Some(vehicle.id);
        self.vehicle_draft = None;
        self.status = Some("fleet_vehicle_saved".to_string());
        self.refresh(store)
    }

    /// Deletes a vehicle. Historical trips and fuel receipts are intentionally retained by core.
    pub fn delete_vehicle(&mut self, store: &Store, id: Uuid) -> socdof_core::CoreResult<()> {
        store.delete_fleet_vehicle(id)?;
        self.confirm_delete = None;
        self.status = Some("fleet_vehicle_deleted".to_string());
        self.refresh(store)
    }

    /// Starts a trip form for the selected or first registered vehicle.
    pub fn start_trip(&mut self, now: i64) {
        let Some(vehicle) = self
            .vehicles
            .iter()
            .find(|vehicle| Some(vehicle.id) == self.selected_vehicle_filter)
            .or_else(|| {
                self.vehicles
                    .iter()
                    .find(|vehicle| Some(vehicle.id) == self.selected_vehicle)
            })
            .or_else(|| self.vehicles.first())
        else {
            self.error = Some("fleet_vehicle_required".to_string());
            return;
        };
        self.trip_draft = Some(FleetTrip {
            id: Uuid::new_v4(),
            vehicle_id: vehicle.id,
            vehicle_plate: vehicle.license_plate.clone(),
            driver: vehicle.assigned_driver.clone(),
            date: socdof_core::domain::project::iso_date(now),
            start_time: "08:30".to_string(),
            end_time: "09:45".to_string(),
            start_location: "Betriebsstätte".to_string(),
            end_location: String::new(),
            purpose: "business".to_string(),
            reason: String::new(),
            customer_name: String::new(),
            contact_id: None,
            start_km: vehicle.current_odometer,
            end_km: vehicle.current_odometer + 25,
            distance_km: 25,
            notes: String::new(),
            created_at: now,
        });
        self.trip_is_new = true;
        self.error = None;
    }

    /// Opens a trip for editing.
    pub fn edit_trip(&mut self, id: Uuid) {
        self.trip_draft = self.trips.iter().find(|trip| trip.id == id).cloned();
        self.trip_is_new = false;
        self.error = None;
    }

    /// Saves a trip and lets the store update the vehicle odometer on insert.
    pub fn save_trip(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        let Some(mut trip) = self.trip_draft.clone() else {
            return Ok(());
        };
        let vehicle = store
            .fleet_vehicle(trip.vehicle_id)?
            .ok_or_else(|| socdof_core::CoreError::NotFound(trip.vehicle_id.to_string()))?;
        trip.vehicle_plate = vehicle.license_plate.clone();
        trip.driver = trip.driver.trim().to_string();
        if trip.driver.is_empty() {
            trip.driver = "Fahrer".to_string();
        }
        trip.date = trip.date.trim().to_string();
        trip.start_time = trip.start_time.trim().to_string();
        trip.end_time = trip.end_time.trim().to_string();
        trip.start_location = trip.start_location.trim().to_string();
        trip.end_location = trip.end_location.trim().to_string();
        trip.reason = trip.reason.trim().to_string();
        trip.customer_name = trip.customer_name.trim().to_string();
        trip.notes = trip.notes.trim().to_string();
        trip.distance_km = FleetTrip::distance(trip.start_km, trip.end_km);
        trip.validate()
            .map_err(socdof_core::CoreError::Validation)?;
        if self.trip_is_new {
            store.insert_fleet_trip(&trip)?;
        } else {
            store.update_fleet_trip(&trip)?;
        }
        self.trip_draft = None;
        self.status = Some("fleet_trip_saved".to_string());
        self.refresh(store)
    }

    /// Deletes a logbook entry.
    pub fn delete_trip(&mut self, store: &Store, id: Uuid) -> socdof_core::CoreResult<()> {
        store.delete_fleet_trip(id)?;
        self.confirm_delete = None;
        self.status = Some("fleet_trip_deleted".to_string());
        self.refresh(store)
    }

    /// Starts a fuel or charging receipt.
    pub fn start_fuel(&mut self, now: i64) {
        let Some(vehicle) = self
            .vehicles
            .iter()
            .find(|vehicle| Some(vehicle.id) == self.selected_vehicle_filter)
            .or_else(|| {
                self.vehicles
                    .iter()
                    .find(|vehicle| Some(vehicle.id) == self.selected_vehicle)
            })
            .or_else(|| self.vehicles.first())
        else {
            self.error = Some("fleet_vehicle_required".to_string());
            return;
        };
        self.fuel_draft = Some(FleetFuel {
            id: Uuid::new_v4(),
            vehicle_id: vehicle.id,
            vehicle_plate: vehicle.license_plate.clone(),
            date: socdof_core::domain::project::iso_date(now),
            odometer: vehicle.current_odometer,
            units_milli: 0,
            total_cost_cents: 0,
            price_per_unit_milli: 0,
            fuel_station: String::new(),
            notes: String::new(),
            created_at: now,
        });
        self.fuel_is_new = true;
        self.error = None;
    }

    /// Opens a receipt for editing.
    pub fn edit_fuel(&mut self, id: Uuid) {
        self.fuel_draft = self.fuel.iter().find(|entry| entry.id == id).cloned();
        self.fuel_is_new = false;
        self.error = None;
    }

    /// Saves a validated fuel or charging receipt.
    pub fn save_fuel(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        let Some(mut entry) = self.fuel_draft.clone() else {
            return Ok(());
        };
        let vehicle = store
            .fleet_vehicle(entry.vehicle_id)?
            .ok_or_else(|| socdof_core::CoreError::NotFound(entry.vehicle_id.to_string()))?;
        entry.vehicle_plate = vehicle.license_plate;
        entry.date = entry.date.trim().to_string();
        entry.fuel_station = entry.fuel_station.trim().to_string();
        entry.notes = entry.notes.trim().to_string();
        entry.price_per_unit_milli =
            FleetFuel::price_per_unit(entry.total_cost_cents, entry.units_milli);
        entry
            .validate()
            .map_err(socdof_core::CoreError::Validation)?;
        if self.fuel_is_new {
            store.insert_fleet_fuel(&entry)?;
        } else {
            store.update_fleet_fuel(&entry)?;
        }
        self.fuel_draft = None;
        self.status = Some("fleet_fuel_saved".to_string());
        self.refresh(store)
    }

    /// Deletes a fuel receipt.
    pub fn delete_fuel(&mut self, store: &Store, id: Uuid) -> socdof_core::CoreResult<()> {
        store.delete_fleet_fuel(id)?;
        self.confirm_delete = None;
        self.status = Some("fleet_fuel_deleted".to_string());
        self.refresh(store)
    }

    /// Returns the trips matching the current logbook filters.
    pub fn filtered_trips(&self) -> Vec<FleetTrip> {
        let query = self.query.trim().to_lowercase();
        self.trips
            .iter()
            .filter(|trip| {
                self.selected_vehicle_filter
                    .map_or(true, |id| trip.vehicle_id == id)
                    && (self.purpose_filter == "all" || trip.purpose == self.purpose_filter)
                    && (self.date_from.is_empty() || trip.date.as_str() >= self.date_from.as_str())
                    && (self.date_to.is_empty() || trip.date.as_str() <= self.date_to.as_str())
                    && (query.is_empty()
                        || trip.vehicle_plate.to_lowercase().contains(&query)
                        || trip.driver.to_lowercase().contains(&query)
                        || trip.start_location.to_lowercase().contains(&query)
                        || trip.end_location.to_lowercase().contains(&query)
                        || trip.reason.to_lowercase().contains(&query)
                        || trip.customer_name.to_lowercase().contains(&query))
            })
            .cloned()
            .collect()
    }

    /// Builds the GoBD CSV of the currently filtered logbook: file name and body.
    pub fn csv_export(&self, company: &str, now: i64) -> FleetExport {
        FleetExport {
            name: csv_file_name(company, now),
            content: csv(&self.filtered_trips()),
        }
    }
}

fn money(cents: i64, currency: &str) -> String {
    Money::from_cents(cents).format_localized(currency)
}
/// Formats a whole number with the thousands separator of the interface language.
fn grouped(language: Language, value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let separator = if language == Language::En { ',' } else { '.' };
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(separator);
        }
        out.push(digit);
    }
    if value < 0 {
        format!("-{out}")
    } else {
        out
    }
}
fn km(texts: &UiTexts, value: i64) -> String {
    format!("{} km", grouped(texts.language(), value))
}

/// Formats a quantity in thousandths with one decimal and the language's separator.
fn units(texts: &UiTexts, milli: i64) -> String {
    let whole = milli / 1000;
    let tenths = (milli % 1000).abs() / 100;
    let separator = if texts.language() == Language::En {
        '.'
    } else {
        ','
    };
    format!("{}{separator}{tenths}", grouped(texts.language(), whole))
}
fn contact_label(contact: &Contact) -> String {
    contact
        .name
        .clone()
        .or_else(|| contact.company_name.clone())
        .or_else(|| contact.email.clone())
        .or_else(|| contact.phone.clone())
        .unwrap_or_default()
}
fn hours_time(value: &str) -> &str {
    value
}

/// Stable id of one control, so pointer tests can address the same widget.
fn control_id(_ui: &egui::Ui, name: &str) -> egui::Id {
    egui::Id::new(("fleet-control", name))
}

/// Draws a small text action (link-like) that reports its click, under a caller-chosen id.
fn text_action(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    id: egui::Id,
    label: &str,
    tone: Tone,
) -> bool {
    let color = tone.color(theme);
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        egui::FontId::proportional(FONT_SMALL),
        color,
    );
    let (rect, _) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
    let focused = focus.register(id);
    let response = ui.interact(rect, id, egui::Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let activated = response.clicked() || focus.activate(id);
    let t = crate::motion::hover_t(ui.ctx(), id, response.hovered() || focused);
    if t > 0.0 {
        let hit = rect.expand(3.0);
        ui.painter().rect_filled(
            hit,
            egui::Rounding::same(crate::tokens::RADIUS_CONTROL),
            crate::motion::mix(egui::Color32::TRANSPARENT, theme.accent.light, t),
        );
    }
    ui.painter().galley(rect.min, galley, color);
    if focused {
        focus.ring(ui, theme, rect.expand(3.0));
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, label));
    let _ = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    activated
}

/// Narrows a dialog to the panel so it cannot paint past the edge on a phone.
fn prepare_dialog(ui: &mut egui::Ui, dialog_width: f32) {
    ui.set_max_width(dialog_width);
    ui.spacing_mut().text_edit_width = (dialog_width - 150.0).max(80.0);
}

/// Draws one fleet form or confirmation above the desktop window layer.
///
/// The desktop paints module windows in the foreground order, so an `egui::Window` in the middle
/// layer ended up behind the fleet window. A foreground area with the shared card frame keeps the
/// dialog visible, centered inside the module window and readable in both themes.
fn fleet_dialog(
    ctx: &Context,
    theme: &Theme,
    title: &str,
    id: &str,
    width: f32,
    pos: egui::Pos2,
    add: impl FnOnce(&mut egui::Ui),
) {
    egui::Area::new(egui::Id::new(id))
        .order(egui::Order::Foreground)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(theme.palette.surface)
                .stroke(egui::Stroke::new(1.0_f32, theme.palette.border))
                .rounding(egui::Rounding::same(crate::tokens::RADIUS_DIALOG))
                .inner_margin(egui::Margin::same(crate::tokens::CARD_PADDING))
                .show(ui, |ui| {
                    ui.set_width((width - 32.0).max(200.0));
                    ui.label(egui::RichText::new(title).strong());
                    ui.add_space(8.0);
                    add(ui);
                });
        });
}

/// Draws one fleet tab with the shared tab button, under a stable id.
fn fleet_tab(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    selected: bool,
    label: &str,
    name: &str,
) -> bool {
    let variant = if selected {
        crate::components::ButtonVariant::Primary
    } else {
        crate::components::ButtonVariant::Ghost
    };
    crate::components::button_with_id(ui, theme, focus, control_id(ui, name), label, variant)
        .activated
}

/// Paints the dark licence plate chip of the reference cards.
fn plate_chip(ui: &mut egui::Ui, theme: &Theme, plate: &str) {
    let font = egui::FontId::proportional(FONT_SMALL);
    let text = if theme.appearance.is_dark() {
        theme.palette.text
    } else {
        theme.palette.surface
    };
    let galley = ui.painter().layout_no_wrap(plate.to_string(), font, text);
    let size = galley.size() + egui::vec2(16.0, 8.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let fill = if theme.appearance.is_dark() {
        theme.palette.surface_muted
    } else {
        egui::Color32::from_rgb(0x1e, 0x29, 0x3b)
    };
    ui.painter()
        .rect_filled(rect, egui::Rounding::same(8.0), fill);
    ui.painter()
        .galley(rect.min + egui::vec2(8.0, 4.0), galley, text);
}

/// Actions a vehicle card reports back to the screen.
#[derive(Debug, Default, Clone, Copy)]
struct VehicleAction {
    /// Open the editor.
    edit: bool,
    /// Ask for the delete confirmation.
    delete: bool,
    /// Filter the logbook by this vehicle.
    trips: bool,
}

/// Draws one vehicle card the way `FleetModule.tsx` shows a fleet entry.
fn vehicle_card(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    vehicle: &FleetVehicle,
) -> VehicleAction {
    let mut action = VehicleAction::default();
    egui::Frame::none()
        .fill(theme.palette.surface)
        .stroke(egui::Stroke::new(1.0_f32, theme.palette.border))
        .rounding(egui::Rounding::same(12.0))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                plate_chip(ui, theme, &vehicle.license_plate);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    badge(
                        ui,
                        theme,
                        texts.get(vehicle_status_key(&vehicle.status)),
                        task_status_tone(&vehicle.status),
                    );
                });
            });
            ui.add_space(8.0);
            ui.label(
                RichText::new(format!("{} {}", vehicle.make, vehicle.model))
                    .strong()
                    .size(15.0),
            );
            let engine = match vehicle.year {
                Some(year) => format!(
                    "{} {year} · {}",
                    texts.get("fleet_built"),
                    vehicle.fuel_type
                ),
                None => vehicle.fuel_type.clone(),
            };
            ui.label(
                RichText::new(engine)
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
            ui.add_space(8.0);
            let separator = ui.available_width();
            let (line, _) =
                ui.allocate_exact_size(egui::vec2(separator, 1.0), egui::Sense::hover());
            ui.painter().rect_filled(line, 0.0, theme.palette.border);
            ui.add_space(6.0);
            for (label, value, color) in [
                (
                    texts.get("fleet_odometer"),
                    km(texts, vehicle.current_odometer),
                    theme.palette.text,
                ),
                (
                    texts.get("fleet_regular_driver"),
                    vehicle.assigned_driver.clone(),
                    theme.palette.text,
                ),
                (
                    texts.get("fleet_inspection"),
                    if vehicle.next_inspection_due.is_empty() {
                        "—".to_string()
                    } else {
                        vehicle.next_inspection_due.clone()
                    },
                    theme.palette.warning,
                ),
            ] {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(label)
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(value).size(FONT_SMALL).strong().color(color));
                    });
                });
            }
            ui.add_space(8.0);
            let (line, _) =
                ui.allocate_exact_size(egui::vec2(separator, 1.0), egui::Sense::hover());
            ui.painter().rect_filled(line, 0.0, theme.palette.border);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if text_action(
                    ui,
                    theme,
                    focus,
                    control_id(ui, &format!("fleet-show-trips-{}", vehicle.id)),
                    texts.get("fleet_show_trips"),
                    Tone::Success,
                ) {
                    action.trips = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::components::icon_button_with_id(
                        ui,
                        theme,
                        focus,
                        control_id(ui, &format!("fleet-delete-vehicle-{}", vehicle.id)),
                        crate::icons::Icon::Trash,
                        texts.get("fleet_delete"),
                    )
                    .activated
                    {
                        action.delete = true;
                    }
                    if crate::components::icon_button_with_id(
                        ui,
                        theme,
                        focus,
                        control_id(ui, &format!("fleet-edit-vehicle-{}", vehicle.id)),
                        crate::icons::Icon::Edit,
                        texts.get("fleet_edit"),
                    )
                    .activated
                    {
                        action.edit = true;
                    }
                });
            });
        });
    action
}
fn purpose_key(value: &str) -> &'static str {
    match value {
        "private" => "fleet_purpose_private",
        "commute" => "fleet_purpose_commute",
        _ => "fleet_purpose_business",
    }
}
fn vehicle_status_key(value: &str) -> &'static str {
    match value {
        "maintenance" => "fleet_vehicle_maintenance",
        "retired" => "fleet_vehicle_retired",
        _ => "fleet_vehicle_active",
    }
}
fn task_status_tone(value: &str) -> Tone {
    match value {
        "retired" => Tone::Neutral,
        "maintenance" => Tone::Warning,
        _ => Tone::Success,
    }
}
fn messages(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &FleetState) {
    // Same feedback as the other modules: success badge after saving, danger badge on errors.
    if let Some(status) = &state.status {
        badge(ui, theme, texts.get(status), Tone::Success);
    }
    if let Some(error) = &state.error {
        badge(ui, theme, error, Tone::Danger);
    }
}
/// Renders the native fleet register, logbook, fuel ledger and analytics.
/// Renders fleet in the full application work area.
pub fn fleet(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut FleetState,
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
            fleet_window(ctx, true, ui, theme, texts, focus, state, store, now);
        });
}
/// Renders fleet inside one native desktop child window.
#[allow(clippy::too_many_arguments)]
pub fn fleet_window(
    ctx: &Context,
    active: bool,
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut FleetState,
    store: &Store,
    now: i64,
) {
    if active && ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        if state.vehicle_draft.is_some() {
            state.vehicle_draft = None;
            focus.close_overlay();
        } else if state.trip_draft.is_some() {
            state.trip_draft = None;
            focus.close_overlay();
        } else if state.fuel_draft.is_some() {
            state.fuel_draft = None;
            focus.close_overlay();
        } else if state.confirm_delete.is_some() {
            state.confirm_delete = None;
            focus.close_overlay();
        } else {
            state.back = true;
        }
    }
    if let Err(error) = state.refresh(store) {
        state.error = Some(error.to_string());
    }

    let currency = store
        .company_profile()
        .map(|profile| profile.currency)
        .unwrap_or_else(|_| "EUR".to_string());
    let query = state.query.trim().to_lowercase();
    // A dialog wider than the panel painted past its edge on a 360 px phone, so it follows the
    // available width like the reference modal does.
    let dialog_width = (ui.available_width() - 32.0).clamp(260.0, 460.0);
    let dialog_area = ui.max_rect();
    // Centred with an estimated height: anchoring to the screen put the window off-panel once the
    // sweep rendered the same dialog at several widths.
    let dialog_pos = egui::pos2(
        dialog_area.left() + ((dialog_area.width() - dialog_width) * 0.5).max(8.0),
        dialog_area.top() + ((dialog_area.height() - 720.0) * 0.5).max(12.0),
    );
    let mut add_vehicle = false;
    let mut add_trip = false;
    let mut add_fuel = false;
    let mut save_vehicle = false;
    let mut save_trip = false;
    let mut save_fuel = false;
    let mut cancel_form = false;
    let mut export_clicked = false;
    let mut edit_vehicle: Option<Uuid> = None;
    let mut edit_trip: Option<Uuid> = None;
    let mut edit_fuel: Option<Uuid> = None;
    let mut delete_action: Option<(&'static str, Uuid)> = None;
    let mut request_delete: Option<(&'static str, Uuid)> = None;
    let mut show_vehicle_trips: Option<Uuid> = None;
    let mut cancel_delete = false;
    let visible_vehicles: Vec<FleetVehicle> = state
        .vehicles
        .iter()
        .filter(|v| {
            query.is_empty()
                || v.license_plate.to_lowercase().contains(&query)
                || v.make.to_lowercase().contains(&query)
                || v.model.to_lowercase().contains(&query)
                || v.assigned_driver.to_lowercase().contains(&query)
        })
        .cloned()
        .collect();
    let visible_trips = state.filtered_trips();
    let stats = metrics(&visible_trips, &state.fuel, &state.vehicles);
    let visible_fuel: Vec<FleetFuel> = state
        .fuel
        .iter()
        .filter(|entry| {
            query.is_empty()
                || entry.vehicle_plate.to_lowercase().contains(&query)
                || entry.fuel_station.to_lowercase().contains(&query)
        })
        .cloned()
        .collect();

    // The reference puts the tab actions into the header card itself, at the right of the title
    // row, so they move with the tab and never take a row of their own.
    let actions = match state.view {
        FleetView::Vehicles => vec![crate::chrome::HeaderAction {
            id: control_id(ui, "fleet-add-vehicle"),
            key: "vehicle",
            label_key: "fleet_add_vehicle",
            primary: true,
        }],
        FleetView::Fuel => vec![crate::chrome::HeaderAction {
            id: control_id(ui, "fleet-add-fuel"),
            key: "fuel",
            label_key: "fleet_add_fuel",
            primary: true,
        }],
        _ => vec![
            crate::chrome::HeaderAction {
                id: control_id(ui, "fleet-export"),
                key: "export",
                label_key: "fleet_export",
                primary: false,
            },
            crate::chrome::HeaderAction {
                id: control_id(ui, "fleet-add-trip"),
                key: "trip",
                label_key: "fleet_add_trip",
                primary: true,
            },
        ],
    };
    let mut header_action = String::new();
    crate::chrome::module_header_with_actions(
        ui,
        theme,
        texts,
        focus,
        crate::chrome::ModuleHeader {
            app: crate::chrome::app_chrome("fleet"),
            title: texts.get("fleet_title"),
            subtitle: texts.get("fleet_subtitle"),
            // The reference header carries the emerald "GoBD / Finanzamt" chip next to the title.
            status: Some((texts.get("fleet_badge"), Tone::Success)),
        },
        &mut state.back,
        &actions,
        &mut |key| header_action = key.to_string(),
    );
    match header_action.as_str() {
        "vehicle" => add_vehicle = true,
        "fuel" => add_fuel = true,
        "trip" => add_trip = true,
        "export" => export_clicked = true,
        _ => {}
    }
    // The header stays outside the scroll area: the reference toolbar is fixed, and a
    // header that scrolls with the content ends up under the window title bar, out of reach.
    egui::ScrollArea::vertical().show(ui, |ui| {
        // Shared width-aware rows: four cards on wide windows, two at 432 px, so no card is
        // squeezed into the leftover strip.
        // The reference KPI strip shows total distance, business distance with its share, fuel cost
        // and the size of the fleet. The tax allowance moved into the analytics tab.
        let kpis: Vec<(String, String)> = vec![
            (
                texts.get("fleet_kpi_distance").to_string(),
                km(texts, stats.total_km),
            ),
            (
                texts.get("fleet_kpi_business").to_string(),
                // `km` already carries the unit; the extra " km" printed "232 km km (73 %)".
                format!(
                    "{} ({} %)",
                    km(texts, stats.business_km),
                    stats.business_pct
                ),
            ),
            (
                texts.get("fleet_kpi_fuel").to_string(),
                money(stats.fuel_cost_cents, &currency),
            ),
            (
                texts.get("fleet_kpi_fleet").to_string(),
                format!(
                    "{} {}",
                    state.vehicles.len(),
                    texts.get("fleet_tab_vehicles")
                ),
            ),
        ];
        crate::components::kpi_cards(ui, theme, &kpis);
        messages(ui, theme, texts, state);
        // The reference tabs carry their counts: "Fahrtenbuch (6)", "Fahrzeuge (3)", "Tankbelege (3)".
        let tabs = [
            (
                FleetView::Logbook,
                format!(
                    "{} ({})",
                    texts.get("fleet_tab_logbook"),
                    visible_trips.len()
                ),
                "fleet-tab-logbook",
            ),
            (
                FleetView::Vehicles,
                format!(
                    "{} ({})",
                    texts.get("fleet_tab_vehicles"),
                    visible_vehicles.len()
                ),
                "fleet-tab-vehicles",
            ),
            (
                FleetView::Fuel,
                format!("{} ({})", texts.get("fleet_tab_fuel"), visible_fuel.len()),
                "fleet-tab-fuel",
            ),
            (
                FleetView::Analytics,
                texts.get("fleet_tab_analytics").to_string(),
                "fleet-tab-analytics",
            ),
        ];
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (view, label, name) in tabs {
                if fleet_tab(ui, theme, focus, state.view == view, &label, name) {
                    state.view = view;
                }
            }
        });
        // The two filter boxes used to share the tab row; on the phone the second one was pushed
        // to x 480 and grew the panel to 612 px. They get their own wrapping row at every width.
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_source("fleet-filter-vehicle")
                .selected_text(
                    state
                        .selected_vehicle_filter
                        .and_then(|id| {
                            state
                                .vehicles
                                .iter()
                                .find(|vehicle| vehicle.id == id)
                                .map(|vehicle| vehicle.license_plate.clone())
                        })
                        .unwrap_or_else(|| texts.get("fleet_filter_all").to_string()),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut state.selected_vehicle_filter,
                        None,
                        texts.get("fleet_filter_all"),
                    );
                    for vehicle in &state.vehicles {
                        ui.selectable_value(
                            &mut state.selected_vehicle_filter,
                            Some(vehicle.id),
                            &vehicle.license_plate,
                        );
                    }
                });
            egui::ComboBox::from_id_source("fleet-filter-purpose")
                .selected_text(texts.get(match state.purpose_filter.as_str() {
                    "business" => "fleet_purpose_business",
                    "private" => "fleet_purpose_private",
                    "commute" => "fleet_purpose_commute",
                    _ => "fleet_filter_all",
                }))
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut state.purpose_filter,
                        "all".to_string(),
                        texts.get("fleet_filter_all"),
                    );
                    for (value, key) in [
                        ("business", "fleet_purpose_business"),
                        ("private", "fleet_purpose_private"),
                        ("commute", "fleet_purpose_commute"),
                    ] {
                        ui.selectable_value(
                            &mut state.purpose_filter,
                            value.to_string(),
                            texts.get(key),
                        );
                    }
                });
        });

        // The date range and the search field get their own rows: inside the wrapped tab row
        // the trailing "To" field was pushed past the window edge at 432 px.
        ui.horizontal(|ui| {
            ui.label(texts.get("fleet_filter_from"));
            ui.add(
                egui::TextEdit::singleline(&mut state.date_from)
                    .desired_width(92.0)
                    .hint_text("YYYY-MM-DD"),
            );
            ui.label(texts.get("fleet_filter_to"));
            ui.add(
                egui::TextEdit::singleline(&mut state.date_to)
                    .desired_width(92.0)
                    .hint_text("YYYY-MM-DD"),
            );
        });
        // A plain `TextEdit` had no hint and no icon, so the row read as an empty box; the kit's
        // search field carries the magnifier and the placeholder like the reference.
        search_field_reserved(
            ui,
            theme,
            focus,
            &mut state.query,
            texts.get("fleet_search"),
            0.0,
        );

        // The dialogs dim the page behind them, like every other modal of the suite.
        let active_dialog = if state.vehicle_draft.is_some() {
            Some("fleet-vehicle-dialog")
        } else if state.trip_draft.is_some() {
            Some("fleet-trip-dialog")
        } else if state.fuel_draft.is_some() {
            Some("fleet-fuel-dialog")
        } else if state.confirm_delete.is_some() {
            Some("fleet-delete-dialog")
        } else {
            None
        };
        if let Some(key) = active_dialog {
            crate::components::modal_scrim(ui.ctx());
            let overlay_key = egui::Id::new(key);
            if focus.overlay_key() != Some(overlay_key) {
                let return_to = focus
                    .focused()
                    .unwrap_or_else(|| egui::Id::new("fleet-dialog-return"));
                focus.open_overlay_for(overlay_key, return_to);
            }
        }
        let contacts_for_dialog = state.contacts.clone();
        if let Some(vehicle) = state.vehicle_draft.as_mut() {
            focus.collecting(true);
            // The reference edits vehicles in a dialog above the list, not in the page flow.
            fleet_dialog(
                ui.ctx(),
                theme,
                texts.get("fleet_vehicle_form"),
                "fleet-vehicle-dialog",
                dialog_width,
                dialog_pos,
                |ui| {
                    prepare_dialog(ui, dialog_width);
                    egui::Grid::new("fleet-vehicle-form")
                        .num_columns(2)
                        .show(ui, |ui| {
                            ui.label(texts.get("fleet_plate"));
                            ui.text_edit_singleline(&mut vehicle.license_plate);
                            ui.end_row();
                            ui.label(texts.get("fleet_make"));
                            ui.text_edit_singleline(&mut vehicle.make);
                            ui.end_row();
                            ui.label(texts.get("fleet_model"));
                            ui.text_edit_singleline(&mut vehicle.model);
                            ui.end_row();
                            ui.label(texts.get("fleet_type"));
                            egui::ComboBox::from_id_source("fleet-vehicle-type")
                                .selected_text(vehicle.vehicle_type.clone())
                                .show_ui(ui, |ui| {
                                    for value in ["car", "van", "truck", "motorcycle", "electric"] {
                                        ui.selectable_value(
                                            &mut vehicle.vehicle_type,
                                            value.to_string(),
                                            value,
                                        );
                                    }
                                });
                            ui.end_row();
                            ui.label(texts.get("fleet_fuel_type"));
                            egui::ComboBox::from_id_source("fleet-fuel-type")
                                .selected_text(vehicle.fuel_type.clone())
                                .show_ui(ui, |ui| {
                                    for value in ["diesel", "petrol", "electric", "hybrid", "cng"] {
                                        ui.selectable_value(
                                            &mut vehicle.fuel_type,
                                            value.to_string(),
                                            value,
                                        );
                                    }
                                });
                            ui.end_row();
                            ui.label(texts.get("fleet_vin"));
                            ui.text_edit_singleline(&mut vehicle.vin);
                            ui.end_row();
                            ui.label(texts.get("fleet_odometer"));
                            ui.add(
                                egui::DragValue::new(&mut vehicle.current_odometer)
                                    .clamp_range(0..=i64::MAX),
                            );
                            ui.end_row();
                            ui.label(texts.get("fleet_driver"));
                            ui.text_edit_singleline(&mut vehicle.assigned_driver);
                            ui.end_row();
                            ui.label(texts.get("fleet_contact"));
                            let contact_text = vehicle
                                .contact_id
                                .and_then(|id| {
                                    contacts_for_dialog
                                        .iter()
                                        .find(|contact| contact.id == id)
                                        .map(contact_label)
                                })
                                .unwrap_or_else(|| texts.get("fleet_no_contact").to_string());
                            egui::ComboBox::from_id_source("fleet-vehicle-contact")
                                .selected_text(contact_text)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut vehicle.contact_id,
                                        None,
                                        texts.get("fleet_no_contact"),
                                    );
                                    for contact in &contacts_for_dialog {
                                        ui.selectable_value(
                                            &mut vehicle.contact_id,
                                            Some(contact.id),
                                            contact_label(contact),
                                        );
                                    }
                                });
                            ui.end_row();
                            ui.label(texts.get("fleet_year"));
                            let mut year = vehicle.year.unwrap_or(2026);
                            if ui
                                .add(egui::DragValue::new(&mut year).clamp_range(1900..=2100))
                                .changed()
                            {
                                vehicle.year = Some(year);
                            }
                            ui.end_row();
                            ui.label(texts.get("fleet_inspection"));
                            ui.text_edit_singleline(&mut vehicle.next_inspection_due);
                            ui.end_row();
                            ui.label(texts.get("fleet_vehicle_status"));
                            egui::ComboBox::from_id_source("fleet-vehicle-status")
                                .selected_text(texts.get(vehicle_status_key(&vehicle.status)))
                                .show_ui(ui, |ui| {
                                    for (value, key) in [
                                        ("active", "fleet_vehicle_active"),
                                        ("maintenance", "fleet_vehicle_maintenance"),
                                        ("retired", "fleet_vehicle_retired"),
                                    ] {
                                        ui.selectable_value(
                                            &mut vehicle.status,
                                            value.to_string(),
                                            texts.get(key),
                                        );
                                    }
                                });
                            ui.end_row();
                            ui.label(texts.get("fleet_notes"));
                            ui.text_edit_multiline(&mut vehicle.notes);
                            ui.end_row();
                        });
                    ui.horizontal(|ui| {
                        if button_with_id(
                            ui,
                            theme,
                            focus,
                            control_id(ui, "fleet-save-vehicle"),
                            texts.get("fleet_save"),
                            ButtonVariant::Primary,
                        )
                        .activated
                        {
                            save_vehicle = true;
                        }
                        if button_with_id(
                            ui,
                            theme,
                            focus,
                            control_id(ui, "fleet-cancel-vehicle"),
                            texts.get("fleet_cancel"),
                            ButtonVariant::Ghost,
                        )
                        .activated
                        {
                            cancel_form = true;
                        }
                    });
                },
            );
            focus.collecting(false);
        }

        if let Some(trip) = state.trip_draft.as_mut() {
            focus.collecting(true);
            fleet_dialog(
                ui.ctx(),
                theme,
                texts.get("fleet_trip_form"),
                "fleet-trip-dialog",
                dialog_width,
                dialog_pos,
                |ui| {
                    prepare_dialog(ui, dialog_width);
                    egui::Grid::new("fleet-trip-form")
                        .num_columns(2)
                        .show(ui, |ui| {
                            ui.label(texts.get("fleet_vehicle"));
                            egui::ComboBox::from_id_source("fleet-trip-vehicle")
                                .selected_text(
                                    state
                                        .vehicles
                                        .iter()
                                        .find(|v| v.id == trip.vehicle_id)
                                        .map(|v| v.license_plate.clone())
                                        .unwrap_or_default(),
                                )
                                .show_ui(ui, |ui| {
                                    for vehicle in &state.vehicles {
                                        ui.selectable_value(
                                            &mut trip.vehicle_id,
                                            vehicle.id,
                                            vehicle.license_plate.clone(),
                                        );
                                    }
                                });
                            ui.end_row();
                            ui.label(texts.get("fleet_driver"));
                            ui.text_edit_singleline(&mut trip.driver);
                            ui.end_row();
                            ui.label(texts.get("fleet_date"));
                            ui.text_edit_singleline(&mut trip.date);
                            ui.end_row();
                            ui.label(texts.get("fleet_start_time"));
                            ui.text_edit_singleline(&mut trip.start_time);
                            ui.end_row();
                            ui.label(texts.get("fleet_end_time"));
                            ui.text_edit_singleline(&mut trip.end_time);
                            ui.end_row();
                            ui.label(texts.get("fleet_start_location"));
                            ui.text_edit_singleline(&mut trip.start_location);
                            ui.end_row();
                            ui.label(texts.get("fleet_end_location"));
                            ui.text_edit_singleline(&mut trip.end_location);
                            ui.end_row();
                            ui.label(texts.get("fleet_purpose"));
                            egui::ComboBox::from_id_source("fleet-trip-purpose")
                                .selected_text(texts.get(purpose_key(&trip.purpose)))
                                .show_ui(ui, |ui| {
                                    for (value, key) in [
                                        ("business", "fleet_purpose_business"),
                                        ("private", "fleet_purpose_private"),
                                        ("commute", "fleet_purpose_commute"),
                                    ] {
                                        ui.selectable_value(
                                            &mut trip.purpose,
                                            value.to_string(),
                                            texts.get(key),
                                        );
                                    }
                                });
                            ui.end_row();
                            ui.label(texts.get("fleet_reason"));
                            ui.text_edit_singleline(&mut trip.reason);
                            ui.end_row();
                            ui.label(texts.get("fleet_customer"));
                            ui.text_edit_singleline(&mut trip.customer_name);
                            ui.end_row();
                            ui.label(texts.get("fleet_contact"));
                            let contact_text = trip
                                .contact_id
                                .and_then(|id| {
                                    contacts_for_dialog
                                        .iter()
                                        .find(|contact| contact.id == id)
                                        .map(contact_label)
                                })
                                .unwrap_or_else(|| texts.get("fleet_no_contact").to_string());
                            egui::ComboBox::from_id_source("fleet-trip-contact")
                                .selected_text(contact_text)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut trip.contact_id,
                                        None,
                                        texts.get("fleet_no_contact"),
                                    );
                                    for contact in &contacts_for_dialog {
                                        ui.selectable_value(
                                            &mut trip.contact_id,
                                            Some(contact.id),
                                            contact_label(contact),
                                        );
                                    }
                                });
                            ui.end_row();
                            ui.label(texts.get("fleet_start_km"));
                            ui.add(
                                egui::DragValue::new(&mut trip.start_km).clamp_range(0..=i64::MAX),
                            );
                            ui.end_row();
                            ui.label(texts.get("fleet_end_km"));
                            ui.add(
                                egui::DragValue::new(&mut trip.end_km).clamp_range(0..=i64::MAX),
                            );
                            ui.end_row();
                            ui.label(texts.get("fleet_distance"));
                            ui.label(km(texts, FleetTrip::distance(trip.start_km, trip.end_km)));
                            ui.end_row();
                            ui.label(texts.get("fleet_notes"));
                            ui.text_edit_multiline(&mut trip.notes);
                            ui.end_row();
                        });
                    ui.horizontal(|ui| {
                        if button_with_id(
                            ui,
                            theme,
                            focus,
                            control_id(ui, "fleet-save-trip"),
                            texts.get("fleet_save"),
                            ButtonVariant::Primary,
                        )
                        .activated
                        {
                            save_trip = true;
                        }
                        if button_with_id(
                            ui,
                            theme,
                            focus,
                            control_id(ui, "fleet-cancel-trip"),
                            texts.get("fleet_cancel"),
                            ButtonVariant::Ghost,
                        )
                        .activated
                        {
                            cancel_form = true;
                        }
                    });
                },
            );
            focus.collecting(false);
        }

        if let Some(entry) = state.fuel_draft.as_mut() {
            focus.collecting(true);
            fleet_dialog(
                ui.ctx(),
                theme,
                texts.get("fleet_fuel_form"),
                "fleet-fuel-dialog",
                dialog_width,
                dialog_pos,
                |ui| {
                    prepare_dialog(ui, dialog_width);
                    egui::Grid::new("fleet-fuel-form")
                        .num_columns(2)
                        .show(ui, |ui| {
                            ui.label(texts.get("fleet_vehicle"));
                            egui::ComboBox::from_id_source("fleet-fuel-vehicle")
                                .selected_text(
                                    state
                                        .vehicles
                                        .iter()
                                        .find(|v| v.id == entry.vehicle_id)
                                        .map(|v| v.license_plate.clone())
                                        .unwrap_or_default(),
                                )
                                .show_ui(ui, |ui| {
                                    for vehicle in &state.vehicles {
                                        ui.selectable_value(
                                            &mut entry.vehicle_id,
                                            vehicle.id,
                                            vehicle.license_plate.clone(),
                                        );
                                    }
                                });
                            ui.end_row();
                            ui.label(texts.get("fleet_date"));
                            ui.text_edit_singleline(&mut entry.date);
                            ui.end_row();
                            ui.label(texts.get("fleet_odometer"));
                            ui.add(
                                egui::DragValue::new(&mut entry.odometer).clamp_range(0..=i64::MAX),
                            );
                            ui.end_row();
                            ui.label(texts.get("fleet_units"));
                            let mut units = format!("{:.3}", entry.units_milli as f64 / 1000.0);
                            if ui.text_edit_singleline(&mut units).changed() {
                                entry.units_milli = (units
                                    .replace(',', ".")
                                    .parse::<f64>()
                                    .unwrap_or(0.0)
                                    .max(0.0)
                                    * 1000.0)
                                    .round()
                                    as i64;
                            }
                            ui.end_row();
                            ui.label(texts.get("fleet_total_cost"));
                            let mut total = format!("{:.2}", entry.total_cost_cents as f64 / 100.0);
                            if ui.text_edit_singleline(&mut total).changed() {
                                entry.total_cost_cents = (total
                                    .replace(',', ".")
                                    .parse::<f64>()
                                    .unwrap_or(0.0)
                                    .max(0.0)
                                    * 100.0)
                                    .round()
                                    as i64;
                            }
                            ui.end_row();
                            ui.label(texts.get("fleet_price_per_unit"));
                            ui.label(money(entry.price_per_unit_milli * 100 / 1000, &currency));
                            ui.end_row();
                            ui.label(texts.get("fleet_station"));
                            ui.text_edit_singleline(&mut entry.fuel_station);
                            ui.end_row();
                            ui.label(texts.get("fleet_notes"));
                            ui.text_edit_multiline(&mut entry.notes);
                            ui.end_row();
                        });
                    ui.horizontal(|ui| {
                        if button_with_id(
                            ui,
                            theme,
                            focus,
                            control_id(ui, "fleet-save-fuel"),
                            texts.get("fleet_save"),
                            ButtonVariant::Primary,
                        )
                        .activated
                        {
                            save_fuel = true;
                        }
                        if button_with_id(
                            ui,
                            theme,
                            focus,
                            control_id(ui, "fleet-cancel-fuel"),
                            texts.get("fleet_cancel"),
                            ButtonVariant::Ghost,
                        )
                        .activated
                        {
                            cancel_form = true;
                        }
                    });
                },
            );
            focus.collecting(false);
        }

        // The lists stay visible behind the dialog, like the reference modal.
        match state.view {
            FleetView::Vehicles => {
                if visible_vehicles.is_empty() {
                    let filtered = !query.trim().is_empty();
                    let action = if filtered {
                        texts.get("empty_reset_filter")
                    } else {
                        texts.get("fleet_add_vehicle")
                    };
                    if crate::components::empty_state_action(
                        ui,
                        theme,
                        focus,
                        texts.get("fleet_empty_vehicles"),
                        texts.get("fleet_empty_vehicles_hint"),
                        action,
                    )
                    .activated
                    {
                        if filtered {
                            state.query.clear();
                        } else {
                            add_vehicle = true;
                        }
                    }
                } else {
                    // The reference shows the fleet as a card grid: three cards on wide windows,
                    // two at tablet width and one on the phone.
                    let width = ui.available_width();
                    let columns = if width >= 900.0 {
                        3
                    } else if width >= 620.0 {
                        2
                    } else {
                        1
                    };
                    for row in visible_vehicles.chunks(columns) {
                        ui.horizontal_top(|ui| {
                            let gap = ui.spacing().item_spacing.x;
                            let card_width = ((width - gap * (columns as f32 - 1.0))
                                / columns as f32)
                                .max(220.0);
                            for vehicle in row {
                                ui.allocate_ui_with_layout(
                                    egui::vec2(card_width, 0.0),
                                    egui::Layout::top_down(egui::Align::Min),
                                    |ui| {
                                        ui.set_width(card_width);
                                        let action = vehicle_card(ui, theme, texts, focus, vehicle);
                                        if action.edit {
                                            edit_vehicle = Some(vehicle.id);
                                        }
                                        if action.delete {
                                            request_delete = Some(("vehicle", vehicle.id));
                                        }
                                        if action.trips {
                                            show_vehicle_trips = Some(vehicle.id);
                                        }
                                    },
                                );
                            }
                        });
                        ui.add_space(8.0);
                    }
                }
            }
            FleetView::Logbook => {
                if visible_trips.is_empty() {
                    let filtered = !query.trim().is_empty()
                        || state.selected_vehicle_filter.is_some()
                        || state.purpose_filter != "all"
                        || !state.date_from.trim().is_empty()
                        || !state.date_to.trim().is_empty();
                    let action = if filtered {
                        texts.get("empty_reset_filter")
                    } else {
                        texts.get("fleet_add_trip")
                    };
                    if crate::components::empty_state_action(
                        ui,
                        theme,
                        focus,
                        texts.get("fleet_empty_trips"),
                        texts.get("fleet_empty_trips_hint"),
                        action,
                    )
                    .activated
                    {
                        if filtered {
                            state.query.clear();
                            state.selected_vehicle_filter = None;
                            state.purpose_filter = "all".to_string();
                            state.date_from.clear();
                            state.date_to.clear();
                        } else {
                            add_trip = true;
                        }
                    }
                } else {
                    // The reference logbook is a table: date and time, vehicle and driver, route,
                    // reason and customer, purpose, odometer, distance and the row actions.
                    card(ui, theme, |ui| {
                        // Fill the card width but keep the height tight, otherwise the card
                        // stretches over the rest of the window below the last row.
                        egui::ScrollArea::horizontal()
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                egui::Grid::new("fleet-logbook-table")
                                    .num_columns(8)
                                    .striped(true)
                                    .min_col_width(104.0)
                                    .spacing([16.0, 8.0])
                                    .show(ui, |ui| {
                                        for key in [
                                            "fleet_col_date",
                                            "fleet_col_vehicle_driver",
                                            "fleet_col_route",
                                            "fleet_col_reason",
                                            "fleet_col_type",
                                            "fleet_col_km",
                                            "fleet_distance",
                                            "fleet_col_actions",
                                        ] {
                                            ui.label(
                                                RichText::new(texts.get(key))
                                                    .size(FONT_SMALL)
                                                    .strong()
                                                    .color(theme.palette.text_muted),
                                            );
                                        }
                                        ui.end_row();
                                        for trip in &visible_trips {
                                            ui.vertical(|ui| {
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(&trip.date).strong(),
                                                    )
                                                    .wrap(false),
                                                );
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(format!(
                                                            "{} – {}",
                                                            hours_time(&trip.start_time),
                                                            hours_time(&trip.end_time)
                                                        ))
                                                        .size(FONT_SMALL)
                                                        .color(theme.palette.text_muted),
                                                    )
                                                    .wrap(false),
                                                );
                                            });
                                            ui.vertical(|ui| {
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(&trip.vehicle_plate).strong(),
                                                    )
                                                    .wrap(false),
                                                );
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(&trip.driver)
                                                            .size(FONT_SMALL)
                                                            .color(theme.palette.text_muted),
                                                    )
                                                    .wrap(false),
                                                );
                                            });
                                            ui.add(
                                                egui::Label::new(format!(
                                                    "{} → {}",
                                                    trip.start_location, trip.end_location
                                                ))
                                                .wrap(false),
                                            );
                                            ui.vertical(|ui| {
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(&trip.reason).strong(),
                                                    )
                                                    .wrap(false),
                                                );
                                                if !trip.customer_name.is_empty() {
                                                    ui.add(
                                                        egui::Label::new(
                                                            RichText::new(&trip.customer_name)
                                                                .size(FONT_SMALL)
                                                                .color(Tone::Accent.color(theme)),
                                                        )
                                                        .wrap(false),
                                                    );
                                                }
                                            });
                                            badge(
                                                ui,
                                                theme,
                                                texts.get(purpose_key(&trip.purpose)),
                                                // The reference colors the three purposes:
                                                // green for business, indigo private, amber commute.
                                                match trip.purpose.as_str() {
                                                    "business" => Tone::Success,
                                                    "private" => Tone::Accent,
                                                    _ => Tone::Warning,
                                                },
                                            );
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(format!(
                                                        "{} → {}",
                                                        grouped(texts.language(), trip.start_km),
                                                        grouped(texts.language(), trip.end_km)
                                                    ))
                                                    .size(FONT_SMALL)
                                                    .color(theme.palette.text_muted),
                                                )
                                                .wrap(false),
                                            );
                                            ui.vertical(|ui| {
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(format!(
                                                            "+{} km",
                                                            grouped(
                                                                texts.language(),
                                                                trip.distance_km
                                                            )
                                                        ))
                                                        .strong(),
                                                    )
                                                    .wrap(false),
                                                );
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(money(
                                                            trip.allowance_cents(),
                                                            &currency,
                                                        ))
                                                        .size(FONT_SMALL)
                                                        .color(theme.palette.text_muted),
                                                    )
                                                    .wrap(false),
                                                );
                                            });
                                            ui.horizontal(|ui| {
                                                if crate::components::icon_button_with_id(
                                                    ui,
                                                    theme,
                                                    focus,
                                                    control_id(
                                                        ui,
                                                        &format!("fleet-edit-trip-{}", trip.id),
                                                    ),
                                                    crate::icons::Icon::Edit,
                                                    texts.get("fleet_edit"),
                                                )
                                                .activated
                                                {
                                                    edit_trip = Some(trip.id);
                                                }
                                                if crate::components::icon_button_with_id(
                                                    ui,
                                                    theme,
                                                    focus,
                                                    control_id(
                                                        ui,
                                                        &format!("fleet-delete-trip-{}", trip.id),
                                                    ),
                                                    crate::icons::Icon::Trash,
                                                    texts.get("fleet_delete"),
                                                )
                                                .activated
                                                {
                                                    request_delete = Some(("trip", trip.id));
                                                }
                                            });
                                            ui.end_row();
                                        }
                                    });
                            });
                    });
                }
            }
            FleetView::Fuel => {
                for entry in &visible_fuel {
                    card(ui, theme, |ui| {
                        ui.horizontal(|ui| {
                            plate_chip(ui, theme, &entry.vehicle_plate);
                            ui.label(RichText::new(&entry.date).strong());
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(money(entry.total_cost_cents, &currency))
                                            .strong()
                                            .size(15.0),
                                    );
                                },
                            );
                        });
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(&entry.fuel_station)
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                        );
                        ui.horizontal_wrapped(|ui| {
                            ui.label(format!(
                                "{} L  ·  {}",
                                units(texts, entry.units_milli),
                                km(texts, entry.odometer)
                            ));
                            ui.label(
                                RichText::new(format!(
                                    "{}: {}",
                                    texts.get("fleet_price_per_unit"),
                                    // The stored value is milli-euro per unit; a tenth of it is
                                    // the cent amount the money formatter expects.
                                    money(entry.price_per_unit_milli / 10, &currency)
                                ))
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                            );
                        });
                        ui.horizontal(|ui| {
                            if crate::components::icon_button_with_id(
                                ui,
                                theme,
                                focus,
                                control_id(ui, &format!("fleet-edit-fuel-{}", entry.id)),
                                crate::icons::Icon::Edit,
                                texts.get("fleet_edit"),
                            )
                            .activated
                            {
                                edit_fuel = Some(entry.id);
                            }
                            if crate::components::icon_button_with_id(
                                ui,
                                theme,
                                focus,
                                control_id(ui, &format!("fleet-delete-fuel-{}", entry.id)),
                                crate::icons::Icon::Trash,
                                texts.get("fleet_delete"),
                            )
                            .activated
                            {
                                request_delete = Some(("fuel", entry.id));
                            }
                        });
                    });
                }
                if visible_fuel.is_empty() {
                    let filtered = !query.trim().is_empty();
                    let action = if filtered {
                        texts.get("empty_reset_filter")
                    } else {
                        texts.get("fleet_add_fuel")
                    };
                    if crate::components::empty_state_action(
                        ui,
                        theme,
                        focus,
                        texts.get("fleet_empty_fuel"),
                        texts.get("fleet_empty_fuel_hint"),
                        action,
                    )
                    .activated
                    {
                        if filtered {
                            state.query.clear();
                        } else {
                            add_fuel = true;
                        }
                    }
                }
            }
            FleetView::Analytics => {
                ui.heading(texts.get("fleet_tab_analytics"));
                egui::Grid::new("fleet-analytics")
                    .num_columns(2)
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label(texts.get("fleet_kpi_vehicles"));
                        ui.label(stats.active_vehicles.to_string());
                        ui.end_row();
                        ui.label(texts.get("fleet_total_distance"));
                        ui.label(km(texts, stats.total_km));
                        ui.end_row();
                        ui.label(texts.get("fleet_business_km"));
                        ui.label(format!(
                            "{} ({}%)",
                            km(texts, stats.business_km),
                            stats.business_pct
                        ));
                        ui.end_row();
                        ui.label(texts.get("fleet_private_km"));
                        ui.label(format!(
                            "{} ({}%)",
                            km(texts, stats.private_km),
                            stats.private_pct
                        ));
                        ui.end_row();
                        ui.label(texts.get("fleet_commute_km"));
                        ui.label(format!(
                            "{} ({}%)",
                            km(texts, stats.commute_km),
                            stats.commute_pct
                        ));
                        ui.end_row();
                        ui.label(texts.get("fleet_kpi_fuel"));
                        ui.label(money(stats.fuel_cost_cents, &currency));
                        ui.end_row();
                        ui.label(texts.get("fleet_kpi_allowance"));
                        ui.label(money(stats.tax_allowance_cents, &currency));
                        ui.end_row();
                        ui.label(texts.get("fleet_allowance_rate"));
                        ui.label(money(COST_PER_KM_CENTS, &currency));
                        ui.end_row();
                    });
            }
        }

        if let Some((kind, id)) = state.confirm_delete {
            focus.collecting(true);
            fleet_dialog(
                ui.ctx(),
                theme,
                texts.get("fleet_delete"),
                "fleet-delete-dialog",
                dialog_width.min(360.0),
                dialog_pos,
                |ui| {
                    prepare_dialog(ui, dialog_width);
                    ui.label(texts.get("fleet_delete_confirm"));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if button_with_id(
                            ui,
                            theme,
                            focus,
                            control_id(ui, "fleet-delete-yes"),
                            texts.get("fleet_delete_yes"),
                            ButtonVariant::Danger,
                        )
                        .activated
                        {
                            delete_action = Some((kind, id));
                        }
                        if button_with_id(
                            ui,
                            theme,
                            focus,
                            control_id(ui, "fleet-delete-cancel"),
                            texts.get("fleet_cancel"),
                            ButtonVariant::Ghost,
                        )
                        .activated
                        {
                            cancel_delete = true;
                        }
                    });
                },
            );
            focus.collecting(false);
        }
    });

    if let Some(id) = show_vehicle_trips {
        // "Fahrten anzeigen" filters the logbook instead of opening a separate screen.
        state.selected_vehicle_filter = Some(id);
        state.view = FleetView::Logbook;
    }
    if let Some(pending) = request_delete {
        state.confirm_delete = Some(pending);
    }
    if cancel_delete {
        state.confirm_delete = None;
    }
    if add_vehicle {
        state.start_vehicle(now);
    }
    if add_trip {
        state.start_trip(now);
    }
    if add_fuel {
        state.start_fuel(now);
    }
    if cancel_form {
        state.vehicle_draft = None;
        state.trip_draft = None;
        state.fuel_draft = None;
    }
    if save_vehicle {
        if let Err(error) = state.save_vehicle(store) {
            state.error = Some(error.to_string());
        }
    }
    if save_trip {
        if let Err(error) = state.save_trip(store) {
            state.error = Some(error.to_string());
        }
    }
    if save_fuel {
        if let Err(error) = state.save_fuel(store) {
            state.error = Some(error.to_string());
        }
    }
    if let Some(id) = edit_vehicle {
        state.selected_vehicle = Some(id);
        if let Some(vehicle) = state.vehicles.iter().find(|v| v.id == id).cloned() {
            state.vehicle_draft = Some(vehicle);
            state.vehicle_is_new = false;
        }
    }
    if let Some(id) = edit_trip {
        state.edit_trip(id);
    }
    if let Some(id) = edit_fuel {
        state.edit_fuel(id);
    }
    if let Some((kind, id)) = delete_action {
        let result = match kind {
            "vehicle" => state.delete_vehicle(store, id),
            "trip" => state.delete_trip(store, id),
            _ => state.delete_fuel(store, id),
        };
        if let Err(error) = result {
            state.error = Some(error.to_string());
        }
    }
    let dialog_open = state.vehicle_draft.is_some()
        || state.trip_draft.is_some()
        || state.fuel_draft.is_some()
        || state.confirm_delete.is_some();
    if !dialog_open {
        if let Some(key) = focus.overlay_key() {
            if [
                egui::Id::new("fleet-vehicle-dialog"),
                egui::Id::new("fleet-trip-dialog"),
                egui::Id::new("fleet-fuel-dialog"),
                egui::Id::new("fleet-delete-dialog"),
            ]
            .contains(&key)
            {
                focus.close_overlay();
            }
        }
    }
    if export_clicked {
        let company = store
            .company_profile()
            .map(|profile| profile.name)
            .unwrap_or_default();
        let export = state.csv_export(&company, now);
        // The desktop asks for a target path; the browser has no file dialog, so the same bytes go
        // through `file_save` as a `Blob` download. Headless hosts (tests, CLI) keep the export in
        // `last_export` without touching the file system.
        #[cfg(target_arch = "wasm32")]
        let result = crate::file_save::save_document(&export.name, export.content.as_bytes());
        #[cfg(all(not(target_arch = "wasm32"), feature = "dialogs"))]
        let result = match rfd::FileDialog::new()
            .set_file_name(&export.name)
            .save_file()
        {
            Some(path) => {
                crate::file_save::save_document(&path.to_string_lossy(), export.content.as_bytes())
            }
            None => Ok(String::new()),
        };
        #[cfg(all(not(target_arch = "wasm32"), not(feature = "dialogs")))]
        let result: Result<String, String> = Ok(String::new());
        state.last_export = Some(export);
        match result {
            Ok(_) => state.status = Some("fleet_exported".to_string()),
            Err(error) => state.error = Some(error),
        }
    }
}

/// Seeds a small, real fleet for the preview scenes.
///
/// The reference opens with example vehicles, trips and fuel receipts; the shipped app keeps demo
/// records out of the product, so seeding lives here and only runs for the preview scene.
pub fn seed_fleet(store: &Store, texts: &UiTexts) -> socdof_core::CoreResult<()> {
    if !store.fleet_vehicles()?.is_empty() {
        return Ok(());
    }
    let now = socdof_core::now_millis();
    let day = 86_400_000;
    let date = |offset: i64| socdof_core::domain::project::iso_date(now + offset * day);

    let make_vehicle = |plate: &str,
                        make: &str,
                        model: &str,
                        vehicle_type: &str,
                        fuel_type: &str,
                        year: i64,
                        odometer: i64,
                        driver: &str,
                        inspection_in_days: i64,
                        status: &str| FleetVehicle {
        id: Uuid::new_v4(),
        license_plate: plate.to_string(),
        make: make.to_string(),
        model: model.to_string(),
        vehicle_type: vehicle_type.to_string(),
        fuel_type: fuel_type.to_string(),
        vin: String::new(),
        current_odometer: odometer,
        assigned_driver: driver.to_string(),
        contact_id: None,
        year: Some(year),
        next_inspection_due: date(inspection_in_days),
        notes: String::new(),
        status: status.to_string(),
        created_at: now,
    };

    let van = make_vehicle(
        "B-SW 4821",
        "Volkswagen",
        "Transporter 6.1",
        "van",
        "diesel",
        2021,
        84_500,
        "Markus Weber",
        50,
        "active",
    );
    let car = make_vehicle(
        "M-AB 2210",
        "Tesla",
        "Model 3",
        "electric",
        "electric",
        2023,
        21_300,
        "Anna Berger",
        180,
        "active",
    );
    let workshop = make_vehicle(
        "HH-CD 9930",
        "Ford",
        "Transit Custom",
        "van",
        "diesel",
        2018,
        132_700,
        "",
        -5,
        "maintenance",
    );
    for vehicle in [&van, &car, &workshop] {
        store.insert_fleet_vehicle(vehicle)?;
    }

    let make_trip = |vehicle: &FleetVehicle,
                     offset: i64,
                     start_time: &str,
                     end_time: &str,
                     from: &str,
                     to: &str,
                     purpose: &str,
                     reason: &str,
                     customer: &str,
                     start_km: i64,
                     end_km: i64| FleetTrip {
        id: Uuid::new_v4(),
        vehicle_id: vehicle.id,
        vehicle_plate: vehicle.license_plate.clone(),
        driver: if vehicle.assigned_driver.is_empty() {
            "Markus Weber".to_string()
        } else {
            vehicle.assigned_driver.clone()
        },
        date: date(offset),
        start_time: start_time.to_string(),
        end_time: end_time.to_string(),
        start_location: from.to_string(),
        end_location: to.to_string(),
        purpose: purpose.to_string(),
        reason: reason.to_string(),
        customer_name: customer.to_string(),
        contact_id: None,
        start_km,
        end_km,
        distance_km: FleetTrip::distance(start_km, end_km),
        notes: String::new(),
        created_at: now,
    };
    let visit = texts.get("fleet_sample_reason_visit").to_string();
    let supplier = texts.get("fleet_sample_reason_supplier").to_string();
    let commute = texts.get("fleet_sample_reason_commute").to_string();
    let customer = texts.get("fleet_sample_customer").to_string();
    let trips = [
        make_trip(
            &van, -1, "08:15", "09:40", "Berlin", "Potsdam", "business", &visit, &customer, 84_412,
            84_454,
        ),
        make_trip(
            &car, -2, "13:30", "14:05", "Berlin", "Berlin", "private", &visit, "", 21_282, 21_300,
        ),
        make_trip(
            &van, -3, "07:05", "09:50", "Berlin", "Hamburg", "business", &supplier, "", 84_286,
            84_412,
        ),
        make_trip(
            &workshop, -5, "16:20", "16:55", "Berlin", "Berlin", "commute", &commute, "", 132_691,
            132_726,
        ),
        make_trip(
            &van, -7, "09:00", "11:10", "Berlin", "Leipzig", "business", &visit, &customer, 84_222,
            84_286,
        ),
        make_trip(
            &car, -9, "18:10", "18:41", "Berlin", "Berlin", "commute", &commute, "", 21_251, 21_282,
        ),
    ];
    for trip in &trips {
        store.insert_fleet_trip(trip)?;
    }

    let fuel_station = texts.get("fleet_sample_station_fuel").to_string();
    let charge_station = texts.get("fleet_sample_station_charge").to_string();
    let make_fuel = |vehicle: &FleetVehicle,
                     offset: i64,
                     odometer: i64,
                     units_milli: i64,
                     total_cost_cents: i64,
                     station: &str| FleetFuel {
        id: Uuid::new_v4(),
        vehicle_id: vehicle.id,
        vehicle_plate: vehicle.license_plate.clone(),
        date: date(offset),
        odometer,
        units_milli,
        total_cost_cents,
        // Milli-euro per litre or kWh, the unit the price column formats.
        price_per_unit_milli: if units_milli > 0 {
            total_cost_cents * 10_000 / units_milli
        } else {
            0
        },
        fuel_station: station.to_string(),
        notes: String::new(),
        created_at: now,
    };
    for entry in [
        make_fuel(&van, -3, 84_300, 68_400, 11_628, &fuel_station),
        make_fuel(&car, -4, 21_260, 52_000, 2_860, &charge_station),
        make_fuel(&workshop, -8, 132_650, 61_200, 10_404, &fuel_station),
    ] {
        store.insert_fleet_fuel(&entry)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fleet_numbers_follow_the_interface_language() {
        let de = UiTexts::embedded(Language::De).expect("de");
        let en = UiTexts::embedded(Language::En).expect("en");
        assert_eq!(km(&de, 84_500), "84.500 km");
        assert_eq!(km(&en, 84_500), "84,500 km");
        assert_eq!(km(&de, 232), "232 km");
        assert_eq!(units(&de, 68_400), "68,4");
        assert_eq!(units(&en, 68_400), "68.4");
        assert_eq!(grouped(Language::De, 132_726), "132.726");
    }

    #[test]
    fn fleet_vehicle_trip_and_fuel_crud_persist() {
        let store = Store::open_in_memory().expect("store");
        let mut state = FleetState::new();
        state.refresh(&store).expect("refresh");
        state.start_vehicle(1_800_000_000_000);
        let mut vehicle = state.vehicle_draft.clone().expect("vehicle");
        vehicle.license_plate = "M-SO 2026".to_string();
        vehicle.make = "VW".to_string();
        vehicle.model = "ID.4".to_string();
        vehicle.assigned_driver = "Yuri".to_string();
        vehicle.vehicle_type = "electric".to_string();
        vehicle.fuel_type = "electric".to_string();
        vehicle.current_odometer = 12_000;
        state.vehicle_draft = Some(vehicle);
        state.save_vehicle(&store).expect("save vehicle");
        let vehicle_id = state.selected_vehicle.expect("vehicle id");

        state.start_trip(1_800_000_000_001);
        let mut trip = state.trip_draft.clone().expect("trip");
        trip.start_location = "Bozen".to_string();
        trip.end_location = "Meran".to_string();
        trip.end_km = 12_030;
        state.trip_draft = Some(trip);
        state.save_trip(&store).expect("save trip");
        assert_eq!(state.trips[0].distance_km, 30);
        assert_eq!(
            store
                .fleet_vehicle(vehicle_id)
                .expect("vehicle")
                .expect("vehicle")
                .current_odometer,
            12_030
        );

        state.start_fuel(1_800_000_000_002);
        let mut fuel = state.fuel_draft.clone().expect("fuel");
        fuel.units_milli = 40_000;
        fuel.total_cost_cents = 8_000;
        fuel.fuel_station = "Station".to_string();
        state.fuel_draft = Some(fuel);
        state.save_fuel(&store).expect("save fuel");
        assert_eq!(state.fuel[0].price_per_unit_milli, 2_000);

        let trip_id = state.trips[0].id;
        let fuel_id = state.fuel[0].id;
        state.delete_trip(&store, trip_id).expect("delete trip");
        state.delete_fuel(&store, fuel_id).expect("delete fuel");
        state
            .delete_vehicle(&store, vehicle_id)
            .expect("delete vehicle");
        assert!(state.vehicles.is_empty());
        assert!(state.trips.is_empty());
        assert!(state.fuel.is_empty());
    }

    #[test]
    fn logbook_filters_match_vehicle_purpose_date_and_search() {
        let first_vehicle = Uuid::new_v4();
        let second_vehicle = Uuid::new_v4();
        let make_trip = |vehicle_id, date: &str, purpose: &str, reason: &str| FleetTrip {
            id: Uuid::new_v4(),
            vehicle_id,
            vehicle_plate: if vehicle_id == first_vehicle {
                "M-SO 2026".to_string()
            } else {
                "BZ-AB 123".to_string()
            },
            driver: "Yuri".to_string(),
            date: date.to_string(),
            start_time: "08:30".to_string(),
            end_time: "09:30".to_string(),
            start_location: "Bozen".to_string(),
            end_location: "Meran".to_string(),
            purpose: purpose.to_string(),
            reason: reason.to_string(),
            customer_name: "Beispiel GmbH".to_string(),
            contact_id: None,
            start_km: 100,
            end_km: 130,
            distance_km: 30,
            notes: String::new(),
            created_at: 1_800_000_000_000,
        };
        let mut state = FleetState::new();
        state.trips = vec![
            make_trip(first_vehicle, "2026-11-10", "business", "Kundentermin"),
            make_trip(first_vehicle, "2026-11-12", "private", "Privat"),
            make_trip(second_vehicle, "2026-11-12", "business", "Werkstatt"),
        ];

        state.selected_vehicle_filter = Some(first_vehicle);
        state.purpose_filter = "business".to_string();
        state.date_from = "2026-11-10".to_string();
        state.date_to = "2026-11-11".to_string();
        state.query = "kund".to_string();

        let filtered = state.filtered_trips();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].reason, "Kundentermin");

        state.query = "nicht vorhanden".to_string();
        assert!(state.filtered_trips().is_empty());
    }

    #[test]
    fn invalid_fleet_records_do_not_persist() {
        let store = Store::open_in_memory().expect("store");
        let mut state = FleetState::new();
        state.start_vehicle(1_800_000_000_000);
        assert!(state.save_vehicle(&store).is_err());
        assert!(store.fleet_vehicles().expect("vehicles").is_empty());
    }

    /// Drives the fleet screen with synthetic pointer events against a real store.
    struct FleetHarness {
        ctx: egui::Context,
        theme: Theme,
        texts: UiTexts,
        focus: FocusState,
        state: FleetState,
        store: Store,
        now: i64,
        time: f64,
    }

    impl FleetHarness {
        fn new(appearance: crate::theme::Appearance) -> Self {
            let store = Store::open_in_memory().expect("store");
            let texts = UiTexts::embedded(Language::De).expect("de");
            seed_fleet(&store, &texts).expect("seed");
            let mut state = FleetState::new();
            state.refresh(&store).expect("refresh");
            let mut harness = Self {
                ctx: crate::theme::headless_context(),
                theme: Theme::new(appearance, "indigo"),
                texts,
                focus: FocusState::default(),
                state,
                store,
                now: 1_800_000_000_000,
                time: 1.0,
            };
            harness.settle();
            harness
        }

        fn frame(&mut self, events: Vec<egui::Event>) {
            self.time += 1.0 / 60.0;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 860.0),
                )),
                events,
                time: Some(self.time),
                ..Default::default()
            };
            let Self {
                ctx,
                theme,
                texts,
                focus,
                state,
                store,
                now,
                ..
            } = self;
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    fleet_window(ctx, true, ui, theme, texts, focus, state, store, *now);
                });
            });
        }

        fn settle(&mut self) {
            for _ in 0..4 {
                self.frame(Vec::new());
            }
        }

        fn rect(&self, name: &str) -> egui::Rect {
            let id = egui::Id::new(("fleet-control", name));
            self.ctx
                .read_response(id)
                .unwrap_or_else(|| panic!("control {name} was not drawn"))
                .rect
        }

        /// Presses and releases the primary button on the centre of a named control.
        fn click(&mut self, name: &str) {
            let pos = self.rect(name).center();
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.frame(vec![egui::Event::PointerMoved(pos)]);
            self.settle();
            self.frame(vec![egui::Event::PointerMoved(pos), button(true)]);
            self.frame(vec![button(false)]);
            self.settle();
        }

        fn press_escape(&mut self) {
            self.frame(vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }]);
            self.settle();
        }
    }

    #[test]
    fn pointer_flow_switches_tabs_filters_and_edits_record() {
        for appearance in [
            crate::theme::Appearance::Light,
            crate::theme::Appearance::Dark,
        ] {
            let mut harness = FleetHarness::new(appearance);
            let vehicle = harness.store.fleet_vehicles().expect("vehicles")[0].clone();

            // Tab switch: the vehicles register is one click away.
            harness.click("fleet-tab-vehicles");
            assert_eq!(harness.state.view, FleetView::Vehicles);

            // "Fahrten anzeigen" filters the logbook to that vehicle.
            harness.click(&format!("fleet-show-trips-{}", vehicle.id));
            assert_eq!(harness.state.view, FleetView::Logbook);
            assert_eq!(harness.state.selected_vehicle_filter, Some(vehicle.id));
            harness.state.selected_vehicle_filter = None;
            harness.settle();

            // Create a trip through the dialog.
            let before = harness.store.fleet_trips().expect("trips").len();
            harness.click("fleet-add-trip");
            assert!(
                harness.state.trip_draft.is_some(),
                "the add button opens the trip dialog"
            );
            let draft = harness.state.trip_draft.as_mut().expect("draft");
            draft.vehicle_id = vehicle.id;
            draft.start_location = "Bozen".to_string();
            draft.end_location = "Meran".to_string();
            draft.start_km = vehicle.current_odometer;
            draft.end_km = vehicle.current_odometer + 32;
            draft.driver = "Anna Berger".to_string();
            harness.settle();
            harness.click("fleet-save-trip");
            assert!(
                harness.state.trip_draft.is_none(),
                "saving closes the dialog"
            );
            let created = harness
                .store
                .fleet_trips()
                .expect("trips")
                .into_iter()
                .find(|trip| trip.start_location == "Bozen")
                .expect("the new trip is stored");
            assert_eq!(
                harness.store.fleet_trips().expect("trips").len(),
                before + 1
            );
            assert_eq!(created.distance_km, 32);

            // Edit it from its row action.
            harness.click(&format!("fleet-edit-trip-{}", created.id));
            assert!(harness.state.trip_draft.is_some());
            harness
                .state
                .trip_draft
                .as_mut()
                .expect("draft")
                .end_location = "Brixen".to_string();
            harness.settle();
            harness.click("fleet-save-trip");
            let edited = harness
                .store
                .fleet_trips()
                .expect("trips")
                .into_iter()
                .find(|trip| trip.id == created.id)
                .expect("trip still there");
            assert_eq!(edited.end_location, "Brixen");
            assert_eq!(edited.start_location, "Bozen");

            // Delete it through the confirmation dialog.
            harness.click(&format!("fleet-delete-trip-{}", created.id));
            assert_eq!(
                harness.state.confirm_delete,
                Some(("trip", created.id)),
                "the row action asks before deleting"
            );
            harness.click("fleet-delete-yes");
            assert!(harness
                .store
                .fleet_trips()
                .expect("trips")
                .iter()
                .all(|trip| trip.id != created.id));
            assert_eq!(harness.store.fleet_trips().expect("trips").len(), before);

            // The same flow for a fuel receipt.
            harness.click("fleet-tab-fuel");
            assert_eq!(harness.state.view, FleetView::Fuel);
            harness.click("fleet-add-fuel");
            assert!(harness.state.fuel_draft.is_some());
            let fuel_draft = harness.state.fuel_draft.as_mut().expect("draft");
            fuel_draft.vehicle_id = vehicle.id;
            fuel_draft.units_milli = 41_500;
            fuel_draft.total_cost_cents = 7_055;
            fuel_draft.fuel_station = "Bozen Nord".to_string();
            harness.settle();
            harness.click("fleet-save-fuel");
            assert!(harness.state.fuel_draft.is_none());
            let receipt = harness
                .store
                .fleet_fuel()
                .expect("fuel")
                .into_iter()
                .find(|entry| entry.fuel_station == "Bozen Nord")
                .expect("the new receipt is stored");
            harness.click(&format!("fleet-edit-fuel-{}", receipt.id));
            harness
                .state
                .fuel_draft
                .as_mut()
                .expect("draft")
                .fuel_station = "Brixen Süd".to_string();
            harness.settle();
            harness.click("fleet-save-fuel");
            assert_eq!(
                harness
                    .store
                    .fleet_fuel()
                    .expect("fuel")
                    .into_iter()
                    .find(|entry| entry.id == receipt.id)
                    .expect("receipt still there")
                    .fuel_station,
                "Brixen Süd"
            );
            harness.click(&format!("fleet-delete-fuel-{}", receipt.id));
            harness.click("fleet-delete-yes");
            assert!(harness
                .store
                .fleet_fuel()
                .expect("fuel")
                .iter()
                .all(|entry| entry.id != receipt.id));

            // The CSV action in the header exports the filtered logbook for real.
            harness.state.view = FleetView::Logbook;
            harness.state.selected_vehicle_filter = None;
            harness.settle();
            harness.click("fleet-export");
            let export = harness
                .state
                .last_export
                .clone()
                .expect("CSV export happened");
            assert!(
                export.name.ends_with(".csv"),
                "the export carries a CSV name: {}",
                export.name
            );
            let lines: Vec<&str> = export.content.lines().collect();
            assert_eq!(
                lines.len(),
                harness.store.fleet_trips().expect("trips").len() + 1,
                "one header row plus one row per trip"
            );
            // The GoBD export starts with the UTF-8 BOM the reference writes.
            assert!(export.content.starts_with("\u{feff}Datum;Uhrzeit;Fahrzeug"));
            assert!(
                export.content.contains(&vehicle.license_plate),
                "the seeded plate is in the file"
            );

            // Escape closes the dialog first, and leaves the module on the second press.
            harness.click("fleet-add-trip");
            assert!(harness.state.trip_draft.is_some());
            harness.press_escape();
            assert!(harness.state.trip_draft.is_none());
            assert!(!harness.state.back);
            harness.press_escape();
            assert!(harness.state.back);
        }
    }
}
