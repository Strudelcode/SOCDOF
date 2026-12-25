//! Native double-entry stock journal embedded in the Products module.
use egui::{Context, RichText, TextEdit, Ui};
use socdof_core::domain::stock::{StockJournalEntry, StockLocation};
use socdof_core::store::Store;
use uuid::Uuid;

use crate::components::{
    badge, button, card, empty_state, search_field_reserved, ButtonVariant, Tone,
};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::theme::Theme;
use crate::tokens::{FONT_SMALL, FONT_TITLE};

const LOCATIONS: [StockLocation; 5] = [
    StockLocation::Vendors,
    StockLocation::Warehouse,
    StockLocation::Customers,
    StockLocation::InventoryLoss,
    StockLocation::Scrap,
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct StockMoveDraft {
    product_id: Option<Uuid>,
    quantity: String,
    source: StockLocation,
    destination: StockLocation,
    reference: String,
    notes: String,
}

impl Default for StockMoveDraft {
    fn default() -> Self {
        Self {
            product_id: None,
            quantity: "1".to_string(),
            source: StockLocation::Vendors,
            destination: StockLocation::Warehouse,
            reference: String::new(),
            notes: String::new(),
        }
    }
}

/// Search, filters, draft and result state for the stock journal.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StockMovesState {
    /// Current free-text query.
    pub query: String,
    /// Optional location filter applied to both movement endpoints.
    pub location_filter: Option<StockLocation>,
    /// Journal entries matching the current query.
    pub entries: Vec<StockJournalEntry>,
    /// Whether the create-movement dialog is open.
    pub create_open: bool,
    draft: StockMoveDraft,
    loaded_query: String,
    loaded: bool,
    /// Translation key for the most recent validation or persistence error.
    pub error: Option<&'static str>,
    /// Translation key for the most recent successful operation.
    pub status: Option<&'static str>,
}

fn movement_totals(entries: &[&StockJournalEntry]) -> (usize, i64, i64, i64) {
    let mut inbound = 0_i64;
    let mut outbound = 0_i64;
    let mut adjustments = 0_i64;
    for entry in entries {
        match entry.dest_location {
            StockLocation::Warehouse => inbound += entry.quantity,
            StockLocation::Customers => outbound += entry.quantity,
            StockLocation::InventoryLoss | StockLocation::Scrap => {
                adjustments += entry.quantity;
            }
            StockLocation::Vendors => {}
        }
    }
    (entries.len(), inbound, outbound, adjustments)
}

impl StockMovesState {
    /// Drops the cached query result so the next frame reads the journal again.
    pub fn invalidate(&mut self) {
        self.loaded = false;
    }

    fn refresh(&mut self, store: &Store) {
        if self.loaded && self.query == self.loaded_query {
            return;
        }
        match store.search_stock_journal_entries(&self.query) {
            Ok(entries) => {
                self.entries = entries;
                self.loaded_query.clone_from(&self.query);
                self.loaded = true;
                self.error = None;
            }
            Err(_) => self.error = Some("stock_journal_error_load"),
        }
    }

    fn save(&mut self, store: &Store, now: i64) {
        let Some(product_id) = self.draft.product_id else {
            self.error = Some("stock_journal_error_product");
            return;
        };
        let Some(quantity) = self
            .draft
            .quantity
            .trim()
            .parse::<i64>()
            .ok()
            .filter(|n| *n > 0)
        else {
            self.error = Some("stock_journal_error_quantity");
            return;
        };
        if self.draft.reference.trim().is_empty() {
            self.error = Some("stock_journal_error_reference");
            return;
        }
        if self.draft.source == self.draft.destination {
            self.error = Some("stock_journal_error_locations");
            return;
        }
        let entry = StockJournalEntry {
            id: Uuid::new_v4(),
            product_id,
            product_name: None,
            product_sku: None,
            quantity,
            source_location: self.draft.source,
            dest_location: self.draft.destination,
            reference: self.draft.reference.trim().to_string(),
            notes: (!self.draft.notes.trim().is_empty())
                .then(|| self.draft.notes.trim().to_string()),
            created_at: now,
        };
        match store.insert_stock_journal_entry(&entry) {
            Ok(_) => {
                self.status = Some("stock_journal_saved");
                self.error = None;
                self.create_open = false;
                self.draft = StockMoveDraft::default();
                self.loaded = false;
                self.refresh(store);
            }
            Err(socdof_core::error::CoreError::Validation(code))
                if code == "stock_insufficient" =>
            {
                self.error = Some("stock_journal_error_insufficient");
            }
            Err(_) => self.error = Some("stock_journal_error_save"),
        }
    }

    fn visible_entries(&self) -> Vec<&StockJournalEntry> {
        self.entries
            .iter()
            .filter(|entry| {
                self.location_filter.map_or(true, |location| {
                    entry.source_location == location || entry.dest_location == location
                })
            })
            .collect()
    }
}

/// Draws the dedicated `Lager` module screen: title bar, stock journal and window frame.
///
/// Returns true when the user asks to leave the screen (Escape on the journal).
#[allow(clippy::too_many_arguments)]
pub fn stock_moves(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut StockMovesState,
    store: &Store,
    now: i64,
) -> bool {
    let mut back = false;
    egui::CentralPanel::default()
        .frame(
            egui::Frame::none()
                .fill(theme.palette.background)
                .inner_margin(egui::Margin::same(24.0)),
        )
        .show(ctx, |ui| {
            if stock_moves_window(ctx, true, ui, theme, texts, focus, state, store, now, false) {
                back = true;
            }
        });
    back
}

/// Renders the stock journal of the dedicated `Lager` module (`show_back = false`) or the
/// embedded view inside Products (`show_back = true`). Returns true when the user leaves it.
#[allow(clippy::too_many_arguments)]
pub fn stock_moves_window(
    ctx: &Context,
    active: bool,
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut StockMovesState,
    store: &Store,
    now: i64,
    show_back: bool,
) -> bool {
    let mut back = false;
    if active && ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        if state.create_open {
            // Escape closes only the transfer form first and keeps the journal on screen.
            state.create_open = false;
        } else {
            back = true;
        }
    }
    state.refresh(store);
    let narrow = ui.available_width() < crate::components::FORM_STACK_WIDTH;
    if narrow {
        // The back button, the title and both actions shared one row; on the phone the title was
        // pushed out and the two actions overlapped each other, so the header stacks instead.
        ui.horizontal_wrapped(|ui| {
            if show_back
                && button(
                    ui,
                    theme,
                    focus,
                    texts.get("products_back"),
                    ButtonVariant::Ghost,
                )
                .activated
            {
                back = true;
            }
            ui.label(
                RichText::new(texts.get("stock_journal_title"))
                    .size(FONT_TITLE)
                    .strong(),
            );
        });
        ui.horizontal_wrapped(|ui| {
            if button(
                ui,
                theme,
                focus,
                texts.get("stock_journal_new"),
                ButtonVariant::Primary,
            )
            .activated
            {
                state.create_open = true;
                if state.draft.product_id.is_none() {
                    state.draft.product_id = store
                        .list_products()
                        .ok()
                        .and_then(|p| p.first().map(|v| v.id));
                }
            }
            if button(
                ui,
                theme,
                focus,
                texts.get("stock_journal_export"),
                ButtonVariant::Secondary,
            )
            .activated
            {
                export_csv(state, texts, now);
            }
        });
    } else {
        ui.horizontal(|ui| {
            if show_back
                && button(
                    ui,
                    theme,
                    focus,
                    texts.get("products_back"),
                    ButtonVariant::Ghost,
                )
                .activated
            {
                back = true;
            }
            ui.label(
                RichText::new(texts.get("stock_journal_title"))
                    .size(FONT_TITLE)
                    .strong(),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("stock_journal_new"),
                    ButtonVariant::Primary,
                )
                .activated
                {
                    state.create_open = true;
                    if state.draft.product_id.is_none() {
                        state.draft.product_id = store
                            .list_products()
                            .ok()
                            .and_then(|p| p.first().map(|v| v.id));
                    }
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("stock_journal_export"),
                    ButtonVariant::Secondary,
                )
                .activated
                {
                    export_csv(state, texts, now);
                }
            });
        });
    }
    ui.label(
        RichText::new(texts.get("stock_journal_subtitle"))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
    );
    ui.add_space(8.0);
    if let Some(error) = state.error {
        badge(ui, theme, texts.get(error), Tone::Danger);
    }
    if let Some(status) = state.status {
        badge(ui, theme, texts.get(status), Tone::Success);
    }
    ui.horizontal_wrapped(|ui| {
        search_field_reserved(
            ui,
            theme,
            focus,
            &mut state.query,
            texts.get("stock_journal_search"),
            180.0,
        );
        egui::ComboBox::from_id_source("stock-journal-location-filter")
            .selected_text(texts.get(location_filter_key(state.location_filter)))
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut state.location_filter,
                    None,
                    texts.get("stock_journal_location_all"),
                );
                for location in LOCATIONS {
                    ui.selectable_value(
                        &mut state.location_filter,
                        Some(location),
                        texts.get(location_key(location)),
                    );
                }
            });
    });
    state.refresh(store);
    let visible = state.visible_entries();
    let all_entries = store.list_stock_journal_entries().unwrap_or_default();
    let all_refs = all_entries.iter().collect::<Vec<_>>();
    let (total_moves, inbound, outbound, adjustments) = movement_totals(&all_refs);
    ui.add_space(8.0);
    let totals = [
        ("stock_journal_total", total_moves.to_string()),
        ("stock_journal_inbound", inbound.to_string()),
        ("stock_journal_outbound", outbound.to_string()),
        ("stock_journal_adjustment", adjustments.to_string()),
    ];
    // A card in a wrapped row is measured after placement; on the phone the third card therefore
    // started at x 423 and grew past the panel. Narrow screens stack the four totals instead.
    let narrow = ui.available_width() < crate::components::FORM_STACK_WIDTH;
    if narrow {
        for (label, value) in totals {
            card(ui, theme, |ui| {
                ui.label(
                    RichText::new(texts.get(label))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.label(RichText::new(value).size(FONT_TITLE).strong());
            });
            ui.add_space(6.0);
        }
    } else {
        ui.horizontal_wrapped(|ui| {
            for (label, value) in totals {
                card(ui, theme, |ui| {
                    ui.label(
                        RichText::new(texts.get(label))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                    ui.label(RichText::new(value).size(FONT_TITLE).strong());
                });
            }
        });
    }
    ui.add_space(8.0);
    if visible.is_empty() {
        card(ui, theme, |ui| {
            empty_state(
                ui,
                theme,
                texts.get("stock_journal_empty"),
                texts.get("stock_journal_subtitle"),
            )
        });
    } else {
        card(ui, theme, |ui| {
            if ui.available_width() < crate::components::FORM_STACK_WIDTH {
                for entry in visible {
                    ui.label(RichText::new(date_label(entry.created_at)).strong());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(&entry.reference);
                        if let Some(product) = entry.product_name.as_deref() {
                            ui.label(product);
                        }
                        ui.label(format!(
                            "{} → {}",
                            texts.get(location_key(entry.source_location)),
                            texts.get(location_key(entry.dest_location))
                        ));
                        let prefix = if entry.stock_delta() > 0 {
                            "+"
                        } else if entry.stock_delta() < 0 {
                            "−"
                        } else {
                            ""
                        };
                        ui.label(format!("{prefix}{}", entry.quantity));
                    });
                    if let Some(notes) = entry.notes.as_deref() {
                        ui.label(
                            RichText::new(notes)
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                        );
                    }
                    ui.add_space(6.0);
                }
                return;
            }
            egui::ScrollArea::horizontal().show(ui, |ui| {
                egui::Grid::new("stock-journal-table")
                    .num_columns(7)
                    .spacing(egui::vec2(14.0, 8.0))
                    .show(ui, |ui| {
                        for key in [
                            "stock_journal_col_date",
                            "stock_journal_col_reference",
                            "stock_journal_col_product",
                            "stock_journal_col_from",
                            "stock_journal_col_to",
                            "stock_journal_col_quantity",
                            "stock_journal_col_notes",
                        ] {
                            ui.label(
                                RichText::new(texts.get(key))
                                    .size(FONT_SMALL)
                                    .strong()
                                    .color(theme.palette.text_muted),
                            );
                        }
                        ui.end_row();
                        for entry in visible {
                            ui.label(date_label(entry.created_at));
                            ui.label(&entry.reference);
                            ui.label(entry.product_name.as_deref().unwrap_or("—"));
                            ui.label(texts.get(location_key(entry.source_location)));
                            ui.label(texts.get(location_key(entry.dest_location)));
                            let prefix = if entry.stock_delta() > 0 {
                                "+"
                            } else if entry.stock_delta() < 0 {
                                "−"
                            } else {
                                ""
                            };
                            ui.label(format!("{prefix}{}", entry.quantity));
                            ui.label(entry.notes.as_deref().unwrap_or("—"));
                            ui.end_row();
                        }
                    });
            });
        });
    }

    create_dialog(ctx, theme, texts, focus, state, store, now);
    back
}

fn create_dialog(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut StockMovesState,
    store: &Store,
    now: i64,
) {
    if !state.create_open {
        return;
    }
    // Dim the journal behind the form, like the other modals of the suite.
    crate::components::modal_scrim(ctx);
    let products = store.list_products().unwrap_or_default();
    let open = state.create_open;
    let mut save = false;
    egui::Area::new(egui::Id::new("stock-journal-create"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(theme.palette.surface)
                .stroke(egui::Stroke::new(1.0_f32, theme.palette.border))
                .rounding(egui::Rounding::same(crate::tokens::RADIUS_DIALOG))
                .inner_margin(egui::Margin::same(crate::tokens::CARD_PADDING))
                .show(ui, |ui| {
                    ui.set_width((ctx.screen_rect().width() - 96.0).clamp(260.0, 440.0));
                    ui.label(egui::RichText::new(texts.get("stock_journal_new_title")).strong());
                    ui.add_space(8.0);
                    egui::ComboBox::from_id_source("stock-journal-product")
                        .selected_text(
                            products
                                .iter()
                                .find(|p| Some(p.id) == state.draft.product_id)
                                .map(|p| p.name.clone())
                                .unwrap_or_else(|| texts.get("stock_journal_product").to_string()),
                        )
                        .show_ui(ui, |ui| {
                            for product in &products {
                                ui.selectable_value(
                                    &mut state.draft.product_id,
                                    Some(product.id),
                                    format!("{} · {}", product.name, product.sku),
                                );
                            }
                        });
                    ui.horizontal(|ui| {
                        ui.label(texts.get("stock_journal_quantity"));
                        ui.add(
                            TextEdit::singleline(&mut state.draft.quantity).desired_width(100.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label(texts.get("stock_journal_source"));
                        location_combo(ui, "stock-journal-source", texts, &mut state.draft.source);
                    });
                    ui.horizontal(|ui| {
                        ui.label(texts.get("stock_journal_destination"));
                        location_combo(
                            ui,
                            "stock-journal-destination",
                            texts,
                            &mut state.draft.destination,
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label(texts.get("stock_journal_reference"));
                        ui.add(
                            TextEdit::singleline(&mut state.draft.reference).desired_width(220.0),
                        );
                    });
                    ui.label(texts.get("stock_journal_notes"));
                    ui.add(TextEdit::multiline(&mut state.draft.notes).desired_rows(2));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if button(
                            ui,
                            theme,
                            focus,
                            texts.get("stock_journal_save"),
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
                            texts.get("stock_journal_cancel"),
                            ButtonVariant::Secondary,
                        )
                        .activated
                        {
                            state.create_open = false;
                        }
                    });
                });
        });
    state.create_open = open && state.create_open;
    if save {
        state.save(store, now);
    }
}

fn location_combo(ui: &mut Ui, id: &str, texts: &UiTexts, selected: &mut StockLocation) {
    egui::ComboBox::from_id_source(id)
        .selected_text(texts.get(location_key(*selected)))
        .show_ui(ui, |ui| {
            for location in LOCATIONS {
                ui.selectable_value(selected, location, texts.get(location_key(location)));
            }
        });
}

fn location_key(location: StockLocation) -> &'static str {
    match location {
        StockLocation::Vendors => "stock_journal_location_vendors",
        StockLocation::Warehouse => "stock_journal_location_warehouse",
        StockLocation::Customers => "stock_journal_location_customers",
        StockLocation::InventoryLoss => "stock_journal_location_loss",
        StockLocation::Scrap => "stock_journal_location_scrap",
    }
}

fn location_filter_key(location: Option<StockLocation>) -> &'static str {
    location
        .map(location_key)
        .unwrap_or("stock_journal_location_all")
}

fn date_label(timestamp: i64) -> String {
    let (year, month, day) = socdof_core::date::civil_from_millis(timestamp);
    format!("{day:02}.{month:02}.{year:04}")
}

fn export_csv(state: &mut StockMovesState, _texts: &UiTexts, now: i64) {
    let entries = state
        .visible_entries()
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
    if entries.is_empty() {
        state.error = Some("stock_journal_error_export");
        return;
    }
    #[cfg(feature = "dialogs")]
    {
        let (year, month, day) = socdof_core::date::civil_from_millis(now);
        let filename = format!("stock_journal_{year:04}-{month:02}-{day:02}.csv");
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(&filename)
            .add_filter("CSV", &["csv"])
            .save_file()
        {
            let mut csv = String::from(
                "\u{feff}date;reference;product;sku;source;destination;quantity;notes\n",
            );
            for entry in &entries {
                let row = [
                    date_label(entry.created_at),
                    entry.reference.clone(),
                    entry.product_name.clone().unwrap_or_default(),
                    entry.product_sku.clone().unwrap_or_default(),
                    entry.source_location.as_str().to_string(),
                    entry.dest_location.as_str().to_string(),
                    entry.quantity.to_string(),
                    entry.notes.clone().unwrap_or_default(),
                ];
                csv.push_str(
                    &row.iter()
                        .map(|value| csv_escape(value))
                        .collect::<Vec<_>>()
                        .join(";"),
                );
                csv.push('\n');
            }
            match std::fs::write(path, csv) {
                Ok(()) => {
                    state.status = Some("stock_journal_exported");
                    state.error = None;
                }
                Err(_) => state.error = Some("stock_journal_error_export"),
            }
        }
    }
    #[cfg(not(feature = "dialogs"))]
    {
        let _ = (entries, _texts, now);
        state.error = Some("stock_journal_error_export");
    }
}

#[cfg(feature = "dialogs")]
fn csv_escape(value: &str) -> String {
    if value
        .chars()
        .any(|character| matches!(character, ';' | '"' | '\n' | '\r'))
    {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

#[cfg(all(test, feature = "dialogs"))]
mod tests {
    use super::*;
    use socdof_core::domain::product::Product;

    #[test]
    fn initial_refresh_loads_existing_rows_and_location_filter_is_applied() {
        let store = Store::open_in_memory().expect("store");
        let mut product = Product::new("Coffee", 1);
        product.stock = 4;
        store.insert_product(&product).expect("product");
        let entry = StockJournalEntry {
            id: Uuid::new_v4(),
            product_id: product.id,
            product_name: None,
            product_sku: None,
            quantity: 2,
            source_location: StockLocation::Vendors,
            dest_location: StockLocation::Warehouse,
            reference: "WH/IN/UI-001".to_string(),
            notes: None,
            created_at: 2,
        };
        store.insert_stock_journal_entry(&entry).expect("entry");

        let mut state = StockMovesState::default();
        state.refresh(&store);
        assert_eq!(state.entries.len(), 1);
        state.location_filter = Some(StockLocation::Warehouse);
        assert_eq!(state.visible_entries().len(), 1);
        state.location_filter = Some(StockLocation::Scrap);
        assert!(state.visible_entries().is_empty());
    }

    #[test]
    fn save_updates_stock_and_keeps_validation_errors_visible() {
        let store = Store::open_in_memory().expect("store");
        let mut product = Product::new("Coffee", 1);
        product.stock = 3;
        store.insert_product(&product).expect("product");

        let mut state = StockMovesState::default();
        state.draft.product_id = Some(product.id);
        state.draft.quantity = "5".to_string();
        state.draft.reference = "WH/IN/UI-002".to_string();
        state.create_open = true;
        state.save(&store, 10);
        assert_eq!(
            store.find_product(product.id).expect("find").unwrap().stock,
            8
        );
        assert_eq!(state.status, Some("stock_journal_saved"));
        assert!(!state.create_open);

        state.draft.product_id = Some(product.id);
        state.draft.quantity = "0".to_string();
        state.draft.reference = "WH/IN/UI-003".to_string();
        state.save(&store, 11);
        assert_eq!(state.error, Some("stock_journal_error_quantity"));
        assert_eq!(store.stock_journal_count().expect("count"), 1);
    }

    #[test]
    fn movement_totals_match_legacy_destination_based_kpis() {
        let product_id = Uuid::new_v4();
        let make = |source_location, dest_location, quantity| StockJournalEntry {
            id: Uuid::new_v4(),
            product_id,
            product_name: None,
            product_sku: None,
            quantity,
            source_location,
            dest_location,
            reference: "TEST".to_string(),
            notes: None,
            created_at: 1,
        };
        let rows = [
            make(StockLocation::Vendors, StockLocation::Warehouse, 8),
            make(StockLocation::Warehouse, StockLocation::Customers, 3),
            make(StockLocation::Warehouse, StockLocation::InventoryLoss, 2),
            make(StockLocation::Warehouse, StockLocation::Scrap, 1),
            make(StockLocation::Customers, StockLocation::Vendors, 4),
        ];
        let refs = rows.iter().collect::<Vec<_>>();
        assert_eq!(movement_totals(&refs), (5, 8, 3, 3));
    }

    #[test]
    fn csv_export_escapes_delimiters_quotes_and_line_breaks() {
        assert_eq!(csv_escape("plain"), "plain");
        assert_eq!(csv_escape("two;columns"), "\"two;columns\"");
        assert_eq!(csv_escape("a\"b"), "\"a\"\"b\"");
        assert_eq!(csv_escape("line\nbreak"), "\"line\nbreak\"");
    }
}

#[cfg(test)]
mod navigation_tests {
    use super::*;
    use crate::i18n::load_texts;
    use socdof_core::domain::settings::Language;

    #[test]
    fn escape_closes_the_transfer_form_before_it_leaves_the_journal() {
        let store = Store::open_in_memory().expect("store");
        let theme = Theme::new(crate::theme::Appearance::Light, "indigo");
        let texts = load_texts(Language::De, &store).expect("texts");
        let mut focus = FocusState::new();
        let mut state = StockMovesState {
            create_open: true,
            ..Default::default()
        };
        let ctx = crate::theme::headless_context();
        let escape = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1280.0, 900.0),
            )),
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            time: Some(1.0),
            ..Default::default()
        };
        let mut back = false;
        let _ = ctx.run(escape(), |ctx| {
            focus.begin_frame(ctx);
            back = stock_moves(ctx, &theme, &texts, &mut focus, &mut state, &store, 1_000);
            focus.finish_frame();
        });
        assert!(
            !state.create_open,
            "Escape must close the transfer form first"
        );
        assert!(!back, "the journal must stay open after closing the form");

        let _ = ctx.run(escape(), |ctx| {
            focus.begin_frame(ctx);
            back = stock_moves(ctx, &theme, &texts, &mut focus, &mut state, &store, 1_000);
            focus.finish_frame();
        });
        assert!(back, "second Escape must leave the journal");
    }
}
