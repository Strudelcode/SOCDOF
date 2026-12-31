//! Domain entities.
//!
//! Each module mirrors a module of the legacy TypeScript application. Fields are named after the
//! legacy JSON keys where possible so the import of existing data stays a straight mapping.

pub mod accounting;
pub mod accounting_report;
pub mod appointment;
pub mod billing;
pub mod contact;
pub mod contact_history;
pub mod countries;
pub mod document;
pub mod dunning;
pub mod fattura;
pub mod fattura_import;
pub mod fleet;
pub mod inventory_count;
pub mod invoice;
pub mod label;
pub mod mail;
pub mod offer;
pub mod payment;
pub mod permission;
pub mod pos;
pub mod product;
pub mod project;
pub mod purchase;
pub mod quick_billing;
pub mod recurring_appointment;
pub mod recurring_invoice;
pub mod recurring_offer;
pub mod recurring_purchase;
pub mod reorder;
pub mod restaurant;
pub mod session;
pub mod settings;
pub mod spreadsheet;
pub mod stock;
pub mod support;
pub mod tax_advisor_ledger;
pub mod therapy;
pub mod user;
pub mod workspace;
