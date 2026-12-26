//! Contacts module screen: the Phase 6 address book.
//!
//! The screen works on the core store directly: it lists and searches through
//! [`Store::list_contacts`]/[`Store::search_contacts`] and writes through [`Store::insert_contact`],
//! [`Store::update_contact`] and [`Store::delete_contact`]. Validation stays in the domain
//! ([`socdof_core::domain::contact::Contact::validate`]); the screen only maps the returned
//! snake_case code to a catalogue key, so invalid input never reaches the database.
//!
//! Views are list, detail and form. Every control registers in the shared [`FocusState`], every
//! visible string comes from the catalogue and all painting uses the design tokens.

use egui::{Align, Context, Rect, RichText, Rounding, Sense, Stroke, Vec2, WidgetInfo, WidgetType};
#[cfg(any(feature = "dialogs", target_arch = "wasm32"))]
use socdof_core::contact_import_export::{export_contacts_csv, export_contacts_vcard};
use socdof_core::contact_import_export::{parse_contacts_csv, parse_contacts_vcard};
use socdof_core::domain::contact::{Contact, ContactKind, ContactPerson, ContactType};
use socdof_core::domain::contact_history::{
    ContactHistory, ContactHistoryEntry, ContactHistoryKind,
};
use socdof_core::domain::countries::{search_countries, Country};
use socdof_core::domain::settings::Language;
use socdof_core::money::Money;
use socdof_core::store::Store;
use uuid::Uuid;

use crate::components::{
    badge, button, button_with_id, card, empty_state, search_field_reserved, ButtonVariant, Tone,
};
use crate::controls::{select, text_field, PopupState};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::icons::Icon;
use crate::theme::Theme;
use crate::tokens::{
    DIALOG_WIDTH_CONFIRM, DIALOG_WIDTH_WIDE, FONT_BODY, FONT_SMALL, FONT_TITLE, RADIUS_CARD,
};

/// Fixed timestamp of the sample contacts, shared with the dashboard fixture.
pub const SAMPLE_NOW_MS: i64 = crate::dashboard::SAMPLE_NOW_MS;

/// Country a new contact starts with, the same default the legacy modal's form uses.
pub const DEFAULT_COUNTRY: &str = "Deutschland";

/// Catalogue keys of the four CRM categories, in [`ContactType`] order.
const TYPE_KEYS: [&str; 4] = [
    "contacts_type_customer",
    "contacts_type_vendor",
    "contacts_type_both",
    "contacts_type_guest",
];

/// View currently shown by the contacts screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ContactsView {
    /// Searchable list of all contacts.
    #[default]
    List,
    /// Read-only detail of the selected contact.
    Detail,
    /// Create or edit form.
    Form,
}

impl ContactsView {
    /// Catalogue key of the view title.
    pub fn title_key(self) -> &'static str {
        match self {
            ContactsView::List => "contacts_title",
            ContactsView::Detail => "contacts_detail_title",
            ContactsView::Form => "contacts_form_title",
        }
    }
}

/// Editable values of one contact.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContactDraft {
    /// Display name.
    pub name: String,
    /// Company name; filled in only for companies.
    pub company: String,
    /// Email address.
    pub email: String,
    /// Phone number.
    pub phone: String,
    /// Street and house number.
    pub street: String,
    /// Postal code.
    pub zip: String,
    /// City.
    pub city: String,
    /// Country; free text, with suggestions from [`COUNTRIES`](socdof_core::domain::countries::COUNTRIES).
    pub country: String,
    /// VAT number or tax id.
    pub tax_id: String,
    /// Internal notes.
    pub notes: String,
    /// Index into [`TYPE_KEYS`].
    pub contact_type: usize,
    /// Contact persons of a company ("sub-contacts" in the legacy UI).
    pub persons: Vec<ContactPerson>,
}

impl ContactDraft {
    /// Fills the draft from a stored contact.
    pub fn from_contact(contact: &Contact) -> Self {
        Self {
            name: contact
                .name
                .clone()
                .or_else(|| contact.company_name.clone())
                .unwrap_or_default(),
            company: contact.company_name.clone().unwrap_or_default(),
            email: contact.email.clone().unwrap_or_default(),
            phone: contact.phone.clone().unwrap_or_default(),
            street: contact.street.clone().unwrap_or_default(),
            zip: contact.zip.clone().unwrap_or_default(),
            city: contact.city.clone().unwrap_or_default(),
            country: contact.country.clone().unwrap_or_default(),
            tax_id: contact.tax_id.clone().unwrap_or_default(),
            notes: contact.notes.clone().unwrap_or_default(),
            contact_type: type_index(contact.contact_type),
            persons: contact.contact_persons.clone(),
        }
    }

    /// Builds the contact to store; `base` keeps id, kind details and creation time when editing.
    pub fn to_contact(&self, base: Option<&Contact>, now: i64) -> Contact {
        let company = non_empty(&self.company);
        let kind = if company.is_some() {
            ContactKind::Company
        } else {
            ContactKind::Person
        };
        let mut contact = match base {
            Some(contact) => contact.clone(),
            None => Contact::new(kind, now),
        };

        contact.kind = kind;
        contact.contact_type = type_from_index(self.contact_type);
        contact.name = non_empty(&self.name);
        contact.company_name = company;
        contact.email = non_empty(&self.email);
        contact.phone = non_empty(&self.phone);
        contact.street = non_empty(&self.street);
        contact.zip = non_empty(&self.zip);
        contact.city = non_empty(&self.city);
        contact.country = non_empty(&self.country);
        contact.tax_id = non_empty(&self.tax_id);
        contact.notes = non_empty(&self.notes);
        contact.contact_persons = self.persons.clone();
        // The legacy save path drops persons without a name, email or phone and keeps one primary.
        contact.sanitize_contact_persons();
        contact.updated_at = now;
        contact
    }
}

/// Pending navigation from a history row of the contact detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContactHistoryAction {
    /// Opens the invoice, offer or trip itself.
    Open {
        /// Document or trip kind.
        kind: ContactHistoryKind,
        /// Identifier of the record.
        id: Uuid,
    },
    /// Opens the owning module list with this search text.
    ShowInList {
        /// Document or trip kind.
        kind: ContactHistoryKind,
        /// Search text (number or licence plate) of the record.
        query: String,
    },
}

/// State of the contacts screen.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContactsState {
    /// Search text; empty lists every contact.
    pub query: String,
    /// Contact-type filter; `None` shows every category.
    pub type_filter: Option<ContactType>,
    /// Contacts matching the last loaded query.
    pub contacts: Vec<Contact>,
    /// Selected contact, shown by the detail view.
    pub selected: Option<Uuid>,
    /// Current view.
    pub view: ContactsView,
    /// Editable values of the form.
    pub draft: ContactDraft,
    /// Dropdown state of the category select.
    pub type_popup: PopupState,
    /// Whether the country suggestion list is open.
    pub country_open: bool,
    /// Highlighted row of the country suggestion list.
    pub country_active: usize,
    /// Whether the delete confirmation is open.
    pub confirm_delete: bool,
    /// Whether the multi-contact creation dialog is open.
    pub batch_open: bool,
    /// Rows in the batch creation dialog.
    pub batch_drafts: Vec<ContactDraft>,
    /// Whether the contact import preview is open.
    pub import_open: bool,
    /// Parsed contacts awaiting confirmation.
    pub import_preview: Vec<Contact>,
    /// Selected category for imported contacts.
    pub import_target_type: usize,
    /// Original filename shown in the preview.
    pub import_file_name: String,
    /// Whether exports should use the currently filtered view instead of every contact.
    pub export_filtered: bool,
    /// Catalogue key of the validation or storage error.
    pub error: Option<&'static str>,
    /// Catalogue key of the last success message.
    pub status: Option<&'static str>,
    /// Set when the back button was activated.
    pub back: bool,
    /// Draft handed from the detail view to the Editor module: title and formatted body.
    pub open_editor: Option<(String, String)>,
    /// History row chosen in the detail view, handled by the shell.
    pub history_action: Option<ContactHistoryAction>,
    loaded_query: String,
    reload: bool,
    legacy_sanitized: bool,
}

impl ContactsState {
    /// Creates an empty screen; the first [`ContactsState::refresh`] loads the list.
    pub fn new() -> Self {
        Self {
            reload: true,
            ..Self::default()
        }
    }

    /// Reloads the list when the query changed or a write invalidated it.
    pub fn refresh(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        if !self.legacy_sanitized {
            store.sanitize_legacy_contact_emails()?;
            self.legacy_sanitized = true;
            self.reload = true;
        }
        if !self.reload && self.loaded_query == self.query {
            return Ok(());
        }

        self.contacts = if self.query.trim().is_empty() {
            store.list_contacts()?
        } else {
            store.search_contacts(&self.query)?
        };
        self.loaded_query = self.query.clone();
        self.reload = false;
        Ok(())
    }

    /// Contacts matching the category filter, in store order.
    pub fn visible_contacts(&self) -> Vec<&Contact> {
        self.contacts
            .iter()
            .filter(|contact| match self.type_filter {
                None => true,
                Some(ContactType::Customer) => matches!(
                    contact.contact_type,
                    ContactType::Customer | ContactType::Both
                ),
                Some(ContactType::Vendor) => matches!(
                    contact.contact_type,
                    ContactType::Vendor | ContactType::Both
                ),
                Some(kind) => contact.contact_type == kind,
            })
            .collect()
    }

    /// Number of contacts in one category, used for the filter counters.
    pub fn type_count(&self, kind: ContactType) -> usize {
        self.contacts
            .iter()
            .filter(|contact| match kind {
                ContactType::Customer => matches!(
                    contact.contact_type,
                    ContactType::Customer | ContactType::Both
                ),
                ContactType::Vendor => matches!(
                    contact.contact_type,
                    ContactType::Vendor | ContactType::Both
                ),
                other => contact.contact_type == other,
            })
            .count()
    }

    /// Selected contact, if it is still part of the loaded list.
    pub fn current(&self) -> Option<&Contact> {
        self.selected
            .and_then(|id| self.contacts.iter().find(|contact| contact.id == id))
    }

    /// Opens the detail view of a contact.
    pub fn select(&mut self, id: Uuid) {
        self.selected = Some(id);
        self.view = ContactsView::Detail;
    }

    /// Opens an empty form.
    pub fn start_new(&mut self) {
        self.selected = None;
        self.draft = ContactDraft::default();
        self.draft.country = DEFAULT_COUNTRY.to_string();
        self.country_open = false;
        self.country_active = 0;
        self.error = None;
        self.status = None;
        self.view = ContactsView::Form;
    }

    /// Opens the legacy-style multi-contact creation dialog with three editable rows.
    pub fn start_batch(&mut self) {
        self.batch_drafts = vec![ContactDraft::default(); 3];
        for draft in &mut self.batch_drafts {
            draft.country = DEFAULT_COUNTRY.to_string();
        }
        self.batch_open = true;
        self.error = None;
        self.status = None;
    }

    /// Validates and inserts every non-empty batch row atomically.
    pub fn save_batch(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        if self.save_batch_in_dialog(store, now)? {
            self.batch_open = false;
            self.batch_drafts.clear();
        }
        Ok(())
    }

    /// Validates and inserts the batch rows but keeps the dialog open until the fade finishes.
    /// Returns whether rows were inserted; validation failures keep the dialog open.
    pub fn save_batch_in_dialog(
        &mut self,
        store: &Store,
        now: i64,
    ) -> socdof_core::CoreResult<bool> {
        let contacts: Vec<Contact> = self
            .batch_drafts
            .iter()
            .filter(|draft| !draft.name.trim().is_empty() || !draft.company.trim().is_empty())
            .enumerate()
            .map(|(index, draft)| draft.to_contact(None, now + index as i64))
            .collect();
        if contacts.is_empty() {
            self.error = Some("contacts_error_name");
            return Ok(false);
        }
        for contact in &contacts {
            if let Err(code) = contact.validate() {
                self.error = Some(validation_key(&code));
                return Ok(false);
            }
        }
        store.insert_contacts(&contacts)?;
        self.error = None;
        self.status = Some("contacts_imported");
        self.reload = true;
        self.refresh(store)?;
        Ok(true)
    }

    /// Opens the form with the selected contact.
    pub fn start_edit(&mut self) {
        let Some(contact) = self.current() else {
            return;
        };
        self.draft = ContactDraft::from_contact(contact);
        self.country_open = false;
        self.country_active = 0;
        self.error = None;
        self.status = None;
        self.view = ContactsView::Form;
    }

    /// Leaves the form without writing.
    pub fn cancel_edit(&mut self) {
        self.country_open = false;
        self.country_active = 0;
        self.error = None;
        self.view = if self.selected.is_some() {
            ContactsView::Detail
        } else {
            ContactsView::List
        };
    }

    /// Validates and stores the draft.
    ///
    /// Validation failures set [`ContactsState::error`] and return `Ok(())`; storage errors are
    /// returned so the caller can report them.
    pub fn save(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let base = self.current().cloned();
        let contact = self.draft.to_contact(base.as_ref(), now);

        if let Err(code) = contact.validate() {
            self.error = Some(validation_key(&code));
            self.status = None;
            return Ok(());
        }

        if base.is_some() {
            store.update_contact(&contact)?;
        } else {
            store.insert_contact(&contact)?;
        }

        self.selected = Some(contact.id);
        self.view = ContactsView::Detail;
        self.country_open = false;
        self.country_active = 0;
        self.error = None;
        self.status = Some("contacts_saved");
        self.reload = true;
        self.refresh(store)?;
        Ok(())
    }

    /// Deletes the selected contact after the caller confirmed it.
    pub fn delete_selected(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        let Some(id) = self.selected else {
            return Ok(());
        };

        store.delete_contact(id)?;
        self.selected = None;
        self.view = ContactsView::List;
        self.confirm_delete = false;
        self.error = None;
        self.status = Some("contacts_deleted");
        self.reload = true;
        self.refresh(store)?;
        Ok(())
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

fn type_index(contact_type: ContactType) -> usize {
    match contact_type {
        ContactType::Customer => 0,
        ContactType::Vendor => 1,
        ContactType::Both => 2,
        ContactType::Guest => 3,
    }
}

fn type_from_index(index: usize) -> ContactType {
    match index {
        1 => ContactType::Vendor,
        2 => ContactType::Both,
        3 => ContactType::Guest,
        _ => ContactType::Customer,
    }
}

fn validation_key(code: &str) -> &'static str {
    match code {
        "email_invalid" => "error_invalid_email",
        _ => "contacts_error_name",
    }
}

/// Applies a picked import file: vCard files go to the vCard parser, everything else to the
/// CSV parser, which detects the delimiter (semicolon, comma or tab) the same way the desktop
/// template does. An empty result is reported as an error instead of opening an empty preview.
fn apply_import_file(state: &mut ContactsState, name: &str, contents: &str, now: i64) {
    let is_vcard = name
        .rsplit('.')
        .next()
        .is_some_and(|v| v.eq_ignore_ascii_case("vcf") || v.eq_ignore_ascii_case("vcard"));
    let parsed = if is_vcard {
        parse_contacts_vcard(contents, ContactType::Guest, now)
    } else {
        parse_contacts_csv(contents, ContactType::Guest, now)
    };
    if parsed.is_empty() {
        state.error = Some("contacts_import_empty");
        state.status = None;
    } else {
        state.import_preview = parsed;
        state.import_file_name = name.to_string();
        state.import_target_type = 3;
        state.import_open = true;
        state.error = None;
        state.status = None;
    }
}

/// Seeds three deterministic contacts for the gallery and the golden snapshots.
///
/// The function is a no-op when the store already has contacts, so it never overwrites data.
pub fn seed_sample(store: &Store, texts: &UiTexts) -> socdof_core::CoreResult<()> {
    if store.contact_count()? > 0 {
        return Ok(());
    }

    let mut company = Contact::new(ContactKind::Company, SAMPLE_NOW_MS);
    company.name = Some(texts.get("contacts_sample_company").to_string());
    company.company_name = company.name.clone();
    company.email = Some("info@muster.example".to_string());
    company.phone = Some("+39 0471 000 001".to_string());
    company.city = Some("Bozen".to_string());
    store.insert_contact(&company)?;

    let mut person = Contact::new(ContactKind::Person, SAMPLE_NOW_MS);
    person.name = Some(texts.get("contacts_sample_person").to_string());
    person.email = Some("yuri@strudel.example".to_string());
    person.phone = Some("+39 0471 000 002".to_string());
    person.city = Some("Meran".to_string());
    person.contact_type = ContactType::Customer;
    store.insert_contact(&person)?;

    let mut vendor = Contact::new(ContactKind::Company, SAMPLE_NOW_MS);
    vendor.name = Some(texts.get("contacts_sample_company_two").to_string());
    vendor.company_name = vendor.name.clone();
    vendor.email = Some("orders@nordlicht.example".to_string());
    vendor.city = Some("Innsbruck".to_string());
    vendor.contact_type = ContactType::Vendor;
    store.insert_contact(&vendor)?;

    Ok(())
}

fn screen_header(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ContactsState,
    title: &str,
    subtitle: &str,
) {
    crate::chrome::module_header(
        ui,
        theme,
        texts,
        focus,
        crate::chrome::ModuleHeader {
            app: crate::chrome::app_chrome("contacts"),
            title,
            subtitle,
            status: None,
        },
        &mut state.back,
    );
}

fn messages(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &ContactsState) {
    if let Some(key) = state.status {
        badge(ui, theme, texts.get(key), Tone::Success);
    }
    if let Some(key) = state.error {
        badge(ui, theme, texts.get(key), Tone::Danger);
    }
}

/// Renders the contacts screen into the context.
/// Draws the module's scrollable content into an existing UI, allowing desktop-window hosting.
pub fn contacts_content(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ContactsState,
    store: &Store,
    now: i64,
) {
    egui::ScrollArea::vertical().show(ui, |ui| match state.view {
        ContactsView::List => list_view(ui, theme, texts, focus, state, store, now),
        ContactsView::Detail => detail_view(ui, theme, texts, focus, state, store, now),
        ContactsView::Form => form_view(ui, theme, texts, focus, state, store, now),
    });
}

/// Renders the full-screen contacts workflow, including refresh and confirmation dialogs.
/// Renders the full-screen contacts workflow.
pub fn contacts(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ContactsState,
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
            contacts_window(ctx, true, ui, theme, texts, focus, state, store, now);
        });
}

/// Renders the complete contacts workflow and its dialogs inside a native desktop window.
#[allow(clippy::too_many_arguments)]
pub fn contacts_window(
    ctx: &Context,
    active: bool,
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ContactsState,
    store: &Store,
    now: i64,
) {
    if active && !state.confirm_delete && ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        match state.view {
            ContactsView::List => state.back = true,
            ContactsView::Detail => state.view = ContactsView::List,
            ContactsView::Form if state.country_open => state.country_open = false,
            ContactsView::Form => state.cancel_edit(),
        }
    }

    if state.refresh(store).is_err() {
        state.error = Some("contacts_error_load");
    }

    if active {
        if let Some(picked) = crate::file_pick::take_picked() {
            match picked {
                Ok((name, contents)) => apply_import_file(state, &name, &contents, now),
                Err(()) => {
                    state.error = Some("contacts_error_load");
                    state.status = None;
                }
            }
        }
    }

    contacts_content(ui, theme, texts, focus, state, store, now);

    let mut open = state.confirm_delete;
    let mut confirm = false;
    let delete_title = texts.get("contacts_delete_title");
    {
        let focus = &mut *focus;
        let _ = crate::components::modal_foreground(
            ctx,
            theme,
            &mut open,
            delete_title,
            DIALOG_WIDTH_CONFIRM,
            |ui| {
                ui.label(texts.get("contacts_delete_body"));
                ui.add_space(12.0);
                let mut close = false;
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("contacts_delete_confirm"),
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
                        texts.get("contacts_delete_cancel"),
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
    if confirm {
        crate::motion::mark_dialog_confirm(ctx, delete_title);
    }
    if !open {
        if crate::motion::take_dialog_confirm(ctx, delete_title)
            && state.delete_selected(store).is_err()
        {
            state.error = Some("contacts_error_delete");
        }
        state.confirm_delete = false;
    } else {
        state.confirm_delete = true;
    }

    let mut save_batch = false;
    let mut cancel_batch = false;
    if state.batch_open {
        // Module windows live in `Order::Foreground`; a plain `egui::Window` painted behind them,
        // so the dialog uses the shared foreground card helper.
        let batch_title = texts.get("contacts_batch_title");
        let mut open = true;
        let still_open = crate::components::modal_foreground(
            ctx,
            theme,
            &mut open,
            batch_title,
            DIALOG_WIDTH_WIDE,
            |ui| {
                ui.label(texts.get("contacts_batch_hint"));
                ui.add_space(8.0);
                for (index, draft) in state.batch_drafts.iter_mut().enumerate() {
                    // Keep the text fields inside the dialog on phone widths; egui's default text
                    // edit width would widen the grid and push the card past the screen edge.
                    let field_width = (ui.available_width() - 150.0).max(110.0);
                    ui.group(|ui| {
                        ui.label(format!("{} {}", texts.get("contacts_batch_row"), index + 1));
                        egui::Grid::new(("contacts-batch", index))
                            .num_columns(2)
                            .show(ui, |ui| {
                                ui.label(texts.get("contacts_name"));
                                ui.add(
                                    egui::TextEdit::singleline(&mut draft.name)
                                        .desired_width(field_width),
                                );
                                ui.end_row();
                                ui.label(texts.get("contacts_company"));
                                ui.add(
                                    egui::TextEdit::singleline(&mut draft.company)
                                        .desired_width(field_width),
                                );
                                ui.end_row();
                                ui.label(texts.get("contacts_email"));
                                ui.add(
                                    egui::TextEdit::singleline(&mut draft.email)
                                        .desired_width(field_width),
                                );
                                ui.end_row();
                                ui.label(texts.get("contacts_phone"));
                                ui.add(
                                    egui::TextEdit::singleline(&mut draft.phone)
                                        .desired_width(field_width),
                                );
                                ui.end_row();
                                ui.label(texts.get("contacts_type"));
                                egui::ComboBox::from_id_source(("contacts-batch-type", index))
                                    .selected_text(texts.get(TYPE_KEYS[draft.contact_type.min(3)]))
                                    .show_ui(ui, |ui| {
                                        for (value, key) in TYPE_KEYS.iter().enumerate() {
                                            ui.selectable_value(
                                                &mut draft.contact_type,
                                                value,
                                                texts.get(key),
                                            );
                                        }
                                    });
                                ui.end_row();
                            });
                    });
                    ui.add_space(6.0);
                }
                ui.horizontal_wrapped(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("contacts_batch_add_row"),
                        ButtonVariant::Ghost,
                    )
                    .activated
                    {
                        state.batch_drafts.push(ContactDraft {
                            country: DEFAULT_COUNTRY.to_string(),
                            ..ContactDraft::default()
                        });
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("contacts_save"),
                        ButtonVariant::Primary,
                    )
                    .activated
                    {
                        save_batch = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("contacts_cancel"),
                        ButtonVariant::Secondary,
                    )
                    .activated
                    {
                        cancel_batch = true;
                    }
                });
                save_batch || cancel_batch
            },
        );
        if save_batch {
            match state.save_batch_in_dialog(store, now) {
                Ok(true) => crate::motion::mark_dialog_confirm(ctx, batch_title),
                Ok(false) => crate::motion::cancel_dialog_close(ctx, batch_title),
                Err(_) => {
                    state.error = Some("contacts_error_save");
                    crate::motion::cancel_dialog_close(ctx, batch_title);
                }
            }
        }
        if !still_open {
            if crate::motion::take_dialog_confirm(ctx, batch_title) {
                state.batch_drafts.clear();
            }
            state.batch_open = false;
        }
    }

    let mut confirm_import = false;
    let mut cancel_import = false;
    if state.import_open {
        let import_title = texts.get("contacts_import_preview_title");
        let mut open = true;
        let still_open =
            crate::components::modal_foreground(ctx, theme, &mut open, import_title, 640.0, |ui| {
                ui.label(format!(
                    "{} · {}",
                    state.import_file_name,
                    state.import_preview.len()
                ));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(texts.get("contacts_import_category"));
                    egui::ComboBox::from_id_source("contacts-import-type")
                        .selected_text(texts.get(TYPE_KEYS[state.import_target_type.min(3)]))
                        .show_ui(ui, |ui| {
                            for (value, key) in TYPE_KEYS.iter().enumerate() {
                                if ui
                                    .selectable_value(
                                        &mut state.import_target_type,
                                        value,
                                        texts.get(key),
                                    )
                                    .changed()
                                {
                                    for contact in &mut state.import_preview {
                                        contact.contact_type = type_from_index(value);
                                    }
                                }
                            }
                        });
                });
                ui.separator();
                let mut remove = Vec::new();
                egui::ScrollArea::vertical()
                    .max_height(360.0)
                    .show(ui, |ui| {
                        for (index, contact) in state.import_preview.iter().enumerate() {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(contact.display_name());
                                ui.label(contact.email.as_deref().unwrap_or(""));
                                ui.label(contact.phone.as_deref().unwrap_or(""));
                                if button(
                                    ui,
                                    theme,
                                    focus,
                                    texts.get("contacts_import_remove"),
                                    ButtonVariant::Ghost,
                                )
                                .activated
                                {
                                    remove.push(index);
                                }
                            });
                        }
                    });
                for index in remove.into_iter().rev() {
                    state.import_preview.remove(index);
                }
                ui.separator();
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("contacts_import_confirm"),
                        ButtonVariant::Primary,
                    )
                    .activated
                    {
                        confirm_import = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("contacts_cancel"),
                        ButtonVariant::Secondary,
                    )
                    .activated
                    {
                        cancel_import = true;
                    }
                });
                confirm_import || cancel_import
            });
        if confirm_import {
            if state.import_preview.is_empty() {
                state.error = Some("contacts_import_empty");
                crate::motion::cancel_dialog_close(ctx, import_title);
            } else if store.insert_contacts(&state.import_preview).is_ok() {
                state.reload = true;
                state.status = Some("contacts_imported");
                state.error = None;
                let _ = state.refresh(store);
            } else {
                state.error = Some("contacts_error_save");
                state.status = None;
                crate::motion::cancel_dialog_close(ctx, import_title);
            }
        }
        if !still_open {
            state.import_preview.clear();
            state.import_open = false;
        }
    }
}

fn list_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ContactsState,
    store: &Store,
    now: i64,
) {
    let _ = (store, now);
    let mut create = false;
    let mut batch = false;
    let mut import = false;
    let mut export_csv = false;
    let mut export_vcard = false;

    // Header card of the reference: accent tile, title with entry count, actions beside it.
    card(ui, theme, |ui| {
        ui.set_width(ui.available_width());
        let wide = ui.available_width() >= 620.0;
        let title = |ui: &mut egui::Ui| {
            ui.horizontal(|ui| {
                let (tile, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                ui.painter()
                    .rect(tile, Rounding::same(10.0), theme.accent.base, Stroke::NONE);
                Icon::Users.draw(
                    ui.painter(),
                    Rect::from_center_size(tile.center(), Vec2::splat(21.0)),
                    theme.palette.accent_on,
                    1.8,
                );
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(texts.get("contacts_title"))
                            .size(FONT_BODY)
                            .family(crate::theme::semibold())
                            .color(theme.palette.text),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{} {} ({} & {})",
                            state.contacts.len(),
                            texts.get("contacts_entries"),
                            texts.get("contacts_type_customer"),
                            texts.get("contacts_type_vendor")
                        ))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                    );
                });
            });
        };
        let mut actions = |ui: &mut egui::Ui| {
            ui.horizontal_wrapped(|ui| {
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("contacts_new"),
                    ButtonVariant::Primary,
                )
                .activated
                {
                    create = true;
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("contacts_batch"),
                    ButtonVariant::Secondary,
                )
                .activated
                {
                    batch = true;
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("contacts_import"),
                    ButtonVariant::Secondary,
                )
                .activated
                {
                    import = true;
                }
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("contacts_export_csv"),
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
                    texts.get("contacts_export_vcard"),
                    ButtonVariant::Secondary,
                )
                .activated
                {
                    export_vcard = true;
                }
            });
        };
        if wide {
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new((ui.available_width() * 0.42).max(220.0), 48.0),
                    egui::Layout::top_down(Align::Min),
                    title,
                );
                ui.add_space(8.0);
                ui.vertical(|ui| actions(ui));
            });
        } else {
            title(ui);
            ui.add_space(10.0);
            actions(ui);
        }
    });
    if create {
        state.start_new();
        return;
    }
    if batch {
        state.start_batch();
    }

    ui.add_space(12.0);
    messages(ui, theme, texts, state);
    ui.add_space(6.0);

    // Filter pills and search, like the reference's segmented category row.
    let mut wanted: Option<Option<ContactType>> = None;
    if ui.available_width() < 560.0 {
        filter_pills(ui, theme, texts, focus, state, &mut wanted);
        ui.add_space(8.0);
        let width = ui.available_width();
        ui.allocate_ui_with_layout(
            Vec2::new(width, 34.0),
            egui::Layout::left_to_right(Align::Center),
            |ui| contact_search(ui, theme, texts, focus, &mut state.query),
        );
    } else {
        // The pills take the row minus the search field's `w-72`, so the search stays beside them
        // instead of wrapping below the scrolled pill strip.
        ui.horizontal(|ui| {
            let search_width = 288.0_f32.min(ui.available_width() * 0.6);
            let pills_width = (ui.available_width() - search_width - 12.0).max(200.0);
            ui.allocate_ui_with_layout(
                Vec2::new(pills_width, 34.0),
                egui::Layout::left_to_right(Align::Center),
                |ui| filter_pills(ui, theme, texts, focus, state, &mut wanted),
            );
            ui.add_space(12.0);
            ui.allocate_ui_with_layout(
                Vec2::new(search_width, 34.0),
                egui::Layout::left_to_right(Align::Center),
                |ui| contact_search(ui, theme, texts, focus, &mut state.query),
            );
        });
    }
    if let Some(kind) = wanted {
        state.type_filter = kind;
    }

    // Native file pickers are enabled by the desktop host. The headless gallery remains portable.
    if import {
        #[cfg(feature = "dialogs")]
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Contacts", &["csv", "vcf", "vcard"])
            .pick_file()
        {
            match std::fs::read_to_string(&path) {
                Ok(contents) => {
                    let name = path.file_name().and_then(|v| v.to_str()).unwrap_or("");
                    apply_import_file(state, name, &contents, now);
                }
                Err(_) => {
                    state.error = Some("contacts_error_load");
                    state.status = None;
                }
            }
        }
        #[cfg(all(not(feature = "dialogs"), target_arch = "wasm32"))]
        {
            // The browser has no native dialog: the hidden file input opens the browser's picker
            // and the read result is applied on the next frame of `contacts_window`.
            crate::file_pick::pick_text_file(
                ui.ctx(),
                "contacts-import-file",
                ".csv,.vcf,.vcard,text/csv,text/vcard,text/plain",
            );
        }
        #[cfg(all(not(feature = "dialogs"), not(target_arch = "wasm32")))]
        {
            state.error = Some("contacts_error_picker");
        }
    }

    if export_csv || export_vcard {
        #[cfg(any(feature = "dialogs", target_arch = "wasm32"))]
        {
            let contacts_to_export = if state.export_filtered {
                state.contacts.clone()
            } else {
                match store.list_contacts() {
                    Ok(contacts) => contacts,
                    Err(_) => {
                        state.error = Some("contacts_error_load");
                        Vec::new()
                    }
                }
            };
            if contacts_to_export.is_empty() {
                state.error = Some("contacts_import_empty");
                state.status = None;
            } else {
                let (extension, mime) = if export_csv {
                    ("csv", "text/csv;charset=utf-8")
                } else {
                    ("vcf", "text/vcard;charset=utf-8")
                };
                let (year, month, day) = socdof_core::date::civil_from_millis(now);
                let filename = format!("kontakte_export_{year:04}-{month:02}-{day:02}.{extension}");
                let content = if export_csv {
                    export_contacts_csv(&contacts_to_export, ';')
                } else {
                    export_contacts_vcard(&contacts_to_export)
                };
                match save_contact_file(&filename, content.as_bytes(), mime) {
                    Ok(_) => {
                        state.status = Some("contacts_exported");
                        state.error = None;
                    }
                    Err(_) => {
                        state.error = Some("contacts_error_save");
                        state.status = None;
                    }
                }
            }
        }
        #[cfg(all(not(feature = "dialogs"), not(target_arch = "wasm32")))]
        {
            state.error = Some("contacts_error_picker");
        }
    }

    ui.add_space(12.0);
    let visible = state.visible_contacts();
    if visible.is_empty() {
        let filtering = !state.query.trim().is_empty() || state.type_filter.is_some();
        card(ui, theme, |ui| {
            if filtering {
                if crate::components::empty_state_action(
                    ui,
                    theme,
                    focus,
                    texts.get("contacts_no_results"),
                    texts.get("contacts_no_results_hint"),
                    texts.get("empty_reset_filter"),
                )
                .activated
                {
                    state.query.clear();
                    state.type_filter = None;
                }
            } else if crate::components::empty_state_action(
                ui,
                theme,
                focus,
                texts.get("contacts_empty_title"),
                texts.get("contacts_empty_hint"),
                texts.get("contacts_new"),
            )
            .activated
            {
                state.start_new();
            }
        });
        return;
    }

    let ids: Vec<Uuid> = visible.iter().map(|contact| contact.id).collect();
    let mut chosen = None;
    let available = ui.available_width();
    let columns = if available < 520.0 {
        1
    } else if available < 860.0 {
        2
    } else if available < 1180.0 {
        3
    } else {
        4
    };
    let mut index = 0;
    while index < ids.len() {
        // Always lay out the full column count and leave the last slots empty: a row of one
        // leftover contact used to stretch that card over the whole window.
        ui.columns(columns, |cols| {
            for (slot, column) in cols.iter_mut().enumerate() {
                let Some(id) = ids.get(index + slot) else {
                    continue;
                };
                let Some(contact) = state.contacts.iter().find(|item| item.id == *id) else {
                    continue;
                };
                if contact_card(column, theme, texts, focus, contact) {
                    chosen = Some(*id);
                }
            }
        });
        ui.add_space(10.0);
        index += columns;
    }
    if let Some(id) = chosen {
        state.select(id);
    }
}

/// The category pills of the reference, scrolled instead of wrapped on phone widths.
fn filter_pills(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &ContactsState,
    wanted: &mut Option<Option<ContactType>>,
) {
    egui::Frame::none()
        .fill(theme.palette.surface_muted)
        .rounding(Rounding::same(10.0))
        .inner_margin(egui::Margin::same(3.0))
        .show(ui, |ui| {
            egui::ScrollArea::horizontal()
                .id_source("contacts-filter-scroll")
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for (kind, label) in [
                            (None, texts.get("contacts_filter_all").to_string()),
                            (
                                Some(ContactType::Customer),
                                format!(
                                    "{} ({})",
                                    texts.get("contacts_type_customer"),
                                    state.type_count(ContactType::Customer)
                                ),
                            ),
                            (
                                Some(ContactType::Guest),
                                format!(
                                    "{} ({})",
                                    texts.get("contacts_type_guest"),
                                    state.type_count(ContactType::Guest)
                                ),
                            ),
                            (
                                Some(ContactType::Vendor),
                                format!(
                                    "{} ({})",
                                    texts.get("contacts_type_vendor"),
                                    state.type_count(ContactType::Vendor)
                                ),
                            ),
                        ] {
                            let selected = state.type_filter == kind;
                            if chip(ui, theme, focus, &label, selected) {
                                *wanted = Some(kind);
                            }
                        }
                    });
                });
        });
}

/// Search field below or beside the pills, depending on the width.
fn contact_search(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    query: &mut String,
) {
    search_field_reserved(ui, theme, focus, query, texts.get("contacts_search"), 0.0);
}

/// One contact card of the reference grid: avatar tile, name, category badge and the contact lines.
fn contact_card(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    contact: &Contact,
) -> bool {
    let inner = card(ui, theme, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        // Header row of the reference: avatar and name on the left, the type badge on the right.
        ui.horizontal(|ui| {
            let initials = initials_of(contact);
            let (tile, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
            ui.painter()
                .rect(tile, Rounding::same(12.0), theme.accent.base, Stroke::NONE);
            let galley = ui.painter().layout_no_wrap(
                initials,
                egui::FontId::proportional(FONT_SMALL),
                theme.palette.accent_on,
            );
            ui.painter().galley(
                tile.center() - galley.size() / 2.0,
                galley,
                theme.palette.accent_on,
            );
            ui.add_space(12.0);
            let badge_width = 96.0_f32.min(ui.available_width() * 0.45);
            let name_width = (ui.available_width() - badge_width).max(60.0);
            ui.allocate_ui_with_layout(
                Vec2::new(name_width, 36.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(contact.display_name())
                                .size(FONT_SMALL)
                                .family(crate::theme::semibold())
                                .color(theme.palette.text),
                        )
                        .truncate(true),
                    );
                    if let Some(company) = contact.company_name.as_deref() {
                        let company = company.trim();
                        if !company.is_empty() && company != contact.display_name() {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(company)
                                        .size(11.0)
                                        .color(theme.palette.text_muted),
                                )
                                .truncate(true),
                            );
                        }
                    }
                },
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                let (key, tone) = match contact.contact_type {
                    ContactType::Customer => ("contacts_type_customer", Tone::Success),
                    ContactType::Vendor => ("contacts_type_vendor", Tone::Accent),
                    ContactType::Both => ("contacts_type_both", Tone::Warning),
                    ContactType::Guest => ("contacts_type_guest", Tone::Neutral),
                };
                badge(ui, theme, texts.get(key), tone);
            });
        });
        ui.add_space(6.0);
        for (icon, value) in [
            (Icon::Globe, contact.email.as_deref()),
            (Icon::Speaker, contact.phone.as_deref()),
            (Icon::Building, contact.city.as_deref()),
        ] {
            let text = value.unwrap_or("").trim();
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                if text.is_empty() {
                    // An empty slot keeps every card of a row the same height, like the grid
                    // of the reference where short cards stretch to the tallest one.
                    return;
                }
                icon.draw(ui.painter(), rect, theme.palette.text_muted, 1.5);
                ui.add_space(6.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(text)
                            .size(11.0)
                            .color(theme.palette.text_muted),
                    )
                    .truncate(true),
                );
            });
        }
    });
    let rect = inner.response.rect;
    let id = egui::Id::new(("contact-card", contact.id));
    let focused = focus.register(id);
    let response = ui.interact(rect, id, Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    if response.hovered() || focused {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        ui.painter().rect_stroke(
            rect.shrink(0.5),
            Rounding::same(RADIUS_CARD),
            Stroke::new(1.0_f32, theme.accent.border),
        );
    }
    if focused {
        focus.ring(ui, theme, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, contact.display_name()));
    response.clicked() || focus.activate(id)
}

/// First two letters of the display name, like the reference avatar tile.
fn initials_of(contact: &Contact) -> String {
    contact
        .display_name()
        .chars()
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

/// Small segmented chip used by the contact filters.
fn chip(
    ui: &mut egui::Ui,
    theme: &Theme,
    focus: &mut FocusState,
    label: &str,
    selected: bool,
) -> bool {
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        egui::FontId::proportional(FONT_SMALL),
        theme.palette.text,
    );
    let width = galley.size().x + 20.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::click());
    let id = egui::Id::new(("contact-chip", label));
    let focused = focus.register(id);
    if selected {
        ui.painter().rect(
            rect,
            Rounding::same(8.0),
            theme.palette.surface,
            Stroke::NONE,
        );
    }
    ui.painter().galley(
        rect.center() - galley.size() / 2.0,
        galley,
        if selected {
            theme.palette.text
        } else {
            theme.palette.text_muted
        },
    );
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    if focused {
        focus.ring(ui, theme, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, label));
    response.clicked() || focus.activate(id)
}
/// Hands generated contact files to the host: a browser download on the web, the save dialog in
/// the desktop window, or the plain file path in headless hosts.
fn save_contact_file(name: &str, bytes: &[u8], mime: &str) -> Result<String, String> {
    #[cfg(target_arch = "wasm32")]
    {
        crate::file_save::save_document_typed(name, bytes, mime)
    }
    #[cfg(all(not(target_arch = "wasm32"), feature = "dialogs"))]
    {
        let _ = mime;
        match rfd::FileDialog::new().set_file_name(name).save_file() {
            Some(path) => crate::file_save::save_document(&path.to_string_lossy(), bytes),
            None => Ok(String::new()),
        }
    }
    #[cfg(all(not(target_arch = "wasm32"), not(feature = "dialogs")))]
    {
        let _ = mime;
        crate::file_save::save_document(name, bytes)
    }
}

#[allow(clippy::too_many_arguments)]
fn detail_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ContactsState,
    store: &Store,
    now: i64,
) {
    let Some(contact) = state.current().cloned() else {
        state.view = ContactsView::List;
        return;
    };

    let subtitle = contact.display_name();
    screen_header(
        ui,
        theme,
        texts,
        focus,
        state,
        texts.get("contacts_detail_title"),
        &subtitle,
    );
    ui.add_space(8.0);
    messages(ui, theme, texts, state);
    ui.add_space(6.0);

    card(ui, theme, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(contact.display_name())
                    .size(FONT_TITLE)
                    .strong(),
            );
            badge(
                ui,
                theme,
                texts.get(TYPE_KEYS[type_index(contact.contact_type)]),
                Tone::Accent,
            );
        });
        ui.add_space(8.0);
        for (label, value) in [
            ("contacts_col_company", contact.company_name.as_deref()),
            ("contacts_email", contact.email.as_deref()),
            ("contacts_phone", contact.phone.as_deref()),
            ("contacts_street", contact.street.as_deref()),
            ("contacts_zip", contact.zip.as_deref()),
            ("contacts_col_city", contact.city.as_deref()),
            ("contacts_country", contact.country.as_deref()),
            ("contacts_tax_id", contact.tax_id.as_deref()),
            ("contacts_notes", contact.notes.as_deref()),
        ] {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(texts.get(label))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.label(value.unwrap_or(""));
            });
        }
    });

    if !contact.contact_persons.is_empty() {
        ui.add_space(12.0);
        card(ui, theme, |ui| {
            ui.label(
                RichText::new(texts.get("contacts_persons_title"))
                    .size(FONT_SMALL)
                    .strong()
                    .color(theme.palette.text_muted),
            );
            for person in &contact.contact_persons {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(person.full_name()).strong());
                    if person.is_primary {
                        badge(
                            ui,
                            theme,
                            texts.get("contacts_person_primary"),
                            Tone::Accent,
                        );
                    }
                    if !person.role.is_empty() {
                        ui.label(
                            RichText::new(person.role.clone())
                                .size(FONT_SMALL)
                                .color(theme.palette.text_muted),
                        );
                    }
                    if !person.email.is_empty() {
                        ui.label(person.email.clone());
                    }
                    if !person.phone.is_empty() {
                        ui.label(person.phone.clone());
                    }
                });
            }
        });
    }

    ui.add_space(12.0);
    let mut email_draft = false;
    let mut single_vcard = false;
    ui.horizontal_wrapped(|ui| {
        if button(
            ui,
            theme,
            focus,
            texts.get("contacts_email_draft"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            email_draft = true;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("contacts_vcard"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            single_vcard = true;
        }
    });
    if single_vcard {
        let text = socdof_core::contact_import_export::generate_vcard_text(&contact, now);
        let name = socdof_core::contact_import_export::vcard_file_name(&contact);
        match save_contact_file(&name, text.as_bytes(), "text/vcard;charset=utf-8") {
            Ok(_) => {
                state.status = Some("contacts_exported");
                state.error = None;
            }
            Err(_) => {
                state.error = Some("contacts_error_save");
                state.status = None;
            }
        }
    }
    if email_draft {
        let company = store.company_profile().unwrap_or_default();
        let text = socdof_core::domain::mail::contact_eml(&contact, &company, now);
        let name = socdof_core::domain::mail::contact_eml_file_name(&contact);
        match save_contact_file(&name, text.as_bytes(), "message/rfc822;charset=utf-8") {
            Ok(_) => {
                state.status = Some("contacts_exported");
                state.error = None;
            }
            Err(_) => {
                state.error = Some("contacts_error_save");
                state.status = None;
            }
        }
    }

    ui.add_space(12.0);
    let mut edit = false;
    let mut delete = false;
    let mut open_editor = false;
    ui.horizontal_wrapped(|ui| {
        if button(
            ui,
            theme,
            focus,
            texts.get("contacts_edit"),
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
            texts.get("contacts_open_editor"),
            ButtonVariant::Secondary,
        )
        .activated
        {
            open_editor = true;
        }
        if button(
            ui,
            theme,
            focus,
            texts.get("contacts_delete"),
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
            texts.get("contacts_back"),
            ButtonVariant::Ghost,
        )
        .activated
        {
            state.view = ContactsView::List;
        }
    });
    if edit {
        state.start_edit();
    }
    if open_editor {
        let mut lines: Vec<String> = Vec::new();
        fn push_line(lines: &mut Vec<String>, texts: &UiTexts, key: &str, value: Option<&str>) {
            if let Some(value) = value.filter(|value| !value.trim().is_empty()) {
                lines.push(format!("{}: {}", texts.get(key), value.trim()));
            }
        }
        push_line(&mut lines, texts, "contacts_name", contact.name.as_deref());
        push_line(
            &mut lines,
            texts,
            "contacts_company",
            contact.company_name.as_deref(),
        );
        push_line(
            &mut lines,
            texts,
            "contacts_street",
            contact.street.as_deref(),
        );
        let place = [contact.zip.as_deref(), contact.city.as_deref()]
            .into_iter()
            .flatten()
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        if !place.is_empty() {
            lines.push(place);
        }
        push_line(
            &mut lines,
            texts,
            "contacts_country",
            contact.country.as_deref(),
        );
        push_line(
            &mut lines,
            texts,
            "contacts_email",
            contact.email.as_deref(),
        );
        push_line(
            &mut lines,
            texts,
            "contacts_phone",
            contact.phone.as_deref(),
        );
        push_line(
            &mut lines,
            texts,
            "contacts_tax_id",
            contact.tax_id.as_deref(),
        );
        push_line(
            &mut lines,
            texts,
            "contacts_notes",
            contact.notes.as_deref(),
        );
        let mut body = lines.join("\n");
        if !body.is_empty() {
            body.push_str("\n\n");
        }
        state.open_editor = Some((
            format!(
                "{} {}",
                texts.get("contacts_detail_title"),
                contact.display_name()
            ),
            body,
        ));
    }

    ui.add_space(12.0);
    let history = store.contact_history(contact.id).unwrap_or_default();
    let section = card(ui, theme, |ui| {
        history_section(ui, theme, texts, focus, contact.id, &history)
    });
    if let Some(action) = section.inner {
        state.history_action = Some(action);
    }
}

/// Tone of the status badge of one history row.
fn history_tone(kind: ContactHistoryKind, status_key: &str) -> Tone {
    match (kind, status_key) {
        (ContactHistoryKind::Invoice, "invoices_status_paid") => Tone::Success,
        (ContactHistoryKind::Invoice, "invoices_status_sent")
        | (ContactHistoryKind::Invoice, "invoices_status_overdue") => Tone::Warning,
        (ContactHistoryKind::Offer, "offers_status_converted") => Tone::Success,
        (ContactHistoryKind::Trip, _) => Tone::Accent,
        _ => Tone::Neutral,
    }
}

/// History card of the contact detail: four KPIs and the chronological entry list.
fn history_section(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    contact_id: Uuid,
    history: &ContactHistory,
) -> Option<ContactHistoryAction> {
    ui.set_width(ui.available_width());
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::hover());
        Icon::History.draw(ui.painter(), rect, theme.palette.text_muted, 1.6);
        ui.add_space(4.0);
        ui.label(
            RichText::new(texts.get("contacts_history_title"))
                .size(FONT_BODY)
                .family(crate::theme::semibold())
                .color(theme.palette.text),
        );
    });
    ui.add_space(8.0);

    let currency = crate::reports::CURRENCY;
    let revenue_text = Money::from_cents(history.total_revenue_cents).format_localized(currency);
    let revenue = crate::motion::count_text(
        ui.ctx(),
        egui::Id::new(("contacts-history-revenue", contact_id)),
        &revenue_text,
        crate::motion::COUNT_SECONDS,
    );
    let open_text = Money::from_cents(history.open_amount_cents).format_localized(currency);
    let open = crate::motion::count_text(
        ui.ctx(),
        egui::Id::new(("contacts-history-open", contact_id)),
        &open_text,
        crate::motion::COUNT_SECONDS,
    );
    let count_text = history.invoice_count.to_string();
    let count = crate::motion::count_text(
        ui.ctx(),
        egui::Id::new(("contacts-history-count", contact_id)),
        &count_text,
        crate::motion::COUNT_SECONDS,
    );
    let last = history
        .last_activity_millis
        .map(crate::reports::format_date)
        .unwrap_or_else(|| "–".to_string());
    let kpis = [
        (
            texts.get("contacts_history_kpi_revenue"),
            revenue,
            theme.palette.success,
        ),
        (
            texts.get("contacts_history_kpi_open"),
            open,
            theme.palette.warning,
        ),
        (
            texts.get("contacts_history_kpi_invoices"),
            count,
            theme.palette.text,
        ),
        (
            texts.get("contacts_history_kpi_last"),
            last,
            theme.palette.text,
        ),
    ];
    ui.columns(4, |columns| {
        for (column, (label, value, color)) in columns.iter_mut().zip(kpis) {
            egui::Frame::none()
                .fill(theme.palette.surface_muted)
                .rounding(Rounding::same(10.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(column, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(label)
                            .size(11.0)
                            .color(theme.palette.text_muted),
                    );
                    ui.label(
                        RichText::new(value)
                            .size(FONT_BODY)
                            .strong()
                            .family(egui::FontFamily::Monospace)
                            .color(color),
                    );
                });
        }
    });

    ui.add_space(10.0);
    if history.entries.is_empty() {
        empty_state(
            ui,
            theme,
            texts.get("contacts_history_empty_title"),
            texts.get("contacts_history_empty_hint"),
        );
        return None;
    }

    let compact = ui.available_width() < 720.0;
    let mut chosen = None;
    for (index, entry) in history.entries.iter().enumerate() {
        if index > 0 {
            ui.add_space(6.0);
        }
        if let Some(action) = history_row(ui, theme, texts, focus, contact_id, entry, compact) {
            if chosen.is_none() {
                chosen = Some(action);
            }
        }
    }
    chosen
}

/// One clickable history row with a separate "show in list" button.
fn history_row(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    contact_id: Uuid,
    entry: &ContactHistoryEntry,
    compact: bool,
) -> Option<ContactHistoryAction> {
    let tone = history_tone(entry.kind, entry.status_key);
    let amount = Money::from_cents(entry.amount_cents).format_localized(&entry.currency_symbol);
    let date = crate::reports::format_date(entry.date_millis);
    let mut action = None;
    // On a phone panel the button wraps below the row instead of pushing it past the card.
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.spacing_mut().item_spacing.y = 6.0;
        let show_label = texts.get("contacts_history_show_in_list");
        let button_width = ui
            .painter()
            .layout_no_wrap(
                show_label.to_string(),
                egui::FontId::proportional(FONT_BODY),
                theme.palette.text,
            )
            .size()
            .x
            + 28.0;
        let info_width = if compact {
            ui.available_width()
        } else {
            (ui.available_width() - button_width - 8.0).max(180.0)
        };
        let info = ui.allocate_ui_with_layout(
            Vec2::new(info_width, 44.0),
            egui::Layout::left_to_right(Align::Center),
            |ui| {
                egui::Frame::none()
                    .fill(theme.palette.surface_muted)
                    .rounding(Rounding::same(10.0))
                    .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.set_min_height(30.0);
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if compact {
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(texts.get(entry.kind.label_key()))
                                            .size(FONT_SMALL)
                                            .strong()
                                            .color(theme.palette.text_muted),
                                    );
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(entry.number.clone())
                                                .size(FONT_SMALL)
                                                .strong()
                                                .family(egui::FontFamily::Monospace)
                                                .color(theme.palette.text),
                                        )
                                        .truncate(true),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(Align::Center),
                                        |ui| {
                                            ui.label(
                                                RichText::new(amount.clone())
                                                    .size(FONT_SMALL)
                                                    .family(egui::FontFamily::Monospace)
                                                    .color(theme.palette.text),
                                            );
                                        },
                                    );
                                });
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(date.clone())
                                            .size(FONT_SMALL)
                                            .color(theme.palette.text_muted),
                                    );
                                    badge(ui, theme, texts.get(entry.status_key), tone);
                                });
                            });
                        } else {
                            ui.allocate_ui_with_layout(
                                Vec2::new(96.0, 20.0),
                                egui::Layout::left_to_right(Align::Center),
                                |ui| {
                                    badge(
                                        ui,
                                        theme,
                                        texts.get(entry.kind.label_key()),
                                        Tone::Neutral,
                                    );
                                },
                            );
                            let fixed = 96.0 + 78.0 + 100.0 + 112.0 + 5.0 * 8.0;
                            let number_width = (ui.available_width() - fixed).max(70.0);
                            ui.allocate_ui_with_layout(
                                Vec2::new(number_width, 20.0),
                                egui::Layout::left_to_right(Align::Center),
                                |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(entry.number.clone())
                                                .size(FONT_SMALL)
                                                .strong()
                                                .family(egui::FontFamily::Monospace)
                                                .color(theme.palette.text),
                                        )
                                        .truncate(true),
                                    );
                                },
                            );
                            ui.allocate_ui_with_layout(
                                Vec2::new(78.0, 20.0),
                                egui::Layout::left_to_right(Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(date.clone())
                                            .size(FONT_SMALL)
                                            .color(theme.palette.text_muted),
                                    );
                                },
                            );
                            ui.allocate_ui_with_layout(
                                Vec2::new(100.0, 20.0),
                                egui::Layout::right_to_left(Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(amount.clone())
                                            .size(FONT_SMALL)
                                            .family(egui::FontFamily::Monospace)
                                            .color(theme.palette.text),
                                    );
                                },
                            );
                            ui.allocate_ui_with_layout(
                                Vec2::new(112.0, 20.0),
                                egui::Layout::left_to_right(Align::Center),
                                |ui| {
                                    badge(ui, theme, texts.get(entry.status_key), tone);
                                },
                            );
                        }
                    });
            },
        );
        let rect = info.response.rect;
        let id = egui::Id::new(("contacts-history-row", contact_id, entry.kind, entry.id));
        let focused = focus.register(id);
        let response = ui.interact(rect, id, Sense::click());
        if response.clicked() {
            focus.set_focus(Some(id));
        }
        if response.hovered() || focused {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            ui.painter().rect_stroke(
                rect.shrink(0.5),
                Rounding::same(10.0),
                Stroke::new(1.0_f32, theme.accent.border),
            );
        }
        if focused {
            focus.ring(ui, theme, rect);
        }
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, entry.number.clone()));
        if response.clicked() || focus.activate(id) {
            action = Some(ContactHistoryAction::Open {
                kind: entry.kind,
                id: entry.id,
            });
        }
        let button_id = egui::Id::new(("contacts-history-list", contact_id, entry.kind, entry.id));
        if button_with_id(
            ui,
            theme,
            focus,
            button_id,
            show_label,
            ButtonVariant::Secondary,
        )
        .activated
        {
            action = Some(ContactHistoryAction::ShowInList {
                kind: entry.kind,
                query: entry.search_text.clone(),
            });
        }
    });
    action
}

/// Writes the localized name of a suggestion into the draft, as selecting it in the legacy modal
/// does, and closes the list.
fn apply_country_suggestion(
    state: &mut ContactsState,
    country: &'static Country,
    language: Language,
) {
    state.draft.country = country.localized_name(language).to_string();
    state.country_open = false;
}

/// Keyboard control of the open country list, like the legacy modal: the arrows move the
/// highlight and Enter takes it. Escape is handled by the screen, which closes the list first.
fn country_keys(ctx: &egui::Context, state: &mut ContactsState, texts: &UiTexts) {
    let language = texts.language();
    let matches = search_countries(&state.draft.country, language);
    if matches.is_empty() {
        return;
    }

    let (down, up, enter) = ctx.input(|input| {
        (
            input.key_pressed(egui::Key::ArrowDown),
            input.key_pressed(egui::Key::ArrowUp),
            input.key_pressed(egui::Key::Enter),
        )
    });
    if down {
        state.country_active = (state.country_active + 1) % matches.len();
    }
    if up {
        state.country_active = if state.country_active == 0 {
            matches.len() - 1
        } else {
            state.country_active - 1
        };
    }
    if enter {
        let index = state.country_active.min(matches.len() - 1);
        apply_country_suggestion(state, matches[index], language);
    }
}

/// Suggestion list under the country field: flag, localized name, prefix hits first.
fn country_suggestions(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    state: &mut ContactsState,
) {
    let language = texts.language();
    let matches = search_countries(&state.draft.country, language);
    if matches.is_empty() {
        return;
    }

    ui.add_space(4.0);
    card(ui, theme, |ui| {
        ui.label(
            RichText::new(texts.get("contacts_country_suggestions"))
                .size(FONT_SMALL)
                .strong()
                .color(theme.palette.text_muted),
        );
        let active = state.country_active.min(matches.len() - 1);
        let mut chosen = None;
        for (index, country) in matches.iter().enumerate() {
            let label = format!("{} {}", country.flag, country.localized_name(language));
            if ui
                .selectable_label(index == active, RichText::new(label).size(FONT_SMALL))
                .clicked()
            {
                chosen = Some(*country);
            }
        }
        if let Some(country) = chosen {
            apply_country_suggestion(state, country, language);
        }
    });
}

fn form_view(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ContactsState,
    store: &Store,
    now: i64,
) {
    let editing = state.selected.is_some();
    let title = if editing {
        texts.get("contacts_edit_title")
    } else {
        texts.get("contacts_new_title")
    };
    let subtitle = texts.get("contacts_subtitle").to_string();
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
            texts.get("contacts_name"),
            texts.get("contacts_name_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.company,
            texts.get("contacts_company"),
            texts.get("contacts_company_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.email,
            texts.get("contacts_email"),
            texts.get("contacts_email_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.phone,
            texts.get("contacts_phone"),
            texts.get("contacts_phone_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.street,
            texts.get("contacts_street"),
            texts.get("contacts_street_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.zip,
            texts.get("contacts_zip"),
            texts.get("contacts_zip_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.city,
            texts.get("contacts_city"),
            texts.get("contacts_city_hint"),
            None,
        );
        ui.add_space(6.0);
        // Country is free text with the legacy suggestion list, not a closed select.
        let country = text_field(
            ui,
            theme,
            focus,
            &mut state.draft.country,
            texts.get("contacts_country"),
            texts.get("contacts_country_hint"),
            None,
        );
        if country.response.changed() || country.response.clicked() {
            state.country_open = true;
            state.country_active = 0;
        }
        if state.country_open {
            country_keys(ui.ctx(), state, texts);
        }
        if state.country_open {
            country_suggestions(ui, theme, texts, state);
        }
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.tax_id,
            texts.get("contacts_tax_id"),
            texts.get("contacts_tax_id_hint"),
            None,
        );
        ui.add_space(6.0);
        text_field(
            ui,
            theme,
            focus,
            &mut state.draft.notes,
            texts.get("contacts_notes"),
            texts.get("contacts_notes_hint"),
            None,
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(texts.get("contacts_type"))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
        let labels: [&str; 4] = std::array::from_fn(|index| texts.get(TYPE_KEYS[index]));
        select(
            ui,
            theme,
            focus,
            &mut state.type_popup,
            "socdof-contact-type",
            &mut state.draft.contact_type,
            &labels,
        );

        // Contact persons ("sub-contacts") of a company, edited in place.
        ui.add_space(12.0);
        ui.label(
            RichText::new(texts.get("contacts_persons_title"))
                .size(FONT_SMALL)
                .strong()
                .color(theme.palette.text_muted),
        );
        if state.draft.persons.is_empty() {
            ui.label(
                RichText::new(texts.get("contacts_persons_empty"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
        }
        let mut remove_person = None;
        let mut set_primary = None;
        for index in 0..state.draft.persons.len() {
            let person = &mut state.draft.persons[index];
            ui.add_space(6.0);
            // Equal columns: a `text_field` fills the width it is given, so the first field of a
            // plain row left the second one a few pixels wide.
            ui.columns(2, |columns| {
                text_field(
                    &mut columns[0],
                    theme,
                    focus,
                    &mut person.first_name,
                    texts.get("contacts_person_first"),
                    "",
                    None,
                );
                text_field(
                    &mut columns[1],
                    theme,
                    focus,
                    &mut person.last_name,
                    texts.get("contacts_person_last"),
                    "",
                    None,
                );
            });
            ui.columns(2, |columns| {
                text_field(
                    &mut columns[0],
                    theme,
                    focus,
                    &mut person.email,
                    texts.get("contacts_person_email"),
                    "",
                    None,
                );
                text_field(
                    &mut columns[1],
                    theme,
                    focus,
                    &mut person.phone,
                    texts.get("contacts_person_phone"),
                    "",
                    None,
                );
            });
            ui.columns(2, |columns| {
                text_field(
                    &mut columns[0],
                    theme,
                    focus,
                    &mut person.role,
                    texts.get("contacts_person_role"),
                    "",
                    None,
                );
                columns[1].horizontal_wrapped(|ui| {
                    if person.is_primary {
                        badge(
                            ui,
                            theme,
                            texts.get("contacts_person_primary"),
                            Tone::Accent,
                        );
                    } else if button(
                        ui,
                        theme,
                        focus,
                        texts.get("contacts_person_primary"),
                        ButtonVariant::Ghost,
                    )
                    .activated
                    {
                        set_primary = Some(index);
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("contacts_person_remove"),
                        ButtonVariant::Danger,
                    )
                    .activated
                    {
                        remove_person = Some(index);
                    }
                });
            });
        }
        if let Some(index) = set_primary {
            for (position, person) in state.draft.persons.iter_mut().enumerate() {
                person.is_primary = position == index;
            }
        }
        if let Some(index) = remove_person {
            state.draft.persons.remove(index);
            let has_primary = state.draft.persons.iter().any(|person| person.is_primary);
            if !has_primary {
                if let Some(first) = state.draft.persons.first_mut() {
                    first.is_primary = true;
                }
            }
        }
        ui.add_space(6.0);
        if button(
            ui,
            theme,
            focus,
            texts.get("contacts_person_add"),
            ButtonVariant::Ghost,
        )
        .activated
        {
            let suffix = Uuid::new_v4().simple().to_string();
            let id = ContactPerson::draft_id(now, &suffix[..5]);
            let primary = state.draft.persons.is_empty();
            state.draft.persons.push(ContactPerson::draft(id, primary));
        }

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
                texts.get("contacts_save"),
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
                texts.get("contacts_cancel"),
                ButtonVariant::Ghost,
            )
            .activated
            {
                cancel = true;
            }
        });
    });

    if save && state.save(store, now).is_err() {
        state.error = Some("contacts_error_save");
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

    fn seeded() -> (Store, ContactsState, UiTexts) {
        let store = Store::open_in_memory().expect("store");
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        seed_sample(&store, &texts).expect("seed");
        let mut state = ContactsState::new();
        state.refresh(&store).expect("refresh");
        (store, state, texts)
    }

    fn render(state: &mut ContactsState, store: &Store) -> String {
        let ctx = crate::theme::headless_context();
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        let theme = Theme::new(Appearance::Light, "indigo");
        let mut focus = FocusState::default();
        // Two frames: egui settles scroll areas and text layout on the second pass.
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
                contacts(ctx, &theme, &texts, &mut focus, state, store, SAMPLE_NOW_MS);
            }));
        }
        crate::snapshot::signature(&output.expect("contacts frame")).join("\n")
    }

    #[test]
    fn creates_edits_and_deletes_a_contact() {
        let store = Store::open_in_memory().expect("store");
        let mut state = ContactsState::new();
        state.refresh(&store).expect("refresh");
        assert!(state.contacts.is_empty());

        state.start_new();
        state.draft.name = "Muster GmbH".to_string();
        state.draft.company = "Muster GmbH".to_string();
        state.draft.email = "info@example.com".to_string();
        state.draft.city = "Bozen".to_string();
        state.save(&store, SAMPLE_NOW_MS).expect("insert");

        assert!(state.error.is_none());
        assert_eq!(state.view, ContactsView::Detail);
        assert_eq!(store.contact_count().expect("count"), 1);
        let id = store.list_contacts().expect("list")[0].id;
        assert_eq!(state.selected, Some(id));

        state.start_edit();
        state.draft.name = "Muster AG".to_string();
        state.save(&store, SAMPLE_NOW_MS + 1).expect("update");
        let stored = store.find_contact(id).expect("find").expect("contact");
        assert_eq!(stored.name.as_deref(), Some("Muster AG"));
        assert_eq!(stored.updated_at, SAMPLE_NOW_MS + 1);

        state.delete_selected(&store).expect("delete");
        assert_eq!(store.contact_count().expect("count"), 0);
        assert_eq!(state.view, ContactsView::List);
        assert_eq!(state.selected, None);
    }

    #[test]
    fn batch_creation_inserts_only_named_rows_atomically() {
        let store = Store::open_in_memory().expect("store");
        let mut state = ContactsState::new();
        state.start_batch();
        state.batch_drafts[0].name = "Ada Lovelace".to_string();
        state.batch_drafts[0].email = "ada@example.org".to_string();
        state.batch_drafts[1].company = "Analytical Engines".to_string();
        state.batch_drafts[1].contact_type = 1;
        state.batch_drafts[2].phone = "+441234567".to_string();

        state
            .save_batch(&store, SAMPLE_NOW_MS)
            .expect("batch insert");

        let contacts = store.list_contacts().expect("contacts");
        assert_eq!(
            contacts.len(),
            2,
            "a row without name or company is skipped"
        );
        assert_eq!(contacts[0].display_name(), "Ada Lovelace");
        assert_eq!(
            contacts[1].company_name.as_deref(),
            Some("Analytical Engines")
        );
        assert_eq!(contacts[1].contact_type, ContactType::Vendor);
        assert!(!state.batch_open);
        assert!(state.batch_drafts.is_empty());
    }

    #[test]
    fn refresh_removes_only_legacy_placeholder_emails() {
        let store = Store::open_in_memory().expect("store");
        let mut legacy = Contact::new(ContactKind::Person, 1);
        legacy.name = Some("Legacy contact".to_string());
        legacy.email = Some("old@import.local".to_string());
        store.insert_contact(&legacy).expect("legacy insert");
        let mut valid = Contact::new(ContactKind::Person, 2);
        valid.name = Some("Real contact".to_string());
        valid.email = Some("real@example.org".to_string());
        store.insert_contact(&valid).expect("valid insert");

        let mut state = ContactsState::new();
        state.refresh(&store).expect("refresh");

        let stored_legacy = store
            .find_contact(legacy.id)
            .expect("find")
            .expect("legacy");
        let stored_valid = store.find_contact(valid.id).expect("find").expect("valid");
        assert_eq!(stored_legacy.email, None);
        assert_eq!(stored_valid.email.as_deref(), Some("real@example.org"));
    }

    #[test]
    fn keeps_the_address_through_the_draft() {
        let mut contact = Contact::new(ContactKind::Company, 0);
        contact.company_name = Some("AlpenTech".to_string());
        contact.street = Some("Bahnhofstrasse 1".to_string());
        contact.zip = Some("8001".to_string());
        contact.city = Some("Zürich".to_string());
        contact.country = Some("Schweiz".to_string());

        let mut draft = ContactDraft::from_contact(&contact);
        assert_eq!(draft.country, "Schweiz");
        draft.street = " Bahnhofstrasse 2 ".to_string();
        draft.tax_id = "CHE-123.456".to_string();
        draft.notes = "Stammkunde".to_string();

        let saved = draft.to_contact(Some(&contact), 5);
        assert_eq!(saved.country.as_deref(), Some("Schweiz"));
        assert_eq!(saved.street.as_deref(), Some("Bahnhofstrasse 2"));
        assert_eq!(saved.tax_id.as_deref(), Some("CHE-123.456"));
        assert_eq!(saved.notes.as_deref(), Some("Stammkunde"));
    }

    #[test]
    fn new_contacts_start_with_the_legacy_default_country() {
        let mut state = ContactsState::new();
        state.start_new();
        assert_eq!(state.draft.country, DEFAULT_COUNTRY);
        assert!(!state.country_open);
    }

    #[test]
    fn country_suggestions_write_the_localized_name() {
        let mut state = ContactsState::new();
        state.start_new();
        state.draft.country = "schweiz".to_string();
        let found = search_countries(&state.draft.country, Language::En);
        assert_eq!(found[0].code, "CH");
        apply_country_suggestion(&mut state, found[0], Language::En);
        assert_eq!(state.draft.country, "Switzerland");
        assert!(!state.country_open);

        // A free-text country survives the save untouched, like the legacy input.
        state.draft.country = "Mittelreich".to_string();
        let saved = state.draft.to_contact(None, 1);
        assert_eq!(saved.country.as_deref(), Some("Mittelreich"));

        // Deleting the value persists no country at all.
        state.draft.country = "   ".to_string();
        let saved = state.draft.to_contact(None, 2);
        assert_eq!(saved.country, None);
    }

    fn press_key(state: &mut ContactsState, store: &Store, key: egui::Key) {
        let text = UiTexts::embedded(Language::De).expect("catalogue");
        let theme = Theme::new(Appearance::Light, "indigo");
        let mut focus = FocusState::default();
        let ctx = crate::theme::headless_context();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(900.0, 1600.0),
            )),
            events: vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            contacts(ctx, &theme, &text, &mut focus, state, store, SAMPLE_NOW_MS);
        });
    }

    #[test]
    fn country_list_follows_the_keyboard() {
        let store = Store::open_in_memory().expect("store");
        let mut state = ContactsState::new();
        state.start_new();
        state.draft.country = "sch".to_string();
        state.country_open = true;

        let matches = search_countries("sch", Language::De);
        assert!(
            matches.len() > 1,
            "the test query matches several countries"
        );

        press_key(&mut state, &store, egui::Key::ArrowDown);
        assert_eq!(state.country_active, 1);
        assert!(state.country_open, "moving does not close the list");

        press_key(&mut state, &store, egui::Key::Enter);
        assert_eq!(
            state.draft.country,
            matches[1].localized_name(Language::De),
            "Enter takes the highlighted row"
        );
        assert!(!state.country_open);

        // Escape closes the list without touching the value.
        state.draft.country = "sch".to_string();
        state.country_open = true;
        state.country_active = 0;
        press_key(&mut state, &store, egui::Key::Escape);
        assert!(!state.country_open);
        assert_eq!(state.draft.country, "sch");
        assert_eq!(state.view, ContactsView::Form);

        // The arrow up from the first row wraps to the last one.
        state.country_open = true;
        state.country_active = 0;
        press_key(&mut state, &store, egui::Key::ArrowUp);
        assert_eq!(
            state.country_active,
            search_countries("sch", Language::De).len() - 1
        );
    }

    #[test]
    fn keeps_contact_persons_through_the_draft() {
        let mut contact = Contact::new(ContactKind::Company, 0);
        contact.company_name = Some("AlpenTech".to_string());
        let mut person = ContactPerson::draft(ContactPerson::draft_id(0, "a1"), true);
        person.first_name = "Anna".to_string();
        person.last_name = " Weber ".to_string();
        person.role = "Einkauf".to_string();
        contact.add_contact_person(person);

        let mut draft = ContactDraft::from_contact(&contact);
        assert_eq!(draft.persons.len(), 1);
        assert!(draft.persons[0].is_primary);
        draft
            .persons
            .push(ContactPerson::draft("cp_blank".to_string(), false));

        let saved = draft.to_contact(Some(&contact), 5);
        assert_eq!(
            saved.contact_persons.len(),
            1,
            "the blank person is dropped"
        );
        assert_eq!(saved.contact_persons[0].last_name, "Weber");
        assert!(saved.contact_persons[0].is_primary);
        assert_eq!(
            saved.contact_person_summary().as_deref(),
            Some("Anna Weber (Einkauf)")
        );
    }

    #[test]
    fn rejects_an_invalid_email_before_writing() {
        let store = Store::open_in_memory().expect("store");
        let mut state = ContactsState::new();
        state.start_new();
        state.draft.name = "Muster GmbH".to_string();
        state.draft.email = "not-an-email".to_string();
        state
            .save(&store, SAMPLE_NOW_MS)
            .expect("validation returns ok");

        assert_eq!(state.error, Some("error_invalid_email"));
        assert_eq!(state.view, ContactsView::Form);
        assert_eq!(store.contact_count().expect("count"), 0);
    }

    #[test]
    fn search_filters_the_list_through_the_store() {
        let (store, mut state, _texts) = seeded();
        assert_eq!(state.contacts.len(), 3);

        let target = state.contacts[0].display_name();
        state.query = target.clone();
        state.refresh(&store).expect("search");

        assert_eq!(state.contacts.len(), 1);
        assert_eq!(state.contacts[0].display_name(), target);
    }

    #[test]
    fn renders_the_list_the_detail_and_the_form() {
        let (store, mut state, texts) = seeded();

        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("contacts_title")));
        assert!(painted.contains(texts.get("contacts_sample_company")));
        assert!(painted.contains(texts.get("contacts_new")));

        let id = state.contacts[0].id;
        state.select(id);
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("contacts_edit")));
        assert!(painted.contains(texts.get("contacts_delete")));

        state.start_edit();
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("contacts_save")));
        assert!(painted.contains(texts.get("contacts_type")));
        assert!(painted.contains(texts.get("contacts_country")));
    }

    #[test]
    fn import_file_sniffs_csv_delimiters_and_vcard() {
        let (_store, mut state, _texts) = seeded();
        apply_import_file(
            &mut state,
            "kontakte.csv",
            "First Name;E-mail Address;Notes\nAda;ada@example.org;'x'\n",
            SAMPLE_NOW_MS,
        );
        assert_eq!(state.import_preview.len(), 1);
        assert_eq!(
            state.import_preview[0].email.as_deref(),
            Some("ada@example.org")
        );
        assert_eq!(state.import_file_name, "kontakte.csv");
        assert_eq!(state.import_target_type, 3);
        assert!(state.import_open);
        assert!(state.error.is_none());

        // Comma-sniffed CSV goes through the same shared helper.
        apply_import_file(
            &mut state,
            "komma.csv",
            "First Name,E-mail Address\nBerta,berta@example.org\n",
            SAMPLE_NOW_MS,
        );
        assert_eq!(state.import_preview.len(), 1);
        assert_eq!(
            state.import_preview[0].email.as_deref(),
            Some("berta@example.org")
        );

        // A .vcf name selects the vCard parser.
        apply_import_file(
            &mut state,
            "karte.vcf",
            "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Clara Karte\r\nEMAIL:clara@example.com\r\nEND:VCARD\r\n",
            SAMPLE_NOW_MS,
        );
        assert_eq!(state.import_preview.len(), 1);
        assert_eq!(
            state.import_preview[0].email.as_deref(),
            Some("clara@example.com")
        );

        // A file without contacts is reported, not opened as an empty preview.
        state.import_open = false;
        apply_import_file(
            &mut state,
            "leer.csv",
            "First Name;E-mail Address\n",
            SAMPLE_NOW_MS,
        );
        assert_eq!(state.error, Some("contacts_import_empty"));
        assert!(!state.import_open);
    }

    #[test]
    fn seeding_is_idempotent() {
        let (store, _state, texts) = seeded();
        seed_sample(&store, &texts).expect("second seed");
        assert_eq!(store.contact_count().expect("count"), 3);
    }

    fn history_store() -> (Store, Contact, Uuid, Uuid, Uuid) {
        use socdof_core::domain::fleet::{FleetTrip, FleetVehicle};
        use socdof_core::domain::invoice::{Invoice, InvoiceLine, InvoiceStatus};
        use socdof_core::domain::offer::{Offer, OfferStatus};
        use socdof_core::money::Money;

        let store = Store::open_in_memory().expect("store");
        let mut contact = Contact::new(ContactKind::Company, SAMPLE_NOW_MS);
        contact.name = Some("Verlauf GmbH".to_string());
        contact.company_name = contact.name.clone();
        store.insert_contact(&contact).expect("contact");
        let line = InvoiceLine {
            description: "Beratung".to_string(),
            quantity_milli: 1_000,
            unit_price: Money::from_cents(10_000),
            tax_rate_bp: 1_900,
            discount_bp: 0,
            product_id: None,
        };
        let make_invoice = |number: &str, status: InvoiceStatus, issued_at: i64| Invoice {
            id: Uuid::new_v4(),
            number: number.to_string(),
            contact_id: contact.id,
            status,
            issued_at,
            due_at: issued_at + 14 * 86_400_000,
            currency_symbol: "€".to_string(),
            note: None,
            tax_total_override_cents: None,
            subject: None,
            sdi: Default::default(),
            channel: Default::default(),
            lines: vec![line.clone()],
        };
        let invoice = make_invoice("INV/2026/0001", InvoiceStatus::Paid, 1_796_000_000_000);
        store.insert_invoice(&invoice).expect("invoice");
        store
            .insert_invoice(&make_invoice(
                "INV/2026/0002",
                InvoiceStatus::Sent,
                1_796_100_000_000,
            ))
            .expect("invoice");
        store
            .insert_invoice(&make_invoice(
                "INV/2026/0003",
                InvoiceStatus::Overdue,
                1_796_200_000_000,
            ))
            .expect("invoice");
        let offer = Offer {
            id: Uuid::new_v4(),
            number: "ANG/2026/0001".to_string(),
            contact_id: contact.id,
            status: OfferStatus::Draft,
            issued_at: 1_796_300_000_000,
            valid_until: 1_797_000_000_000,
            currency_symbol: "€".to_string(),
            subject: None,
            note: None,
            converted_invoice_id: None,
            converted_invoice_number: None,
            lines: vec![line],
        };
        store.insert_offer(&offer).expect("offer");
        let vehicle = FleetVehicle {
            id: Uuid::new_v4(),
            license_plate: "BZ 101".to_string(),
            make: "VW".to_string(),
            model: "Bus".to_string(),
            vehicle_type: "van".to_string(),
            fuel_type: "diesel".to_string(),
            vin: String::new(),
            current_odometer: 1_000,
            assigned_driver: "Ada".to_string(),
            contact_id: Some(contact.id),
            year: Some(2020),
            next_inspection_due: String::new(),
            notes: String::new(),
            status: "active".to_string(),
            created_at: SAMPLE_NOW_MS,
        };
        store.insert_fleet_vehicle(&vehicle).expect("vehicle");
        let trip = FleetTrip {
            id: Uuid::new_v4(),
            vehicle_id: vehicle.id,
            vehicle_plate: "BZ 101".to_string(),
            driver: "Ada".to_string(),
            date: "2026-12-12".to_string(),
            start_time: "08:00".to_string(),
            end_time: "09:00".to_string(),
            start_location: "Büro".to_string(),
            end_location: "Kunde".to_string(),
            purpose: "business".to_string(),
            reason: "Besuch".to_string(),
            customer_name: "Verlauf GmbH".to_string(),
            contact_id: None,
            start_km: 1_000,
            end_km: 1_050,
            distance_km: 50,
            notes: String::new(),
            created_at: SAMPLE_NOW_MS,
        };
        store.insert_fleet_trip(&trip).expect("trip");
        (store, contact, invoice.id, offer.id, trip.id)
    }

    #[test]
    fn history_shows_entries_kpis_and_a_clean_empty_state() {
        let (store, contact, _invoice, _offer, _trip) = history_store();
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        let mut state = ContactsState::new();
        state.refresh(&store).expect("refresh");
        state.select(contact.id);
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("contacts_history_title")));
        assert!(painted.contains(texts.get("contacts_history_kpi_revenue")));
        assert!(painted.contains("119,00 €"));
        assert!(painted.contains("238,00 €"));
        assert!(painted.contains(texts.get("contacts_history_kpi_invoices")));
        assert!(painted.contains(texts.get("contacts_history_kpi_last")));
        assert!(painted.contains("INV/2026/0001"));
        assert!(painted.contains("ANG/2026/0001"));
        assert!(painted.contains("BZ 101"));
        assert!(painted.contains("15,00 €"));
        assert!(painted.contains(texts.get("fleet_purpose_business")));
        let newest = painted.find("BZ 101").expect("trip row");
        let older = painted.find("INV/2026/0001").expect("invoice row");
        assert!(newest < older, "newest entry is painted first");
        assert!(painted.contains("12.12.2026"));

        // A contact without documents or trips keeps a clear empty state.
        let store = Store::open_in_memory().expect("store");
        let mut lonely = Contact::new(ContactKind::Person, SAMPLE_NOW_MS);
        lonely.name = Some("Ohne Verlauf".to_string());
        store.insert_contact(&lonely).expect("contact");
        let mut state = ContactsState::new();
        state.refresh(&store).expect("refresh");
        state.select(lonely.id);
        let painted = render(&mut state, &store);
        assert!(painted.contains(texts.get("contacts_history_empty_title")));
        assert!(painted.contains(texts.get("contacts_history_empty_hint")));
    }

    #[test]
    fn history_rows_open_by_enter_and_show_in_list_uses_the_search_text() {
        let (store, contact, invoice, offer, _trip) = history_store();
        let mut state = ContactsState::new();
        state.refresh(&store).expect("refresh");
        state.select(contact.id);
        let text = UiTexts::embedded(Language::De).expect("catalogue");
        let theme = Theme::new(Appearance::Light, "indigo");
        let ctx = crate::theme::headless_context();
        let mut focus = FocusState::default();

        let row_id = egui::Id::new((
            "contacts-history-row",
            contact.id,
            ContactHistoryKind::Invoice,
            invoice,
        ));
        focus.set_focus(Some(row_id));
        let input = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1000.0, 1800.0),
            )),
            events: vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::default(),
            }],
            ..Default::default()
        };
        let _ = ctx.run(input(), |ctx| {
            focus.begin_frame(ctx);
            contacts(
                ctx,
                &theme,
                &text,
                &mut focus,
                &mut state,
                &store,
                SAMPLE_NOW_MS,
            );
        });
        assert_eq!(
            state.history_action,
            Some(ContactHistoryAction::Open {
                kind: ContactHistoryKind::Invoice,
                id: invoice,
            })
        );

        // The button next to the row asks the shell to filter the owning list.
        state.history_action = None;
        let offer_button = egui::Id::new((
            "contacts-history-list",
            contact.id,
            ContactHistoryKind::Offer,
            offer,
        ));
        focus.set_focus(Some(offer_button));
        let _ = ctx.run(input(), |ctx| {
            focus.begin_frame(ctx);
            contacts(
                ctx,
                &theme,
                &text,
                &mut focus,
                &mut state,
                &store,
                SAMPLE_NOW_MS,
            );
        });
        assert_eq!(
            state.history_action,
            Some(ContactHistoryAction::ShowInList {
                kind: ContactHistoryKind::Offer,
                query: "ANG/2026/0001".to_string(),
            })
        );
    }
}
