//! Writes a browser-ready database image that opens on a purchase order sheet.
//!
//! The parity captures need the Rust edition to show the same order the TypeScript reference shows.
//! Driving the setup wizard and the forms for every capture is slow and fragile, so this harness
//! seeds the record set once (single administrator with auto login, company profile, the supplier,
//! one catalogue product and the order of the reference) and stores the database image the web host
//! keeps in IndexedDB.
//!
//! ```bash
//! cargo run -p socdof-ui --bin socdof-ui-seed-sheet -- target/purchase-sheet.snapshot
//! ```

use std::path::PathBuf;

use socdof_core::auth_security::{self, AuthSecuritySettings};
use socdof_core::domain::contact::{Contact, ContactKind, ContactType};
use socdof_core::domain::permission::Role;
use socdof_core::domain::product::Product;
use socdof_core::domain::purchase::{PurchaseOrder, PurchaseOrderLine, PurchaseOrderStatus};
use socdof_core::domain::settings::{CompanyProfile, ThemeMode};
use socdof_core::domain::user::{User, UserRole};
use socdof_core::money::Money;
use socdof_core::security::hash_password;
use socdof_core::settings_service::{self, PortableSettings};
use socdof_core::store::Store;
use socdof_ui::auth::seed_auth_user;

/// Timestamp of the order date (2026-11-28T00:00:00Z).
const ORDER_DAY: i64 = 1_795_824_000_000;
/// Timestamp of the expected delivery (2026-12-05T00:00:00Z).
const DELIVERY_DAY: i64 = 1_796_428_800_000;
/// Timestamp the rows were written.
const NOW: i64 = 1_795_910_400_000;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let target: PathBuf = args
        .next()
        .unwrap_or_else(|| "target/purchase-sheet.snapshot".to_string())
        .into();
    // `--theme dark` pins the appearance of the seeded workspace, so a capture run never has to
    // click the tray toggle (and both editions can be seeded into the same theme).
    let mut theme = ThemeMode::Light;
    // `--long-values` seeds the longest realistic values instead of the short demo ones, so a
    // narrow-panel capture shows whether a field clips or a row overflows.
    let mut long_values = false;
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--theme" => {
                theme = match args.next().as_deref() {
                    Some("dark") => ThemeMode::Dark,
                    Some("light") => ThemeMode::Light,
                    other => panic!("--theme expects light or dark, got {other:?}"),
                }
            }
            "--long-values" => long_values = true,
            other => panic!("unknown argument {other}"),
        }
    }
    let database = target.with_extension("db");
    if database.exists() {
        std::fs::remove_file(&database)?;
    }
    let store = Store::open(&database)?;
    let user = seed(&store)?;
    let mut preferences = settings_service::preferences(&store, user)?;
    preferences.theme_mode = theme;
    settings_service::save_preferences(&store, user, &preferences)?;
    if long_values {
        seed_long_values(&store)?;
    }
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&target, store.snapshot_bytes()?)?;
    println!(
        "{} bytes written to {}",
        std::fs::metadata(&target)?.len(),
        target.display()
    );
    Ok(())
}

/// Replaces the demo strings with the longest values the reference would show, so the narrow
/// settings panel is measured against real content instead of short placeholders.
fn seed_long_values(store: &Store) -> Result<(), Box<dyn std::error::Error>> {
    let mut company = store.company_profile()?;
    company.name = "Norddeutsche Spezialmaschinenbau und Handelsgesellschaft mbH".to_string();
    company.legal_form = "Gesellschaft mit beschränkter Haftung (GmbH & Co. KG)".to_string();
    company.street = "Industriestraße 128–134, Gebäude 7, Eingang B".to_string();
    company.zip_city = "20457 Hamburg-Steinwerder".to_string();
    company.email = "buchhaltung.norddeutschland@spezialmaschinenbau.example".to_string();
    company.phone = "+49 40 123456789-2048".to_string();
    company.tax_id = "DE123456789 / 22/815/08150".to_string();
    company.bank_name = "Hamburger Sparkasse von 1827".to_string();
    company.bank_account_holder = "Norddeutsche Spezialmaschinenbau GmbH".to_string();
    company.iban = "DE21 2005 0550 1234 5678 90".to_string();
    company.bic = "HASPDEHHXXX".to_string();
    company.smtp_host = "smtp.spezialmaschinenbau.example".to_string();
    company.smtp_user = "rechnungswesen@norddeutsche-spezialmaschinenbau.example".to_string();
    company.card_terminal_name = "SumUp Solo Lesegerät – Filiale Hafen".to_string();
    company.sdi_transmitter_vat = "IT01234567890".to_string();
    company.sdi_fiscal_code = "01234567890".to_string();
    company.sdi_default_recipient_code = "M5UXCR1".to_string();
    company.sdi_pec = "fatturazione.elettronica@spezialmaschinenbau.example".to_string();
    company.backup_folder_path =
        r"C:\Benutzer\Yuri\Dokumente\SOCDOF\Automatische Sicherungen6".to_string();
    store.save_company_profile(&company)?;
    settings_service::save_portable_settings(
        store,
        &PortableSettings {
            enabled: true,
            data_folder: r"D:\SOCDOF Portable\Datenbank und Sicherungen\Stand 2026".to_string(),
        },
    )?;

    let assistant = User {
        id: uuid::Uuid::new_v4(),
        username: "maximiliane.konstanze.schmidt-langenscheidt".to_string(),
        display_name: "Maximiliane Konstanze Schmidt-Langenscheidt".to_string(),
        role: UserRole::User,
        role_id: None,
        active: true,
        password_hash: hash_password("Socdof2026!")?,
        must_change_password: false,
        passwordless: false,
        created_at: NOW,
        updated_at: NOW,
    };
    store.insert_user(&assistant)?;

    let role = Role {
        id: uuid::Uuid::new_v4(),
        name: "Buchhaltung Norddeutschland – Rechnungswesen & Lohn".to_string(),
        description:
            "Darf Rechnungen, Angebote und Mahnungen erstellen, aber keine Benutzer verwalten."
                .to_string(),
        is_builtin: false,
        permissions: Vec::new(),
        created_at: NOW,
        updated_at: NOW,
    };
    store.insert_role(&role)?;
    Ok(())
}

/// Fills the demo workspace of the sheet capture and returns the seeded administrator.
fn seed(store: &Store) -> Result<uuid::Uuid, Box<dyn std::error::Error>> {
    let user = seed_auth_user(store, NOW)?;
    // A business workspace so the desktop pins the same twelve apps as the reference capture
    // (`AuthGate.tsx:173-183`).
    store.put_setting(
        &format!("account_type:{}", user.id),
        &serde_json::Value::String("business".to_string()),
    )?;
    auth_security::save(
        store,
        &AuthSecuritySettings {
            auto_login_single_user: true,
            allow_quick_user_switch: true,
        },
    )?;

    let company = CompanyProfile {
        name: "SOCDOF Demo GmbH".to_string(),
        street: "Hafenstraße 12".to_string(),
        zip_city: "20457 Hamburg".to_string(),
        country: "Deutschland".to_string(),
        email: "info@socdof.example".to_string(),
        phone: "+49 40 123456".to_string(),
        tax_id: "DE123456789".to_string(),
        ..CompanyProfile::default()
    };
    store.save_company_profile(&company)?;

    let mut vendor = Contact::new(ContactKind::Company, NOW);
    vendor.company_name = Some("Nordlicht Handels GmbH".to_string());
    vendor.name = Some("Einkauf Nordlicht".to_string());
    vendor.contact_type = ContactType::Vendor;
    vendor.street = Some("Hafenstraße 4".to_string());
    vendor.zip = Some("20457".to_string());
    vendor.city = Some("Hamburg".to_string());
    vendor.country = Some("Deutschland".to_string());
    vendor.email = Some("einkauf@nordlicht.example".to_string());
    vendor.phone = Some("+49 30 1234567".to_string());
    store.insert_contact(&vendor)?;

    let mut product = Product::new("Handschuhe Nitril", NOW);
    product.sku = "HS-100".to_string();
    product.category = "Arbeitskleidung".to_string();
    product.unit = "Stück".to_string();
    product.price = Money::from_cents(1_990);
    product.cost_price = Money::from_cents(1_250);
    product.stock = 0;
    product.reorder_level = 5;
    product.target_stock = 20;
    store.insert_product(&product)?;

    let order = PurchaseOrder {
        id: uuid::Uuid::new_v4(),
        number: "PO/2026/0001".to_string(),
        vendor_id: vendor.id,
        status: PurchaseOrderStatus::Ordered,
        order_date: ORDER_DAY,
        expected_at: Some(DELIVERY_DAY),
        currency_symbol: "€".to_string(),
        note: Some("Bitte per Spedition anliefern.".to_string()),
        lines: vec![PurchaseOrderLine {
            product_id: Some(product.id),
            description: "Handschuhe Nitril".to_string(),
            quantity_milli: 10_000,
            unit_cost: Money::from_cents(1_250),
            tax_rate_bp: 1900,
        }],
        legacy_id: None,
        created_at: NOW,
        updated_at: NOW,
    };
    store.insert_purchase_order(&order)?;
    Ok(user.id)
}
