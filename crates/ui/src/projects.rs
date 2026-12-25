//! Native project portfolio and task management.
//!
//! The screen uses the same project/task records and validation as the shared core store. It keeps
//! integer cents and thousandths of an hour in the domain layer, so the UI never rounds persisted
//! business values through floating point.

use egui::{Context, RichText};
use socdof_core::domain::contact::Contact;
use socdof_core::domain::invoice::{Invoice, InvoiceLine, InvoiceStatus};
use socdof_core::domain::project::{
    default_code, iso_date, metrics, Project, ProjectTask, DEFAULT_HOURLY_RATE_CENTS,
};
use socdof_core::domain::settings::Language;
use socdof_core::money::Money;
use socdof_core::store::Store;
use uuid::Uuid;

use crate::components::{
    badge, button, button_with_id, card, search_field_reserved, ButtonVariant, Tone,
};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::theme::Theme;
use crate::tokens::FONT_SMALL;

/// Main view of the project portfolio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProjectsView {
    /// Project list with selected project details.
    #[default]
    Portfolio,
    /// Tasks grouped by Kanban status.
    Kanban,
    /// Flat task list across projects.
    Tasks,
}

/// Editable state of the project portfolio.
#[derive(Debug, Clone)]
pub struct ProjectsState {
    /// Projects currently loaded from SQLite.
    pub projects: Vec<Project>,
    /// Tasks currently loaded from SQLite.
    pub tasks: Vec<ProjectTask>,
    /// Contacts available for linking a customer to a project.
    pub contacts: Vec<Contact>,
    /// Selected project.
    pub selected: Option<Uuid>,
    /// Search filter.
    pub query: String,
    /// Selected portfolio view.
    pub view: ProjectsView,
    /// Optional project status filter (`all` disables it).
    pub status_filter: String,
    /// Optional project category filter (`all` disables it).
    pub category_filter: String,
    /// Project form draft.
    pub draft: Option<Project>,
    /// Whether the current project draft is a new record.
    pub draft_is_new: bool,
    /// Task form draft.
    pub task_draft: Option<ProjectTask>,
    /// Whether the current task draft is a new record.
    pub task_is_new: bool,
    /// Project delete confirmation.
    pub confirm_delete: bool,
    /// Project whose card asked for the delete confirmation.
    pub pending_delete: Option<Uuid>,
    /// Last error.
    pub error: Option<String>,
    /// Last success message.
    pub status: Option<String>,
    /// Invoice created from billable project tasks; the host opens it in Invoices.
    pub created_invoice: Option<Uuid>,
    /// Request to return to the desktop.
    pub back: bool,
}

impl Default for ProjectsState {
    fn default() -> Self {
        Self {
            projects: Vec::new(),
            tasks: Vec::new(),
            contacts: Vec::new(),
            selected: None,
            query: String::new(),
            view: ProjectsView::Portfolio,
            status_filter: "all".to_string(),
            category_filter: "all".to_string(),
            draft: None,
            draft_is_new: false,
            task_draft: None,
            task_is_new: false,
            confirm_delete: false,
            pending_delete: None,
            error: None,
            status: None,
            created_invoice: None,
            back: false,
        }
    }
}

impl ProjectsState {
    /// Creates an empty project screen.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reloads projects and tasks from the persistent store.
    pub fn refresh(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        self.projects = store.projects()?;
        self.tasks = store.project_tasks_all()?;
        self.contacts = store.list_contacts()?;
        if self
            .selected
            .is_some_and(|id| !self.projects.iter().any(|p| p.id == id))
        {
            self.selected = None;
        }
        Ok(())
    }

    /// Clears transient state and reloads the current portfolio.
    pub fn reset_for_open(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        self.query.clear();
        self.view = ProjectsView::Portfolio;
        self.status_filter = "all".to_string();
        self.category_filter = "all".to_string();
        self.draft = None;
        self.task_draft = None;
        self.confirm_delete = false;
        self.error = None;
        self.status = None;
        self.created_invoice = None;
        self.back = false;
        self.refresh(store)
    }

    /// Starts a new project with the same suggested code and hourly rate as the legacy module.
    pub fn start_new(&mut self, now: i64) {
        let year = iso_date(now)
            .split('-')
            .next()
            .and_then(|value| value.parse::<i64>().ok())
            .unwrap_or(1970);
        let contact = self.contacts.first();
        self.draft = Some(Project {
            id: Uuid::new_v4(),
            title: String::new(),
            code: default_code(year, self.projects.len()),
            description: String::new(),
            contact_id: contact.map(|contact| contact.id),
            client_name: contact.map(Contact::display_name).unwrap_or_default(),
            category: "client_work".to_string(),
            status: "active".to_string(),
            priority: "medium".to_string(),
            budget_cents: 250_000,
            hourly_rate_cents: DEFAULT_HOURLY_RATE_CENTS,
            start_date: iso_date(now),
            deadline: String::new(),
            color: "#4f46e5".to_string(),
            created_at: now,
            updated_at: now,
        });
        self.draft_is_new = true;
        self.error = None;
        self.status = None;
    }

    /// Opens an existing project for editing.
    pub fn start_edit(&mut self) {
        if let Some(project) = self.current().cloned() {
            self.draft = Some(project);
            self.draft_is_new = false;
            self.error = None;
            self.status = None;
        }
    }

    /// Opens the edit form of one project without selecting it in the portfolio.
    pub fn start_edit_project(&mut self, id: Uuid) {
        if let Some(project) = self
            .projects
            .iter()
            .find(|project| project.id == id)
            .cloned()
        {
            self.draft = Some(project);
            self.draft_is_new = false;
            self.error = None;
            self.status = None;
        }
    }

    /// Deletes one project after its card asked for the confirmation.
    pub fn delete_project(&mut self, store: &Store, id: Uuid) -> socdof_core::CoreResult<()> {
        store.delete_project(id)?;
        self.pending_delete = None;
        if self.selected == Some(id) {
            self.selected = None;
        }
        self.confirm_delete = false;
        self.status = Some("projects_deleted".to_string());
        self.refresh(store)
    }

    /// Cancels the project editor without writing to SQLite.
    pub fn cancel_edit(&mut self) {
        self.draft = None;
        self.error = None;
    }

    /// Saves a validated project and refreshes the portfolio.
    pub fn save(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let Some(mut project) = self.draft.clone() else {
            return Ok(());
        };
        project.normalize();
        if let Some(contact_id) = project.contact_id {
            if let Some(contact) = self
                .contacts
                .iter()
                .find(|contact| contact.id == contact_id)
            {
                project.client_name = contact.display_name();
            }
        }
        project.updated_at = now;
        project
            .validate()
            .map_err(socdof_core::CoreError::Validation)?;
        if self.draft_is_new {
            store.insert_project(&project)?;
        } else {
            store.update_project(&project)?;
        }
        self.selected = Some(project.id);
        self.draft = None;
        self.error = None;
        self.status = Some("projects_saved".to_string());
        self.refresh(store)
    }

    /// Deletes the selected project and all of its tasks through the core store.
    pub fn delete_selected(&mut self, store: &Store) -> socdof_core::CoreResult<()> {
        let Some(id) = self.selected else {
            return Ok(());
        };
        store.delete_project(id)?;
        self.selected = None;
        self.confirm_delete = false;
        self.status = Some("projects_deleted".to_string());
        self.refresh(store)
    }

    /// Exports the complete portfolio using the shared core CSV format.
    pub fn export_csv(&self, path: &std::path::Path) -> socdof_core::CoreResult<u64> {
        let content = socdof_core::domain::project::csv(&self.projects, &self.tasks);
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            std::fs::create_dir_all(parent)?;
        }
        // Write beside the target and rename afterwards, so a failed write never leaves a half
        // exported file in place of the previous one.
        let mut temporary = path.to_path_buf();
        temporary.set_extension("csv.part");
        if let Err(error) = std::fs::write(&temporary, content.as_bytes()) {
            let _ = std::fs::remove_file(&temporary);
            return Err(error.into());
        }
        if std::fs::rename(&temporary, path).is_err() {
            // Windows refuses to rename over an existing file; fall back to a direct write and
            // remove the temporary copy either way.
            let fallback = std::fs::write(path, content.as_bytes());
            let _ = std::fs::remove_file(&temporary);
            fallback?;
        }
        Ok(content.len() as u64)
    }

    /// Creates a draft invoice from billable, logged tasks using the same template defaults
    /// and tax calculation as the desktop command path.
    pub fn create_invoice(
        &mut self,
        store: &Store,
        project_id: Uuid,
        now: i64,
    ) -> socdof_core::CoreResult<Uuid> {
        let project = store
            .project(project_id)?
            .ok_or_else(|| socdof_core::CoreError::NotFound(project_id.to_string()))?;
        let contact_id = project.contact_id.ok_or_else(|| {
            socdof_core::CoreError::Validation("project_contact_required".to_string())
        })?;
        if store.find_contact(contact_id)?.is_none() {
            return Err(socdof_core::CoreError::Validation(
                "project_contact_unknown".to_string(),
            ));
        }
        let tasks = store.project_tasks(project_id)?;
        let billable: Vec<_> = tasks
            .into_iter()
            .filter(|task| task.billable && task.logged_hours_milli > 0)
            .collect();
        if billable.is_empty() {
            return Err(socdof_core::CoreError::Validation(
                "project_billable_tasks_required".to_string(),
            ));
        }

        let company = store.company_profile()?;
        let template = socdof_core::invoice_template::active(store)?;
        let rate = if project.hourly_rate_cents == 0 {
            DEFAULT_HOURLY_RATE_CENTS
        } else {
            project.hourly_rate_cents
        };
        // The number comes from the reference series (`INV/YYYY/NNNN`) and is allocated together
        // with the insert, so it can never collide with another writer.
        let invoice = store.insert_invoice_numbered(now, |number| Invoice {
            id: Uuid::new_v4(),
            number,
            contact_id,
            status: InvoiceStatus::Draft,
            issued_at: now,
            due_at: now + template.due_days.max(0) * 86_400_000,
            currency_symbol: company.currency,
            note: Some(format!("Projekt {} - {}", project.code, project.title)),
            tax_total_override_cents: None,
            subject: None,
            sdi: Default::default(),
            channel: Default::default(),
            lines: billable
                .iter()
                .map(|task| InvoiceLine {
                    description: format!("{} - {}", project.code, task.title),
                    quantity_milli: task.logged_hours_milli,
                    unit_price: Money::from_cents(rate),
                    tax_rate_bp: 1900,
                    discount_bp: 0,
                    product_id: None,
                })
                .collect(),
        })?;
        self.created_invoice = Some(invoice.id);
        self.status = Some("projects_invoice_created".to_string());
        Ok(invoice.id)
    }

    /// Selected project.
    pub fn current(&self) -> Option<&Project> {
        self.selected
            .and_then(|id| self.projects.iter().find(|p| p.id == id))
    }

    /// Tasks belonging to the selected project.
    pub fn current_tasks(&self) -> Vec<&ProjectTask> {
        self.selected
            .map(|id| {
                self.tasks
                    .iter()
                    .filter(|task| task.project_id == id)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Starts a task draft for the selected project.
    pub fn start_task(&mut self, now: i64) {
        let Some(project_id) = self
            .selected
            .or_else(|| self.projects.first().map(|project| project.id))
        else {
            return;
        };
        self.selected = Some(project_id);
        self.task_draft = Some(ProjectTask {
            id: Uuid::new_v4(),
            project_id,
            title: String::new(),
            description: String::new(),
            status: "todo".to_string(),
            priority: "medium".to_string(),
            assignee: String::new(),
            estimated_hours_milli: 2_000,
            logged_hours_milli: 0,
            due_date: String::new(),
            billable: true,
            created_at: now,
        });
        self.task_is_new = true;
        self.error = None;
    }

    /// Opens a task for editing.
    pub fn edit_task(&mut self, id: Uuid) {
        if let Some(task) = self.tasks.iter().find(|task| task.id == id).cloned() {
            self.task_draft = Some(task);
            self.task_is_new = false;
            self.error = None;
        }
    }

    /// Saves a task after core validation.
    pub fn save_task(&mut self, store: &Store, now: i64) -> socdof_core::CoreResult<()> {
        let Some(mut task) = self.task_draft.clone() else {
            return Ok(());
        };
        task.normalize();
        task.validate()
            .map_err(socdof_core::CoreError::Validation)?;
        let previous_project_id = if self.task_is_new {
            None
        } else {
            store
                .project_task(task.id)?
                .map(|existing| existing.project_id)
        };
        if self.task_is_new {
            store.insert_project_task(&task)?;
        } else {
            store.update_project_task(&task)?;
        }
        if let Some(previous_id) = previous_project_id.filter(|id| *id != task.project_id) {
            touch_project(store, previous_id, now)?;
        }
        touch_project(store, task.project_id, now)?;
        self.task_draft = None;
        self.status = Some("projects_task_saved".to_string());
        self.refresh(store)
    }

    /// Moves one task to another Kanban status.
    pub fn set_task_status(
        &mut self,
        store: &Store,
        task_id: Uuid,
        status: &str,
    ) -> socdof_core::CoreResult<()> {
        let task = store
            .project_task(task_id)?
            .ok_or_else(|| socdof_core::CoreError::NotFound(task_id.to_string()))?;
        if self
            .selected
            .is_some_and(|selected_id| selected_id != task.project_id)
        {
            return Err(socdof_core::CoreError::Validation(
                "projects_task_project_mismatch".to_string(),
            ));
        }
        // The quick actions of the reference move a task one column at a time. A jump over a
        // column is refused before anything is written, so the board never becomes inconsistent.
        if task.status != status
            && !socdof_core::domain::project::allowed_task_transition(&task.status, status)
        {
            return Err(socdof_core::CoreError::Validation(
                "projects_task_transition_invalid".to_string(),
            ));
        }
        store.set_project_task_status(task.project_id, task_id, status)?;
        touch_project(store, task.project_id, socdof_core::now_millis())?;
        self.refresh(store)
    }

    /// Applies one Kanban move for the screen and reports a refused step in the message line.
    ///
    /// This is the path the two transition buttons take. The board paints only legal targets, so
    /// a refused request comes from a row that changed underneath the button; it writes nothing
    /// and leaves a translated sentence in [`ProjectsState::error`].
    pub fn apply_task_transition(
        &mut self,
        store: &Store,
        task_id: Uuid,
        status: &str,
        texts: &UiTexts,
    ) -> socdof_core::CoreResult<()> {
        if let Err(error) = self.set_task_status(store, task_id, status) {
            self.error = Some(match &error {
                socdof_core::CoreError::Validation(code)
                    if code == "projects_task_transition_invalid" =>
                {
                    texts.get("projects_task_transition_invalid").to_string()
                }
                other => other.to_string(),
            });
            self.status = None;
            return Err(error);
        }
        self.error = None;
        Ok(())
    }

    /// Deletes a task from its owning project, including from the all-projects view.
    pub fn delete_task(&mut self, store: &Store, task_id: Uuid) -> socdof_core::CoreResult<()> {
        let task = store
            .project_task(task_id)?
            .ok_or_else(|| socdof_core::CoreError::NotFound(task_id.to_string()))?;
        if self
            .selected
            .is_some_and(|selected_id| selected_id != task.project_id)
        {
            return Err(socdof_core::CoreError::Validation(
                "projects_task_project_mismatch".to_string(),
            ));
        }
        store.delete_project_task(task.project_id, task_id)?;
        touch_project(store, task.project_id, socdof_core::now_millis())?;
        self.status = Some("projects_task_deleted".to_string());
        self.refresh(store)
    }
}

fn touch_project(store: &Store, project_id: Uuid, now: i64) -> socdof_core::CoreResult<()> {
    let mut project = store
        .project(project_id)?
        .ok_or_else(|| socdof_core::CoreError::NotFound(project_id.to_string()))?;
    project.updated_at = now;
    store.update_project(&project)
}

fn money(cents: i64, currency: &str) -> String {
    // Same formatter as the invoices and the POS: German grouping and decimal comma.
    Money::from_cents(cents).format_localized(currency)
}

/// Logged hours with the decimal separator of the interface language.
fn hours(texts: &UiTexts, milli: i64) -> String {
    let value = format!("{:.1}", milli as f64 / 1_000.0);
    let value = if texts.language() == Language::En {
        value
    } else {
        value.replace('.', ",")
    };
    format!("{value} h")
}

fn category_key(category: &str) -> &'static str {
    match category {
        "client_work" => "projects_category_client_work",
        "internal" => "projects_category_internal",
        "maintenance" => "projects_category_maintenance",
        "development" => "projects_category_development",
        _ => "projects_category_marketing",
    }
}

fn priority_key(priority: &str) -> &'static str {
    match priority {
        "low" => "projects_priority_low",
        "medium" => "projects_priority_medium",
        "high" => "projects_priority_high",
        _ => "projects_priority_urgent",
    }
}

fn task_status_key(status: &str) -> &'static str {
    match status {
        "in_progress" => "projects_task_progress",
        "review" => "projects_task_review",
        "done" => "projects_task_done",
        _ => "projects_task_todo",
    }
}

fn status_label(status: &str) -> &'static str {
    match status {
        "active" => "projects_status_active",
        "planning" => "projects_status_planning",
        "review" => "projects_status_review",
        "completed" => "projects_status_completed",
        "on_hold" => "projects_status_on_hold",
        _ => "projects_status_cancelled",
    }
}

fn messages(ui: &mut egui::Ui, theme: &Theme, texts: &UiTexts, state: &ProjectsState) {
    // Same feedback as the other modules: a success badge after saving, a danger badge for an
    // error. Core validation stores a catalogue key; translated text passes through unchanged.
    if let Some(status) = &state.status {
        badge(ui, theme, texts.get(status), Tone::Success);
    }
    if let Some(error) = &state.error {
        badge(ui, theme, texts.get(error), Tone::Danger);
    }
}
/// Renders the native project portfolio with project CRUD and task/Kanban actions.
/// Renders projects in the full application work area.
pub fn projects(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ProjectsState,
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
            projects_window(ctx, true, ui, theme, texts, focus, state, store, now);
        });
}
/// Renders projects inside one native desktop child window.
#[allow(clippy::too_many_arguments)]
pub fn projects_window(
    ctx: &Context,
    active: bool,
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut ProjectsState,
    store: &Store,
    now: i64,
) {
    if active && ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        if state.task_draft.is_some() {
            state.task_draft = None;
        } else if state.draft.is_some() {
            state.cancel_edit();
        } else {
            state.back = true;
        }
    }
    if let Err(error) = state.refresh(store) {
        state.error = Some(error.to_string());
    }

    let currency = store
        .company_profile()
        .map(|p| p.currency)
        .unwrap_or_else(|_| "EUR".to_string());
    let contacts = state.contacts.clone();
    let project_options = state.projects.clone();
    let stats = metrics(&state.projects, &state.tasks);
    let mut new_project = false;
    let mut cancel_project = false;
    let mut save_project = false;
    let mut edit_project_id: Option<Uuid> = None;
    let mut delete_confirmed: Option<Uuid> = None;
    let mut new_task = false;
    let mut cancel_task = false;
    let mut save_task = false;
    let mut edit_task: Option<Uuid> = None;
    let mut delete_task: Option<Uuid> = None;
    let mut change_task: Option<(Uuid, &'static str)> = None;
    let mut bill_project: Option<Uuid> = None;
    #[cfg(feature = "dialogs")]
    let mut export_csv = false;

    let query = state.query.trim().to_lowercase();
    let filtered: Vec<Project> = state
        .projects
        .iter()
        .filter(|project| {
            (state.status_filter == "all" || project.status == state.status_filter)
                && (state.category_filter == "all" || project.category == state.category_filter)
                && (query.is_empty()
                    || project.title.to_lowercase().contains(&query)
                    || project.code.to_lowercase().contains(&query)
                    || project.client_name.to_lowercase().contains(&query)
                    || project.description.to_lowercase().contains(&query))
        })
        .cloned()
        .collect();
    let visible_tasks: Vec<ProjectTask> = state
        .tasks
        .iter()
        .filter(|task| {
            state
                .selected
                .map_or(true, |project_id| task.project_id == project_id)
                && (query.is_empty()
                    || task.title.to_lowercase().contains(&query)
                    || task.assignee.to_lowercase().contains(&query))
        })
        .cloned()
        .collect();

    // The reference header carries the blue "Portfolio & Billing" chip and the two actions:
    // "Neues Projekt" always, "Aufgabe hinzufügen" on the Kanban board while projects exist.
    let mut actions = Vec::new();
    if state.view == ProjectsView::Kanban && !state.projects.is_empty() {
        actions.push(crate::chrome::HeaderAction {
            id: egui::Id::new(("projects-control", "projects-new-task")),
            key: "task",
            label_key: "projects_new_task",
            primary: false,
        });
    }
    actions.push(crate::chrome::HeaderAction {
        id: egui::Id::new(("projects-control", "projects-new")),
        key: "project",
        label_key: "projects_new",
        primary: true,
    });
    let mut header_action = String::new();
    crate::chrome::module_header_with_actions(
        ui,
        theme,
        texts,
        focus,
        crate::chrome::ModuleHeader {
            app: crate::chrome::app_chrome("projects"),
            title: texts.get("projects_title"),
            subtitle: texts.get("projects_subtitle"),
            status: Some((texts.get("projects_badge"), Tone::Accent)),
        },
        &mut state.back,
        &actions,
        &mut |key| header_action = key.to_string(),
    );
    match header_action.as_str() {
        "project" => new_project = true,
        "task" => new_task = true,
        _ => {}
    }
    // The header stays outside the scroll area: the reference toolbar is fixed, and a
    // header that scrolls with the content ends up under the window title bar, out of reach.
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(10.0);

        // Shared width-aware rows: separate cards at 432 px instead of one squeezed strip.
        let kpis: Vec<(String, String)> = vec![
            (
                texts.get("projects_kpi_active").to_string(),
                stats.active_projects_count.to_string(),
            ),
            (
                texts.get("projects_kpi_budget").to_string(),
                money(stats.total_budget_cents, &currency),
            ),
            (
                texts.get("projects_kpi_tasks").to_string(),
                format!(
                    "{} / {}",
                    stats.completed_tasks_count, stats.total_tasks_count
                ),
            ),
            (
                texts.get("projects_kpi_billable").to_string(),
                money(stats.billable_revenue_cents, &currency),
            ),
            (
                texts.get("projects_kpi_logged").to_string(),
                hours(texts, stats.total_logged_hours_milli),
            ),
            (
                texts.get("projects_kpi_estimated").to_string(),
                hours(texts, stats.total_estimated_hours_milli),
            ),
            (
                texts.get("projects_kpi_completion").to_string(),
                format!("{}%", stats.completion_rate),
            ),
        ];
        crate::components::kpi_cards(ui, theme, &kpis);
        ui.add_space(10.0);
        messages(ui, theme, texts, state);
        ui.horizontal_wrapped(|ui| {
            for (view, key) in [
                (ProjectsView::Portfolio, "projects_view_portfolio"),
                (ProjectsView::Kanban, "projects_view_kanban"),
                (ProjectsView::Tasks, "projects_view_tasks"),
            ] {
                if ui
                    .selectable_label(state.view == view, texts.get(key))
                    .clicked()
                {
                    state.view = view;
                }
            }
            ui.separator();
        });
        // The three filter boxes used to share the tab row; on the phone the last one was pushed
        // to x 449 and grew the panel to 582 px. They get their own wrapping row at every width.
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_source("projects-filter-project")
                .selected_text(
                    state
                        .selected
                        .and_then(|id| {
                            state
                                .projects
                                .iter()
                                .find(|project| project.id == id)
                                .map(|project| project.title.clone())
                        })
                        .unwrap_or_else(|| texts.get("projects_filter_all_projects").to_string()),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut state.selected,
                        None,
                        texts.get("projects_filter_all_projects"),
                    );
                    for project in &state.projects {
                        ui.selectable_value(&mut state.selected, Some(project.id), &project.title);
                    }
                });
            egui::ComboBox::from_id_source("projects-filter-status")
                .selected_text(if state.status_filter == "all" {
                    texts.get("projects_filter_all")
                } else {
                    texts.get(status_label(&state.status_filter))
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut state.status_filter,
                        "all".to_string(),
                        texts.get("projects_filter_all"),
                    );
                    for (value, key) in [
                        ("active", "projects_status_active"),
                        ("planning", "projects_status_planning"),
                        ("review", "projects_status_review"),
                        ("completed", "projects_status_completed"),
                        ("on_hold", "projects_status_on_hold"),
                        ("cancelled", "projects_status_cancelled"),
                    ] {
                        ui.selectable_value(
                            &mut state.status_filter,
                            value.to_string(),
                            texts.get(key),
                        );
                    }
                });
            egui::ComboBox::from_id_source("projects-filter-category")
                .selected_text(if state.category_filter == "all" {
                    texts.get("projects_filter_all")
                } else {
                    texts.get(category_key(&state.category_filter))
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut state.category_filter,
                        "all".to_string(),
                        texts.get("projects_filter_all"),
                    );
                    for value in [
                        "client_work",
                        "internal",
                        "maintenance",
                        "development",
                        "marketing",
                    ] {
                        ui.selectable_value(
                            &mut state.category_filter,
                            value.to_string(),
                            texts.get(category_key(value)),
                        );
                    }
                });
        });

        if let Some(task) = state.task_draft.as_mut() {
            card(ui, theme, |ui| {
                ui.heading(texts.get("projects_task_edit"));
                egui::ComboBox::from_id_source("projects-task-project")
                    .selected_text(
                        project_options
                            .iter()
                            .find(|project| project.id == task.project_id)
                            .map(|project| project.title.clone())
                            .unwrap_or_default(),
                    )
                    .show_ui(ui, |ui| {
                        for project in &project_options {
                            ui.selectable_value(&mut task.project_id, project.id, &project.title);
                        }
                    });
                ui.text_edit_singleline(&mut task.title);
                ui.text_edit_multiline(&mut task.description);
                ui.horizontal(|ui| {
                    ui.label(texts.get("projects_assignee"));
                    ui.text_edit_singleline(&mut task.assignee);
                    ui.label(texts.get("projects_due"));
                    ui.text_edit_singleline(&mut task.due_date);
                });
                egui::ComboBox::from_id_source("projects-task-status")
                    .selected_text(texts.get(task_status_key(&task.status)))
                    .show_ui(ui, |ui| {
                        for (value, key) in [
                            ("todo", "projects_task_todo"),
                            ("in_progress", "projects_task_progress"),
                            ("review", "projects_task_review"),
                            ("done", "projects_task_done"),
                        ] {
                            ui.selectable_value(
                                &mut task.status,
                                value.to_string(),
                                texts.get(key),
                            );
                        }
                    });
                egui::ComboBox::from_id_source("projects-task-priority")
                    .selected_text(texts.get(priority_key(&task.priority)))
                    .show_ui(ui, |ui| {
                        for value in ["low", "medium", "high", "urgent"] {
                            ui.selectable_value(
                                &mut task.priority,
                                value.to_string(),
                                texts.get(priority_key(value)),
                            );
                        }
                    });
                ui.horizontal(|ui| {
                    ui.label(texts.get("projects_estimated_hours"));
                    let mut estimated = (task.estimated_hours_milli as f64 / 1_000.0).to_string();
                    if ui.text_edit_singleline(&mut estimated).changed() {
                        task.estimated_hours_milli = ((estimated
                            .replace(',', ".")
                            .parse::<f64>()
                            .unwrap_or(0.0)
                            .max(0.0))
                            * 1_000.0)
                            .round() as i64;
                    }
                    ui.label(texts.get("projects_logged_hours"));
                    let mut logged = (task.logged_hours_milli as f64 / 1_000.0).to_string();
                    if ui.text_edit_singleline(&mut logged).changed() {
                        task.logged_hours_milli = ((logged
                            .replace(',', ".")
                            .parse::<f64>()
                            .unwrap_or(0.0)
                            .max(0.0))
                            * 1_000.0)
                            .round() as i64;
                    }
                    ui.checkbox(&mut task.billable, texts.get("projects_billable"));
                });
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("projects_save"),
                        ButtonVariant::Primary,
                    )
                    .activated
                    {
                        save_task = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("projects_cancel"),
                        ButtonVariant::Ghost,
                    )
                    .activated
                    {
                        cancel_task = true;
                    }
                });
            });
        }

        if let Some(project) = state.draft.as_mut() {
            card(ui, theme, |ui| {
                ui.heading(texts.get("projects_edit"));
                egui::Grid::new("projects-project-form")
                    .num_columns(2)
                    .spacing([10.0, 8.0])
                    .show(ui, |ui| {
                        ui.label(texts.get("projects_name"));
                        ui.text_edit_singleline(&mut project.title);
                        ui.end_row();
                        ui.label(texts.get("projects_code"));
                        ui.text_edit_singleline(&mut project.code);
                        ui.end_row();
                        ui.label(texts.get("projects_client"));
                        ui.text_edit_singleline(&mut project.client_name);
                        ui.end_row();
                        ui.label(texts.get("projects_contact"));
                        egui::ComboBox::from_id_source("projects-contact")
                            .selected_text(
                                project
                                    .contact_id
                                    .and_then(|id| {
                                        contacts
                                            .iter()
                                            .find(|contact| contact.id == id)
                                            .map(|contact| contact.display_name())
                                    })
                                    .unwrap_or_else(|| {
                                        texts.get("projects_no_contact").to_string()
                                    }),
                            )
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut project.contact_id,
                                    None,
                                    texts.get("projects_no_contact"),
                                );
                                for contact in &contacts {
                                    ui.selectable_value(
                                        &mut project.contact_id,
                                        Some(contact.id),
                                        contact.display_name(),
                                    );
                                }
                            });
                        ui.end_row();
                        ui.label(texts.get("projects_description"));
                        ui.text_edit_multiline(&mut project.description);
                        ui.end_row();
                        ui.label(texts.get("projects_category"));
                        egui::ComboBox::from_id_source("projects-category")
                            .selected_text(texts.get(category_key(&project.category)))
                            .show_ui(ui, |ui| {
                                for value in [
                                    "client_work",
                                    "internal",
                                    "maintenance",
                                    "development",
                                    "marketing",
                                ] {
                                    ui.selectable_value(
                                        &mut project.category,
                                        value.to_string(),
                                        texts.get(category_key(value)),
                                    );
                                }
                            });
                        ui.end_row();
                        ui.label(texts.get("projects_status"));
                        egui::ComboBox::from_id_source("projects-status")
                            .selected_text(texts.get(status_label(&project.status)))
                            .show_ui(ui, |ui| {
                                for (value, key) in [
                                    ("active", "projects_status_active"),
                                    ("planning", "projects_status_planning"),
                                    ("review", "projects_status_review"),
                                    ("completed", "projects_status_completed"),
                                    ("on_hold", "projects_status_on_hold"),
                                    ("cancelled", "projects_status_cancelled"),
                                ] {
                                    ui.selectable_value(
                                        &mut project.status,
                                        value.to_string(),
                                        texts.get(key),
                                    );
                                }
                            });
                        ui.end_row();
                        ui.label(texts.get("projects_priority"));
                        egui::ComboBox::from_id_source("projects-priority")
                            .selected_text(texts.get(priority_key(&project.priority)))
                            .show_ui(ui, |ui| {
                                for value in ["low", "medium", "high"] {
                                    ui.selectable_value(
                                        &mut project.priority,
                                        value.to_string(),
                                        texts.get(priority_key(value)),
                                    );
                                }
                            });
                        ui.end_row();
                        ui.label(texts.get("projects_budget"));
                        let mut budget = format!("{:.2}", project.budget_cents as f64 / 100.0);
                        if ui.text_edit_singleline(&mut budget).changed() {
                            project.budget_cents = ((budget
                                .replace(',', ".")
                                .parse::<f64>()
                                .unwrap_or(0.0)
                                .max(0.0))
                                * 100.0)
                                .round() as i64;
                        }
                        ui.end_row();
                        ui.label(texts.get("projects_hourly_rate"));
                        let mut rate = format!("{:.2}", project.hourly_rate_cents as f64 / 100.0);
                        if ui.text_edit_singleline(&mut rate).changed() {
                            project.hourly_rate_cents = ((rate
                                .replace(',', ".")
                                .parse::<f64>()
                                .unwrap_or(0.0)
                                .max(0.0))
                                * 100.0)
                                .round()
                                as i64;
                        }
                        ui.end_row();
                        ui.label(texts.get("projects_start_date"));
                        ui.text_edit_singleline(&mut project.start_date);
                        ui.end_row();
                        ui.label(texts.get("projects_deadline"));
                        ui.text_edit_singleline(&mut project.deadline);
                        ui.end_row();
                        ui.label(texts.get("projects_color"));
                        ui.text_edit_singleline(&mut project.color);
                        ui.end_row();
                    });
                ui.horizontal(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("projects_save"),
                        ButtonVariant::Primary,
                    )
                    .activated
                    {
                        save_project = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("projects_cancel"),
                        ButtonVariant::Ghost,
                    )
                    .activated
                    {
                        cancel_project = true;
                    }
                });
            });
        } else if state.view == ProjectsView::Portfolio {
            // The heading and the export share one row; the reference puts the create action in
            // the module header.
            #[cfg(feature = "dialogs")]
            let narrow = ui.available_width() < crate::components::FORM_STACK_WIDTH;
            ui.horizontal(|ui| {
                ui.heading(texts.get("projects_portfolio"));
                #[cfg(feature = "dialogs")]
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("projects_export"),
                    ButtonVariant::Secondary,
                )
                .activated
                {
                    export_csv = true;
                }
            });
            #[cfg(feature = "dialogs")]
            if narrow {
                ui.horizontal_wrapped(|ui| {
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("projects_export"),
                        ButtonVariant::Secondary,
                    )
                    .activated
                    {
                        export_csv = true;
                    }
                });
            }
            ui.horizontal(|ui| {
                search_field_reserved(
                    ui,
                    theme,
                    focus,
                    &mut state.query,
                    texts.get("projects_search"),
                    0.0,
                );
            });
            // The reference portfolio is one full-width card grid
            // (`grid-cols-1 md:grid-cols-2 lg:grid-cols-3`); a list with a detail card beside it
            // does not exist there.
            let columns_per_row = if ui.available_width() < 640.0 {
                1
            } else if ui.available_width() < 960.0 {
                2
            } else {
                3
            };
            if filtered.is_empty() {
                card(ui, theme, |ui| {
                    crate::components::empty_state(
                        ui,
                        theme,
                        texts.get("projects_empty_title"),
                        texts.get("projects_empty_desc"),
                    );
                    ui.vertical_centered(|ui| {
                        ui.add_space(2.0);
                        if button(
                            ui,
                            theme,
                            focus,
                            texts.get("projects_empty_action"),
                            ButtonVariant::Primary,
                        )
                        .activated
                        {
                            new_project = true;
                        }
                        ui.add_space(2.0);
                    });
                });
            } else {
                for chunk in filtered.chunks(columns_per_row) {
                    // Always lay out the full grid row: a short last row keeps its column width
                    // instead of stretching the remaining cards over the whole page.
                    ui.columns(columns_per_row, |columns| {
                        for (index, project) in chunk.iter().enumerate() {
                            let column = &mut columns[index];
                            let selected = state.selected == Some(project.id);
                            let tasks: Vec<&ProjectTask> = state
                                .tasks
                                .iter()
                                .filter(|task| task.project_id == project.id)
                                .collect();
                            let done = tasks.iter().filter(|task| task.status == "done").count();
                            let progress = if tasks.is_empty() {
                                0
                            } else {
                                ((done as f64 / tasks.len() as f64) * 100.0).round() as i64
                            };
                            let rate = if project.hourly_rate_cents == 0 {
                                DEFAULT_HOURLY_RATE_CENTS
                            } else {
                                project.hourly_rate_cents
                            };
                            let stats = CardStats {
                                done,
                                total: tasks.len(),
                                progress,
                                logged_milli: tasks
                                    .iter()
                                    .map(|task| task.logged_hours_milli)
                                    .sum(),
                                billable_cents: tasks
                                    .iter()
                                    .filter(|task| task.billable)
                                    .map(|task| task.billable_cents(rate))
                                    .sum(),
                            };
                            let view = CardView {
                                selected,
                                pending_delete: state.pending_delete == Some(project.id),
                            };
                            if let Some(action) = portfolio_card(
                                column, theme, texts, project, &currency, stats, view,
                            ) {
                                // Only the body click and the board action select the project;
                                // the footer actions hand their work back here instead.
                                let effect = apply_card_action(action, project.id, state);
                                if let Some(id) = effect.bill {
                                    bill_project = Some(id);
                                }
                                if let Some(id) = effect.edit {
                                    edit_project_id = Some(id);
                                }
                                if let Some(id) = effect.delete {
                                    delete_confirmed = Some(id);
                                }
                            }
                        }
                    });
                    ui.add_space(8.0);
                }
            }
        } else if state.view == ProjectsView::Kanban {
            ui.horizontal_wrapped(|ui| {
                ui.heading(texts.get("projects_view_kanban"));
                search_field_reserved(
                    ui,
                    theme,
                    focus,
                    &mut state.query,
                    texts.get("projects_search"),
                    0.0,
                );
                if state.projects.is_empty()
                    && button(
                        ui,
                        theme,
                        focus,
                        texts.get("projects_new_task"),
                        ButtonVariant::Primary,
                    )
                    .activated
                {
                    new_task = true;
                }
            });
            let columns_per_row = if ui.available_width() < crate::components::FORM_STACK_WIDTH {
                1
            } else {
                4
            };
            let board = [
                ("todo", "projects_task_todo"),
                ("in_progress", "projects_task_progress"),
                ("review", "projects_task_review"),
                ("done", "projects_task_done"),
            ];
            for chunk in board.chunks(columns_per_row) {
                ui.columns(chunk.len(), |columns| {
                    for (index, (status, key)) in chunk.iter().enumerate() {
                        card(&mut columns[index], theme, |ui| {
                            let in_column = visible_tasks
                                .iter()
                                .filter(|task| task.status == *status)
                                .count();
                            // The reference header carries the count of the column.
                            ui.heading(format!("{} ({in_column})", texts.get(key)));
                            if in_column == 0 {
                                // The reference draws a dashed placeholder instead of an empty column.
                                let (rect, _) = ui.allocate_exact_size(
                                    egui::vec2(ui.available_width(), 48.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().rect_stroke(
                                    rect,
                                    egui::Rounding::same(10.0),
                                    egui::Stroke::new(1.0_f32, theme.palette.border),
                                );
                                ui.painter().text(
                                    rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    texts.get("projects_task_empty"),
                                    egui::FontId::proportional(FONT_SMALL),
                                    theme.palette.text_muted,
                                );
                            }
                            for task in visible_tasks.iter().filter(|task| task.status == *status) {
                                ui.separator();
                                ui.label(RichText::new(&task.title).strong());
                                if let Some(project) = state
                                    .projects
                                    .iter()
                                    .find(|project| project.id == task.project_id)
                                {
                                    ui.label(
                                        RichText::new(&project.code)
                                            .size(FONT_SMALL)
                                            .color(theme.palette.text_muted),
                                    );
                                }
                                // An empty assignee leaves no leading separator.
                                let logged = hours(texts, task.logged_hours_milli);
                                if task.assignee.trim().is_empty() {
                                    ui.label(logged);
                                } else {
                                    ui.label(format!("{} · {logged}", task.assignee));
                                }
                                ui.horizontal_wrapped(|ui| {
                                    if button(
                                        ui,
                                        theme,
                                        focus,
                                        texts.get("projects_task_edit"),
                                        ButtonVariant::Ghost,
                                    )
                                    .activated
                                    {
                                        edit_task = Some(task.id);
                                    }
                                    if button(
                                        ui,
                                        theme,
                                        focus,
                                        texts.get("projects_task_delete"),
                                        ButtonVariant::Ghost,
                                    )
                                    .activated
                                    {
                                        delete_task = Some(task.id);
                                    }
                                });
                                // The reference offers one step back and one step forward; no
                                // jump over a column, so every click writes a valid state.
                                ui.horizontal_wrapped(|ui| {
                                    // Stable ids so the UI path can be driven by synthetic clicks.
                                    if let Some(previous) =
                                        socdof_core::domain::project::previous_task_status(
                                            &task.status,
                                        )
                                    {
                                        let id = egui::Id::new((
                                            "projects-control",
                                            format!("projects-task-back-{}", task.id),
                                        ));
                                        if button_with_id(
                                            ui,
                                            theme,
                                            focus,
                                            id,
                                            texts.get("projects_task_back"),
                                            ButtonVariant::Ghost,
                                        )
                                        .activated
                                        {
                                            change_task = Some((task.id, previous));
                                        }
                                    }
                                    if let Some(next) =
                                        socdof_core::domain::project::next_task_status(&task.status)
                                    {
                                        let id = egui::Id::new((
                                            "projects-control",
                                            format!("projects-task-next-{}", task.id),
                                        ));
                                        if button_with_id(
                                            ui,
                                            theme,
                                            focus,
                                            id,
                                            texts.get("projects_task_next"),
                                            ButtonVariant::Primary,
                                        )
                                        .activated
                                        {
                                            change_task = Some((task.id, next));
                                        }
                                    }
                                });
                            }
                        });
                    }
                });
            }
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.heading(texts.get("projects_view_tasks"));
                search_field_reserved(
                    ui,
                    theme,
                    focus,
                    &mut state.query,
                    texts.get("projects_search"),
                    0.0,
                );
                if button(
                    ui,
                    theme,
                    focus,
                    texts.get("projects_new_task"),
                    ButtonVariant::Primary,
                )
                .activated
                {
                    new_task = true;
                }
            });
            card(ui, theme, |ui| {
                if ui.available_width() < crate::components::FORM_STACK_WIDTH {
                    // Five task columns reached 578 px; the phone stacks title, project and state.
                    for task in &visible_tasks {
                        ui.label(RichText::new(&task.title).strong());
                        let project_name = state
                            .projects
                            .iter()
                            .find(|project| project.id == task.project_id)
                            .map(|project| project.title.as_str())
                            .unwrap_or("—");
                        ui.horizontal_wrapped(|ui| {
                            ui.label(project_name);
                            ui.label(&task.assignee);
                            ui.label(texts.get(task_status_key(&task.status)));
                            ui.label(hours(texts, task.logged_hours_milli));
                        });
                        ui.horizontal_wrapped(|ui| {
                            if button(
                                ui,
                                theme,
                                focus,
                                texts.get("projects_task_edit"),
                                ButtonVariant::Ghost,
                            )
                            .activated
                            {
                                edit_task = Some(task.id);
                            }
                            if button(
                                ui,
                                theme,
                                focus,
                                texts.get("projects_task_delete"),
                                ButtonVariant::Ghost,
                            )
                            .activated
                            {
                                delete_task = Some(task.id);
                            }
                        });
                        ui.add_space(6.0);
                    }
                    return;
                }
                egui::Grid::new("projects-all-tasks")
                    .striped(true)
                    .num_columns(5)
                    .show(ui, |ui| {
                        for heading in [
                            "projects_task_title",
                            "projects_client",
                            "projects_assignee",
                            "projects_status",
                            "projects_logged_hours",
                        ] {
                            ui.label(RichText::new(texts.get(heading)).strong());
                        }
                        ui.end_row();
                        for task in &visible_tasks {
                            ui.label(&task.title);
                            let project_name = state
                                .projects
                                .iter()
                                .find(|project| project.id == task.project_id)
                                .map(|project| project.title.as_str())
                                .unwrap_or("—");
                            ui.label(project_name);
                            ui.label(&task.assignee);
                            ui.label(texts.get(task_status_key(&task.status)));
                            ui.horizontal(|ui| {
                                ui.label(hours(texts, task.logged_hours_milli));
                                if button(
                                    ui,
                                    theme,
                                    focus,
                                    texts.get("projects_task_edit"),
                                    ButtonVariant::Ghost,
                                )
                                .activated
                                {
                                    edit_task = Some(task.id);
                                }
                                if button(
                                    ui,
                                    theme,
                                    focus,
                                    texts.get("projects_task_delete"),
                                    ButtonVariant::Ghost,
                                )
                                .activated
                                {
                                    delete_task = Some(task.id);
                                }
                            });
                            ui.end_row();
                        }
                    });
            });
        }
    });

    if new_project {
        state.start_new(now);
    }
    if let Some(id) = edit_project_id {
        state.start_edit_project(id);
    }
    if let Some(id) = delete_confirmed {
        if let Err(error) = state.delete_project(store, id) {
            state.error = Some(error.to_string());
        }
    }
    if cancel_project {
        state.cancel_edit();
    }
    if save_project {
        if let Err(error) = state.save(store, now) {
            state.error = Some(error.to_string());
        }
    }
    if new_task {
        state.start_task(now);
    }
    if cancel_task {
        state.task_draft = None;
    }
    if save_task {
        if let Err(error) = state.save_task(store, now) {
            state.error = Some(error.to_string());
        }
    }
    if let Some(id) = edit_task {
        state.edit_task(id);
    }
    if let Some(id) = delete_task {
        if let Err(error) = state.delete_task(store, id) {
            state.error = Some(error.to_string());
        }
    }
    if let Some((id, status)) = change_task {
        let _ = state.apply_task_transition(store, id, status, texts);
    }
    if let Some(project_id) = bill_project {
        if let Err(error) = state.create_invoice(store, project_id, now) {
            state.error = Some(error.to_string());
        }
    }
    #[cfg(feature = "dialogs")]
    if export_csv {
        let company = store
            .company_profile()
            .map(|profile| profile.name)
            .unwrap_or_default();
        let suggested = socdof_core::domain::project::csv_file_name(&company, now);
        if let Some(path) = rfd::FileDialog::new().set_file_name(&suggested).save_file() {
            match state.export_csv(&path) {
                Ok(_) => {
                    state.error = None;
                    state.status = Some("projects_exported".to_string());
                }
                Err(_) => {
                    state.status = None;
                    state.error = Some("projects_export_failed".to_string());
                }
            }
        }
    }
}

/// Tone of a portfolio status pill, matching the colors of `ProjectsModule.tsx`.
fn status_tone(status: &str) -> Tone {
    match status {
        "active" => Tone::Success,
        "planning" | "completed" => Tone::Accent,
        "review" => Tone::Warning,
        _ => Tone::Neutral,
    }
}

/// Formats the stored `YYYY-MM-DD` date the way the interface language writes dates.
fn display_iso(iso: &str, language: Language) -> String {
    let mut parts = iso.split('-');
    let (Some(year), Some(month), Some(day)) = (parts.next(), parts.next(), parts.next()) else {
        return iso.to_string();
    };
    if language == Language::En {
        format!("{month}/{day}/{year}")
    } else {
        format!("{day}.{month}.{year}")
    }
}

/// Period line of a portfolio card: start and deadline, or whichever one is set.
fn card_period(texts: &UiTexts, project: &Project) -> String {
    let start = display_iso(&project.start_date, texts.language());
    let deadline = display_iso(&project.deadline, texts.language());
    match (start.is_empty(), deadline.is_empty()) {
        (true, true) => String::new(),
        (false, false) => format!("{start} – {deadline}"),
        (false, true) => start,
        (true, false) => deadline,
    }
}

/// Draws the progress track and its filled share; the bar grows on first show while the
/// percentage label already shows the final value.
fn progress_bar(ui: &mut egui::Ui, theme: &Theme, percent: i64, project_id: Uuid) {
    let progress = crate::motion::appear(
        ui.ctx(),
        egui::Id::new(("project-progress", project_id)),
        crate::motion::CHART_SECONDS,
    );
    crate::components::animated_bar(
        ui,
        theme,
        percent.clamp(0, 100) as f32 / 100.0,
        progress,
        6.0,
    );
}

/// Numbers one portfolio card shows besides the project record itself.
#[derive(Debug, Clone, Copy)]
struct CardStats {
    /// Tasks of the project that are done.
    done: usize,
    /// All tasks of the project.
    total: usize,
    /// Completed share in percent, rounded like the reference.
    progress: i64,
    /// Logged hours of the project in thousandths.
    logged_milli: i64,
    /// Billable value of the project in cents.
    billable_cents: i64,
}

/// What a click on one portfolio card asks the caller to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CardAction {
    /// Open the project in the detail pane.
    Select,
    /// Open the project on the Kanban board.
    Kanban,
    /// Create the invoice of the project.
    Bill,
    /// Open the edit form of the project.
    Edit,
    /// Ask for the delete confirmation on the card.
    Delete,
    /// Delete the project after its card asked for confirmation.
    ConfirmDelete,
    /// Drop the delete confirmation on the card.
    CancelDelete,
}

/// Appearance and delete state of one portfolio card.
#[derive(Debug, Clone, Copy, Default)]
struct CardView {
    /// Whether the card is the selected project.
    selected: bool,
    /// Whether this card currently asks for the delete confirmation.
    pending_delete: bool,
}

/// Work a card action hands back to the screen after the card was painted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct CardEffect {
    /// Project whose invoice should be created.
    bill: Option<Uuid>,
    /// Project whose edit form should open.
    edit: Option<Uuid>,
    /// Project whose deletion was confirmed on its card.
    delete: Option<Uuid>,
}

/// Applies one card action to the state.
///
/// Only the body click and the board action mark the project as selected; the footer actions hand
/// their work back to the screen so that billing, editing or deleting a project never also selects
/// it in the portfolio.
fn apply_card_action(
    action: CardAction,
    project_id: Uuid,
    state: &mut ProjectsState,
) -> CardEffect {
    let mut effect = CardEffect::default();
    match action {
        CardAction::Select => {
            state.selected = Some(project_id);
            state.confirm_delete = false;
            state.pending_delete = None;
        }
        CardAction::Kanban => {
            state.selected = Some(project_id);
            state.view = ProjectsView::Kanban;
            state.confirm_delete = false;
            state.pending_delete = None;
        }
        CardAction::Bill => effect.bill = Some(project_id),
        CardAction::Edit => effect.edit = Some(project_id),
        CardAction::Delete => state.pending_delete = Some(project_id),
        CardAction::ConfirmDelete => effect.delete = Some(project_id),
        CardAction::CancelDelete => state.pending_delete = None,
    }
    effect
}

/// Draws a small tinted footer action like the reference card actions and reports a click.
fn card_action_chip(
    ui: &mut egui::Ui,
    theme: &Theme,
    label: &str,
    tone: Tone,
) -> (bool, egui::Rect) {
    let color = tone.color(theme);
    let font = egui::FontId::proportional(FONT_SMALL);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, color);
    let size = galley.size() + egui::vec2(16.0, 8.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let alpha = if response.hovered() { 58 } else { 30 };
    ui.painter().rect_filled(
        rect,
        egui::Rounding::same(8.0),
        egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha),
    );
    ui.painter()
        .galley(rect.min + egui::vec2(8.0, 4.0), galley, color);
    (
        response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked(),
        rect,
    )
}

/// Hit areas one portfolio card painted in a frame.
///
/// The tests drive the card with synthetic pointer events and need to address the chip rectangles,
/// so the layout reports them together with the action the frame registered.
/// The screen only needs `action`; `card` and `actions` exist so the pointer tests can address the
/// body and the chips exactly where the card painted them.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug, Clone)]
struct CardHit {
    /// Rectangle of the whole card, used by the body click.
    card: egui::Rect,
    /// Footer chips with the action each of them triggers.
    actions: Vec<(CardAction, egui::Rect)>,
    /// Action registered in this frame, if any.
    action: Option<CardAction>,
}

impl Default for CardHit {
    fn default() -> Self {
        Self {
            card: egui::Rect::NOTHING,
            actions: Vec::new(),
            action: None,
        }
    }
}

/// Draws one portfolio card the way `ProjectsModule.tsx` shows a project.
///
/// The reference card carries the code chip, the status pill, the title, the client, a progress bar
/// with its percent value, the budget and logged strip, and four footer actions; the Rust card adds
/// the project period. Returns the action the user picked, `Select` when the card body was clicked.
fn portfolio_card(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    project: &Project,
    currency: &str,
    stats: CardStats,
    view: CardView,
) -> Option<CardAction> {
    portfolio_card_layout(ui, theme, texts, project, currency, stats, view).action
}

/// Paints one portfolio card and reports its hit areas and the action it registered.
fn portfolio_card_layout(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &UiTexts,
    project: &Project,
    currency: &str,
    stats: CardStats,
    view: CardView,
) -> CardHit {
    let selected = view.selected;
    let mut action = None;
    // Clicking a footer chip must not also select the card, so the body hit area skips those rects.
    let mut action_rects: Vec<(CardAction, egui::Rect)> = Vec::new();
    let border = if selected {
        Tone::Accent.color(theme)
    } else {
        theme.palette.border
    };
    let fill = if selected {
        theme.palette.surface_muted
    } else {
        theme.palette.surface
    };
    let response = egui::Frame::none()
        .fill(fill)
        .stroke(egui::Stroke::new(1.0_f32, border))
        .rounding(egui::Rounding::same(12.0))
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // A narrow column would push the status pill past the right edge, so the header wraps.
            ui.horizontal_wrapped(|ui| {
                badge(ui, theme, &project.code, Tone::Accent);
                badge(
                    ui,
                    theme,
                    texts.get(status_label(&project.status)),
                    status_tone(&project.status),
                );
            });
            ui.add_space(6.0);
            ui.label(egui::RichText::new(&project.title).strong().size(15.0));
            if !project.client_name.is_empty() {
                ui.label(
                    egui::RichText::new(&project.client_name)
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            }
            let period = card_period(texts, project);
            if !period.is_empty() {
                ui.label(
                    egui::RichText::new(format!("{}: {period}", texts.get("projects_period")))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "{} ({}/{})",
                        texts.get("projects_tasks"),
                        stats.done,
                        stats.total
                    ))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("{} %", stats.progress))
                            .size(FONT_SMALL)
                            .strong(),
                    );
                });
            });
            ui.add_space(4.0);
            progress_bar(ui, theme, stats.progress, project.id);
            ui.add_space(8.0);
            ui.columns(2, |columns| {
                columns[0].vertical(|ui| {
                    ui.label(
                        egui::RichText::new(texts.get("projects_budget"))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                    ui.label(
                        egui::RichText::new(money(project.budget_cents, currency))
                            .strong()
                            .size(FONT_SMALL),
                    );
                });
                columns[1].vertical(|ui| {
                    ui.label(
                        egui::RichText::new(texts.get("projects_card_logged"))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "{} ({})",
                            hours(texts, stats.logged_milli),
                            money(stats.billable_cents, currency)
                        ))
                        .strong()
                        .size(FONT_SMALL)
                        .color(theme.palette.success),
                    );
                });
            });
            if view.pending_delete {
                ui.label(
                    egui::RichText::new(texts.get("projects_delete_confirm"))
                        .size(FONT_SMALL)
                        .color(theme.palette.text_muted),
                );
                ui.add_space(4.0);
            }
            ui.add_space(8.0);
            let separator = ui.available_width();
            let (line, _) =
                ui.allocate_exact_size(egui::vec2(separator, 1.0), egui::Sense::hover());
            ui.painter().rect_filled(line, 0.0, theme.palette.border);
            ui.add_space(6.0);
            // While a delete confirmation is open the card shows only its two answers, so the
            // destructive footer action cannot be repeated by accident.
            let chips = if view.pending_delete {
                vec![
                    (
                        texts.get("projects_cancel"),
                        Tone::Neutral,
                        CardAction::CancelDelete,
                    ),
                    (
                        texts.get("projects_delete_yes"),
                        Tone::Danger,
                        CardAction::ConfirmDelete,
                    ),
                ]
            } else {
                vec![
                    (
                        texts.get("projects_view_kanban"),
                        Tone::Accent,
                        CardAction::Kanban,
                    ),
                    (
                        texts.get("projects_card_bill"),
                        Tone::Success,
                        CardAction::Bill,
                    ),
                    (
                        texts.get("projects_card_edit"),
                        Tone::Neutral,
                        CardAction::Edit,
                    ),
                    (
                        texts.get("projects_delete"),
                        Tone::Danger,
                        CardAction::Delete,
                    ),
                ]
            };
            ui.horizontal_wrapped(|ui| {
                for (label, tone, picked) in chips {
                    let (clicked, rect) = card_action_chip(ui, theme, label, tone);
                    if clicked {
                        action = Some(picked);
                    }
                    action_rects.push((picked, rect));
                }
            });
        })
        .response;
    let over_action = ui
        .input(|input| input.pointer.hover_pos())
        .is_some_and(|pos| {
            action_rects
                .iter()
                .any(|(_, rect)| rect.expand(2.0).contains(pos))
        });
    if action.is_none() && !over_action {
        let body_clicked = ui
            .interact(
                response.rect,
                ui.id().with(("portfolio-card", project.id)),
                egui::Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked();
        if body_clicked {
            return CardHit {
                card: response.rect,
                actions: action_rects,
                action: Some(CardAction::Select),
            };
        }
    }
    CardHit {
        card: response.rect,
        actions: action_rects,
        action,
    }
}

/// Seeds a small, real project portfolio for the preview scenes.
///
/// The reference portfolio opens with example projects; the Rust edition keeps demo records out of
/// the product, so the preview seeds them through the same store API the user writes to.
pub fn seed_projects(store: &Store, texts: &UiTexts) -> socdof_core::CoreResult<()> {
    if !store.projects()?.is_empty() {
        return Ok(());
    }
    let now = socdof_core::now_millis();
    let day = 86_400_000;
    let client = texts.get("projects_sample_client").to_string();
    let start = iso_date(now - 6 * day);

    let website = Project {
        id: Uuid::new_v4(),
        title: texts.get("projects_sample_website").to_string(),
        code: default_code(2026, 0),
        description: texts.get("projects_sample_website_desc").to_string(),
        contact_id: None,
        client_name: client.clone(),
        category: "client_work".to_string(),
        status: "active".to_string(),
        priority: "high".to_string(),
        budget_cents: 1_250_000,
        hourly_rate_cents: DEFAULT_HOURLY_RATE_CENTS,
        start_date: start.clone(),
        deadline: iso_date(now + 21 * day),
        color: "indigo".to_string(),
        created_at: now,
        updated_at: now,
    };
    store.insert_project(&website)?;

    let portal = Project {
        id: Uuid::new_v4(),
        title: texts.get("projects_sample_portal").to_string(),
        code: default_code(2026, 1),
        description: texts.get("projects_sample_portal_desc").to_string(),
        contact_id: None,
        client_name: client,
        category: "development".to_string(),
        status: "planning".to_string(),
        priority: "medium".to_string(),
        budget_cents: 4_800_000,
        hourly_rate_cents: DEFAULT_HOURLY_RATE_CENTS,
        start_date: start,
        deadline: iso_date(now + 45 * day),
        color: "teal".to_string(),
        created_at: now,
        updated_at: now,
    };
    store.insert_project(&portal)?;

    let tasks = [
        (
            &website,
            "projects_sample_task_briefing",
            "done",
            "high",
            8_000,
            9_500,
            3,
        ),
        (
            &website,
            "projects_sample_task_design",
            "in_progress",
            "high",
            16_000,
            6_000,
            9,
        ),
        (
            &website,
            "projects_sample_task_review",
            "todo",
            "medium",
            4_000,
            0,
            14,
        ),
        (
            &portal,
            "projects_sample_task_concept",
            "in_progress",
            "urgent",
            24_000,
            4_500,
            10,
        ),
    ];
    for (project, title_key, status, priority, estimated, logged, due_in_days) in tasks {
        store.insert_project_task(&ProjectTask {
            id: Uuid::new_v4(),
            project_id: project.id,
            title: texts.get(title_key).to_string(),
            description: String::new(),
            status: status.to_string(),
            priority: priority.to_string(),
            assignee: String::new(),
            estimated_hours_milli: estimated,
            logged_hours_milli: logged,
            due_date: iso_date(now + due_in_days * day),
            billable: true,
            created_at: now,
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Appearance;

    #[test]
    fn formats_budget_and_hours_in_the_interface_language() {
        let de = UiTexts::embedded(Language::De).expect("de");
        assert_eq!(money(123_456, "€"), "1.234,56 €");
        assert_eq!(money(0, "€"), "0,00 €");
        assert_eq!(hours(&de, 5_400), "5,4 h");
        let en = UiTexts::embedded(Language::En).expect("en");
        assert_eq!(hours(&en, 5_400), "5.4 h");
    }

    #[test]
    fn project_and_task_crud_persist_through_the_store() {
        let store = Store::open_in_memory().expect("store");
        let mut state = ProjectsState::new();
        state.refresh(&store).expect("refresh");
        state.start_new(1_800_000_000_000);
        let mut project = state.draft.clone().expect("draft");
        project.title = "Rust migration".to_string();
        project.code = "PRJ-2027-01".to_string();
        state.draft = Some(project);
        state.save(&store, 1_800_000_000_001).expect("save");
        let project_id = state.selected.expect("selected");
        assert_eq!(store.projects().expect("projects").len(), 1);

        state.start_task(1_800_000_000_002);
        let mut task = state.task_draft.clone().expect("task draft");
        task.title = "Port the portfolio".to_string();
        task.logged_hours_milli = 1_500;
        state.task_draft = Some(task);
        state
            .save_task(&store, 1_800_000_000_002)
            .expect("save task");
        assert_eq!(store.project_tasks(project_id).expect("tasks").len(), 1);
        assert_eq!(
            metrics(&state.projects, &state.tasks).total_logged_hours_milli,
            1_500
        );

        let task_id = state.tasks[0].id;
        for step in ["in_progress", "review", "done"] {
            state
                .set_task_status(&store, task_id, step)
                .expect("one step of the workflow");
        }
        assert_eq!(state.tasks[0].status, "done");
        state.delete_task(&store, task_id).expect("delete task");
        assert!(state.tasks.is_empty());
        state.delete_selected(&store).expect("delete project");
        assert!(state.projects.is_empty());
    }

    #[test]
    fn all_projects_view_can_update_and_delete_tasks_without_a_selection() {
        let store = Store::open_in_memory().expect("store");
        let mut state = ProjectsState::new();
        state.refresh(&store).expect("refresh");

        state.start_new(1_800_000_000_000);
        let mut first = state.draft.clone().expect("first project");
        first.title = "First project".to_string();
        first.code = "FIRST".to_string();
        state.draft = Some(first);
        state.save(&store, 1_800_000_000_001).expect("save first");
        let first_id = state.selected.expect("first id");

        state.start_task(1_800_000_000_002);
        let mut first_task = state.task_draft.clone().expect("first task");
        first_task.title = "First task".to_string();
        first_task.project_id = first_id;
        state.task_draft = Some(first_task);
        state
            .save_task(&store, 1_800_000_000_003)
            .expect("save first task");

        state.start_new(1_800_000_000_004);
        let mut second = state.draft.clone().expect("second project");
        second.title = "Second project".to_string();
        second.code = "SECOND".to_string();
        state.draft = Some(second);
        state.save(&store, 1_800_000_000_005).expect("save second");
        let second_id = state.selected.expect("second id");

        state.start_task(1_800_000_000_006);
        let mut second_task = state.task_draft.clone().expect("second task");
        second_task.title = "Second task".to_string();
        second_task.project_id = second_id;
        state.task_draft = Some(second_task);
        state
            .save_task(&store, 1_800_000_000_007)
            .expect("save second task");
        let second_task_id = state
            .tasks
            .iter()
            .find(|task| task.title == "Second task")
            .expect("second task persisted")
            .id;

        state.selected = None;
        for step in ["in_progress", "review", "done"] {
            state
                .set_task_status(&store, second_task_id, step)
                .expect("update task in all-projects view");
        }
        assert_eq!(
            store
                .project_task(second_task_id)
                .expect("load task")
                .expect("task exists")
                .status,
            "done"
        );

        state
            .delete_task(&store, second_task_id)
            .expect("delete task in all-projects view");
        assert!(store
            .project_task(second_task_id)
            .expect("load deleted task")
            .is_none());
        assert_eq!(store.projects().expect("projects").len(), 2);
    }

    #[test]
    fn project_billing_creates_a_real_invoice_from_billable_logged_tasks() {
        use socdof_core::domain::contact::{Contact, ContactKind};

        let store = Store::open_in_memory().expect("store");
        let mut contact = Contact::new(ContactKind::Company, 1_800_000_000_000);
        contact.company_name = Some("Beispiel GmbH".to_string());
        store.insert_contact(&contact).expect("contact");

        let mut state = ProjectsState::new();
        state.refresh(&store).expect("refresh");
        state.start_new(1_800_000_000_000);
        let mut project = state.draft.clone().expect("draft");
        project.title = "Beratung".to_string();
        project.contact_id = Some(contact.id);
        project.client_name = contact.display_name();
        state.draft = Some(project);
        state.save(&store, 1_800_000_000_001).expect("save project");

        state.start_task(1_800_000_000_002);
        let mut task = state.task_draft.clone().expect("task");
        task.title = "Konzept".to_string();
        task.logged_hours_milli = 2_500;
        task.billable = true;
        state.task_draft = Some(task);
        state
            .save_task(&store, 1_800_000_000_002)
            .expect("save task");

        let project_id = state.selected.expect("project");
        let invoice_id = state
            .create_invoice(&store, project_id, 1_800_000_000_003)
            .expect("create invoice");
        let invoice = store
            .find_invoice(invoice_id)
            .expect("find")
            .expect("invoice");
        assert_eq!(invoice.contact_id, contact.id);
        assert_eq!(invoice.lines.len(), 1);
        assert_eq!(invoice.lines[0].quantity_milli, 2_500);
        assert_eq!(invoice.total_gross().cents(), 28_263);
        assert_eq!(state.created_invoice, Some(invoice_id));
        // The draft carries the number of the reference series.
        let year = socdof_core::date::civil_from_millis(1_800_000_000_003).0;
        assert_eq!(invoice.number, format!("INV/{year:04}/0001"));
    }

    #[test]
    fn project_billing_numbers_a_second_invoice_sequentially() {
        use socdof_core::domain::contact::{Contact, ContactKind};

        let store = Store::open_in_memory().expect("store");
        let mut contact = Contact::new(ContactKind::Company, 1_800_000_000_000);
        contact.company_name = Some("Beispiel GmbH".to_string());
        store.insert_contact(&contact).expect("contact");

        let mut state = ProjectsState::new();
        state.refresh(&store).expect("refresh");
        state.start_new(1_800_000_000_000);
        let mut project = state.draft.clone().expect("draft");
        project.title = "Beratung".to_string();
        project.contact_id = Some(contact.id);
        project.client_name = contact.display_name();
        state.draft = Some(project);
        state.save(&store, 1_800_000_000_001).expect("save project");
        let project_id = state.selected.expect("project");

        state.start_task(1_800_000_000_002);
        let mut task = state.task_draft.clone().expect("task");
        task.title = "Konzept".to_string();
        task.logged_hours_milli = 2_500;
        task.billable = true;
        state.task_draft = Some(task);
        state
            .save_task(&store, 1_800_000_000_002)
            .expect("save task");

        let now = 1_800_000_000_003;
        let year = socdof_core::date::civil_from_millis(now).0;
        let first = state
            .create_invoice(&store, project_id, now)
            .expect("first");
        let second = state
            .create_invoice(&store, project_id, now)
            .expect("second");
        let numbers: Vec<String> = [first, second]
            .into_iter()
            .map(|id| {
                store
                    .find_invoice(id)
                    .expect("find")
                    .expect("invoice")
                    .number
            })
            .collect();
        assert_eq!(
            numbers,
            vec![format!("INV/{year:04}/0001"), format!("INV/{year:04}/0002")]
        );
        assert_ne!(numbers[0], numbers[1]);
    }

    #[test]
    fn kanban_transitions_move_one_column_and_refuse_a_jump() {
        let store = Store::open_in_memory().expect("store");
        let mut state = ProjectsState::new();
        state.refresh(&store).expect("refresh");
        state.start_new(1_800_000_000_000);
        let mut project = state.draft.clone().expect("draft");
        project.title = "Board".to_string();
        state.draft = Some(project);
        state.save(&store, 1_800_000_000_001).expect("save project");
        let project_id = state.selected.expect("project");

        state.start_task(1_800_000_000_002);
        let mut task = state.task_draft.clone().expect("task");
        task.title = "Move me".to_string();
        state.task_draft = Some(task);
        state
            .save_task(&store, 1_800_000_000_002)
            .expect("save task");
        let task_id = state.tasks[0].id;
        let stored_status = |id| {
            store
                .project_task(id)
                .expect("load task")
                .expect("task exists")
                .status
        };
        assert_eq!(stored_status(task_id), "todo");

        // A jump over a column is refused and writes nothing.
        let error = state
            .set_task_status(&store, task_id, "done")
            .expect_err("a jump must be refused");
        assert!(matches!(error, socdof_core::CoreError::Validation(_)));
        assert_eq!(stored_status(task_id), "todo");
        assert_eq!(state.tasks[0].status, "todo");

        // The store rejects the same jump even without the UI guard.
        assert!(store
            .set_project_task_status(project_id, task_id, "review")
            .is_err());
        assert_eq!(stored_status(task_id), "todo");

        // One step forward and one step back are the two moves of the reference.
        state
            .set_task_status(&store, task_id, "in_progress")
            .expect("forward");
        assert_eq!(stored_status(task_id), "in_progress");
        state
            .set_task_status(&store, task_id, "todo")
            .expect("back");
        assert_eq!(stored_status(task_id), "todo");

        // A reload keeps the written state.
        let mut reloaded = ProjectsState::new();
        reloaded.refresh(&store).expect("reload");
        assert_eq!(reloaded.tasks[0].status, "todo");
    }

    #[test]
    fn the_refused_transition_message_is_translated_in_all_languages() {
        for language in [Language::De, Language::En, Language::Fr, Language::Es] {
            let texts = UiTexts::embedded(language).expect("texts");
            let text = texts.get("projects_task_transition_invalid");
            assert_ne!(text, "projects_task_transition_invalid", "{language:?}");
            assert!(!text.is_empty());
        }
    }

    #[test]
    fn invalid_project_does_not_write_to_store() {
        let store = Store::open_in_memory().expect("store");
        let mut state = ProjectsState::new();
        state.start_new(1_800_000_000_000);
        state.draft.as_mut().expect("draft").title.clear();
        assert!(state.save(&store, 1_800_000_000_001).is_err());
        assert!(store.projects().expect("projects").is_empty());
    }

    /// Drives one portfolio card with synthetic pointer events and records its hit areas.
    struct CardHarness {
        ctx: egui::Context,
        theme: Theme,
        texts: UiTexts,
        project: Project,
        stats: CardStats,
        pending_delete: bool,
        time: f64,
        hit: CardHit,
    }

    impl CardHarness {
        fn new(appearance: Appearance, pending_delete: bool) -> Self {
            Self {
                ctx: crate::theme::headless_context(),
                theme: Theme::new(appearance, "indigo"),
                texts: UiTexts::embedded(Language::De).expect("de"),
                project: sample_portfolio_project(),
                stats: CardStats {
                    done: 1,
                    total: 3,
                    progress: 33,
                    logged_milli: 15_500,
                    billable_cents: 147_250,
                },
                pending_delete,
                time: 1.0,
                hit: CardHit::default(),
            }
        }

        fn frame(&mut self, events: Vec<egui::Event>) {
            self.time += 1.0 / 60.0;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(560.0, 900.0),
                )),
                events,
                time: Some(self.time),
                ..Default::default()
            };
            let Self {
                ctx,
                theme,
                texts,
                project,
                stats,
                pending_delete,
                hit,
                ..
            } = self;
            let view = CardView {
                selected: false,
                pending_delete: *pending_delete,
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    *hit = portfolio_card_layout(ui, theme, texts, project, "EUR", *stats, view);
                });
            });
        }

        /// Paints the card until the hit areas stop moving, then returns them.
        fn settle(&mut self) -> CardHit {
            let mut previous = None;
            for _ in 0..8 {
                self.frame(Vec::new());
                if previous == Some(self.hit.card) {
                    break;
                }
                previous = Some(self.hit.card);
            }
            self.hit.clone()
        }

        /// Presses and releases the primary button like the pointer harness of `controls.rs`.
        fn click(&mut self, pos: egui::Pos2) -> Option<CardAction> {
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.frame(vec![egui::Event::PointerMoved(pos)]);
            self.frame(vec![egui::Event::PointerMoved(pos), button(true)]);
            self.frame(vec![button(false)]);
            self.hit.action
        }
    }

    fn sample_portfolio_project() -> Project {
        Project {
            id: Uuid::nil(),
            title: "Website-Relaunch".to_string(),
            code: "PRJ-2026-01".to_string(),
            description: String::new(),
            contact_id: None,
            client_name: "Musterfirma GmbH".to_string(),
            category: "client_work".to_string(),
            status: "active".to_string(),
            priority: "medium".to_string(),
            budget_cents: 1_250_000,
            hourly_rate_cents: DEFAULT_HOURLY_RATE_CENTS,
            start_date: "2026-12-02".to_string(),
            deadline: "2026-12-29".to_string(),
            color: "#6366f1".to_string(),
            created_at: 0,
            updated_at: 0,
        }
    }

    #[test]
    fn footer_chips_trigger_their_own_action_without_selecting_the_card() {
        for appearance in [Appearance::Light, Appearance::Dark] {
            let mut harness = CardHarness::new(appearance, false);
            let settled = harness.settle();
            let chips = settled.actions.clone();
            assert_eq!(
                chips.len(),
                4,
                "expected four footer chips at {appearance:?}"
            );
            let expected = [
                CardAction::Kanban,
                CardAction::Bill,
                CardAction::Edit,
                CardAction::Delete,
            ];
            for (index, (action, rect)) in chips.iter().enumerate() {
                assert_eq!(*action, expected[index]);
                assert!(
                    settled.card.contains_rect(*rect),
                    "chip {index} lies outside the card at {appearance:?}: {rect:?}"
                );
                let registered = harness.click(rect.center());
                assert_eq!(
                    registered,
                    Some(expected[index]),
                    "clicking footer chip {index} did not trigger {:?} at {appearance:?}",
                    expected[index]
                );
                assert_ne!(
                    registered,
                    Some(CardAction::Select),
                    "clicking footer chip {index} also selected the project at {appearance:?}"
                );
            }
        }
    }

    #[test]
    fn clicking_the_card_body_outside_the_chips_selects_the_project() {
        for appearance in [Appearance::Light, Appearance::Dark] {
            let mut harness = CardHarness::new(appearance, false);
            let settled = harness.settle();
            let chips = settled.actions;
            // The title area sits above the progress row and away from every footer chip.
            let body = egui::pos2(settled.card.left() + 40.0, settled.card.top() + 56.0);
            assert!(
                settled.card.contains(body),
                "the body probe must lie inside the card at {appearance:?}"
            );
            assert!(
                !chips.iter().any(|(_, rect)| rect.contains(body)),
                "the body probe must not lie on a footer chip at {appearance:?}"
            );
            let registered = harness.click(body);
            assert_eq!(
                registered,
                Some(CardAction::Select),
                "the card body did not select the project at {appearance:?}"
            );
            assert!(
                !chips
                    .iter()
                    .any(|(action, _)| *action == CardAction::Select),
                "no footer chip may map to the card selection at {appearance:?}"
            );
        }
    }

    #[test]
    fn footer_actions_never_select_the_project_except_the_card_body() {
        for action in [CardAction::Bill, CardAction::Edit, CardAction::Delete] {
            let mut state = ProjectsState::new();
            state.projects.push(sample_portfolio_project());
            let effect = apply_card_action(action, Uuid::nil(), &mut state);
            assert_eq!(
                state.selected, None,
                "{action:?} selected the project although it only has to run its own action"
            );
            match action {
                CardAction::Bill => assert_eq!(effect.bill, Some(Uuid::nil())),
                CardAction::Edit => assert_eq!(effect.edit, Some(Uuid::nil())),
                CardAction::Delete => {
                    assert_eq!(state.pending_delete, Some(Uuid::nil()));
                    assert_eq!(effect.delete, None);
                }
                _ => unreachable!(),
            }
        }

        let mut state = ProjectsState::new();
        state.pending_delete = Some(Uuid::nil());
        let effect = apply_card_action(CardAction::Select, Uuid::nil(), &mut state);
        assert_eq!(state.selected, Some(Uuid::nil()));
        assert_eq!(state.pending_delete, None);
        assert_eq!(effect, CardEffect::default());

        let mut state = ProjectsState::new();
        apply_card_action(CardAction::Kanban, Uuid::nil(), &mut state);
        assert_eq!(state.selected, Some(Uuid::nil()));
        assert_eq!(state.view, ProjectsView::Kanban);
    }

    #[test]
    fn delete_confirmation_on_a_card_only_offers_its_two_answers() {
        for appearance in [Appearance::Light, Appearance::Dark] {
            let mut harness = CardHarness::new(appearance, true);
            let settled = harness.settle();
            let chips = settled.actions.clone();
            assert_eq!(
                chips.len(),
                2,
                "a card asking for the delete confirmation shows two chips at {appearance:?}"
            );
            assert_eq!(chips[0].0, CardAction::CancelDelete);
            assert_eq!(chips[1].0, CardAction::ConfirmDelete);

            let registered = harness.click(chips[1].1.center());
            assert_eq!(
                registered,
                Some(CardAction::ConfirmDelete),
                "the confirmation chip did not confirm the deletion at {appearance:?}"
            );
            assert_ne!(registered, Some(CardAction::Select));

            let registered = harness.click(chips[0].1.center());
            assert_eq!(
                registered,
                Some(CardAction::CancelDelete),
                "the cancel chip did not drop the confirmation at {appearance:?}"
            );
        }
    }

    #[test]
    fn portfolio_period_follows_the_interface_language() {
        assert_eq!(display_iso("2026-12-08", Language::De), "08.12.2026");
        assert_eq!(display_iso("2026-12-08", Language::Fr), "08.12.2026");
        assert_eq!(display_iso("2026-12-08", Language::En), "12/08/2026");
        assert_eq!(display_iso("", Language::De), "");
    }

    /// Drives the real project window with synthetic pointer events, like `FleetHarness`.
    ///
    /// Every frame renders `projects_window`, the renderer behind the desktop window and the
    /// preview scenes, so a click travels the same path as a click on the running app.
    struct ProjectsHarness {
        ctx: egui::Context,
        theme: Theme,
        texts: UiTexts,
        focus: FocusState,
        state: ProjectsState,
        store: Store,
        now: i64,
        time: f64,
        height: f32,
        shapes: Vec<String>,
        task_id: Uuid,
    }

    impl ProjectsHarness {
        fn new(appearance: Appearance) -> Self {
            let store = Store::open_in_memory().expect("store");
            let texts = UiTexts::embedded(Language::De).expect("de");
            let mut state = ProjectsState::new();
            state.refresh(&store).expect("refresh");
            state.start_new(1_800_000_000_000);
            let mut project = state.draft.clone().expect("draft");
            project.title = "Kanban board".to_string();
            project.code = "PRJ-2026-11".to_string();
            state.draft = Some(project);
            state.save(&store, 1_800_000_000_001).expect("save project");
            let project_id = state.selected.expect("project");
            state.start_task(1_800_000_000_002);
            let mut task = state.task_draft.clone().expect("task");
            task.title = "Move me".to_string();
            task.logged_hours_milli = 1_500;
            state.task_draft = Some(task);
            state
                .save_task(&store, 1_800_000_000_002)
                .expect("save task");
            let task_id = state.tasks[0].id;
            state.view = ProjectsView::Kanban;
            state.selected = Some(project_id);
            state.error = None;
            state.status = None;
            let mut harness = Self {
                ctx: crate::theme::headless_context(),
                theme: Theme::new(appearance, "indigo"),
                texts,
                focus: FocusState::default(),
                state,
                store,
                now: 1_800_000_000_000,
                time: 1.0,
                height: 860.0,
                shapes: Vec::new(),
                task_id,
            };
            harness.settle();
            harness
        }

        fn frame(&mut self, events: Vec<egui::Event>) {
            self.time += 1.0 / 60.0;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, self.height),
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
                shapes,
                ..
            } = self;
            let output = ctx.run(input, |ctx| {
                focus.begin_frame(ctx);
                egui::CentralPanel::default().show(ctx, |ui| {
                    projects_window(ctx, true, ui, theme, texts, focus, state, store, *now);
                });
                focus.finish_frame();
            });
            *shapes = crate::snapshot::signature(&output);
        }

        fn settle(&mut self) {
            for _ in 0..4 {
                self.frame(Vec::new());
            }
        }

        fn rect(&self, name: &str) -> egui::Rect {
            let id = egui::Id::new(("projects-control", name));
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

        fn stored_status(&self) -> String {
            self.store
                .project_task(self.task_id)
                .expect("load task")
                .expect("task exists")
                .status
        }

        fn painted(&self) -> String {
            self.shapes.join("\n")
        }

        /// Presses and releases a key through the real focus state.
        fn tap_key(&mut self, key: egui::Key) {
            for pressed in [true, false] {
                self.frame(vec![egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }]);
            }
            self.settle();
        }
    }

    #[test]
    fn header_badge_and_actions_work_with_pointer_and_keyboard() {
        for appearance in [Appearance::Light, Appearance::Dark] {
            let mut harness = ProjectsHarness::new(appearance);
            assert_eq!(harness.state.view, ProjectsView::Kanban);
            let painted = harness.painted();
            assert!(
                painted.contains(harness.texts.get("projects_badge")),
                "the header shows the portfolio chip"
            );
            assert!(painted.contains(harness.texts.get("projects_new")));
            assert!(painted.contains(harness.texts.get("projects_new_task")));

            // Pointer path: the header actions open the same forms as the old body buttons.
            harness.click("projects-new-task");
            assert!(harness.state.task_draft.is_some());
            harness.state.task_draft = None;
            harness.settle();
            harness.click("projects-new");
            assert!(harness.state.draft.is_some());
            harness.state.cancel_edit();
            harness.settle();

            // Keyboard path: Tab reaches the primary header action and Enter activates it.
            let target = egui::Id::new(("projects-control", "projects-new"));
            let mut reached = false;
            for _ in 0..80 {
                harness.tap_key(egui::Key::Tab);
                if harness.focus.focused() == Some(target) {
                    reached = true;
                    break;
                }
            }
            assert!(reached, "Tab reaches the header action");
            harness.tap_key(egui::Key::Enter);
            assert!(
                harness.state.draft.is_some(),
                "Enter opens the project form"
            );
            harness.tap_key(egui::Key::Escape);
            assert!(
                harness.state.draft.is_none(),
                "Escape closes the project form"
            );

            // Portfolio without projects: only the project action stays, the empty state uses the
            // shared helper and keeps its first-project button.
            harness.state.view = ProjectsView::Portfolio;
            harness.state.query = "kein-treffer".to_string();
            harness.height = 1600.0;
            harness.settle();
            let painted = harness.painted();
            assert!(painted.contains(harness.texts.get("projects_badge")));
            assert!(painted.contains(harness.texts.get("projects_empty_title")));
            assert!(painted.contains(harness.texts.get("projects_empty_desc")));
            assert!(painted.contains(harness.texts.get("projects_empty_action")));
            assert!(!painted.contains(harness.texts.get("projects_new_task")));
        }
    }

    #[test]
    fn saved_message_is_a_success_badge_and_errors_use_a_danger_badge() {
        let mut harness = ProjectsHarness::new(Appearance::Light);
        harness.state.view = ProjectsView::Portfolio;
        harness.state.status = Some("projects_saved".to_string());
        harness.settle();
        let text = harness.texts.get("projects_saved").to_string();
        let success_fill = crate::tokens::with_alpha(Tone::Success.color(&harness.theme), 14);
        assert!(harness.painted().contains(&text));
        assert!(
            harness.painted().contains(&format!("{success_fill:?}")),
            "the saved message is painted as the shared success badge"
        );

        harness.state.status = None;
        harness.state.error = Some("projects_task_transition_invalid".to_string());
        harness.settle();
        let error = harness
            .texts
            .get("projects_task_transition_invalid")
            .to_string();
        let danger_fill = crate::tokens::with_alpha(Tone::Danger.color(&harness.theme), 14);
        assert!(harness.painted().contains(&error));
        assert!(
            harness.painted().contains(&format!("{danger_fill:?}")),
            "errors use the shared danger badge"
        );
    }

    #[test]
    fn kanban_buttons_change_the_stored_status_and_report_a_refused_jump() {
        for appearance in [Appearance::Light, Appearance::Dark] {
            let mut harness = ProjectsHarness::new(appearance);
            let next = format!("projects-task-next-{}", harness.task_id);
            let back = format!("projects-task-back-{}", harness.task_id);
            assert_eq!(harness.stored_status(), "todo");

            // Forward through the painted button of the board.
            harness.click(&next);
            assert_eq!(harness.stored_status(), "in_progress");
            assert_eq!(harness.state.tasks[0].status, "in_progress");
            harness.click(&next);
            assert_eq!(harness.stored_status(), "review");

            // And one step back again.
            harness.click(&back);
            assert_eq!(harness.stored_status(), "in_progress");
            assert_eq!(harness.state.tasks[0].status, "in_progress");

            // Reloading the view from the database keeps the stored status.
            let mut reloaded = ProjectsState::new();
            reloaded.refresh(&harness.store).expect("reload");
            reloaded.view = ProjectsView::Kanban;
            assert_eq!(reloaded.tasks[0].status, "in_progress");
            harness.state = reloaded;
            harness.settle();
            assert_eq!(harness.state.tasks[0].status, "in_progress");

            // A jump is refused through the same handler the buttons call: nothing is written and
            // the screen shows the translated sentence.
            let error = harness
                .state
                .apply_task_transition(&harness.store, harness.task_id, "done", &harness.texts)
                .expect_err("a jump must be refused");
            assert!(matches!(error, socdof_core::CoreError::Validation(_)));
            assert_eq!(harness.stored_status(), "in_progress");
            assert_eq!(harness.state.tasks[0].status, "in_progress");
            harness.settle();
            let message = harness.texts.get("projects_task_transition_invalid");
            assert!(
                harness.painted().contains(message),
                "the board shows the refusal: {message}"
            );
        }
    }

    #[test]
    fn portfolio_metrics_use_integer_domain_values() {
        let store = Store::open_in_memory().expect("store");
        let mut state = ProjectsState::new();
        state.refresh(&store).expect("refresh");
        assert_eq!(metrics(&state.projects, &state.tasks).total_tasks_count, 0);
    }
}
