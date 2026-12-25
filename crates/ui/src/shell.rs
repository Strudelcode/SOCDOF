//! Shell overlays: start menu, command palette, tray flyout and onboarding.
//!
//! Each overlay is a small, testable state machine. The models decide open/close, filtering,
//! selection and the seen flag of the onboarding; the render functions only paint the models from
//! the design tokens and translate key presses into model calls. Overlays trap the keyboard focus
//! through [`FocusState`], close on Escape and (except the onboarding, which is a modal) on a click
//! outside their panel.

use egui::{
    Align2, Color32, Context, FontId, Id, Key, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2,
    WidgetInfo, WidgetType,
};
use socdof_core::store::Store;
use uuid::Uuid;

use crate::components::{button, search_field, ButtonVariant};
use crate::desktop::{AppId, IconGrid, TASKBAR_HEIGHT};
use crate::focus::FocusState;
use crate::i18n::UiTexts;
use crate::icons::Icon;
use crate::studio::StudioState;
use crate::theme::Theme;
use crate::tokens::{FONT_BODY, FONT_HEADING, FONT_SMALL, RADIUS_CARD};
use crate::wallpaper::{Wallpaper, WallpaperState};
use crate::widgets::WidgetLayer;

/// Number of onboarding pages.
pub const ONBOARDING_STEPS: usize = 4;

/// Catalogue keys of the onboarding pages.
const ONBOARDING_STEP_KEYS: [&str; ONBOARDING_STEPS] = [
    "onboarding_step_1",
    "onboarding_step_2",
    "onboarding_step_3",
    "onboarding_step_4",
];

/// Quick action offered by the command palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteQuickAction {
    /// Opens a new outgoing invoice form.
    NewInvoice,
    /// Opens a new contact form.
    NewContact,
    /// Opens a new product form.
    NewProduct,
    /// Opens the stock journal's create-movement dialog.
    NewStockMove,
    /// Opens a new purchase order form.
    NewPurchase,
}

impl PaletteQuickAction {
    /// App that owns the action and its permission.
    pub fn app(self) -> AppId {
        match self {
            Self::NewInvoice => AppId::new("invoices"),
            Self::NewContact => AppId::new("contacts"),
            Self::NewProduct | Self::NewStockMove => AppId::new("products"),
            Self::NewPurchase => AppId::new("purchases"),
        }
    }

    fn label_key(self) -> &'static str {
        match self {
            Self::NewInvoice => "palette_action_new_invoice",
            Self::NewContact => "palette_action_new_contact",
            Self::NewProduct => "palette_action_new_product",
            Self::NewStockMove => "palette_action_new_stock_move",
            Self::NewPurchase => "palette_action_new_purchase",
        }
    }
}

/// Kind of record a palette hit opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteRecordKind {
    /// CRM contact.
    Contact,
    /// Outgoing invoice.
    Invoice,
    /// Offer document.
    Offer,
    /// Product or stock article.
    Product,
    /// Fleet trip in the logbook.
    Trip,
    /// Project card.
    Project,
}

/// Direct record target of a palette hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PaletteRecord {
    /// Record type.
    pub kind: PaletteRecordKind,
    /// Identifier of the record in its module.
    pub id: Uuid,
}

impl PaletteRecord {
    /// Builds a record target.
    pub fn new(kind: PaletteRecordKind, id: Uuid) -> Self {
        Self { kind, id }
    }

    /// App that owns the record.
    pub fn app(self) -> AppId {
        match self.kind {
            PaletteRecordKind::Contact => AppId::new("contacts"),
            PaletteRecordKind::Invoice | PaletteRecordKind::Offer => AppId::new("invoices"),
            PaletteRecordKind::Product => AppId::new("products"),
            PaletteRecordKind::Trip => AppId::new("fleet"),
            PaletteRecordKind::Project => AppId::new("projects"),
        }
    }
}

/// Action a shell command performs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellAction {
    /// Opens an app window.
    OpenApp(AppId),
    /// Opens a record directly in its module.
    OpenRecord(PaletteRecord),
    /// Runs a create workflow in the target app.
    QuickAction(PaletteQuickAction),
    /// Switches between light and dark appearance.
    ToggleTheme,
    /// Selects the next bundled wallpaper.
    NextWallpaper,
    /// Shows the onboarding again.
    ShowOnboarding,
    /// Leaves the desktop and returns to the gallery.
    CloseDesktop,
    /// Opens the Studio drawer.
    OpenStudio,
    /// Opens the Studio drawer on the document layout tab.
    OpenLayout,
    /// Locks the session without revoking it.
    Lock,
    /// Signs out and revokes the session.
    SignOut,
}

/// One entry of the command palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Command {
    /// Action executed when the command is chosen.
    pub action: ShellAction,
    /// Catalogue key of the visible label.
    pub label_key: &'static str,
}

/// Commands offered by the palette, in display order.
pub const COMMANDS: [Command; 10] = [
    Command {
        action: ShellAction::OpenApp(AppId::new("contacts")),
        label_key: "app_contacts",
    },
    Command {
        action: ShellAction::OpenApp(AppId::new("products")),
        label_key: "app_products",
    },
    Command {
        action: ShellAction::OpenApp(AppId::new("invoices")),
        label_key: "app_invoices",
    },
    Command {
        action: ShellAction::OpenApp(AppId::new("therapy")),
        label_key: "app_therapy",
    },
    Command {
        action: ShellAction::OpenStudio,
        label_key: "command_studio",
    },
    Command {
        action: ShellAction::OpenLayout,
        label_key: "command_layout",
    },
    Command {
        action: ShellAction::ToggleTheme,
        label_key: "command_theme",
    },
    Command {
        action: ShellAction::NextWallpaper,
        label_key: "command_wallpaper",
    },
    Command {
        action: ShellAction::ShowOnboarding,
        label_key: "command_onboarding",
    },
    Command {
        action: ShellAction::CloseDesktop,
        label_key: "command_close",
    },
];

/// Account row of the start menu's user switcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountEntry {
    /// Account identifier.
    pub id: uuid::Uuid,
    /// Sign-in name used to prefill the login form.
    pub username: String,
    /// Display name shown in the row.
    pub name: String,
    /// Whether this is the signed-in account.
    pub current: bool,
    /// Role label printed under the display name.
    pub role: String,
}

/// Entry of the start menu power flyout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerAction {
    /// Locks the session without revoking it.
    Lock,
    /// Signs out and revokes the session.
    SignOut,
    /// Leaves the desktop.
    Quit,
}

impl PowerAction {
    /// Shell action the entry runs.
    pub fn action(self) -> ShellAction {
        match self {
            PowerAction::Lock => ShellAction::Lock,
            PowerAction::SignOut => ShellAction::SignOut,
            PowerAction::Quit => ShellAction::CloseDesktop,
        }
    }
}

/// Result of one interaction with the start menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartMenuChoice {
    /// Launch an app.
    App(AppId),
    /// Run a power action.
    Power(PowerAction),
    /// Switch to another account by its sign-in name.
    Switch(String),
    /// Toggle the fullscreen mode of the host viewport.
    Fullscreen,
    /// Switch between the light and the dark appearance.
    ToggleTheme,
    /// Open the command palette with every command and app.
    OpenPalette,
    /// Open the language picker of the tray chip.
    Language,
    /// Open a fixed external web page (GitHub repository or desktop download page).
    OpenLink(&'static str),
}

/// Public repository of the suite, opened by the start menu's GitHub chip.
pub const START_GITHUB_URL: &str = "https://github.com/Strudelcode/SOCDOF";
/// Download page of the desktop installer, opened by the start menu's download card.
pub const START_DOWNLOAD_URL: &str = "https://github.com/Strudelcode/SOCDOF/releases/latest";

/// Height the start menu's app list may grow to before it scrolls.
pub const START_MENU_LIST_HEIGHT: f32 = 260.0;
/// Width of the power flyout.
pub const POWER_FLYOUT_WIDTH: f32 = 196.0;

/// Entries of the power flyout with their catalogue keys and icons.
pub const POWER_ITEMS: [(PowerAction, &str, Icon); 3] = [
    (PowerAction::Lock, "power_lock", Icon::Moon),
    (PowerAction::SignOut, "power_sign_out", Icon::User),
    (PowerAction::Quit, "power_quit", Icon::Close),
];

/// State of the start menu.
#[derive(Debug, Clone, Default)]
pub struct StartMenu {
    open: bool,
    query: String,
    selected: usize,
    power_open: bool,
    power_selected: usize,
    accounts: Vec<AccountEntry>,
}

impl StartMenu {
    /// Builds a closed start menu.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the menu is visible.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens the menu with an empty query and the first entry selected.
    ///
    /// The account list is dropped, so the host refills it from the store whenever the menu opens.
    pub fn open(&mut self) {
        self.open = true;
        self.query.clear();
        self.selected = 0;
        self.power_open = false;
        self.power_selected = 0;
        self.accounts.clear();
    }

    /// Closes the menu.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// Toggles the menu.
    pub fn toggle(&mut self) {
        if self.open {
            self.close();
        } else {
            self.open();
        }
    }

    /// Whether the power flyout is open.
    pub fn power_open(&self) -> bool {
        self.power_open
    }

    /// Opens the power flyout with its first entry selected.
    pub fn open_power(&mut self) {
        self.power_open = true;
        self.power_selected = 0;
    }

    /// Closes the power flyout.
    pub fn close_power(&mut self) {
        self.power_open = false;
    }

    /// Toggles the power flyout.
    pub fn toggle_power(&mut self) {
        if self.power_open {
            self.close_power();
        } else {
            self.open_power();
        }
    }

    /// Index of the selected power entry.
    pub fn power_selected(&self) -> usize {
        self.power_selected
    }

    /// Moves the power selection with wrap-around.
    pub fn move_power_selection(&mut self, delta: i32) {
        let total = POWER_ITEMS.len() as i32;
        self.power_selected = (self.power_selected as i32 + delta).rem_euclid(total) as usize;
    }

    /// Escape handling: closes the power flyout first, then the menu.
    ///
    /// Returns whether the menu itself closed.
    pub fn dismiss(&mut self) -> bool {
        if self.power_open {
            self.close_power();
            false
        } else {
            self.close();
            true
        }
    }

    /// Accounts shown by the user switcher.
    pub fn accounts(&self) -> &[AccountEntry] {
        &self.accounts
    }

    /// Replaces the accounts shown by the user switcher.
    pub fn set_accounts(&mut self, accounts: Vec<AccountEntry>) {
        self.accounts = accounts;
    }

    /// Search text typed by the user.
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Replaces the search text and resets the selection.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
        self.selected = 0;
    }

    /// Index of the selected result.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// Selects a result by index, clamped to the current list.
    pub fn select(&mut self, index: usize) {
        self.selected = index;
    }

    /// Icon indices that match the query, in reading order.
    pub fn results(&self, icons: &IconGrid) -> Vec<usize> {
        let needle = self.query.trim().to_lowercase();
        icons
            .icons()
            .iter()
            .enumerate()
            .filter(|(_, icon)| {
                needle.is_empty()
                    || icon.label().to_lowercase().contains(&needle)
                    || icon.app().as_str().contains(&needle)
            })
            .map(|(index, _)| index)
            .collect()
    }

    /// Moves the selection through the results with wrap-around.
    pub fn move_selection(&mut self, delta: i32, total: usize) {
        if total == 0 {
            self.selected = 0;
            return;
        }
        let current = self.selected.min(total - 1) as i32;
        self.selected = (current + delta).rem_euclid(total as i32) as usize;
    }
}

/// State of the command palette.
#[derive(Debug, Clone, Default)]
pub struct CommandPalette {
    open: bool,
    closing: bool,
    query: String,
    selected: usize,
    search_error: bool,
}

impl CommandPalette {
    /// Builds a closed palette.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the palette is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Whether the palette still paints while its exit fade runs.
    pub fn is_visible(&self) -> bool {
        self.open || self.closing
    }

    /// Whether the palette is fading out and ignores input.
    pub fn is_closing(&self) -> bool {
        self.closing
    }

    /// Opens the palette with an empty query.
    pub fn open(&mut self) {
        self.open = true;
        self.closing = false;
        self.query.clear();
        self.selected = 0;
        self.search_error = false;
    }

    /// Closes the palette; a palette that was not open stays closed.
    pub fn close(&mut self) {
        if self.open {
            self.open = false;
            self.closing = true;
        }
    }

    /// Ends the close fade and drops the query.
    pub fn finish_close(&mut self) {
        self.open = false;
        self.closing = false;
        self.query.clear();
        self.selected = 0;
    }

    /// Search text typed by the user.
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Replaces the search text and resets the selection.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
        self.selected = 0;
        self.search_error = false;
    }

    /// Index of the selected command.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// Selects a command by index.
    pub fn select(&mut self, index: usize) {
        self.selected = index;
    }

    /// Command indices that match the query, best match first.
    pub fn results(&self, texts: &UiTexts) -> Vec<usize> {
        let mut ranked: Vec<(u32, usize)> = COMMANDS
            .iter()
            .enumerate()
            .filter_map(|(index, command)| {
                fuzzy_score(self.query(), texts.get(command.label_key)).map(|score| (score, index))
            })
            .collect();
        ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        ranked.into_iter().map(|(_, index)| index).collect()
    }

    /// Moves the selection through the results with wrap-around.
    pub fn move_selection(&mut self, delta: i32, total: usize) {
        if total == 0 {
            self.selected = 0;
            return;
        }
        let current = self.selected.min(total - 1) as i32;
        self.selected = (current + delta).rem_euclid(total as i32) as usize;
    }

    /// Action of the selected command, `None` when nothing matches.
    pub fn selected_action(&self, texts: &UiTexts) -> Option<ShellAction> {
        let results = self.results(texts);
        results
            .get(self.selected.min(results.len().saturating_sub(1)))
            .map(|index| COMMANDS[*index].action)
    }
}

/// Width of the palette card; the reference spotlight is `max-w-2xl` (672 points).
const PALETTE_WIDTH: f32 = 672.0;
/// Distance from the top of the screen, matching the reference's `pt-20`.
const PALETTE_TOP: f32 = 80.0;

#[derive(Debug, Clone)]
struct PaletteItem {
    label: String,
    detail: String,
    action: ShellAction,
    icon: Icon,
    /// Tile color of the entry; `None` keeps the account accent.
    tint: Option<Color32>,
    /// Small chip next to the title (invoice state).
    badge: Option<String>,
}

/// Category label under a shell command, like the reference's `categoryLabel`.
fn command_category_key(action: ShellAction) -> &'static str {
    match action {
        ShellAction::OpenStudio | ShellAction::OpenLayout => "palette_category_work",
        ShellAction::ToggleTheme | ShellAction::NextWallpaper => "palette_category_appearance",
        ShellAction::ShowOnboarding => "palette_category_help",
        ShellAction::QuickAction(_) => "palette_category_create",
        _ => "palette_category_system",
    }
}

/// Description of an app from the app store catalogue, empty when it has none.
fn app_description(texts: &UiTexts, slug: &str) -> String {
    // Catalogue keys use underscores; the one hyphenated slug (`app-store`) would otherwise miss.
    let key = format!("app_store_desc_{}", slug.replace('-', "_"));
    let value = texts.get(&key);
    if value == key {
        String::new()
    } else {
        value.to_string()
    }
}

/// Every launcher app that is not already one of the fixed commands.
///
/// The reference spotlight lists all modules of the app store with their description next to the
/// name; the commands cover the apps that also have a shell action, so those are skipped here to
/// keep one row per app. Apps without a chrome entry fall back to the label of the icon grid.
fn palette_app_results(query: &str, texts: &UiTexts, icons: &IconGrid) -> Vec<PaletteItem> {
    icons
        .icons()
        .iter()
        .filter(|icon| {
            !COMMANDS.iter().any(|command| {
                matches!(command.action, ShellAction::OpenApp(existing) if existing == icon.app())
            })
        })
        .filter_map(|icon| {
            let slug = icon.app().as_str();
            let chrome = crate::chrome::APPS
                .iter()
                .copied()
                .find(|app| app.slug == slug);
            let (label, detail, glyph, tint) = match chrome {
                Some(app) => (
                    crate::chrome::app_title(texts, app),
                    app_description(texts, slug),
                    app.icon,
                    Some(crate::chrome::tint(app)),
                ),
                None => (icon.label().to_string(), String::new(), icon.icon(), None),
            };
            if fuzzy_score(query, &label).is_none()
                && fuzzy_score(query, &detail).is_none()
                && fuzzy_score(query, slug).is_none()
            {
                return None;
            }
            Some(PaletteItem {
                label,
                detail,
                action: ShellAction::OpenApp(icon.app()),
                icon: glyph,
                tint,
                badge: None,
            })
        })
        .collect()
}

fn palette_command_results(
    state: &CommandPalette,
    texts: &UiTexts,
    icons: &IconGrid,
) -> Vec<PaletteItem> {
    state
        .results(texts)
        .into_iter()
        .filter_map(|index| {
            let command = COMMANDS[index];
            if let ShellAction::OpenApp(app) = command.action {
                icons.label_of(app)?;
            }
            let (icon, tint, detail) = match command.action {
                ShellAction::OpenApp(app) => {
                    let chrome = crate::chrome::app_chrome(app.as_str());
                    (
                        chrome.icon,
                        Some(crate::chrome::tint(chrome)),
                        app_description(texts, app.as_str()),
                    )
                }
                _ => (
                    command_icon(command.action),
                    None,
                    texts.get(command_category_key(command.action)).to_string(),
                ),
            };
            Some(PaletteItem {
                label: texts.get(command.label_key).to_string(),
                detail,
                action: command.action,
                icon,
                tint,
                badge: None,
            })
        })
        .collect()
}

fn palette_quick_action_results(
    query: &str,
    texts: &UiTexts,
    icons: &IconGrid,
) -> Vec<PaletteItem> {
    [
        PaletteQuickAction::NewInvoice,
        PaletteQuickAction::NewContact,
        PaletteQuickAction::NewProduct,
        PaletteQuickAction::NewStockMove,
        PaletteQuickAction::NewPurchase,
    ]
    .into_iter()
    .filter(|action| icons.label_of(action.app()).is_some())
    .filter_map(|action| {
        let label = texts.get(action.label_key());
        fuzzy_score(query, label)?;
        Some(PaletteItem {
            label: label.to_string(),
            detail: texts
                .get(command_category_key(ShellAction::QuickAction(action)))
                .to_string(),
            action: ShellAction::QuickAction(action),
            icon: Icon::Plus,
            tint: None,
            badge: None,
        })
    })
    .collect()
}

fn palette_record_match(query: &str, number: &str, name: &str, extra: &str) -> Option<u32> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Some(0);
    }
    let number = number.to_lowercase();
    let name = name.to_lowercase();
    let extra = extra.to_lowercase();
    // Exact numbers win, then names that start with the query, then every partial hit.
    if !number.is_empty() && number == query {
        return Some(100);
    }
    if name.starts_with(&query) {
        return Some(80);
    }
    if !number.is_empty() && number.starts_with(&query) {
        return Some(75);
    }
    if name.split_whitespace().any(|word| word.starts_with(&query)) {
        return Some(65);
    }
    if !number.is_empty() && number.contains(&query) {
        return Some(50);
    }
    if name.contains(&query) {
        return Some(40);
    }
    if extra.contains(&query) {
        return Some(20);
    }
    None
}

fn join_detail(parts: &[&str]) -> String {
    parts
        .iter()
        .filter(|part| !part.trim().is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" · ")
}

fn palette_record_results(
    store: &Store,
    texts: &UiTexts,
    icons: &IconGrid,
    query: &str,
) -> socdof_core::CoreResult<Vec<PaletteItem>> {
    let query = query.trim().to_lowercase();
    let empty = query.is_empty();
    let limit = if empty { 1 } else { 4 };
    let can_contacts = icons.label_of(AppId::new("contacts")).is_some();
    let can_invoices = icons.label_of(AppId::new("invoices")).is_some();
    let can_products = icons.label_of(AppId::new("products")).is_some();
    let can_fleet = icons.label_of(AppId::new("fleet")).is_some();
    let can_projects = icons.label_of(AppId::new("projects")).is_some();
    let mut hits: Vec<(u32, u8, String, PaletteItem)> = Vec::new();

    if can_contacts {
        let chrome = crate::chrome::app_chrome("contacts");
        let mut matches = Vec::new();
        for contact in store.list_contacts()? {
            let label = contact.display_name();
            let company = contact.company_name.clone().unwrap_or_default();
            let email = contact.email.clone().unwrap_or_default();
            let city = contact.city.clone().unwrap_or_default();
            let phone = contact.phone.clone().unwrap_or_default();
            let extra = format!("{company} {email} {phone} {city}");
            if let Some(score) = palette_record_match(&query, "", &label, &extra) {
                let detail = if !company.trim().is_empty() && company != label {
                    company
                } else if !email.trim().is_empty() {
                    email
                } else {
                    city
                };
                matches.push((
                    score,
                    PaletteItem {
                        label,
                        detail,
                        action: ShellAction::OpenRecord(PaletteRecord::new(
                            PaletteRecordKind::Contact,
                            contact.id,
                        )),
                        icon: Icon::Users,
                        tint: Some(crate::chrome::tint(chrome)),
                        badge: Some(texts.get("palette_type_contact").to_string()),
                    },
                ));
            }
        }
        matches.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.label.to_lowercase().cmp(&b.1.label.to_lowercase()))
        });
        for (score, item) in matches.into_iter().take(limit) {
            hits.push((score, 0, item.label.clone(), item));
        }
    }

    if can_invoices {
        let chrome = crate::chrome::app_chrome("invoices");
        let contacts: Vec<_> = if can_contacts {
            store.list_contacts()?
        } else {
            Vec::new()
        };
        let mut matches = Vec::new();
        for invoice in store.list_invoices()? {
            let contact_name = store
                .invoice_recipient(&invoice)?
                .map(|contact| contact.display_name())
                .or_else(|| {
                    contacts
                        .iter()
                        .find(|contact| contact.id == invoice.contact_id)
                        .map(|contact| contact.display_name())
                })
                .unwrap_or_default();
            let status = texts.get(crate::invoices::status_key(invoice.status));
            let amount = invoice.total_gross().to_decimal_string();
            let lines = invoice
                .lines
                .iter()
                .map(|line| line.description.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            let note = invoice.note.as_deref().unwrap_or_default();
            let extra = format!("{note} {lines} {status}");
            if let Some(score) =
                palette_record_match(&query, &invoice.number, &contact_name, &extra)
            {
                let detail = join_detail(&[&contact_name, &amount, status]);
                matches.push((
                    score,
                    PaletteItem {
                        label: invoice.number.clone(),
                        detail,
                        action: ShellAction::OpenRecord(PaletteRecord::new(
                            PaletteRecordKind::Invoice,
                            invoice.id,
                        )),
                        icon: Icon::Receipt,
                        tint: Some(crate::chrome::tint(chrome)),
                        badge: Some(texts.get("palette_type_invoice").to_string()),
                    },
                ));
            }
        }
        matches.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.label.to_lowercase().cmp(&b.1.label.to_lowercase()))
        });
        for (score, item) in matches.into_iter().take(limit) {
            hits.push((score, 1, item.label.clone(), item));
        }
    }

    if can_invoices {
        let chrome = crate::chrome::app_chrome("invoices");
        let contacts = store.list_contacts()?;
        let mut matches = Vec::new();
        for offer in store.list_offers()? {
            let recipient = contacts
                .iter()
                .find(|contact| contact.id == offer.contact_id)
                .map(|contact| contact.display_name())
                .unwrap_or_default();
            let status = texts.get(crate::invoices::offer_status_key(offer.status));
            let amount = offer.total_gross().to_decimal_string();
            let subject = offer.subject.clone().unwrap_or_default();
            let note = offer.note.as_deref().unwrap_or_default();
            let extra = format!("{subject} {note} {status}");
            let name = if subject.trim().is_empty() {
                recipient.clone()
            } else {
                subject.clone()
            };
            if let Some(score) = palette_record_match(
                &query,
                &offer.number,
                &name,
                &format!("{recipient} {extra}"),
            ) {
                let detail = join_detail(&[&recipient, &amount, status]);
                matches.push((
                    score,
                    PaletteItem {
                        label: offer.number.clone(),
                        detail,
                        action: ShellAction::OpenRecord(PaletteRecord::new(
                            PaletteRecordKind::Offer,
                            offer.id,
                        )),
                        icon: Icon::FileText,
                        tint: Some(crate::chrome::tint(chrome)),
                        badge: Some(texts.get("palette_type_offer").to_string()),
                    },
                ));
            }
        }
        matches.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.label.to_lowercase().cmp(&b.1.label.to_lowercase()))
        });
        for (score, item) in matches.into_iter().take(limit) {
            hits.push((score, 2, item.label.clone(), item));
        }
    }

    if can_products {
        let chrome = crate::chrome::app_chrome("products");
        let stock_label = texts.get("palette_stock");
        let mut matches = Vec::new();
        for product in store.list_products()? {
            let barcode = product.barcode.as_deref().unwrap_or_default();
            let description = product.description.as_deref().unwrap_or_default();
            let extra = format!("{barcode} {} {description}", product.category);
            if let Some(score) = palette_record_match(&query, &product.sku, &product.name, &extra) {
                let stock = format!("{stock_label}: {} {}", product.stock, product.unit);
                let detail = join_detail(&[&product.sku, &stock]);
                matches.push((
                    score,
                    PaletteItem {
                        label: product.name.clone(),
                        detail,
                        action: ShellAction::OpenRecord(PaletteRecord::new(
                            PaletteRecordKind::Product,
                            product.id,
                        )),
                        icon: Icon::Package,
                        tint: Some(crate::chrome::tint(chrome)),
                        badge: Some(texts.get("palette_type_product").to_string()),
                    },
                ));
            }
        }
        matches.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.label.to_lowercase().cmp(&b.1.label.to_lowercase()))
        });
        for (score, item) in matches.into_iter().take(limit) {
            hits.push((score, 3, item.label.clone(), item));
        }
    }

    if can_fleet {
        let chrome = crate::chrome::app_chrome("fleet");
        let mut matches = Vec::new();
        for trip in store.fleet_trips()? {
            let route = format!(
                "{} → {}",
                trip.start_location.trim(),
                trip.end_location.trim()
            );
            let label = if trip.reason.trim().is_empty() {
                route.clone()
            } else {
                trip.reason.clone()
            };
            let extra = format!(
                "{} {} {} {} {}",
                trip.driver, trip.customer_name, route, trip.date, trip.notes
            );
            let number = trip.vehicle_plate.clone();
            if let Some(score) = palette_record_match(&query, &number, &label, &extra) {
                let km = format!("{} km", trip.distance_km);
                let detail = join_detail(&[&trip.date, &trip.vehicle_plate, &km]);
                matches.push((
                    score,
                    PaletteItem {
                        label,
                        detail,
                        action: ShellAction::OpenRecord(PaletteRecord::new(
                            PaletteRecordKind::Trip,
                            trip.id,
                        )),
                        icon: Icon::Car,
                        tint: Some(crate::chrome::tint(chrome)),
                        badge: Some(texts.get("palette_type_trip").to_string()),
                    },
                ));
            }
        }
        matches.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.label.to_lowercase().cmp(&b.1.label.to_lowercase()))
        });
        for (score, item) in matches.into_iter().take(limit) {
            hits.push((score, 4, item.label.clone(), item));
        }
    }

    if can_projects {
        let chrome = crate::chrome::app_chrome("projects");
        let mut matches = Vec::new();
        for project in store.projects()? {
            let budget =
                socdof_core::money::Money::from_cents(project.budget_cents).to_decimal_string();
            let extra = format!(
                "{} {} {} {} {}",
                project.client_name,
                project.description,
                project.status,
                project.category,
                project.deadline
            );
            if let Some(score) = palette_record_match(&query, &project.code, &project.title, &extra)
            {
                let detail = join_detail(&[&project.code, &project.client_name, &budget]);
                matches.push((
                    score,
                    PaletteItem {
                        label: project.title.clone(),
                        detail,
                        action: ShellAction::OpenRecord(PaletteRecord::new(
                            PaletteRecordKind::Project,
                            project.id,
                        )),
                        icon: Icon::Folder,
                        tint: Some(crate::chrome::tint(chrome)),
                        badge: Some(texts.get("palette_type_project").to_string()),
                    },
                ));
            }
        }
        matches.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.label.to_lowercase().cmp(&b.1.label.to_lowercase()))
        });
        for (score, item) in matches.into_iter().take(limit) {
            hits.push((score, 5, item.label.clone(), item));
        }
    }

    hits.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.2.to_lowercase().cmp(&b.2.to_lowercase()))
    });
    let cap = if empty { 6 } else { 20 };
    Ok(hits.into_iter().take(cap).map(|hit| hit.3).collect())
}

/// Scores a label against a query: prefix beats substring, substring beats subsequence.
pub fn fuzzy_score(query: &str, label: &str) -> Option<u32> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Some(0);
    }
    let haystack = label.to_lowercase();
    if haystack.starts_with(&needle) {
        return Some(3);
    }
    if haystack.contains(&needle) {
        return Some(2);
    }
    let mut chars = haystack.chars();
    for wanted in needle.chars() {
        if !chars.any(|candidate| candidate == wanted) {
            return None;
        }
    }
    Some(1)
}

/// State of the tray flyout.
#[derive(Debug, Clone, Default)]
pub struct Tray {
    open: bool,
}

impl Tray {
    /// Builds a closed tray flyout.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the flyout is visible.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens the flyout.
    pub fn open(&mut self) {
        self.open = true;
    }

    /// Closes the flyout.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// Toggles the flyout.
    pub fn toggle(&mut self) {
        self.open = !self.open;
    }
}

/// Quick action of the tray flyout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    /// Switches the appearance.
    ToggleTheme,
    /// Selects the next wallpaper.
    NextWallpaper,
    /// Shows the onboarding again.
    ShowOnboarding,
    /// Leaves the desktop.
    CloseDesktop,
}

impl From<TrayAction> for ShellAction {
    fn from(action: TrayAction) -> Self {
        match action {
            TrayAction::ToggleTheme => ShellAction::ToggleTheme,
            TrayAction::NextWallpaper => ShellAction::NextWallpaper,
            TrayAction::ShowOnboarding => ShellAction::ShowOnboarding,
            TrayAction::CloseDesktop => ShellAction::CloseDesktop,
        }
    }
}

/// Multi-page first-run flow.
#[derive(Debug, Clone, Default)]
pub struct Onboarding {
    step: usize,
    seen: bool,
}

impl Onboarding {
    /// Builds an unseen onboarding that starts on the first page.
    pub fn new() -> Self {
        Self::default()
    }

    /// Restores the seen flag, for example from the window host's storage.
    pub fn restore(seen: bool) -> Self {
        Self { step: 0, seen }
    }

    /// Whether the flow still has to be shown.
    pub fn is_open(&self) -> bool {
        !self.seen
    }

    /// Current page, counted from zero.
    pub fn step(&self) -> usize {
        self.step
    }

    /// Whether the flow was completed or skipped before.
    pub fn seen(&self) -> bool {
        self.seen
    }

    /// One-based page and total pages.
    pub fn progress(&self) -> (usize, usize) {
        (self.step + 1, ONBOARDING_STEPS)
    }

    /// Goes to the next page; the last page finishes the flow.
    pub fn next(&mut self) {
        if self.step + 1 >= ONBOARDING_STEPS {
            self.finish();
        } else {
            self.step += 1;
        }
    }

    /// Goes back one page.
    pub fn back(&mut self) {
        self.step = self.step.saturating_sub(1);
    }

    /// Marks the flow as seen and hides it.
    pub fn finish(&mut self) {
        self.seen = true;
        self.step = 0;
    }

    /// Shows the flow again from the first page.
    pub fn restart(&mut self) {
        self.seen = false;
        self.step = 0;
    }
}

/// Taskbar overflow menu for app buttons that no longer fit on the bar.
#[derive(Debug, Clone, Default)]
pub struct OverflowMenu {
    open: bool,
}

impl OverflowMenu {
    /// Builds a closed menu.
    pub fn new() -> Self {
        Self { open: false }
    }

    /// Whether the menu is visible.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Shows the menu.
    pub fn open(&mut self) {
        self.open = true;
    }

    /// Hides the menu.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// Toggles the menu.
    pub fn toggle(&mut self) {
        self.open = !self.open;
    }
}

/// One virtual desktop of the task view.
///
/// Mirrors the reference `VirtualDesktop` type: a stable id (`desktop-<n>`), the name shown on the
/// strip card and nothing else that the desktop view needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualDesktop {
    id: String,
    name: String,
}

impl VirtualDesktop {
    /// Builds a desktop from an id and its display name.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
        }
    }

    /// Stable identifier.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Name on the strip card.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Short label of the reference "move to" buttons (`Desktop 2` becomes `D2`).
    pub fn short_name(&self) -> String {
        self.name.replace("Desktop ", "D")
    }
}

/// Task view overlay with the virtual desktops and the window overview.
///
/// The reference keeps the desktops in `DesktopWindowWorkspace` and shows them in `TaskViewModal`;
/// the native shell keeps the same state here, so the strip, its rename editor and the active
/// desktop survive a frame and are persisted with the account layout.
#[derive(Debug, Clone)]
pub struct TaskView {
    open: bool,
    desktops: Vec<VirtualDesktop>,
    active: String,
    editing: Option<String>,
    rename: String,
    rename_focus: bool,
}

impl Default for TaskView {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskView {
    /// Builds a closed task view with the two reference desktops.
    pub fn new() -> Self {
        let desktops: Vec<VirtualDesktop> =
            socdof_core::settings_service::default_virtual_desktops()
                .into_iter()
                .map(|desktop| VirtualDesktop::new(desktop.id, desktop.name))
                .collect();
        let active = desktops
            .first()
            .map(|desktop| desktop.id.clone())
            .unwrap_or_else(|| "desktop-1".to_string());
        Self {
            open: false,
            desktops,
            active,
            editing: None,
            rename: String::new(),
            rename_focus: false,
        }
    }

    /// Whether the overview is visible.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Shows the overview.
    pub fn open(&mut self) {
        self.open = true;
    }

    /// Hides the overview and stops an inline rename.
    pub fn close(&mut self) {
        self.open = false;
        self.editing = None;
    }

    /// Toggles the overview.
    pub fn toggle(&mut self) {
        if self.open {
            self.close();
        } else {
            self.open();
        }
    }

    /// Desktops in strip order.
    pub fn desktops(&self) -> &[VirtualDesktop] {
        &self.desktops
    }

    /// Id of the active desktop.
    pub fn active_id(&self) -> &str {
        &self.active
    }

    /// Whether a desktop id is the active one.
    pub fn is_active(&self, id: &str) -> bool {
        self.active == id
    }

    /// Whether the desktop id exists.
    pub fn has_desktop(&self, id: &str) -> bool {
        self.desktops.iter().any(|desktop| desktop.id == id)
    }

    /// Makes a desktop active. Returns whether the id existed.
    pub fn select(&mut self, id: &str) -> bool {
        if !self.has_desktop(id) {
            return false;
        }
        self.active = id.to_owned();
        self.editing = None;
        self.open = false;
        true
    }

    /// Adds a desktop named like the reference (`Desktop <count + 1>`) and makes it active.
    pub fn add(&mut self) -> Option<String> {
        if self.desktops.len() >= socdof_core::settings_service::DESKTOP_MAX_VIRTUAL_DESKTOPS {
            return None;
        }
        // The reference numbers the new desktop by the current count, not by the highest id.
        let name = format!("Desktop {}", self.desktops.len() + 1);
        let id = format!("desktop-{}", self.desktops.len() + 1);
        let id = if self.has_desktop(&id) {
            let mut next = self.desktops.len() + 1;
            loop {
                let candidate = format!("desktop-{next}");
                if !self.has_desktop(&candidate) {
                    break candidate;
                }
                next += 1;
            }
        } else {
            id
        };
        self.desktops.push(VirtualDesktop::new(id.clone(), name));
        self.active = id.clone();
        self.editing = None;
        self.open = false;
        Some(id)
    }

    /// Removes a desktop. Returns the desktop that takes over when the active one is removed.
    ///
    /// The reference keeps at least one desktop and never removes the last card.
    pub fn remove(&mut self, id: &str) -> Option<String> {
        if self.desktops.len() <= 1 {
            return None;
        }
        let position = self.desktops.iter().position(|desktop| desktop.id == id)?;
        self.desktops.remove(position);
        if self.editing.as_deref() == Some(id) {
            self.editing = None;
        }
        let fallback = self.desktops[0].id.clone();
        if self.active == id {
            self.active = fallback.clone();
        }
        Some(fallback)
    }

    /// Renames a desktop; blank names are ignored like the reference.
    pub fn rename(&mut self, id: &str, name: &str) -> bool {
        let name = name.trim();
        if name.is_empty() {
            return false;
        }
        let Some(desktop) = self.desktops.iter_mut().find(|desktop| desktop.id == id) else {
            return false;
        };
        desktop.name = name
            .chars()
            .take(socdof_core::settings_service::VIRTUAL_DESKTOP_NAME_MAX)
            .collect();
        true
    }

    /// Starts the inline rename of a desktop.
    pub fn begin_rename(&mut self, id: &str) -> bool {
        let Some(desktop) = self.desktops.iter().find(|desktop| desktop.id == id) else {
            return false;
        };
        self.rename = desktop.name.clone();
        self.editing = Some(id.to_owned());
        self.rename_focus = true;
        true
    }

    /// Whether the rename editor still has to take the keyboard focus.
    pub fn take_rename_focus(&mut self) -> bool {
        std::mem::take(&mut self.rename_focus)
    }

    /// Desktop whose name is being edited.
    pub fn rename_target(&self) -> Option<&str> {
        self.editing.as_deref()
    }

    /// Buffer of the inline rename.
    pub fn rename_buffer_mut(&mut self) -> &mut String {
        &mut self.rename
    }

    /// Applies the inline rename.
    pub fn commit_rename(&mut self) -> bool {
        let Some(id) = self.editing.clone() else {
            return false;
        };
        let buffer = self.rename.clone();
        let renamed = self.rename(&id, &buffer);
        self.editing = None;
        renamed
    }

    /// Drops the inline rename.
    pub fn cancel_rename(&mut self) {
        self.editing = None;
    }

    /// Switches to the previous or next desktop, wrapping around like the reference shortcut.
    pub fn step(&mut self, forward: bool) -> Option<String> {
        if self.desktops.len() < 2 {
            return None;
        }
        let current = self
            .desktops
            .iter()
            .position(|desktop| desktop.id == self.active)
            .unwrap_or(0);
        let next = if forward {
            (current + 1) % self.desktops.len()
        } else {
            (current + self.desktops.len() - 1) % self.desktops.len()
        };
        let id = self.desktops[next].id.clone();
        self.active = id.clone();
        Some(id)
    }

    /// Replaces the desktops from a saved layout, keeping a sane active desktop.
    pub fn restore(&mut self, desktops: impl IntoIterator<Item = (String, String)>, active: &str) {
        let restored: Vec<VirtualDesktop> = desktops
            .into_iter()
            .map(|(id, name)| VirtualDesktop::new(id, name))
            .collect();
        if restored.is_empty() {
            *self = Self::new();
            return;
        }
        self.desktops = restored;
        self.active = if self.has_desktop(active) {
            active.to_owned()
        } else {
            self.desktops[0].id.clone()
        };
        self.editing = None;
    }
}

/// Shell overlays, wallpaper and widgets of the desktop.
#[derive(Debug, Clone, Default)]
pub struct ShellState {
    /// Start menu.
    pub start: StartMenu,
    /// Command palette.
    pub palette: CommandPalette,
    /// Tray flyout.
    pub tray: Tray,
    /// First-run flow.
    pub onboarding: Onboarding,
    /// Wallpaper selection.
    pub wallpaper: WallpaperState,
    /// Widgets layer.
    pub widgets: WidgetLayer,
    /// Studio drawer with the letterhead and the clean mode.
    pub studio: StudioState,
    /// Window overview.
    pub task_view: TaskView,
    /// Overflow menu of app buttons that do not fit on the taskbar.
    pub overflow: OverflowMenu,
    /// Clock settings of the company profile (date format, seconds, time zone).
    pub clock: crate::desktop::ClockSettings,
    /// Desktop folders that group app icons.
    pub folders: crate::desktop::FolderSet,
    /// Files filed on the desktop and its folders, plus the upload location.
    pub storage: crate::desktop::DesktopStorage,
    /// Language picker of the tray chip (`LanguageSelectionModal` in the reference).
    pub language_modal: bool,
    /// Right-click menu of an app button.
    ///
    /// The reference opens the same card from a taskbar button, a desktop tile and a start-menu
    /// tile (`taskbarIconContextMenu`, `desktopIconContextMenu`, `startMenuIconContextMenu`), so all
    /// three of them store it here.
    pub taskbar_menu: Option<crate::desktop::TaskbarMenu>,
    /// Apps pinned to the taskbar, in bar order.
    ///
    /// The reference persists `pinnedTaskbar`; a host starts from [`crate::desktop::PINNED_TASKBAR`]
    /// and replaces the list with the stored order. Pinning appends, unpinning removes.
    pub taskbar_pins: Vec<crate::desktop::AppId>,
}

impl ShellState {
    /// Builds the default shell: closed overlays, aurora wallpaper, widgets on.
    pub fn new() -> Self {
        Self {
            start: StartMenu::new(),
            palette: CommandPalette::new(),
            tray: Tray::new(),
            onboarding: Onboarding::new(),
            wallpaper: WallpaperState::default(),
            widgets: WidgetLayer::new(),
            studio: StudioState::new(),
            task_view: TaskView::new(),
            overflow: OverflowMenu::new(),
            clock: crate::desktop::ClockSettings::default(),
            folders: crate::desktop::FolderSet::new(),
            storage: crate::desktop::DesktopStorage::new(),
            language_modal: false,
            taskbar_menu: None,
            taskbar_pins: crate::desktop::PINNED_TASKBAR
                .iter()
                .map(|slug| crate::desktop::AppId::new(slug))
                .collect(),
        }
    }

    /// Whether an app sits on the taskbar.
    pub fn taskbar_pinned(&self, app: crate::desktop::AppId) -> bool {
        self.taskbar_pins.contains(&app)
    }

    /// Pins an app at the end of the bar. Returns whether the bar changed.
    pub fn pin_taskbar(&mut self, app: crate::desktop::AppId) -> bool {
        if self.taskbar_pinned(app) {
            return false;
        }
        self.taskbar_pins.push(app);
        true
    }

    /// Releases an app from the bar. Returns whether the bar changed.
    pub fn unpin_taskbar(&mut self, app: crate::desktop::AppId) -> bool {
        let before = self.taskbar_pins.len();
        self.taskbar_pins.retain(|pinned| *pinned != app);
        self.taskbar_pins.len() != before
    }

    /// Closes start menu, palette and tray flyout.
    pub fn close_overlays(&mut self) {
        self.start.close();
        self.palette.close();
        self.tray.close();
        self.task_view.close();
        self.overflow.close();
        self.taskbar_menu = None;
    }

    /// Dismisses the highest-priority transient overlay without disturbing other shell state.
    /// First-run onboarding is intentionally modal and is not dismissed by Escape.
    pub fn dismiss_top_overlay(&mut self) -> bool {
        if self.task_view.rename_target().is_some() {
            // `Escape` in the inline editor only drops the rename, like the reference input.
            self.task_view.cancel_rename();
            return true;
        }
        if self.taskbar_menu.is_some() {
            self.taskbar_menu = None;
        } else if self.task_view.is_open() {
            self.task_view.close();
        } else if self.palette.is_open() {
            self.palette.close();
        } else if self.start.is_open() {
            self.start.close();
        } else if self.tray.is_open() {
            self.tray.close();
        } else if self.overflow.is_open() {
            self.overflow.close();
        } else {
            return false;
        }
        true
    }

    /// Whether any overlay is visible.
    pub fn overlay_open(&self) -> bool {
        self.onboarding.is_open()
            || self.start.is_open()
            || self.palette.is_open()
            || self.tray.is_open()
            || self.task_view.is_open()
            || self.overflow.is_open()
            || self.folders.overlay_open()
    }

    /// Opens the start menu and closes the other overlays.
    pub fn open_start(&mut self) {
        self.close_overlays();
        self.start.open();
    }

    /// Toggles the start menu.
    pub fn toggle_start(&mut self) {
        if self.start.is_open() {
            self.close_overlays();
        } else {
            self.open_start();
        }
    }

    /// Opens the command palette and closes the other overlays.
    pub fn open_palette(&mut self) {
        self.close_overlays();
        self.palette.open();
    }

    /// Toggles the taskbar overflow menu, closing the other overlays first.
    pub fn toggle_overflow(&mut self) {
        if self.overflow.is_open() {
            self.close_overlays();
        } else {
            self.close_overlays();
            self.overflow.open();
        }
    }

    /// Toggles the tray flyout.
    pub fn toggle_tray(&mut self) {
        if self.tray.is_open() {
            self.close_overlays();
        } else {
            self.close_overlays();
            self.tray.open();
        }
    }
}

/// Focus key of an overlay, so switching overlays re-seats the focus.
/// Asks the next frame of any host to open the command palette (title-bar search button).
pub fn request_palette(ctx: &Context) {
    ctx.data_mut(|data| data.insert_temp(Id::new("socdof-palette-request"), true));
}

/// Takes a pending palette request, if the search button was activated.
pub fn take_palette_request(ctx: &Context) -> bool {
    ctx.data_mut(|data| data.remove_temp::<bool>(Id::new("socdof-palette-request")))
        .unwrap_or(false)
}

fn overlay_key(name: &str) -> Id {
    Id::new(("socdof-shell-overlay", name))
}

/// Opens or keeps the focus trap of an overlay.
fn begin_overlay(focus: &mut FocusState, key: Id, trigger: Id) {
    if focus.overlay_key() != Some(key) {
        focus.open_overlay_for(key, trigger);
    }
    focus.collecting(true);
}

/// Releases the focus trap and drops the focus back to the screen.
fn end_overlay(focus: &mut FocusState) {
    focus.collecting(false);
    focus.close_overlay();
    focus.set_focus(None);
}

/// Whether the pointer clicked outside `rect`.
fn pointer_clicked_outside(ctx: &Context, rect: Rect) -> bool {
    ctx.input(|input| {
        input.pointer.any_click()
            && input
                .pointer
                .interact_pos()
                .is_some_and(|pos| !rect.contains(pos))
    })
}

/// Panel frame of every overlay.
fn panel_frame(theme: &Theme) -> egui::Frame {
    egui::Frame::none()
        .fill(theme.palette.surface)
        .stroke(Stroke::new(1.0_f32, theme.palette.border))
        .rounding(egui::Rounding::same(RADIUS_CARD))
        .inner_margin(egui::Margin::same(12.0))
}

/// Company and account line of the start menu header and footer.
pub struct StartMenuHeader<'a> {
    /// Company name printed next to the logo.
    pub company: &'a str,
    /// Display name of the signed-in account.
    pub user: &'a str,
    /// Role label under the display name.
    pub role: &'a str,
}

/// Content width of the start menu panel.
///
/// The reference panel is 384 points wide with twenty points of padding on both sides, so its
/// content column is 342 points wide (`DesktopWindowWorkspace.tsx`, `w-96 p-5`).
pub const START_MENU_WIDTH: f32 = 342.0;
/// Tile order of the start menu's pinned grid, left to right and top to bottom.
///
/// The reference lists the pinned desktop apps in this order in the start menu
/// (`DesktopWindowWorkspace.tsx`, `pinnedDesktop`), which differs from the column-first desktop grid.
pub const START_MENU_APPS: [&str; 8] = [
    "settings",
    "dashboard",
    "app-store",
    "documentation",
    "contacts",
    "calendar",
    "calculator",
    "widgets",
];
/// Margin inside the start menu frame (the reference `p-5`).
pub const START_FRAME_MARGIN: f32 = 20.0;
/// Left inset of the panel from the screen edge (the reference `left-4`).
pub const START_MENU_INSET: f32 = 16.0;

/// Frame of the start menu panel: white card, twelve point radius, twenty point padding.
/// Frame of the start menu card. The blur of `Startmenü & Taskleiste` lowers the fill alpha, so the
/// panel becomes as translucent as the reference `backdrop-blur` card.
fn start_frame(theme: &Theme, blur: u8) -> egui::Frame {
    let max = crate::settings::MAX_START_MENU_BLUR.max(1) as f32;
    let alpha = 255.0 - (blur.min(crate::settings::MAX_START_MENU_BLUR) as f32 / max) * 120.0;
    egui::Frame::none()
        .fill(crate::tokens::with_alpha(
            theme.palette.surface,
            alpha.round() as u8,
        ))
        .stroke(Stroke::new(1.0_f32, theme.palette.border))
        .rounding(egui::Rounding::same(16.0))
        .inner_margin(egui::Margin::same(START_FRAME_MARGIN))
        .shadow(egui::epaint::Shadow {
            offset: egui::Vec2::new(0.0, 6.0),
            blur: 24.0,
            spread: 0.0,
            color: Color32::from_black_alpha(if theme.appearance.is_dark() { 90 } else { 34 }),
        })
}

/// Shortens a label until it fits `max_width` and appends an ellipsis.
fn fitted_label(
    painter: &egui::Painter,
    text: &str,
    font: FontId,
    color: Color32,
    max_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut label = text.to_owned();
    let mut galley = painter.layout_no_wrap(label.clone(), font.clone(), color);
    while galley.size().x > max_width && !label.is_empty() {
        label.pop();
        galley = painter.layout_no_wrap(format!("{label}…"), font.clone(), color);
    }
    galley
}

/// Horizontal rule between the sections of the start menu.
fn start_rule(ui: &mut Ui, theme: &Theme) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, theme.palette.border);
}

/// Square icon button of the start menu footer.
fn start_footer_button(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    rect: Rect,
    icon: Icon,
    label: &str,
    active: bool,
) -> bool {
    let id = Id::new(("socdof-start-footer", label));
    let response = ui.interact(rect, id, Sense::click());
    let focused = focus.register(id);
    let painter = ui.painter();
    // The reference footer toggles sit on a soft slate disc (`p-1.5 rounded-full bg-slate-100`).
    painter.circle_filled(
        rect.center(),
        14.0,
        if active || focused || response.hovered() {
            theme.accent.light
        } else {
            theme.palette.surface_muted
        },
    );
    icon.draw(
        painter,
        Rect::from_center_size(rect.center(), Vec2::splat(16.0)),
        if active || focused {
            theme.accent_text()
        } else {
            theme.palette.text_muted
        },
        1.6,
    );
    if focused {
        focus.ring(ui, theme, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, label));
    response.clicked() || focus.activate(id)
}

/// One quick-link chip of the start menu (language, handbook, GitHub, feedback).
#[allow(clippy::too_many_arguments)]
fn start_quick_chip(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    rect: Rect,
    key: &str,
    icon: Icon,
    label: &str,
    tooltip: &str,
) -> bool {
    let id = Id::new(("socdof-start-quick", key));
    let response = ui.interact(rect, id, Sense::click()).on_hover_text(tooltip);
    let focused = focus.register(id);
    crate::parity::record("start-quick", key, rect);
    let dark = theme.appearance.is_dark();
    let (background, foreground) = match key {
        "language" if dark => (
            Color32::from_rgba_unmultiplied(0x02, 0x2c, 0x22, 140),
            Color32::from_rgb(0x6e, 0xe7, 0xb7),
        ),
        "language" => (
            Color32::from_rgb(0xec, 0xfd, 0xf5),
            Color32::from_rgb(0x04, 0x78, 0x57),
        ),
        "docs" if dark => (
            Color32::from_rgba_unmultiplied(0x08, 0x2f, 0x49, 140),
            Color32::from_rgb(0x7d, 0xd3, 0xfc),
        ),
        "docs" => (
            Color32::from_rgb(0xf0, 0xf9, 0xff),
            Color32::from_rgb(0x03, 0x69, 0xa1),
        ),
        "feedback" if dark => (
            Color32::from_rgba_unmultiplied(0x43, 0x1a, 0x07, 140),
            Color32::from_rgb(0xfd, 0xba, 0x74),
        ),
        "feedback" => (
            Color32::from_rgb(0xff, 0xf7, 0xed),
            Color32::from_rgb(0xc4, 0x32, 0x0c),
        ),
        _ if dark => (
            Color32::from_rgb(0x1e, 0x29, 0x3b),
            Color32::from_rgb(0xe2, 0xe8, 0xf0),
        ),
        _ => (
            Color32::from_rgb(0xf1, 0xf5, 0xf9),
            Color32::from_rgb(0x1d, 0x29, 0x39),
        ),
    };
    let painter = ui.painter().clone();
    let hovered = response.hovered() || focused;
    painter.rect(
        rect,
        egui::Rounding::same(10.0),
        background,
        Stroke::new(
            1.0_f32,
            if hovered {
                foreground.gamma_multiply(0.55)
            } else {
                foreground.gamma_multiply(0.25)
            },
        ),
    );
    let galley = fitted_label(
        &painter,
        label,
        FontId::new(10.5, crate::theme::semibold()),
        foreground,
        rect.width() - 24.0,
    );
    let content_width = 14.0 + 4.0 + galley.size().x;
    let left = rect.center().x - content_width / 2.0;
    icon.draw(
        &painter,
        Rect::from_center_size(Pos2::new(left + 7.0, rect.center().y), Vec2::splat(14.0)),
        foreground,
        1.5,
    );
    painter.galley(
        Pos2::new(left + 18.0, rect.center().y - galley.size().y / 2.0),
        galley,
        foreground,
    );
    if focused {
        focus.ring(ui, theme, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, label));
    response.clicked() || focus.activate(id)
}

/// Everything the start menu panel paints with, grouped to keep the painter call readable.
struct StartMenuDraw<'a> {
    theme: &'a Theme,
    texts: &'a UiTexts,
    icons: &'a IconGrid,
    header: &'a StartMenuHeader<'a>,
}

/// Draws the start menu card: company header, search, pinned tiles and the account footer.
fn start_menu_panel(
    ui: &mut Ui,
    draw: &StartMenuDraw<'_>,
    focus: &mut FocusState,
    state: &mut StartMenu,
    chosen: &mut Option<StartMenuChoice>,
    menu: &mut Option<crate::desktop::TaskbarMenu>,
) {
    let StartMenuDraw {
        theme,
        texts,
        icons,
        header,
    } = draw;
    let width = START_MENU_WIDTH.min(ui.available_width());
    ui.set_width(width);
    let painter = ui.painter().clone();
    // Header (`flex items-center gap-2.5 pb-3.5 border-b`): the mark, then the company name.
    let (head, _) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::hover());
    let logo = Rect::from_min_size(head.min, Vec2::splat(36.0));
    crate::tokens::gradient_round_rect(
        &painter,
        logo,
        12.0,
        &[
            Color32::from_rgb(0x47, 0x55, 0x69),
            Color32::from_rgb(0x0f, 0x17, 0x2a),
        ],
    );
    painter.text(
        logo.center(),
        Align2::CENTER_CENTER,
        "S",
        FontId::new(20.0, crate::theme::semibold()),
        Color32::WHITE,
    );
    let company = fitted_label(
        &painter,
        header.company,
        FontId::new(14.0, crate::theme::semibold()),
        theme.palette.text,
        width - 46.0,
    );
    painter.galley(
        Pos2::new(head.left() + 46.0, head.center().y - company.size().y / 2.0),
        company,
        theme.palette.text,
    );
    ui.add_space(14.0);
    start_rule(ui, theme);
    // Search (`py-2.5` around a thirty point field).
    ui.add_space(10.0);
    let search = search_field(
        ui,
        theme,
        focus,
        &mut state.query,
        texts.get("start_search"),
    );
    // The selected app shortcut belongs to the search field only: Enter on a focused tile, chip
    // or footer button must activate that control instead of launching the first result.
    let search_focused = focus.focused() == Some(search.response.id);
    ui.add_space(10.0);
    let results = state.results(icons);
    let filtering = !state.query.trim().is_empty();
    if filtering {
        if results.is_empty() {
            ui.label(
                RichText::new(texts.get("start_empty"))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
            );
        }
        let (down, up) = ui.input(|input| {
            (
                !state.power_open() && input.key_pressed(Key::ArrowDown),
                !state.power_open() && input.key_pressed(Key::ArrowUp),
            )
        });
        let mut navigated = false;
        if !results.is_empty() {
            if down {
                state.move_selection(1, results.len());
                navigated = true;
            }
            if up {
                state.move_selection(-1, results.len());
                navigated = true;
            }
        }
        let selected = if results.is_empty() {
            0
        } else {
            state.selected().min(results.len() - 1)
        };
        state.select(selected);
        egui::ScrollArea::vertical()
            .max_height(START_MENU_LIST_HEIGHT)
            .show(ui, |ui| {
                for (position, index) in results.iter().enumerate() {
                    let icon = &icons.icons()[*index];
                    let row_id = Id::new(("socdof-start-item", icon.app().as_str()));
                    if navigated && position == selected {
                        focus.set_focus(Some(row_id));
                    }
                    if shell_row(
                        ui,
                        theme,
                        focus,
                        row_id,
                        Some(icon.icon()),
                        icon.label(),
                        position == selected,
                    ) {
                        *chosen = Some(StartMenuChoice::App(icon.app()));
                    }
                }
            });
        if search_focused
            && ui.input(|input| input.key_pressed(Key::Enter))
            && chosen.is_none()
            && !state.power_open()
            && !results.is_empty()
        {
            *chosen = results
                .get(selected)
                .map(|index| StartMenuChoice::App(icons.icons()[*index].app()));
        }
    } else {
        // Section header (`text-[11px] font-bold uppercase tracking-wider` + `Alle Apps (n)`).
        let (section, _) = ui.allocate_exact_size(Vec2::new(width, 17.0), Sense::hover());
        let caption = theme.palette.text_muted;
        let title = painter.layout_no_wrap(
            texts.get("start_pinned").to_uppercase(),
            FontId::new(11.0, crate::theme::semibold()),
            caption,
        );
        painter.galley(section.min, title, caption);
        let all_label = format!("{} ({})", texts.get("start_all_apps"), icons.icons().len());
        let all = painter.layout_no_wrap(
            all_label,
            FontId::new(11.0, crate::theme::semibold()),
            theme.accent_text(),
        );
        let all_rect = Rect::from_min_size(
            Pos2::new(section.right() - all.size().x, section.top()),
            all.size(),
        );
        let all_id = Id::new("socdof-start-all-apps");
        let all_response = ui.interact(all_rect, all_id, Sense::click());
        painter.galley(all_rect.min, all, theme.accent_text());
        if all_response.clicked() {
            *chosen = Some(StartMenuChoice::OpenPalette);
        }
        ui.add_space(8.0);
        // Pinned tiles: four columns of 78.5 x 76.5 with a forty point tile (`grid gap-2`).
        let pinned: Vec<_> = START_MENU_APPS
            .iter()
            .filter_map(|slug| {
                icons
                    .icons()
                    .iter()
                    .find(|icon| icon.app().as_str() == *slug)
            })
            .collect();
        let apps: Vec<_> = if pinned.is_empty() {
            icons.icons().iter().collect()
        } else {
            pinned
        };
        let rows = apps.len().div_ceil(4).max(1) as f32;
        let gap = 8.0;
        let cell_width = (width - gap * 3.0) / 4.0;
        let cell_height = 76.5;
        let (grid, _) = ui.allocate_exact_size(
            Vec2::new(width, cell_height * rows + gap * (rows - 1.0)),
            Sense::hover(),
        );
        let (down, up) = ui.input(|input| {
            (
                !state.power_open() && input.key_pressed(Key::ArrowDown),
                !state.power_open() && input.key_pressed(Key::ArrowUp),
            )
        });
        if !apps.is_empty() {
            if down {
                state.move_selection(1, apps.len());
            }
            if up {
                state.move_selection(-1, apps.len());
            }
            let selected = state.selected().min(apps.len() - 1);
            state.select(selected);
            if search_focused && ui.input(|input| input.key_pressed(Key::Enter)) && chosen.is_none()
            {
                *chosen = Some(StartMenuChoice::App(apps[selected].app()));
            }
        }
        for (position, icon) in apps.iter().enumerate() {
            let column = position % 4;
            let row = position / 4;
            let cell = Rect::from_min_size(
                Pos2::new(
                    grid.left() + column as f32 * (cell_width + gap),
                    grid.top() + row as f32 * (cell_height + gap),
                ),
                Vec2::new(cell_width, cell_height),
            );
            let id = Id::new(("socdof-start-tile", icon.app().as_str()));
            // The tile is locatable by its app, so the parity runs and the tests can right-click it.
            crate::parity::record("start-tile", icon.app().as_str(), cell);
            // The tile caption is shortened; hover shows the full app name.
            let response = ui
                .interact(cell, id, Sense::click())
                .on_hover_text(icon.label());
            let focused = focus.register(id);
            if response.hovered() || focused {
                painter.rect_filled(
                    cell,
                    egui::Rounding::same(12.0),
                    theme.palette.surface_muted,
                );
            }
            let tile = Rect::from_min_size(
                Pos2::new(cell.center().x - 20.0, cell.top() + 8.0),
                Vec2::splat(40.0),
            );
            crate::desktop::paint_app_chip(&painter, theme, tile, icon.app());
            let label = fitted_label(
                &painter,
                icon.label(),
                FontId::proportional(11.0),
                theme.palette.text,
                cell_width - 8.0,
            );
            painter.galley(
                Pos2::new(cell.center().x - label.size().x / 2.0, tile.bottom() + 4.0),
                label,
                theme.palette.text,
            );
            if focused {
                focus.ring(ui, theme, cell);
            }
            response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, icon.label()));
            if response.clicked() || focus.activate(id) {
                *chosen = Some(StartMenuChoice::App(icon.app()));
            }
            // A right click opens the app menu of the tile (`startMenuIconContextMenu`); the start
            // menu itself stays open behind it, like the reference overlay.
            if response.secondary_clicked() {
                if let Some(pos) = response.interact_pointer_pos() {
                    *menu = Some(crate::desktop::TaskbarMenu {
                        app: icon.app(),
                        pos,
                        from_tile: true,
                    });
                }
            }
        }
    }
    // Download card (`downloadBannerState.show` in the reference): opens the release page where
    // the Windows installer lives. The browser cannot run the installer itself, so the card links
    // straight to the releases instead of faking an in-app download.
    ui.add_space(10.0);
    let (card_rect, _) = ui.allocate_exact_size(Vec2::new(width, 46.0), Sense::hover());
    let card_id = Id::new("socdof-start-download");
    let card_response = ui
        .interact(card_rect, card_id, Sense::click())
        .on_hover_text(texts.get("start_download_title"));
    let card_focused = focus.register(card_id);
    crate::parity::record("start-download", "card", card_rect);
    let painter = ui.painter().clone();
    painter.rect(
        card_rect,
        egui::Rounding::same(12.0),
        if card_response.hovered() || card_focused {
            theme.accent.light
        } else {
            theme.palette.surface_muted
        },
        Stroke::new(1.0_f32, theme.palette.border),
    );
    let tile = Rect::from_min_size(
        Pos2::new(card_rect.left() + 10.0, card_rect.center().y - 14.0),
        Vec2::splat(28.0),
    );
    painter.rect_filled(tile, egui::Rounding::same(8.0), theme.accent.base);
    Icon::Download.draw(
        &painter,
        Rect::from_center_size(tile.center(), Vec2::splat(15.0)),
        Color32::WHITE,
        1.6,
    );
    let title_galley = fitted_label(
        &painter,
        texts.get("start_download_title"),
        FontId::new(12.0, crate::theme::semibold()),
        theme.palette.text,
        card_rect.width() - 88.0,
    );
    painter.galley(
        Pos2::new(tile.right() + 9.0, card_rect.top() + 8.0),
        title_galley,
        theme.palette.text,
    );
    let sub_galley = fitted_label(
        &painter,
        texts.get("start_download_sub"),
        FontId::proportional(10.0),
        theme.palette.text_muted,
        card_rect.width() - 88.0,
    );
    painter.galley(
        Pos2::new(tile.right() + 9.0, card_rect.top() + 25.0),
        sub_galley,
        theme.palette.text_muted,
    );
    Icon::ChevronRight.draw(
        &painter,
        Rect::from_center_size(
            Pos2::new(card_rect.right() - 16.0, card_rect.center().y),
            Vec2::splat(14.0),
        ),
        theme.palette.text_muted,
        1.6,
    );
    if card_focused {
        focus.ring(ui, theme, card_rect);
    }
    card_response
        .widget_info(|| WidgetInfo::labeled(WidgetType::Button, texts.get("start_download_title")));
    if card_response.clicked() || focus.activate(card_id) {
        *chosen = Some(StartMenuChoice::OpenLink(START_DOWNLOAD_URL));
    }
    // Quick links (`grid-cols-4 gap-1.5`): language, handbook, GitHub and feedback.
    ui.add_space(8.0);
    let quick_gap = 6.0;
    let chip_width = ((width - quick_gap * 3.0) / 4.0).floor();
    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::hover());
    let language = texts.language().as_str().to_ascii_uppercase();
    let quick = [
        (
            "language",
            Icon::Languages,
            language.as_str(),
            texts.get("language_label"),
            StartMenuChoice::Language,
        ),
        (
            "docs",
            Icon::BookOpen,
            texts.get("app_documentation"),
            texts.get("app_documentation"),
            StartMenuChoice::App(AppId::new("documentation")),
        ),
        (
            "github",
            Icon::Globe,
            "GitHub",
            "GitHub",
            StartMenuChoice::OpenLink(START_GITHUB_URL),
        ),
        (
            "feedback",
            Icon::Info,
            texts.get("start_quick_feedback"),
            texts.get("start_quick_feedback"),
            StartMenuChoice::App(AppId::new("feedback")),
        ),
    ];
    for (index, (key, icon, label, tooltip, choice)) in quick.into_iter().enumerate() {
        let rect = Rect::from_min_size(
            Pos2::new(
                row_rect.left() + index as f32 * (chip_width + quick_gap),
                row_rect.top(),
            ),
            Vec2::new(chip_width, row_rect.height()),
        );
        if start_quick_chip(ui, theme, focus, rect, key, icon, label, tooltip) {
            *chosen = Some(choice);
        }
    }
    ui.add_space(12.0);
    start_rule(ui, theme);
    ui.add_space(12.0);
    // Footer (`flex items-center gap-3 border-t pt-3`): account on the left, three toggles right.
    let (foot, _) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::hover());
    painter.circle_filled(
        Pos2::new(foot.left() + 18.0, foot.center().y),
        18.0,
        theme.accent.light,
    );
    Icon::User.draw(
        &painter,
        Rect::from_center_size(
            Pos2::new(foot.left() + 18.0, foot.center().y),
            Vec2::splat(18.0),
        ),
        theme.accent_text(),
        1.6,
    );
    let name = fitted_label(
        &painter,
        header.user,
        FontId::new(13.0, crate::theme::semibold()),
        theme.palette.text,
        width - 46.0 - 108.0,
    );
    painter.galley(
        Pos2::new(foot.left() + 46.0, foot.center().y - 9.0),
        name,
        theme.palette.text,
    );
    let role = fitted_label(
        &painter,
        header.role,
        FontId::proportional(11.0),
        theme.palette.text_muted,
        width - 46.0 - 108.0,
    );
    painter.galley(
        Pos2::new(foot.left() + 46.0, foot.center().y + 4.0),
        role,
        theme.palette.text_muted,
    );
    let theme_icon = if theme.appearance.is_dark() {
        Icon::Sun
    } else {
        Icon::Moon
    };
    let buttons = [
        (Icon::Expand, "start_fullscreen"),
        (theme_icon, "start_theme"),
        (Icon::Power, "start_power"),
    ];
    let mut right = foot.right();
    for (index, (icon, id)) in buttons.into_iter().enumerate().rev() {
        let rect = Rect::from_min_size(
            Pos2::new(right - 28.0, foot.center().y - 14.0),
            Vec2::splat(28.0),
        );
        right = rect.left() - 6.0;
        let active = index == 2 && state.power_open();
        crate::parity::record("start-footer", id, rect);
        if start_footer_button(ui, theme, focus, rect, icon, id, active) {
            match index {
                0 => *chosen = Some(StartMenuChoice::Fullscreen),
                1 => *chosen = Some(StartMenuChoice::ToggleTheme),
                _ => state.toggle_power(),
            }
        }
    }
}

/// Draws one selectable overlay row and reports whether it was activated.
fn shell_row(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    id: Id,
    icon: Option<Icon>,
    label: &str,
    active: bool,
) -> bool {
    let focused = focus.register(id);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::click());
    // A long row label is shortened; hover shows it in full.
    let response = response.on_hover_text(label);
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let activated = response.clicked() || focus.activate(id);
    if active || response.hovered() || focused {
        ui.painter().rect(
            rect,
            egui::Rounding::same(7.0),
            if active {
                theme.accent.ring
            } else {
                theme.accent.light
            },
            Stroke::NONE,
        );
    }
    if active {
        ui.painter().rect_filled(
            Rect::from_min_max(
                Pos2::new(rect.left() + 1.0, rect.top() + 7.0),
                Pos2::new(rect.left() + 3.0, rect.bottom() - 7.0),
            ),
            egui::Rounding::same(1.0),
            theme.accent_text(),
        );
    }
    let mut left = rect.left() + 8.0;
    if let Some(icon) = icon {
        icon.draw(
            ui.painter(),
            Rect::from_center_size(Pos2::new(left + 8.0, rect.center().y), Vec2::splat(15.0)),
            if active || focused {
                theme.accent_text()
            } else {
                theme.palette.text_muted
            },
            1.55,
        );
        left += 26.0;
    }
    let family = if active {
        crate::theme::semibold()
    } else {
        egui::FontFamily::Proportional
    };
    // A long app name is shortened with an ellipsis instead of painting past the row: the
    // reference truncates its list entries the same way.
    let galley = fitted_label(
        ui.painter(),
        label,
        FontId::new(FONT_BODY, family),
        if active {
            theme.palette.text
        } else {
            theme.palette.text_muted
        },
        rect.right() - left - 8.0,
    );
    ui.painter().galley(
        Pos2::new(left, rect.center().y - galley.size().y / 2.0),
        galley,
        theme.palette.text,
    );
    if focused {
        focus.ring(ui, theme, rect);
    }
    response.widget_info(|| WidgetInfo::labeled(WidgetType::SelectableLabel, label));
    activated
}

/// Theme and panel finish of the start menu card.
#[derive(Clone, Copy)]
pub struct StartMenuLook<'a> {
    /// Resolved theme.
    pub theme: &'a Theme,
    /// Blur of the panel in pixels, `0`–`20`.
    pub blur: u8,
}

/// Draws the start menu with its power flyout and returns the chosen entry.
#[allow(clippy::too_many_arguments)]
pub fn start_menu(
    ctx: &Context,
    look: StartMenuLook<'_>,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut StartMenu,
    icons: &IconGrid,
    header: StartMenuHeader<'_>,
    menu: &mut Option<crate::desktop::TaskbarMenu>,
) -> Option<StartMenuChoice> {
    let theme = look.theme;
    if !state.is_open() {
        return None;
    }
    if focus.escape() {
        if state.dismiss() {
            end_overlay(focus);
        }
        return None;
    }
    let key = overlay_key("start");
    begin_overlay(focus, key, Id::new("socdof-taskbar-start"));
    let mut chosen: Option<StartMenuChoice> = None;
    if state.power_open() {
        let (down, up, enter) = ctx.input(|input| {
            (
                input.key_pressed(Key::ArrowDown),
                input.key_pressed(Key::ArrowUp),
                input.key_pressed(Key::Enter),
            )
        });
        if down {
            state.move_power_selection(1);
        }
        if up {
            state.move_power_selection(-1);
        }
        if enter {
            chosen = Some(StartMenuChoice::Power(
                POWER_ITEMS[state.power_selected()].0,
            ));
        }
    }
    let panel = egui::Area::new(key.with("panel"))
        .order(egui::Order::Foreground)
        .anchor(
            Align2::LEFT_BOTTOM,
            Vec2::new(START_MENU_INSET, -(TASKBAR_HEIGHT + 8.0)),
        )
        .show(ctx, |ui| {
            // Keep the card inside the host: on a 360 px panel the fixed 342 px width plus the
            // left inset would otherwise paint a few pixels past the edge.
            ui.set_max_width((ctx.screen_rect().width() - 2.0 * START_MENU_INSET).max(220.0));
            start_frame(theme, look.blur).show(ui, |ui| {
                let draw = StartMenuDraw {
                    theme,
                    texts,
                    icons,
                    header: &header,
                };
                start_menu_panel(ui, &draw, focus, state, &mut chosen, menu);
            });
        });
    let mut flyout_rect = None;
    if state.power_open() {
        let screen = ctx.screen_rect();
        let width = POWER_FLYOUT_WIDTH.min((screen.width() - 24.0).max(120.0));
        // The panel frame adds its padding around the clamped panel width, so the flyout needs
        // more room on the right than the bare width suggests (it ended at 444 px on the phone).
        let x: f32 = (START_MENU_INSET + START_MENU_WIDTH + START_FRAME_MARGIN * 2.0 + 8.0)
            .min(screen.width() - width - 40.0)
            .max(12.0);
        let selected = state.power_selected();
        let flyout = egui::Area::new(key.with("power"))
            .order(egui::Order::Foreground)
            .anchor(Align2::LEFT_BOTTOM, Vec2::new(x, -(TASKBAR_HEIGHT + 8.0)))
            .show(ctx, |ui| {
                panel_frame(theme).show(ui, |ui| {
                    ui.set_width(width);
                    ui.label(
                        RichText::new(texts.get("start_power"))
                            .size(FONT_SMALL)
                            .color(theme.palette.text_muted),
                    );
                    ui.add_space(4.0);
                    for (index, (action, label_key, icon)) in POWER_ITEMS.iter().enumerate() {
                        let row_id = Id::new(("socdof-power-item", *label_key));
                        crate::parity::record(
                            "power",
                            label_key,
                            Rect::from_min_size(
                                ui.cursor().min,
                                Vec2::new(ui.available_width(), 32.0),
                            ),
                        );
                        if shell_row(
                            ui,
                            theme,
                            focus,
                            row_id,
                            Some(*icon),
                            texts.get(label_key),
                            index == selected,
                        ) {
                            chosen = Some(StartMenuChoice::Power(*action));
                        }
                    }
                });
            });
        flyout_rect = Some(flyout.response.rect);
    }
    focus.collecting(false);
    let inside = flyout_rect.map_or(panel.response.rect, |rect| panel.response.rect.union(rect));
    if state.is_open() && pointer_clicked_outside(ctx, inside) {
        state.close();
    }
    if chosen.is_some() || !state.is_open() {
        end_overlay(focus);
    }
    chosen
}

/// Header row of the palette: search icon, frameless field and the shortcut/clear chip.
fn palette_search_row(
    ui: &mut Ui,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut CommandPalette,
    width: f32,
) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
        Icon::Search.draw(
            ui.painter(),
            Rect::from_center_size(icon_rect.center(), Vec2::splat(18.0)),
            theme.accent.base,
            2.0,
        );
        ui.add_space(4.0);
        let field_width = (width - 32.0 - 64.0).max(120.0);
        let response = ui.add_sized(
            Vec2::new(field_width, 36.0),
            egui::TextEdit::singleline(&mut state.query)
                .hint_text(texts.get("palette_placeholder"))
                .frame(false)
                .desired_width(f32::INFINITY)
                .text_color(theme.palette.text),
        );
        let focused = focus.register(response.id);
        if response.clicked() {
            focus.set_focus(Some(response.id));
        }
        if focused {
            ui.memory_mut(|memory| memory.request_focus(response.id));
        } else {
            ui.memory_mut(|memory| memory.surrender_focus(response.id));
        }
        if response.changed() {
            state.set_query(state.query.clone());
        }
        // Right chip: the shortcut while the field is empty, a clear button while typing.
        let (chip_rect, chip) = ui.allocate_exact_size(Vec2::new(52.0, 24.0), Sense::click());
        let empty = state.query.trim().is_empty();
        ui.painter().rect(
            chip_rect,
            egui::Rounding::same(6.0),
            theme.palette.surface_muted,
            Stroke::new(1.0_f32, theme.palette.border),
        );
        ui.painter().text(
            chip_rect.center(),
            Align2::CENTER_CENTER,
            if empty {
                texts.get("palette_shortcut_chip")
            } else {
                "×"
            },
            FontId::proportional(10.5),
            theme.palette.text_muted,
        );
        if chip.clicked() && !empty {
            state.set_query("");
        }
    });
    ui.add_space(6.0);
}

/// Heading above a block of palette results, the uppercase label of the reference list.
fn palette_group_heading(ui: &mut Ui, theme: &Theme, label: &str) {
    ui.add_space(4.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 14.0), Sense::hover());
    let color = theme.palette.text_muted;
    let galley = ui.painter().layout_no_wrap(
        label.to_uppercase(),
        FontId::new(9.5, crate::theme::semibold()),
        color,
    );
    ui.painter().galley(
        Pos2::new(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
}

/// Title galley that marks the matched part of the query, like the reference list.
///
/// A label that no longer fits falls back to the plain truncated title, so the highlight can never
/// widen a row.
fn palette_title(
    painter: &egui::Painter,
    label: &str,
    query: &str,
    font: FontId,
    color: Color32,
    highlight: Color32,
    max_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let needle = query.trim().to_lowercase();
    let haystack = label.to_lowercase();
    // Byte offsets only line up while lowercasing keeps every character length.
    let span = if needle.is_empty() || haystack.len() != label.len() {
        None
    } else {
        haystack
            .find(&needle)
            .map(|start| (start, start + needle.len()))
    };
    let Some((start, end)) = span else {
        return fitted_label(painter, label, font, color, max_width);
    };
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    for (index, piece) in [&label[..start], &label[start..end], &label[end..]]
        .into_iter()
        .enumerate()
    {
        let piece_color = if index == 1 { highlight } else { color };
        job.append(
            piece,
            0.0,
            egui::TextFormat {
                font_id: font.clone(),
                color: piece_color,
                ..Default::default()
            },
        );
    }
    let galley = painter.layout_job(job);
    if galley.size().x > max_width {
        fitted_label(painter, label, font, color, max_width)
    } else {
        galley
    }
}

/// One result row: colored tile, title, description, chip and the enter marker.
#[allow(clippy::too_many_arguments)]
fn palette_row(
    ui: &mut Ui,
    theme: &Theme,
    focus: &mut FocusState,
    id: Id,
    item: &PaletteItem,
    selected: bool,
    query: &str,
) -> bool {
    let focused = focus.register(id);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::click());
    if response.clicked() {
        focus.set_focus(Some(id));
    }
    let activated = response.clicked() || focus.activate(id);
    let painter = ui.painter();
    // Only one row carries the accent fill. The focus of the trap is drawn as a ring so the row the
    // keyboard sits on never competes with the selected row.
    if selected {
        painter.rect(
            rect,
            egui::Rounding::same(10.0),
            theme.accent.base,
            Stroke::NONE,
        );
    } else if response.hovered() {
        painter.rect(
            rect,
            egui::Rounding::same(10.0),
            theme.accent.light,
            Stroke::NONE,
        );
    } else if focused {
        painter.rect(
            rect,
            egui::Rounding::same(10.0),
            Color32::TRANSPARENT,
            Stroke::new(1.0_f32, theme.accent.base),
        );
    }
    // 32 point tile with the app colour, white glyph like the reference rows.
    let tile = Rect::from_min_size(
        Pos2::new(rect.left() + 8.0, rect.center().y - 16.0),
        Vec2::splat(32.0),
    );
    painter.rect_filled(
        tile,
        egui::Rounding::same(8.0),
        if selected {
            crate::tokens::with_alpha(Color32::WHITE, 32)
        } else {
            item.tint.unwrap_or(theme.accent.light)
        },
    );
    let glyph = if selected || item.tint.is_some() {
        Color32::WHITE
    } else {
        theme.accent_text()
    };
    item.icon.draw(
        painter,
        Rect::from_center_size(tile.center(), Vec2::splat(18.0)),
        glyph,
        1.7,
    );
    let title_color = if selected {
        Color32::WHITE
    } else {
        theme.palette.text
    };
    let muted = if selected {
        crate::tokens::with_alpha(Color32::WHITE, 205)
    } else {
        theme.palette.text_muted
    };
    let text_left = tile.right() + 10.0;
    let text_width = (rect.right() - 12.0 - text_left).max(60.0);
    // The selected row keeps white text; its match is drawn brighter, the rest a touch dimmer.
    let highlight = if selected {
        Color32::WHITE
    } else {
        theme.accent.base
    };
    let title = palette_title(
        painter,
        &item.label,
        query,
        FontId::new(12.5, crate::theme::semibold()),
        title_color,
        highlight,
        text_width,
    );
    let title_y = if item.detail.is_empty() {
        rect.center().y - title.size().y / 2.0
    } else {
        rect.center().y - 13.0
    };
    painter.galley(Pos2::new(text_left, title_y), title.clone(), title_color);
    if let Some(badge) = item.badge.as_ref() {
        let galley = painter.layout_no_wrap(badge.clone(), FontId::proportional(9.5), muted);
        let chip = Rect::from_min_size(
            Pos2::new(
                text_left + title.size().x + 8.0,
                title_y + (title.size().y - (galley.size().y + 2.0)) / 2.0,
            ),
            galley.size() + Vec2::new(9.0, 2.0),
        );
        painter.rect_filled(
            chip,
            egui::Rounding::same(4.0),
            if selected {
                crate::tokens::with_alpha(Color32::WHITE, 48)
            } else {
                theme.accent.light
            },
        );
        painter.galley(chip.min + Vec2::new(4.5, 1.0), galley, muted);
    }
    if !item.detail.is_empty() {
        let detail = fitted_label(
            painter,
            &item.detail,
            FontId::proportional(11.0),
            muted,
            text_width,
        );
        painter.galley(Pos2::new(text_left, rect.center().y + 3.0), detail, muted);
    }
    activated
}

/// Empty result block of the palette, naming the query like the reference does.
fn palette_empty_state(ui: &mut Ui, theme: &Theme, texts: &UiTexts, query: &str) {
    ui.add_space(24.0);
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
        Icon::Search.draw(
            ui.painter(),
            Rect::from_center_size(rect.center(), Vec2::splat(30.0)),
            crate::tokens::with_alpha(theme.palette.text_muted, 110),
            1.6,
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!(
                "{} \"{}\"",
                texts.get("palette_no_results"),
                query.trim()
            ))
            .size(FONT_SMALL)
            .color(theme.palette.text_muted),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(texts.get("palette_no_results_hint"))
                .size(FONT_SMALL)
                .color(theme.palette.text_muted),
        );
    });
    ui.add_space(24.0);
}

/// Footer of the palette with the key hints and the product name of the reference.
///
/// The footer is painted instead of laid out: on a narrow host the hints of three languages do not
/// fit next to the product name, and a laid-out row would widen the card past the screen edge. The
/// hint line is truncated with an ellipsis, the product name stays right-aligned.
fn palette_footer(ui: &mut Ui, theme: &Theme, texts: &UiTexts) {
    ui.add_space(4.0);
    start_rule(ui, theme);
    ui.add_space(5.0);
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
    let painter = ui.painter();
    let color = theme.palette.text_muted;
    let name = texts.get("palette_spotlight");
    let name_galley = painter.layout_no_wrap(name.to_string(), FontId::proportional(10.0), color);
    let right = rect.right() - 2.0;
    painter.galley(
        Pos2::new(
            right - name_galley.size().x,
            rect.center().y - name_galley.size().y / 2.0,
        ),
        name_galley.clone(),
        color,
    );
    let hints = format!(
        "↑↓ {} · Enter {} · Esc {}",
        texts.get("palette_navigate"),
        texts.get("palette_select"),
        texts.get("palette_close")
    );
    let max = (right - rect.left() - name_galley.size().x - 14.0).max(80.0);
    let galley = fitted_label(painter, &hints, FontId::proportional(10.5), color, max);
    painter.galley(
        Pos2::new(rect.left() + 1.0, rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
    ui.add_space(4.0);
}

/// Draws the command palette and returns the chosen command.
pub fn command_palette(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut CommandPalette,
    icons: &IconGrid,
    store: &Store,
) -> Option<ShellAction> {
    if !state.is_visible() {
        return None;
    }
    let appear_id = Id::new("socdof-palette-appear");
    let exit_id = Id::new("socdof-palette-exit");
    let mut closing = false;
    let progress;
    if state.is_open() {
        crate::motion::clear_exit(ctx, exit_id);
        let appear = crate::motion::appear(ctx, appear_id, crate::motion::DURATION_BASE);
        if focus.escape() {
            if crate::motion::reduced(ctx) {
                crate::motion::clear_exit(ctx, exit_id);
                crate::motion::forget_appear(ctx, appear_id);
                state.finish_close();
                end_overlay(focus);
                return None;
            }
            let from = appear;
            state.close();
            crate::motion::begin_exit(ctx, exit_id, from);
            closing = true;
            progress = from;
        } else {
            progress = appear;
        }
    } else {
        // The global Escape handler closed the model; paint the exit fade before cleaning up.
        if crate::motion::reduced(ctx) {
            crate::motion::clear_exit(ctx, exit_id);
            crate::motion::forget_appear(ctx, appear_id);
            state.finish_close();
            end_overlay(focus);
            return None;
        }
        if !crate::motion::is_exiting(ctx, exit_id) {
            crate::motion::begin_exit(ctx, exit_id, 1.0);
        }
        match crate::motion::exit_remaining(ctx, exit_id) {
            Some(remaining) if remaining > 0.0 => {
                closing = true;
                progress = remaining;
            }
            _ => {
                crate::motion::clear_exit(ctx, exit_id);
                crate::motion::forget_appear(ctx, appear_id);
                state.finish_close();
                end_overlay(focus);
                return None;
            }
        }
    }
    let interactive = !closing && state.is_open();
    let key = overlay_key("palette");
    begin_overlay(focus, key, Id::new("socdof-palette"));
    let mut chosen = None;
    let top = PALETTE_TOP + (1.0 - progress) * 8.0;
    let panel = egui::Area::new(key.with("panel"))
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_TOP, Vec2::new(0.0, top))
        .show(ctx, |ui| {
            ui.set_opacity(progress);
            egui::Frame::none()
                .fill(theme.palette.surface)
                .stroke(Stroke::new(1.0_f32, theme.palette.border))
                .rounding(egui::Rounding::same(16.0))
                .show(ui, |ui| {
                    // The reference spotlight is a `max-w-2xl` card (672 points); narrow hosts keep
                    // a margin instead of squeezing the rows.
                    let width =
                        PALETTE_WIDTH.min((ui.ctx().screen_rect().width() - 32.0).max(280.0));
                    ui.set_width(width);
                    palette_search_row(ui, theme, texts, focus, state, width);
                    start_rule(ui, theme);
                    let query = state.query().trim().to_lowercase();
                    // Apps first, like the reference list; the shell commands and the create actions
                    // follow, and records join from the first character on. Each block carries the
                    // heading of the reference list (`SOCDOF Module`, `Schnellaktionen`, records).
                    let mut apps = palette_app_results(&query, texts, icons);
                    let mut actions = palette_quick_action_results(&query, texts, icons);
                    // Commands that open an app belong to the app block, the rest to the actions.
                    for item in palette_command_results(state, texts, icons) {
                        if matches!(item.action, ShellAction::OpenApp(_)) {
                            apps.push(item);
                        } else {
                            actions.push(item);
                        }
                    }
                    // Data hits come first: an exact number or name prefix must be the top row,
                    // above fuzzy app and action matches.
                    let mut sections: Vec<(&'static str, Vec<PaletteItem>)> = Vec::new();
                    match palette_record_results(store, texts, icons, &query) {
                        Ok(records) => {
                            state.search_error = false;
                            sections.push(("palette_group_data", records));
                        }
                        Err(_) => state.search_error = true,
                    }
                    sections.push(("palette_group_apps", apps));
                    sections.push(("palette_group_actions", actions));
                    // One flat list for the keyboard selection, with the index of every heading.
                    let mut items = Vec::new();
                    let mut headings = Vec::new();
                    for (key, mut block) in sections {
                        if block.is_empty() {
                            continue;
                        }
                        headings.push((items.len(), key));
                        items.append(&mut block);
                    }
                    if state.search_error {
                        ui.label(
                            RichText::new(texts.get("palette_search_error"))
                                .size(FONT_SMALL)
                                .color(theme.palette.danger),
                        );
                    }
                    ui.add_space(6.0);
                    let (down, up, page_down, page_up) = if interactive {
                        ui.input(|input| {
                            (
                                input.key_pressed(Key::ArrowDown),
                                input.key_pressed(Key::ArrowUp),
                                input.key_pressed(Key::PageDown),
                                input.key_pressed(Key::PageUp),
                            )
                        })
                    } else {
                        (false, false, false, false)
                    };
                    let mut navigated = false;
                    if !items.is_empty() {
                        if down {
                            state.move_selection(1, items.len());
                            navigated = true;
                        }
                        if up {
                            state.move_selection(-1, items.len());
                            navigated = true;
                        }
                        if page_down {
                            state.move_selection(5, items.len());
                            navigated = true;
                        }
                        if page_up {
                            state.move_selection(-5, items.len());
                            navigated = true;
                        }
                    }
                    let selected = if items.is_empty() {
                        0
                    } else {
                        state.selected().min(items.len() - 1)
                    };
                    state.select(selected);
                    // Header, footer and the card offset come off the screen height, so the list never
                    // pushes the footer of the card past the bottom edge.
                    let list_height = (ctx.screen_rect().height() - PALETTE_TOP - 190.0).max(140.0);
                    egui::ScrollArea::vertical()
                        .max_height(list_height)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            if items.is_empty() {
                                palette_empty_state(ui, theme, texts, &query);
                                return;
                            }
                            for (position, item) in items.iter().enumerate() {
                                if let Some((_, key)) =
                                    headings.iter().find(|(start, _)| *start == position)
                                {
                                    palette_group_heading(ui, theme, texts.get(key));
                                }
                                let row_id =
                                    Id::new(("socdof-palette-item", position, &item.label));
                                if navigated && position == selected {
                                    focus.set_focus(Some(row_id));
                                }
                                if palette_row(
                                    ui,
                                    theme,
                                    focus,
                                    row_id,
                                    item,
                                    position == selected,
                                    &query,
                                ) && interactive
                                {
                                    chosen = Some(item.action);
                                }
                            }
                        });
                    if interactive
                        && ui.input(|input| input.key_pressed(Key::Enter))
                        && chosen.is_none()
                    {
                        chosen = items.get(selected).map(|item| item.action);
                    }
                    palette_footer(ui, theme, texts);
                });
        });
    focus.collecting(false);
    let outside = interactive && pointer_clicked_outside(ctx, panel.response.rect);
    if outside {
        if crate::motion::reduced(ctx) {
            crate::motion::clear_exit(ctx, exit_id);
            crate::motion::forget_appear(ctx, appear_id);
            state.finish_close();
            end_overlay(focus);
            return None;
        }
        state.close();
        crate::motion::begin_exit(ctx, exit_id, progress);
    }
    if chosen.is_some() {
        crate::motion::clear_exit(ctx, exit_id);
        crate::motion::forget_appear(ctx, appear_id);
        state.finish_close();
        end_overlay(focus);
    }
    chosen
}

/// Icon of a command.
fn command_icon(action: ShellAction) -> Icon {
    match action {
        ShellAction::OpenStudio | ShellAction::OpenLayout => Icon::Settings,
        ShellAction::OpenApp(_) => Icon::Folder,
        ShellAction::OpenRecord(_) => Icon::Search,
        ShellAction::QuickAction(_) => Icon::Plus,
        ShellAction::ToggleTheme => Icon::Sun,
        ShellAction::NextWallpaper => Icon::Refresh,
        ShellAction::ShowOnboarding => Icon::Info,
        ShellAction::CloseDesktop => Icon::Close,
        ShellAction::Lock => Icon::Moon,
        ShellAction::SignOut => Icon::User,
    }
}

/// Draws the tray flyout and returns the chosen quick action.
pub fn tray_flyout(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut Tray,
) -> Option<TrayAction> {
    if !state.is_open() {
        return None;
    }
    if focus.escape() {
        state.close();
        end_overlay(focus);
        return None;
    }
    let key = overlay_key("tray");
    begin_overlay(focus, key, Id::new("socdof-taskbar-tray"));
    let mut chosen = None;
    let actions = [
        (TrayAction::ToggleTheme, "tray_theme", Icon::Sun),
        (TrayAction::NextWallpaper, "tray_wallpaper", Icon::Refresh),
        (TrayAction::ShowOnboarding, "tray_onboarding", Icon::Info),
        (TrayAction::CloseDesktop, "tray_close", Icon::Close),
    ];
    let panel = egui::Area::new(key.with("panel"))
        .order(egui::Order::Foreground)
        .anchor(
            Align2::RIGHT_BOTTOM,
            Vec2::new(-12.0, -(TASKBAR_HEIGHT + 8.0)),
        )
        .show(ctx, |ui| {
            panel_frame(theme).show(ui, |ui| {
                ui.set_width(264.0);
                ui.label(
                    RichText::new(texts.get("tray_title"))
                        .size(FONT_HEADING)
                        .strong(),
                );
                ui.add_space(6.0);
                for (action, key, icon) in actions {
                    let row_id = Id::new(("socdof-tray-item", key));
                    if shell_row(ui, theme, focus, row_id, Some(icon), texts.get(key), false) {
                        chosen = Some(action);
                    }
                }
            });
        });
    focus.collecting(false);
    if state.is_open() && pointer_clicked_outside(ctx, panel.response.rect) {
        state.close();
    }
    if chosen.is_some() || !state.is_open() {
        end_overlay(focus);
    }
    chosen
}

/// Draws the onboarding modal.
pub fn onboarding(
    ctx: &Context,
    theme: &Theme,
    texts: &UiTexts,
    focus: &mut FocusState,
    state: &mut Onboarding,
) {
    if !state.is_open() {
        return;
    }
    if focus.escape() {
        state.finish();
        end_overlay(focus);
        return;
    }
    let key = overlay_key("onboarding");
    begin_overlay(focus, key, Id::new("socdof-onboarding"));
    let mut next = false;
    let mut back = false;
    let mut skip = false;
    let step = state.step().min(ONBOARDING_STEPS - 1);
    egui::Area::new(key.with("panel"))
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            panel_frame(theme).show(ui, |ui| {
                // The 440 px card with its frame reached 448 px; it follows the screen width.
                let width = 440.0_f32.min((ui.ctx().screen_rect().width() - 48.0).max(280.0));
                ui.set_width(width);
                ui.label(
                    RichText::new(texts.get("onboarding_title"))
                        .size(FONT_HEADING)
                        .strong(),
                );
                ui.label(
                    RichText::new(format!(
                        "{} {} / {}",
                        texts.get("onboarding_progress"),
                        state.progress().0,
                        state.progress().1
                    ))
                    .size(FONT_SMALL)
                    .color(theme.palette.text_muted),
                );
                ui.add_space(10.0);
                ui.label(texts.get(ONBOARDING_STEP_KEYS[step]));
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if step > 0
                        && button(
                            ui,
                            theme,
                            focus,
                            texts.get("onboarding_back"),
                            ButtonVariant::Secondary,
                        )
                        .activated
                    {
                        back = true;
                    }
                    let finish = step + 1 >= ONBOARDING_STEPS;
                    let label = if finish {
                        texts.get("onboarding_finish")
                    } else {
                        texts.get("onboarding_next")
                    };
                    if button(ui, theme, focus, label, ButtonVariant::Primary).activated {
                        next = true;
                    }
                    if button(
                        ui,
                        theme,
                        focus,
                        texts.get("onboarding_skip"),
                        ButtonVariant::Ghost,
                    )
                    .activated
                    {
                        skip = true;
                    }
                });
            });
        });
    focus.collecting(false);
    if back {
        state.back();
    }
    if next {
        state.next();
    }
    if skip {
        state.finish();
    }
    if state.seen() {
        end_overlay(focus);
    }
}

/// Button of the wallpaper switch, used by the tray and the onboarding.
pub fn wallpaper_label(wallpaper: Wallpaper) -> &'static str {
    wallpaper.label_key()
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Pos2, RawInput};
    use socdof_core::domain::contact::{Contact, ContactKind};
    use socdof_core::domain::invoice::{Invoice, InvoiceLine, InvoiceStatus};
    use socdof_core::domain::product::Product;
    use socdof_core::domain::settings::Language;
    use socdof_core::money::Money;

    use crate::desktop::DesktopIcon;
    use crate::theme::Appearance;

    fn icons(texts: &UiTexts) -> IconGrid {
        IconGrid::new(vec![
            DesktopIcon::new(
                AppId::new("contacts"),
                texts.get("app_contacts"),
                Icon::User,
            ),
            DesktopIcon::new(
                AppId::new("products"),
                texts.get("app_products"),
                Icon::Folder,
            ),
            DesktopIcon::new(
                AppId::new("invoices"),
                texts.get("app_invoices"),
                Icon::Calendar,
            ),
        ])
    }

    #[test]
    fn start_menu_filters_apps_by_label_and_slug() {
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        let grid = icons(&texts);
        let mut menu = StartMenu::new();
        menu.open();
        assert_eq!(menu.results(&grid).len(), 3);
        menu.set_query("kont");
        assert_eq!(menu.results(&grid), vec![0]);
        menu.set_query("rech");
        assert_eq!(menu.results(&grid), vec![2]);
        menu.set_query("invoice");
        assert_eq!(menu.results(&grid), vec![2]);
        menu.set_query("gibtesnicht");
        assert!(menu.results(&grid).is_empty());
    }

    #[test]
    fn start_menu_navigation_wraps_and_resets_on_open() {
        let mut menu = StartMenu::new();
        assert!(!menu.is_open());
        menu.open();
        assert!(menu.is_open());
        menu.move_selection(1, 3);
        assert_eq!(menu.selected(), 1);
        menu.move_selection(-2, 3);
        assert_eq!(menu.selected(), 2);
        menu.move_selection(1, 3);
        assert_eq!(menu.selected(), 0);
        menu.set_query("x");
        assert_eq!(menu.selected(), 0);
        menu.close();
        assert!(!menu.is_open());
    }

    #[test]
    fn fuzzy_scores_prefix_over_substring_over_subsequence() {
        assert_eq!(fuzzy_score("kon", "Kontakte"), Some(3));
        assert_eq!(fuzzy_score("akt", "Kontakte"), Some(2));
        assert_eq!(fuzzy_score("kt", "Kontakte"), Some(2));
        assert_eq!(fuzzy_score("knt", "Kontakte"), Some(1));
        assert_eq!(fuzzy_score("", "Kontakte"), Some(0));
        assert_eq!(fuzzy_score("zz", "Kontakte"), None);
    }

    #[test]
    fn palette_titles_mark_the_matched_part_of_the_query() {
        let ctx = crate::theme::headless_context();
        let font = FontId::new(12.5, crate::theme::semibold());
        let color = Color32::BLACK;
        let highlight = Color32::RED;
        // The fonts exist only after the first frame, so the galleys are laid out inside one.
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                Id::new("palette-title-test"),
            ));
            let marked = palette_title(
                &painter,
                "Neue Rechnung",
                "rech",
                font.clone(),
                color,
                highlight,
                400.0,
            );
            let painted: Vec<Color32> = marked
                .job
                .sections
                .iter()
                .map(|section| section.format.color)
                .collect();
            assert_eq!(painted, vec![color, highlight, color]);

            // A query without a contiguous match keeps the plain title.
            let plain = palette_title(
                &painter,
                "Neue Rechnung",
                "zzz",
                font.clone(),
                color,
                highlight,
                400.0,
            );
            assert_eq!(plain.job.sections.len(), 1);

            // A label that does not fit falls back to the truncated title of the row.
            let narrow = palette_title(
                &painter,
                "Neue Rechnung",
                "rech",
                font,
                color,
                highlight,
                24.0,
            );
            assert!(narrow.size().x <= 24.0, "title is not truncated");
        });
    }

    #[test]
    fn palette_ranks_and_executes_the_selected_command() {
        let texts = UiTexts::embedded(Language::En).expect("catalogue");
        let mut palette = CommandPalette::new();
        palette.open();
        assert_eq!(palette.results(&texts).len(), COMMANDS.len());
        palette.set_query("switch");
        let results = palette.results(&texts);
        assert_eq!(results.len(), 1);
        assert_eq!(
            palette.selected_action(&texts),
            Some(ShellAction::ToggleTheme)
        );

        palette.set_query("contacts");
        assert_eq!(
            palette.selected_action(&texts),
            Some(ShellAction::OpenApp(AppId::new("contacts")))
        );

        palette.set_query("zzz");
        assert!(palette.results(&texts).is_empty());
        assert_eq!(palette.selected_action(&texts), None);

        palette.set_query("");
        palette.select(0);
        assert_eq!(
            palette.selected_action(&texts),
            Some(ShellAction::OpenApp(AppId::new("contacts")))
        );
    }

    #[test]
    fn palette_hides_app_commands_without_a_visible_app_icon() {
        let texts = UiTexts::embedded(Language::En).expect("catalogue");
        let mut palette = CommandPalette::new();
        palette.open();
        palette.set_query("contacts");
        let no_apps = IconGrid::new(Vec::new());
        assert!(palette_command_results(&palette, &texts, &no_apps).is_empty());

        palette.set_query("switch");
        assert!(palette_command_results(&palette, &texts, &no_apps)
            .iter()
            .any(|item| item.action == ShellAction::ToggleTheme));
    }

    #[test]
    fn palette_quick_actions_match_queries_and_respect_app_visibility() {
        let texts = UiTexts::embedded(Language::En).expect("catalogue");
        let icons = IconGrid::new(vec![
            DesktopIcon::new(AppId::new("contacts"), "Contacts", Icon::Users),
            DesktopIcon::new(AppId::new("products"), "Products", Icon::Package),
            DesktopIcon::new(AppId::new("invoices"), "Invoices", Icon::Receipt),
        ]);
        let stock_results = palette_quick_action_results("stock", &texts, &icons);
        assert_eq!(stock_results.len(), 1);
        assert_eq!(
            stock_results[0].action,
            ShellAction::QuickAction(PaletteQuickAction::NewStockMove)
        );
        assert!(!palette_quick_action_results("purchase", &texts, &icons)
            .iter()
            .any(
                |result| result.action == ShellAction::QuickAction(PaletteQuickAction::NewPurchase)
            ));
    }

    #[test]
    fn palette_search_returns_matching_contacts_products_and_customer_invoices() {
        let store = Store::open_in_memory().expect("store");
        let mut contact = Contact::new(ContactKind::Company, 1_000);
        contact.name = Some("Acme".to_string());
        contact.company_name = Some("Acme Industries".to_string());
        store.insert_contact(&contact).expect("insert contact");

        let mut product = Product::new("Acme Widget", 1_000);
        product.sku = "ACME-42".to_string();
        store.insert_product(&product).expect("insert product");

        let invoice = Invoice {
            id: uuid::Uuid::new_v4(),
            number: "INV-2026-001".to_string(),
            contact_id: contact.id,
            status: InvoiceStatus::Sent,
            issued_at: 1_000,
            due_at: 2_000,
            currency_symbol: "€".to_string(),
            note: None,
            tax_total_override_cents: None,
            subject: None,
            sdi: Default::default(),
            channel: Default::default(),
            lines: vec![InvoiceLine {
                description: "Consulting".to_string(),
                quantity_milli: 1_000,
                unit_price: Money::from_cents(10_000),
                tax_rate_bp: 1_900,
                discount_bp: 0,
                product_id: None,
            }],
        };
        store.insert_invoice(&invoice).expect("insert invoice");

        let icons = IconGrid::new(vec![
            DesktopIcon::new(AppId::new("contacts"), "Contacts", Icon::Users),
            DesktopIcon::new(AppId::new("products"), "Products", Icon::Package),
            DesktopIcon::new(AppId::new("invoices"), "Invoices", Icon::Receipt),
        ]);
        let texts = UiTexts::embedded(Language::En).expect("catalogue");
        let results =
            palette_record_results(&store, &texts, &icons, "acme").expect("search records");
        assert!(results.iter().any(|result| result.label == "Acme"
            && result.action
                == ShellAction::OpenRecord(PaletteRecord::new(
                    PaletteRecordKind::Contact,
                    contact.id,
                ))));
        assert!(results.iter().any(|result| result.label == "Acme Widget"
            && result.action
                == ShellAction::OpenRecord(PaletteRecord::new(
                    PaletteRecordKind::Product,
                    product.id,
                ))
            && result
                .badge
                .as_deref()
                .is_some_and(|badge| !badge.is_empty())));
        assert!(results.iter().any(|result| result.label == "INV-2026-001"
            && result.action
                == ShellAction::OpenRecord(PaletteRecord::new(
                    PaletteRecordKind::Invoice,
                    invoice.id,
                ))));

        // A single character already filters, and the empty state suggests records.
        assert!(!palette_record_results(&store, &texts, &icons, "a")
            .expect("one letter")
            .is_empty());
        let suggestions =
            palette_record_results(&store, &texts, &icons, "").expect("empty query suggestions");
        assert!(!suggestions.is_empty());
        assert!(suggestions
            .iter()
            .all(|result| matches!(result.action, ShellAction::OpenRecord(_))));
        assert!(palette_record_results(&store, &texts, &icons, "zzzz")
            .expect("no hit")
            .is_empty());
    }

    #[test]
    fn palette_searches_offers_trips_and_projects_with_relevance() {
        let store = Store::open_in_memory().expect("store");
        let mut contact = Contact::new(ContactKind::Company, 1_000);
        contact.name = Some("Acme Kunde".to_string());
        store.insert_contact(&contact).expect("insert contact");

        let mut product = Product::new("Acme Widget", 1_000);
        product.sku = "ACME-42".to_string();
        product.stock = 17;
        product.unit = "Stk".to_string();
        store.insert_product(&product).expect("insert product");

        let offer = socdof_core::domain::offer::Offer {
            id: uuid::Uuid::new_v4(),
            number: "ANG/2026/0007".to_string(),
            contact_id: contact.id,
            status: socdof_core::domain::offer::OfferStatus::Draft,
            issued_at: 1_000,
            valid_until: 2_000,
            currency_symbol: "€".to_string(),
            subject: Some("Acme Beratung".to_string()),
            note: None,
            converted_invoice_id: None,
            converted_invoice_number: None,
            lines: Vec::new(),
        };
        store.insert_offer(&offer).expect("insert offer");

        let vehicle = socdof_core::domain::fleet::FleetVehicle {
            id: uuid::Uuid::new_v4(),
            license_plate: "AC-123".to_string(),
            make: "VW".to_string(),
            model: "Bus".to_string(),
            vehicle_type: "van".to_string(),
            fuel_type: "diesel".to_string(),
            vin: String::new(),
            current_odometer: 1_000,
            assigned_driver: "Max".to_string(),
            contact_id: None,
            year: Some(2024),
            next_inspection_due: String::new(),
            notes: String::new(),
            status: "active".to_string(),
            created_at: 1_000,
        };
        store.insert_fleet_vehicle(&vehicle).expect("vehicle");
        let trip = socdof_core::domain::fleet::FleetTrip {
            id: uuid::Uuid::new_v4(),
            vehicle_id: vehicle.id,
            vehicle_plate: "AC-123".to_string(),
            driver: "Max".to_string(),
            date: "2026-12-01".to_string(),
            start_time: "08:00".to_string(),
            end_time: "09:00".to_string(),
            start_location: "Büro".to_string(),
            end_location: "Acme Kunde".to_string(),
            purpose: "business".to_string(),
            reason: "Acme Tour".to_string(),
            customer_name: "Acme Kunde".to_string(),
            contact_id: None,
            start_km: 1_000,
            end_km: 1_025,
            distance_km: 25,
            notes: String::new(),
            created_at: 1_000,
        };
        store.insert_fleet_trip(&trip).expect("trip");
        let project = socdof_core::domain::project::Project {
            id: uuid::Uuid::new_v4(),
            title: "Acme Projekt".to_string(),
            code: "PRJ-2026-01".to_string(),
            description: "Beratung".to_string(),
            contact_id: Some(contact.id),
            client_name: "Acme Kunde".to_string(),
            category: "client_work".to_string(),
            status: "active".to_string(),
            priority: "medium".to_string(),
            budget_cents: 50_000,
            hourly_rate_cents: 9_000,
            start_date: String::new(),
            deadline: String::new(),
            color: "#336699".to_string(),
            created_at: 1_000,
            updated_at: 1_000,
        };
        store.insert_project(&project).expect("project");

        let texts = UiTexts::embedded(Language::En).expect("catalogue");
        let icons = IconGrid::new(vec![
            DesktopIcon::new(AppId::new("contacts"), "Contacts", Icon::Users),
            DesktopIcon::new(AppId::new("products"), "Products", Icon::Package),
            DesktopIcon::new(AppId::new("invoices"), "Invoices", Icon::Receipt),
            DesktopIcon::new(AppId::new("fleet"), "Fleet", Icon::Car),
            DesktopIcon::new(AppId::new("projects"), "Projects", Icon::Folder),
        ]);
        let results =
            palette_record_results(&store, &texts, &icons, "acme").expect("search all modules");
        for kind in [
            PaletteRecordKind::Contact,
            PaletteRecordKind::Offer,
            PaletteRecordKind::Product,
            PaletteRecordKind::Trip,
            PaletteRecordKind::Project,
        ] {
            assert!(
                results.iter().any(|result| matches!(
                    result.action,
                    ShellAction::OpenRecord(PaletteRecord { kind: found, .. }) if found == kind
                )),
                "missing kind {kind:?}"
            );
        }
        let offer_hit = results
            .iter()
            .find(|result| result.label == "ANG/2026/0007")
            .expect("offer hit");
        assert_eq!(
            offer_hit.action,
            ShellAction::OpenRecord(PaletteRecord::new(PaletteRecordKind::Offer, offer.id))
        );
        assert!(offer_hit.detail.contains("Acme Kunde"));
        let product_hit = results
            .iter()
            .find(|result| result.label == "Acme Widget")
            .expect("product hit");
        assert!(product_hit.detail.contains("17"));
        let trip_hit = results
            .iter()
            .find(|result| result.label == "Acme Tour")
            .expect("trip hit");
        assert!(trip_hit.detail.contains("2026-12-01"));
        let project_hit = results
            .iter()
            .find(|result| result.label == "Acme Projekt")
            .expect("project hit");
        assert_eq!(
            project_hit.action,
            ShellAction::OpenRecord(PaletteRecord::new(PaletteRecordKind::Project, project.id))
        );
    }

    #[test]
    fn palette_ranks_exact_number_before_name_prefix_before_substring() {
        let store = Store::open_in_memory().expect("store");
        let mut exact_contact = Contact::new(ContactKind::Company, 1_000);
        exact_contact.name = Some("Kunde".to_string());
        store.insert_contact(&exact_contact).expect("contact");
        let invoice = Invoice {
            id: uuid::Uuid::new_v4(),
            number: "TREFFER".to_string(),
            contact_id: exact_contact.id,
            status: InvoiceStatus::Draft,
            issued_at: 1_000,
            due_at: 2_000,
            currency_symbol: "€".to_string(),
            note: None,
            tax_total_override_cents: None,
            subject: None,
            sdi: Default::default(),
            channel: Default::default(),
            lines: vec![InvoiceLine {
                description: "Beratung".to_string(),
                quantity_milli: 1_000,
                unit_price: Money::from_cents(10_000),
                tax_rate_bp: 1_900,
                discount_bp: 0,
                product_id: None,
            }],
        };
        store.insert_invoice(&invoice).expect("invoice");
        let mut prefix = Contact::new(ContactKind::Person, 1_000);
        prefix.name = Some("Treffer Kunde".to_string());
        store.insert_contact(&prefix).expect("prefix contact");
        let mut substring = Contact::new(ContactKind::Person, 1_000);
        substring.name = Some("Mein Treffer".to_string());
        store.insert_contact(&substring).expect("substring contact");

        let texts = UiTexts::embedded(Language::En).expect("catalogue");
        let icons = IconGrid::new(vec![
            DesktopIcon::new(AppId::new("contacts"), "Contacts", Icon::Users),
            DesktopIcon::new(AppId::new("invoices"), "Invoices", Icon::Receipt),
        ]);
        let results =
            palette_record_results(&store, &texts, &icons, "treffer").expect("ranked results");
        let labels: Vec<&str> = results.iter().map(|result| result.label.as_str()).collect();
        let exact = labels
            .iter()
            .position(|label| *label == "TREFFER")
            .expect("exact number");
        let prefix = labels
            .iter()
            .position(|label| *label == "Treffer Kunde")
            .expect("name prefix");
        let substring = labels
            .iter()
            .position(|label| *label == "Mein Treffer")
            .expect("substring");
        assert!(exact < prefix, "{labels:?}");
        assert!(prefix < substring, "{labels:?}");
    }

    #[test]
    fn palette_keyboard_navigation_opens_the_selected_record() {
        let store = Store::open_in_memory().expect("store");
        let mut contact = Contact::new(ContactKind::Company, 1_000);
        contact.name = Some("Kunde 42".to_string());
        store.insert_contact(&contact).expect("contact");
        let mut product = Product::new("Widget 42", 1_000);
        product.sku = "SKU-42".to_string();
        store.insert_product(&product).expect("product");
        let texts = UiTexts::embedded(Language::En).expect("catalogue");
        let icons = IconGrid::new(vec![
            DesktopIcon::new(AppId::new("contacts"), "Contacts", Icon::Users),
            DesktopIcon::new(AppId::new("products"), "Products", Icon::Package),
        ]);
        let ctx = crate::theme::headless_context();
        let theme = Theme::new(Appearance::Light, "indigo");
        let mut focus = FocusState::default();
        let mut palette = CommandPalette::new();
        palette.open();
        palette.set_query("42");
        let key = |key: Key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 800.0))),
            time: Some(1.0),
            events: vec![key(Key::ArrowDown), key(Key::Enter)],
            ..Default::default()
        };
        let mut chosen = None;
        let _ = ctx.run(input, |ctx| {
            focus.begin_frame(ctx);
            theme.apply(ctx);
            chosen = command_palette(
                ctx,
                &theme,
                &texts,
                &mut focus,
                &mut palette,
                &icons,
                &store,
            );
            focus.finish_frame();
        });
        assert_eq!(
            chosen.expect("keyboard opened the second hit"),
            ShellAction::OpenRecord(PaletteRecord::new(PaletteRecordKind::Product, product.id))
        );
        assert!(!palette.is_open());
    }

    #[test]
    fn palette_does_not_search_records_for_hidden_apps() {
        let store = Store::open_in_memory().expect("store");
        let mut contact = Contact::new(ContactKind::Company, 1_000);
        contact.name = Some("Acme".to_string());
        store.insert_contact(&contact).expect("insert contact");

        let texts = UiTexts::embedded(Language::En).expect("catalogue");
        let results = palette_record_results(&store, &texts, &IconGrid::new(Vec::new()), "acme")
            .expect("search with no visible apps");
        assert!(results.is_empty());
    }

    #[test]
    fn tray_and_onboarding_state_machines() {
        let mut tray = Tray::new();
        assert!(!tray.is_open());
        tray.toggle();
        assert!(tray.is_open());
        tray.close();
        assert!(!tray.is_open());

        let mut onboarding = Onboarding::new();
        assert!(onboarding.is_open());
        assert_eq!(onboarding.progress(), (1, ONBOARDING_STEPS));
        onboarding.next();
        assert_eq!(onboarding.step(), 1);
        onboarding.back();
        assert_eq!(onboarding.step(), 0);
        for _ in 0..ONBOARDING_STEPS {
            onboarding.next();
        }
        assert!(onboarding.seen());
        assert!(!onboarding.is_open());
        onboarding.restart();
        assert!(onboarding.is_open());
        assert!(Onboarding::restore(true).seen());
    }

    #[test]
    fn shell_overlays_are_mutually_exclusive() {
        let mut shell = ShellState::new();
        shell.open_start();
        assert!(shell.start.is_open());
        shell.open_palette();
        assert!(shell.palette.is_open());
        assert!(!shell.start.is_open());
        shell.toggle_tray();
        assert!(shell.tray.is_open());
        assert!(!shell.palette.is_open());
        shell.toggle_tray();
        assert!(!shell.tray.is_open());
        shell.onboarding.restart();
        assert!(shell.overlay_open());
    }

    #[test]
    fn escape_dismisses_only_the_topmost_transient_overlay() {
        let mut shell = ShellState::new();
        shell.task_view.open();
        shell.palette.open();
        assert!(shell.dismiss_top_overlay());
        assert!(!shell.task_view.is_open());
        assert!(shell.palette.is_open());
    }

    #[test]
    fn overlays_paint_without_a_display() {
        let ctx = crate::theme::headless_context();
        let theme = Theme::new(Appearance::Light, "indigo");
        let texts = UiTexts::embedded(Language::De).expect("catalogue");
        let grid = icons(&texts);
        let input = || RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 800.0))),
            time: Some(1.0),
            ..Default::default()
        };

        // egui keeps a freshly created Area invisible for its first frame, so every overlay is
        // rendered twice and only the second frame is inspected.
        let mut focus = FocusState::default();
        let mut start = StartMenu::new();
        start.open();
        let mut render = || {
            ctx.run(input(), |ctx| {
                focus.begin_frame(ctx);
                theme.apply(ctx);
                start_menu(
                    ctx,
                    StartMenuLook {
                        theme: &theme,
                        blur: 0,
                    },
                    &texts,
                    &mut focus,
                    &mut start,
                    &grid,
                    StartMenuHeader {
                        company: "SOCDOF Demo GmbH",
                        user: "Anna Weber",
                        role: "Administrator",
                    },
                    &mut None,
                );
                focus.finish_frame();
            })
        };
        let _ = render();
        let output = render();
        assert!(output.shapes.len() > 8, "start menu drew little");

        let mut focus = FocusState::default();
        let mut palette = CommandPalette::new();
        let store = Store::open_in_memory().expect("store");
        palette.open();
        let mut render = || {
            ctx.run(input(), |ctx| {
                focus.begin_frame(ctx);
                theme.apply(ctx);
                command_palette(ctx, &theme, &texts, &mut focus, &mut palette, &grid, &store);
                focus.finish_frame();
            })
        };
        let _ = render();
        let output = render();
        assert!(output.shapes.len() > 8, "palette drew little");

        let mut focus = FocusState::default();
        let mut tray = Tray::new();
        tray.open();
        let mut render = || {
            ctx.run(input(), |ctx| {
                focus.begin_frame(ctx);
                theme.apply(ctx);
                tray_flyout(ctx, &theme, &texts, &mut focus, &mut tray);
                focus.finish_frame();
            })
        };
        let _ = render();
        let output = render();
        assert!(output.shapes.len() > 8, "tray drew little");

        let mut focus = FocusState::default();
        let mut first_run = Onboarding::new();
        let mut render = || {
            ctx.run(input(), |ctx| {
                focus.begin_frame(ctx);
                theme.apply(ctx);
                onboarding(ctx, &theme, &texts, &mut focus, &mut first_run);
                focus.finish_frame();
            })
        };
        let _ = render();
        let output = render();
        assert!(
            output.shapes.len() > 8,
            "onboarding drew little: {} shapes, open={}",
            output.shapes.len(),
            first_run.is_open()
        );
    }

    #[test]
    fn wallpaper_label_resolves_from_the_catalogue() {
        let texts = UiTexts::embedded(Language::Fr).expect("catalogue");
        for wallpaper in Wallpaper::ALL {
            assert_ne!(texts.get(wallpaper_label(wallpaper)), wallpaper.label_key());
        }
    }
}

#[cfg(test)]
mod start_power_tests {
    use super::*;

    fn account(username: &str, current: bool) -> AccountEntry {
        AccountEntry {
            id: uuid::Uuid::new_v4(),
            username: username.to_owned(),
            name: username.to_owned(),
            current,
            role: String::from("Administrator"),
        }
    }

    #[test]
    fn the_power_flyout_dismisses_before_the_menu() {
        let mut menu = StartMenu::new();
        menu.open();
        menu.toggle_power();
        assert!(menu.power_open());
        assert!(!menu.dismiss(), "the first escape only closes the flyout");
        assert!(menu.is_open());
        assert!(!menu.power_open());
        assert!(menu.dismiss(), "the second escape closes the menu");
        assert!(!menu.is_open());
    }

    #[test]
    fn the_power_selection_wraps_in_both_directions() {
        let mut menu = StartMenu::new();
        assert_eq!(menu.power_selected(), 0);
        menu.move_power_selection(-1);
        assert_eq!(menu.power_selected(), POWER_ITEMS.len() - 1);
        menu.move_power_selection(1);
        assert_eq!(menu.power_selected(), 0);
    }

    #[test]
    fn reopening_the_menu_drops_stale_accounts_and_power_state() {
        let mut menu = StartMenu::new();
        menu.set_accounts(vec![account("anna", true)]);
        menu.open_power();
        menu.open();
        assert!(menu.accounts().is_empty(), "the host refills the list");
        assert!(!menu.power_open());
        assert_eq!(menu.power_selected(), 0);
    }

    #[test]
    fn power_entries_map_to_shell_actions() {
        assert_eq!(PowerAction::Lock.action(), ShellAction::Lock);
        assert_eq!(PowerAction::SignOut.action(), ShellAction::SignOut);
        assert_eq!(PowerAction::Quit.action(), ShellAction::CloseDesktop);
    }

    #[test]
    fn task_view_starts_with_the_reference_desktops() {
        let task_view = TaskView::new();
        assert!(!task_view.is_open());
        assert_eq!(task_view.desktops().len(), 2);
        assert_eq!(task_view.desktops()[0].id(), "desktop-1");
        assert_eq!(task_view.desktops()[0].name(), "Desktop 1");
        assert_eq!(task_view.active_id(), "desktop-1");
        assert_eq!(task_view.desktops()[1].short_name(), "D2");
    }

    #[test]
    fn task_view_adds_removes_and_selects_desktops() {
        let mut task_view = TaskView::new();
        let third = task_view.add().expect("third desktop");
        assert_eq!(third, "desktop-3");
        assert_eq!(task_view.desktops().len(), 3);
        assert_eq!(task_view.active_id(), "desktop-3");
        assert_eq!(task_view.desktops()[2].name(), "Desktop 3");

        // Selecting a card makes it active and closes the overview, like the reference.
        task_view.open();
        assert!(task_view.select("desktop-2"));
        assert_eq!(task_view.active_id(), "desktop-2");
        assert!(!task_view.is_open());
        assert!(!task_view.select("desktop-9"));

        // Removing the active desktop falls back to the first card.
        assert_eq!(task_view.remove("desktop-2").as_deref(), Some("desktop-1"));
        assert_eq!(task_view.active_id(), "desktop-1");
        assert_eq!(task_view.desktops().len(), 2);
        assert_eq!(task_view.remove("desktop-1").as_deref(), Some("desktop-3"));
        assert_eq!(task_view.active_id(), "desktop-3");
        assert_eq!(task_view.desktops().len(), 1);
        // The reference never removes the last desktop.
        assert_eq!(task_view.remove("desktop-3"), None);
        assert_eq!(task_view.desktops().len(), 1);
    }

    #[test]
    fn task_view_rename_and_step() {
        let mut task_view = TaskView::new();
        assert!(task_view.begin_rename("desktop-2"));
        assert_eq!(task_view.rename_target(), Some("desktop-2"));
        task_view.rename_buffer_mut().clear();
        task_view.rename_buffer_mut().push_str("  Privat  ");
        assert!(task_view.commit_rename());
        assert_eq!(task_view.desktops()[1].name(), "Privat");
        assert_eq!(task_view.rename_target(), None);

        // A blank name keeps the old one, like the reference input.
        assert!(task_view.begin_rename("desktop-2"));
        task_view.rename_buffer_mut().clear();
        assert!(!task_view.commit_rename());
        assert_eq!(task_view.desktops()[1].name(), "Privat");
        assert!(!task_view.rename("desktop-1", "   "));

        assert_eq!(task_view.step(true).as_deref(), Some("desktop-2"));
        assert_eq!(task_view.step(true).as_deref(), Some("desktop-1"));
        assert_eq!(task_view.step(false).as_deref(), Some("desktop-2"));
    }

    #[test]
    fn task_view_restore_repairs_the_active_desktop() {
        let mut task_view = TaskView::new();
        task_view.restore(
            vec![
                ("desktop-1".to_string(), "Büro".to_string()),
                ("desktop-7".to_string(), "Werkstatt".to_string()),
            ],
            "desktop-4",
        );
        assert_eq!(task_view.desktops().len(), 2);
        assert_eq!(task_view.active_id(), "desktop-1");
        task_view.restore(
            vec![("desktop-7".to_string(), "Werkstatt".to_string())],
            "desktop-7",
        );
        assert_eq!(task_view.active_id(), "desktop-7");
        task_view.restore(Vec::new(), "desktop-7");
        assert_eq!(task_view.desktops().len(), 2);
        assert_eq!(task_view.active_id(), "desktop-1");

        // `Escape` in the inline editor only drops the rename.
        let mut shell = ShellState::new();
        shell.task_view.open();
        shell.task_view.begin_rename("desktop-2");
        assert!(shell.dismiss_top_overlay());
        assert!(shell.task_view.is_open());
        assert_eq!(shell.task_view.rename_target(), None);
    }
}
