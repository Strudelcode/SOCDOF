//! App Store: module catalogue, licence state and persisted activation.
//!
//! The catalogue is defined here once, next to [`AppModule`], so the UI never keeps its own module
//! list. Activation is stored as a single settings value; a missing value means every licensed
//! module is active. System modules cannot be disabled, and locked modules can never be activated.
//!
//! All read and write operations go through [`Store`], so a restart keeps the selection and the
//! desktop shell, dashboard and future navigation all resolve the same state.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::domain::permission::{AppModule, ALL_MODULES};
use crate::error::{CoreError, CoreResult};
use crate::store::Store;

/// Settings key of the persisted activation state.
pub const APP_STORE_SETTINGS_KEY: &str = "app_store_activation";

/// Licence under which a module is available.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModuleLicense {
    /// Part of the product and permanently licensed.
    Included,
    /// Licensed for evaluation and can be activated like an included module.
    Trial,
    /// No licence; activation is rejected until a licence is installed.
    Locked,
}

/// One catalogue entry. The metadata is compile-time data, while `active` is resolved from the
/// persisted activation state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreModule {
    /// Stable module identifier.
    pub module: AppModule,
    /// Catalogue key of the module name.
    pub name_key: &'static str,
    /// Catalogue key of the module description.
    pub description_key: &'static str,
    /// Installed application version.
    pub version: &'static str,
    /// Licence state reported by the core.
    pub license: ModuleLicense,
    /// Whether the module is required by the application and cannot be disabled.
    pub required: bool,
    /// Whether the module is currently usable.
    pub active: bool,
}

impl StoreModule {
    /// Whether the activation switch can be changed.
    pub fn can_toggle(&self) -> bool {
        !self.required && self.license != ModuleLicense::Locked
    }

    /// Catalogue key of the current activation badge.
    pub fn state_key(&self) -> &'static str {
        if self.license == ModuleLicense::Locked {
            "app_store_state_locked"
        } else if self.active {
            "app_store_state_active"
        } else {
            "app_store_state_inactive"
        }
    }

    /// Catalogue key of the licence badge.
    pub fn license_key(&self) -> &'static str {
        match self.license {
            ModuleLicense::Included => "app_store_license_included",
            ModuleLicense::Trial => "app_store_license_trial",
            ModuleLicense::Locked => "app_store_license_locked",
        }
    }
}

/// One static catalogue definition.
#[derive(Debug, Clone, Copy)]
struct ModuleDefinition {
    module: AppModule,
    name_key: &'static str,
    description_key: &'static str,
    license: ModuleLicense,
    required: bool,
}

const fn definition(
    module: AppModule,
    name_key: &'static str,
    description_key: &'static str,
    license: ModuleLicense,
    required: bool,
) -> ModuleDefinition {
    ModuleDefinition {
        module,
        name_key,
        description_key,
        license,
        required,
    }
}

/// The catalogue, in the same order as the permission matrix.
const MODULES: [ModuleDefinition; 20] = [
    definition(
        AppModule::Dashboard,
        "settings_module_dashboard",
        "app_store_desc_dashboard",
        ModuleLicense::Included,
        true,
    ),
    definition(
        AppModule::Contacts,
        "settings_module_contacts",
        "app_store_desc_contacts",
        ModuleLicense::Included,
        false,
    ),
    definition(
        AppModule::Products,
        "settings_module_products",
        "app_store_desc_products",
        ModuleLicense::Included,
        false,
    ),
    definition(
        AppModule::Invoices,
        "settings_module_invoices",
        "app_store_desc_invoices",
        ModuleLicense::Included,
        false,
    ),
    definition(
        AppModule::Accounting,
        "settings_module_accounting",
        "app_store_desc_accounting",
        ModuleLicense::Included,
        false,
    ),
    definition(
        AppModule::Purchases,
        "settings_module_purchases",
        "app_store_desc_purchases",
        ModuleLicense::Trial,
        false,
    ),
    definition(
        AppModule::Pos,
        "settings_module_pos",
        "app_store_desc_pos",
        ModuleLicense::Included,
        false,
    ),
    definition(
        AppModule::Calendar,
        "settings_module_calendar",
        "app_store_desc_calendar",
        ModuleLicense::Included,
        false,
    ),
    definition(
        AppModule::Settings,
        "settings_module_settings",
        "app_store_desc_settings",
        ModuleLicense::Included,
        true,
    ),
    definition(
        AppModule::Users,
        "settings_module_users",
        "app_store_desc_users",
        ModuleLicense::Included,
        true,
    ),
    definition(
        AppModule::Reports,
        "settings_module_reports",
        "app_store_desc_reports",
        ModuleLicense::Trial,
        false,
    ),
    definition(
        AppModule::Support,
        "settings_module_support",
        "app_store_desc_support",
        ModuleLicense::Trial,
        false,
    ),
    definition(
        AppModule::Therapy,
        "settings_module_therapy",
        "app_store_desc_therapy",
        ModuleLicense::Trial,
        false,
    ),
    definition(
        AppModule::Editor,
        "settings_module_editor",
        "app_store_desc_editor",
        ModuleLicense::Trial,
        false,
    ),
    definition(
        AppModule::Documentation,
        "settings_module_documentation",
        "app_store_desc_documentation",
        ModuleLicense::Trial,
        false,
    ),
    definition(
        AppModule::Projects,
        "settings_module_projects",
        "app_store_desc_projects",
        ModuleLicense::Trial,
        false,
    ),
    definition(
        AppModule::Fleet,
        "settings_module_fleet",
        "app_store_desc_fleet",
        ModuleLicense::Trial,
        false,
    ),
    definition(
        AppModule::Restaurant,
        "settings_module_restaurant",
        "app_store_desc_restaurant",
        ModuleLicense::Trial,
        false,
    ),
    definition(
        AppModule::QuickBilling,
        "settings_module_quick_billing",
        "app_store_desc_quick_billing",
        ModuleLicense::Trial,
        false,
    ),
    definition(
        AppModule::Spreadsheet,
        "settings_module_table",
        "app_store_desc_table",
        ModuleLicense::Trial,
        false,
    ),
];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Activation {
    disabled: BTreeSet<String>,
    /// Modules the user switched on explicitly, which overrides the reference start-up set.
    enabled: BTreeSet<String>,
}

/// Modules the reference first run leaves deactivated.
///
/// The reference desktop starts with a reduced set: `support`, `reports`, `therapy`, `fleet`,
/// `ios_billing` and `table` stay in the App Store until the user enables them, every other
/// licensed module starts active.
/// Which of the active modules the desktop grid shows is a separate product decision (the grid
/// shows twelve Rust module tiles instead of the twelve original TypeScript apps); it is tracked
/// as an open question in `NEXT_STEPS_AI.md`.
pub const REFERENCE_STARTUP_DISABLED: [&str; 6] = [
    "support",
    "reports",
    "therapy",
    "fleet",
    "ios_billing",
    "table",
];

fn load(store: &Store) -> CoreResult<Activation> {
    match store.get_setting(APP_STORE_SETTINGS_KEY)? {
        Some(value) => Ok(serde_json::from_value(value)?),
        None => Ok(Activation::default()),
    }
}

fn save(store: &Store, activation: &Activation) -> CoreResult<()> {
    store.put_setting(APP_STORE_SETTINGS_KEY, &serde_json::to_value(activation)?)
}

fn module_definition(module: AppModule) -> &'static ModuleDefinition {
    MODULES
        .iter()
        .find(|definition| definition.module == module)
        .expect("every AppModule has an app-store definition")
}

fn resolved_active(definition: &ModuleDefinition, activation: &Activation) -> bool {
    if definition.required {
        return true;
    }
    if definition.license == ModuleLicense::Locked {
        return false;
    }
    if activation.disabled.contains(definition.module.as_str()) {
        return false;
    }
    if activation.enabled.contains(definition.module.as_str()) {
        return true;
    }
    !REFERENCE_STARTUP_DISABLED.contains(&definition.module.as_str())
}

/// Loads the complete catalogue with the persisted activation state.
pub fn modules(store: &Store) -> CoreResult<Vec<StoreModule>> {
    let activation = load(store)?;
    Ok(MODULES
        .iter()
        .map(|definition| StoreModule {
            module: definition.module,
            name_key: definition.name_key,
            description_key: definition.description_key,
            version: env!("CARGO_PKG_VERSION"),
            license: definition.license,
            required: definition.required,
            active: resolved_active(definition, &activation),
        })
        .collect())
}

/// Modules that are currently usable, in catalogue order.
pub fn active_modules(store: &Store) -> CoreResult<Vec<AppModule>> {
    Ok(modules(store)?
        .into_iter()
        .filter(|module| module.active)
        .map(|module| module.module)
        .collect())
}

/// Whether one module is currently usable.
pub fn is_active(store: &Store, module: AppModule) -> CoreResult<bool> {
    Ok(modules(store)?
        .iter()
        .any(|entry| entry.module == module && entry.active))
}

/// Activates or deactivates a module and persists the decision.
///
/// Unknown identifiers, repeat requests, required system modules and locked modules are rejected
/// with a stable validation code that the UI translates.
pub fn set_active(store: &Store, id: &str, active: bool) -> CoreResult<()> {
    let module = AppModule::from_storage(id).ok_or(CoreError::NotFound(id.to_string()))?;
    let definition = module_definition(module);
    let mut activation = load(store)?;
    let current = resolved_active(definition, &activation);
    if current == active {
        return Err(CoreError::Validation(
            if active {
                "app_module_already_active"
            } else {
                "app_module_already_inactive"
            }
            .to_string(),
        ));
    }
    if active && definition.license == ModuleLicense::Locked {
        return Err(CoreError::Validation("app_module_not_licensed".to_string()));
    }
    if !active && definition.required {
        return Err(CoreError::Validation("app_module_required".to_string()));
    }

    if active {
        activation.disabled.remove(module.as_str());
        activation.enabled.insert(module.as_str().to_string());
    } else {
        activation.disabled.insert(module.as_str().to_string());
        activation.enabled.remove(module.as_str());
    }
    save(store, &activation)
}

/// Applies a wizard module selection to the persisted App Store activation map.
///
/// Required modules always remain active, locked modules remain disabled, and licensed modules are
/// enabled or disabled to match `selected`.
pub fn apply_selection(store: &Store, selected: &[String]) -> CoreResult<()> {
    let mut activation = load(store)?;
    for definition in MODULES {
        let slug = definition.module.as_str();
        if definition.required {
            activation.disabled.remove(slug);
            activation.enabled.insert(slug.to_string());
            continue;
        }
        if definition.license == ModuleLicense::Locked {
            activation.enabled.remove(slug);
            continue;
        }
        if selected.iter().any(|item| item == slug) {
            activation.disabled.remove(slug);
            activation.enabled.insert(slug.to_string());
        } else {
            activation.disabled.insert(slug.to_string());
            activation.enabled.remove(slug);
        }
    }
    save(store, &activation)
}

/// Catalogue definitions are kept in sync with the permission matrix.
pub fn catalogue_modules() -> [AppModule; 20] {
    ALL_MODULES
}

/// Accent colour of a store bundle; the UI resolves it into theme colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BundleAccent {
    /// Blue, for education.
    Blue,
    /// Indigo, for trade and ERP.
    Indigo,
    /// Amber, for hospitality.
    Amber,
    /// Teal, for office work.
    Teal,
}

/// One installable app bundle of the store.
///
/// The bundle only names modules: whether a module of the bundle is already installed is read from
/// the persisted activation state, so a bundle never carries a copy of it.
#[derive(Debug, Clone, Copy)]
pub struct StoreBundle {
    /// Stable bundle identifier.
    pub id: &'static str,
    /// Catalogue key of the bundle title.
    pub title_key: &'static str,
    /// Catalogue key of the one-line tagline.
    pub tagline_key: &'static str,
    /// Catalogue key of the description.
    pub description_key: &'static str,
    /// Catalogue key of the audience badge.
    pub badge_key: &'static str,
    /// Modules the bundle switches on.
    pub modules: &'static [AppModule],
    /// Accent of the bundle card.
    pub accent: BundleAccent,
}

/// The bundles of the reference store, mapped onto the Rust module catalogue.
///
/// `AppStoreModule.tsx:381-450` ships four bundles; the calculator, widgets and `ios_billing`
/// modules of the legacy app have no Rust counterpart, so the education and hospitality bundles
/// use the closest catalogue modules instead (spreadsheet, documentation, quick billing).
pub const BUNDLES: [StoreBundle; 4] = [
    StoreBundle {
        id: "school_bundle",
        title_key: "app_store_bundle_school_title",
        tagline_key: "app_store_bundle_school_tagline",
        description_key: "app_store_bundle_school_desc",
        badge_key: "app_store_bundle_school_badge",
        modules: &[
            AppModule::Spreadsheet,
            AppModule::Calendar,
            AppModule::Documentation,
            AppModule::Editor,
            AppModule::Contacts,
        ],
        accent: BundleAccent::Blue,
    },
    StoreBundle {
        id: "business_bundle",
        title_key: "app_store_bundle_business_title",
        tagline_key: "app_store_bundle_business_tagline",
        description_key: "app_store_bundle_business_desc",
        badge_key: "app_store_bundle_business_badge",
        modules: &[
            AppModule::Invoices,
            AppModule::Accounting,
            AppModule::Contacts,
            AppModule::Products,
            AppModule::Purchases,
        ],
        accent: BundleAccent::Indigo,
    },
    StoreBundle {
        id: "gastro_bundle",
        title_key: "app_store_bundle_gastro_title",
        tagline_key: "app_store_bundle_gastro_tagline",
        description_key: "app_store_bundle_gastro_desc",
        badge_key: "app_store_bundle_gastro_badge",
        modules: &[
            AppModule::Restaurant,
            AppModule::QuickBilling,
            AppModule::Pos,
            AppModule::Products,
        ],
        accent: BundleAccent::Amber,
    },
    StoreBundle {
        id: "office_bundle",
        title_key: "app_store_bundle_office_title",
        tagline_key: "app_store_bundle_office_tagline",
        description_key: "app_store_bundle_office_desc",
        badge_key: "app_store_bundle_office_badge",
        modules: &[
            AppModule::Calendar,
            AppModule::Projects,
            AppModule::Support,
            AppModule::Documentation,
        ],
        accent: BundleAccent::Teal,
    },
];

/// Number of modules of a bundle that are currently usable.
pub fn bundle_active_count(store: &Store, bundle: &StoreBundle) -> CoreResult<usize> {
    let catalogue = modules(store)?;
    Ok(bundle
        .modules
        .iter()
        .filter(|module| {
            catalogue
                .iter()
                .any(|entry| entry.module == **module && entry.active)
        })
        .count())
}

/// Activates every inactive, licensed module of a bundle and returns how many were switched on.
pub fn install_bundle(store: &Store, bundle: &StoreBundle) -> CoreResult<usize> {
    let catalogue = modules(store)?;
    let mut installed = 0;
    for module in bundle.modules {
        let Some(entry) = catalogue.iter().find(|entry| entry.module == *module) else {
            continue;
        };
        if entry.active || !entry.can_toggle() {
            continue;
        }
        set_active(store, module.as_str(), true)?;
        installed += 1;
    }
    Ok(installed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> Store {
        Store::open_in_memory().expect("store")
    }

    #[test]
    fn catalogue_covers_every_permission_module() {
        assert_eq!(
            MODULES.iter().map(|entry| entry.module).collect::<Vec<_>>(),
            ALL_MODULES
        );
        assert!(MODULES
            .iter()
            .all(|entry| !entry.description_key.is_empty()));
        assert!(MODULES
            .iter()
            .all(|entry| entry.name_key.starts_with("settings_module_")));
    }

    #[test]
    fn defaults_include_licensed_modules_and_hide_locked_ones() {
        let store = store();
        let modules = modules(&store).expect("catalogue");
        assert_eq!(modules.len(), ALL_MODULES.len());
        assert!(modules
            .iter()
            .filter(|module| module.license == ModuleLicense::Locked)
            .all(|module| !module.active));
        // Licensed modules start active, except the five that the reference start-up set keeps in
        // the App Store (`REFERENCE_STARTUP_DISABLED`): the legacy desktop filters `ios_billing` and
        // `restaurant` out of the installed list, so the register is installed on demand there too.
        // Required modules are always active.
        assert!(modules
            .iter()
            .filter(|module| module.license != ModuleLicense::Locked)
            .all(|module| {
                module.required
                    || module.active != REFERENCE_STARTUP_DISABLED.contains(&module.module.as_str())
            }));
        assert!(modules
            .iter()
            .filter(|module| module.required)
            .all(|module| module.active && !module.can_toggle()));
        // The reference start set is pinned by name, so a changed constant cannot make the check
        // above follow it silently: exactly these five modules start in the App Store.
        let inactive: Vec<&str> = modules
            .iter()
            .filter(|module| !module.active)
            .map(|module| module.module.as_str())
            .collect();
        assert_eq!(
            inactive,
            vec![
                "reports",
                "support",
                "therapy",
                "fleet",
                "ios_billing",
                "table"
            ]
        );
        assert_eq!(
            modules.iter().filter(|module| module.active).count(),
            14,
            "the reference start set keeps fourteen modules active"
        );
    }

    #[test]
    fn activation_is_persisted_and_resolved_for_navigation() {
        let store = store();
        set_active(&store, "contacts", false).expect("deactivate");
        assert!(!is_active(&store, AppModule::Contacts).expect("state"));
        assert!(!active_modules(&store)
            .expect("active")
            .contains(&AppModule::Contacts));
        let contacts = modules(&store)
            .expect("catalogue")
            .into_iter()
            .find(|module| module.module == AppModule::Contacts)
            .expect("contacts");
        assert!(!contacts.active);
        assert_eq!(contacts.state_key(), "app_store_state_inactive");

        set_active(&store, "contacts", true).expect("activate");
        assert!(is_active(&store, AppModule::Contacts).expect("state"));
        assert!(active_modules(&store)
            .expect("active")
            .contains(&AppModule::Contacts));
    }

    #[test]
    fn rejects_repeat_required_and_unknown_modules() {
        let store = store();
        assert!(matches!(
            set_active(&store, "contacts", true),
            Err(CoreError::Validation(code)) if code == "app_module_already_active"
        ));
        assert!(matches!(
            set_active(&store, "dashboard", false),
            Err(CoreError::Validation(code)) if code == "app_module_required"
        ));
        // `therapy` belongs to the reference start-up set: off by default, switchable on.
        assert!(!is_active(&store, AppModule::Therapy).expect("state"));
        set_active(&store, "therapy", true).expect("activate");
        assert!(is_active(&store, AppModule::Therapy).expect("state"));
        assert!(matches!(
            set_active(&store, "unknown", true),
            Err(CoreError::NotFound(id)) if id == "unknown"
        ));
    }

    #[test]
    fn apply_selection_persists_setup_apps_while_keeping_required_ones() {
        let store = store();
        let chosen = vec![
            "contacts".to_string(),
            "calendar".to_string(),
            "therapy".to_string(),
        ];
        apply_selection(&store, &chosen).expect("apply selection");
        let active = active_modules(&store).expect("active");
        assert!(active.contains(&AppModule::Dashboard));
        assert!(active.contains(&AppModule::Settings));
        assert!(active.contains(&AppModule::Users));
        assert!(active.contains(&AppModule::Contacts));
        assert!(active.contains(&AppModule::Calendar));
        assert!(active.contains(&AppModule::Therapy));
        assert!(!active.contains(&AppModule::Invoices));
        assert!(!active.contains(&AppModule::Accounting));
    }
}
