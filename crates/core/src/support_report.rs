//! Privacy-first support snapshot.
//! Build facts only; this module never reads local user or business data.
use serde::Serialize;

/// Compact diagnostic record safe to review before sharing.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SupportSnapshot {
    /// Product name.
    pub product: &'static str,
    /// Compiled package version.
    pub version: &'static str,
    /// Target operating system.
    pub operating_system: &'static str,
    /// Target architecture.
    pub architecture: &'static str,
    /// Whether this build has debug assertions.
    pub debug_build: bool,
    /// Data classes explicitly excluded from the report.
    pub privacy_exclusions: [&'static str; 7],
    /// Snapshot schema, independent of SQLite schema.
    pub report_schema: u32,
}

impl SupportSnapshot {
    /// Creates a report from compile-time facts only; no local state is inspected.
    pub const fn current() -> Self {
        Self {
            product: "SOCDOF",
            version: env!("CARGO_PKG_VERSION"),
            operating_system: std::env::consts::OS,
            architecture: std::env::consts::ARCH,
            debug_build: cfg!(debug_assertions),
            privacy_exclusions: [
                "database contents", "account names and identifiers", "personal/company profile",
                "documents and attachments", "application log messages", "environment variables",
                "absolute filesystem paths",
            ],
            report_schema: 1,
        }
    }

    /// Returns stable, pretty-printed JSON suitable for a user-reviewed attachment.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_is_versioned_and_contains_only_allowlisted_fields() {
        let report = SupportSnapshot::current();
        let json = report.to_json().expect("serialize report");
        let value: serde_json::Value = serde_json::from_str(&json).expect("valid json");
        let object = value.as_object().expect("object");
        assert_eq!(object.len(), 7);
        assert_eq!(report.report_schema, 1);
        assert_eq!(report.product, "SOCDOF");
        assert!(report.privacy_exclusions.iter().any(|entry| *entry == "database contents"));
        assert!(!json.contains("APPDATA"));
        assert!(!json.contains("username"));
        assert!(!json.contains("database_path"));
    }

    #[test]
    fn report_is_deterministic_for_same_build() {
        assert_eq!(SupportSnapshot::current().to_json().expect("first"),
                   SupportSnapshot::current().to_json().expect("second"));
    }
}
