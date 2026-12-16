//! Letterhead settings that are not part of the company profile.
//!
//! The settings window keeps the legal extras of the letterhead — managing director, commercial
//! register, chamber, profession and up to four free footer lines — under
//! `native_letterhead_settings_v1`. The documents need the same values, so this module reads the
//! stored JSON and turns it into the lines a renderer prints. Every field is optional: an old
//! database, an old JSON blob or no setting at all gives an empty letterhead, and empty fields are
//! dropped instead of printed as a placeholder.

use serde::{Deserialize, Serialize};

use crate::error::CoreResult;
use crate::store::Store;

/// Storage key of the letterhead settings written by the settings window.
pub const SETTING_KEY: &str = "native_letterhead_settings_v1";

/// Legal extras of the letterhead.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Letterhead {
    /// PNG used as the printed stationery.
    pub logo_path: String,
    /// Subject the form starts with.
    pub default_subject: String,
    /// Managing director printed on the document.
    pub managing_director: String,
    /// Commercial register entry.
    pub commercial_register: String,
    /// Chamber of commerce.
    pub chamber: String,
    /// Profession or professional title.
    pub profession: String,
    /// Free footer lines, printed in this order.
    pub footer_lines: [String; 4],
    /// Whether the stationery background is printed.
    pub show_background: bool,
    /// Whether the fold marks are printed.
    pub show_fold_marks: bool,
}

impl Default for Letterhead {
    fn default() -> Self {
        Self {
            logo_path: String::new(),
            default_subject: String::new(),
            managing_director: String::new(),
            commercial_register: String::new(),
            chamber: String::new(),
            profession: String::new(),
            footer_lines: std::array::from_fn(|_| String::new()),
            show_background: false,
            show_fold_marks: true,
        }
    }
}

impl Letterhead {
    /// Reads the letterhead from a stored JSON value; an unreadable value gives the default.
    pub fn from_value(value: Option<serde_json::Value>) -> Self {
        value
            .and_then(|value| serde_json::from_value(value).ok())
            .unwrap_or_default()
    }

    /// Loads the letterhead of the open store.
    pub fn load(store: &Store) -> Self {
        Self::from_value(store.get_setting(SETTING_KEY).ok().flatten())
    }

    /// Lines printed in the document footer, in order, without empty ones.
    ///
    /// The legal entries come first (`Geschäftsführer: …`, `Handelsregister: …`,
    /// `Kammer: …`, `Berufsbezeichnung: …`), then the free footer lines as written.
    pub fn document_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (label, value) in [
            ("Geschäftsführer", &self.managing_director),
            ("Handelsregister", &self.commercial_register),
            ("Kammer", &self.chamber),
            ("Berufsbezeichnung", &self.profession),
        ] {
            let value = value.trim();
            if !value.is_empty() {
                lines.push(format!("{label}: {value}"));
            }
        }
        for line in &self.footer_lines {
            let line = line.trim();
            if !line.is_empty() {
                lines.push(line.to_string());
            }
        }
        lines
    }
}

/// Reads the letterhead lines the renderers print, empty when nothing is configured.
pub fn document_lines(store: &Store) -> Vec<String> {
    Letterhead::load(store).document_lines()
}

/// Stores the letterhead under `native_letterhead_settings_v1`.
pub fn save(store: &Store, letterhead: &Letterhead) -> CoreResult<()> {
    let value = serde_json::to_value(letterhead)?;
    store.put_setting(SETTING_KEY, &value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_json_and_empty_fields_are_handled() {
        assert_eq!(Letterhead::from_value(None), Letterhead::default());

        // An old blob without the newer keys keeps its values and defaults the rest.
        let old = serde_json::json!({ "managing_director": "Anna Muster" });
        let letterhead = Letterhead::from_value(Some(old));
        assert_eq!(letterhead.managing_director, "Anna Muster");
        assert_eq!(letterhead.chamber, "");
        assert!(letterhead.show_fold_marks);

        let letterhead = Letterhead {
            managing_director: "Anna Muster".to_string(),
            chamber: "  Handelskammer Bozen ".to_string(),
            profession: "Steuerberaterin".to_string(),
            footer_lines: [
                "Amtsgericht Bozen".to_string(),
                String::new(),
                String::new(),
                "   ".to_string(),
            ],
            ..Letterhead::default()
        };
        assert_eq!(
            letterhead.document_lines(),
            vec![
                "Geschäftsführer: Anna Muster".to_string(),
                "Kammer: Handelskammer Bozen".to_string(),
                "Berufsbezeichnung: Steuerberaterin".to_string(),
                "Amtsgericht Bozen".to_string(),
            ]
        );
        assert!(Letterhead::default().document_lines().is_empty());
    }

    #[test]
    fn the_company_profile_carries_the_lines_of_the_letterhead_setting() {
        let store = Store::open_in_memory().expect("store");
        assert!(store
            .company_profile()
            .expect("profile")
            .letterhead_lines
            .is_empty());

        let letterhead = Letterhead {
            managing_director: "Anna Muster".to_string(),
            commercial_register: "HRB 4711".to_string(),
            footer_lines: [
                "Amtsgericht Bozen".to_string(),
                String::new(),
                String::new(),
                String::new(),
            ],
            ..Letterhead::default()
        };
        save(&store, &letterhead).expect("letterhead saved");
        assert_eq!(
            store.company_profile().expect("profile").letterhead_lines,
            vec![
                "Geschäftsführer: Anna Muster".to_string(),
                "Handelsregister: HRB 4711".to_string(),
                "Amtsgericht Bozen".to_string(),
            ]
        );

        // Saving the profile does not freeze a copy of the letterhead lines into the profile JSON.
        let profile = store.company_profile().expect("profile");
        store.save_company_profile(&profile).expect("profile saved");
        assert_eq!(
            store
                .company_profile()
                .expect("profile")
                .letterhead_lines
                .len(),
            3
        );
    }

    #[test]
    fn the_store_round_trips_the_letterhead_and_reports_no_lines_by_default() {
        let store = Store::open_in_memory().expect("store");
        assert!(document_lines(&store).is_empty());

        let letterhead = Letterhead {
            commercial_register: "HRB 4711".to_string(),
            ..Letterhead::default()
        };
        save(&store, &letterhead).expect("store letterhead");
        assert_eq!(document_lines(&store), vec!["Handelsregister: HRB 4711"]);
    }
}
