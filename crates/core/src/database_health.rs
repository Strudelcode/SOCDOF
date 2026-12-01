//! Read-only SQLite integrity diagnostics for the desktop storage inspector.
//!
//! The checker never opens a missing database in create mode and never modifies user data. It
//! reports stable, non-path-bearing error codes so diagnostics can be shared without leaking a
//! home-directory or company path.

use std::path::Path;

use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};

/// Result of a read-only database integrity check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DatabaseHealth {
    /// SQLite's full quick-check returned exactly ok.
    Healthy,
    /// The configured file does not exist.
    Missing,
    /// SQLite could not open or validate the file.
    Corrupt,
}

/// Safe summary returned by the storage diagnostics panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatabaseHealthReport {
    /// Result category.
    pub status: DatabaseHealth,
    /// File name only; the full local path is deliberately not included.
    pub database_name: String,
    /// Database file size, if it exists.
    pub file_bytes: Option<u64>,
    /// SQLite schema version, if readable.
    pub schema_version: Option<i64>,
    /// Rows returned by PRAGMA quick_check.
    pub quick_check: Vec<String>,
    /// Stable machine-readable issue code; never contains a local path.
    pub issue_code: Option<String>,
    /// Timestamp supplied by the caller in Unix milliseconds.
    pub checked_at: i64,
    /// Non-fatal local storage observations.
    pub warnings: Vec<String>,
}

/// Runs a read-only integrity check against an existing SQLite file.
pub fn check_database(path: &Path, checked_at: i64) -> DatabaseHealthReport {
    let database_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("database")
        .to_string();
    let file_bytes = std::fs::metadata(path).ok().map(|metadata| metadata.len());
    let mut report = DatabaseHealthReport {
        status: DatabaseHealth::Missing,
        database_name,
        file_bytes,
        schema_version: None,
        quick_check: Vec::new(),
        issue_code: None,
        checked_at,
        warnings: Vec::new(),
    };

    if !path.is_file() {
        report.issue_code = Some("database_missing".to_string());
        return report;
    }

    for suffix in ["-wal", "-shm"] {
        let sidecar = std::path::PathBuf::from(format!("{}{suffix}", path.display()));
        if sidecar.exists() {
            report.warnings.push(format!("sqlite_sidecar_present:{suffix}"));
        }
    }

    let connection = match Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY) {
        Ok(connection) => connection,
        Err(_) => {
            report.status = DatabaseHealth::Corrupt;
            report.issue_code = Some("database_open_failed".to_string());
            return report;
        }
    };

    report.schema_version = connection
        .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
        .ok();

    let check = connection.prepare("PRAGMA quick_check").and_then(|mut statement| {
        let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
    });
    match check {
        Ok(rows) if rows.len() == 1 && rows[0].eq_ignore_ascii_case("ok") => {
            report.status = DatabaseHealth::Healthy;
            report.quick_check = rows;
        }
        Ok(rows) => {
            report.status = DatabaseHealth::Corrupt;
            report.issue_code = Some("database_integrity_failed".to_string());
            report.quick_check = rows;
        }
        Err(_) => {
            report.status = DatabaseHealth::Corrupt;
            report.issue_code = Some("database_integrity_check_failed".to_string());
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;
    use uuid::Uuid;

    fn scratch() -> std::path::PathBuf {
        std::env::temp_dir().join(format!("socdof-db-health-{}", Uuid::new_v4()))
    }

    #[test]
    fn checks_a_valid_database_without_modifying_it() {
        let dir = scratch();
        std::fs::create_dir_all(&dir).expect("directory");
        let path = dir.join("socdof.db");
        let store = Store::open(&path).expect("database");
        let schema = store.schema_version().expect("schema");
        drop(store);

        let report = check_database(&path, 1234);
        assert_eq!(report.status, DatabaseHealth::Healthy);
        assert_eq!(report.quick_check, vec!["ok"]);
        assert_eq!(report.schema_version, Some(schema));
        assert_eq!(report.checked_at, 1234);
        assert_eq!(report.database_name, "socdof.db");
        assert!(!report.database_name.contains(std::path::MAIN_SEPARATOR));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn distinguishes_missing_and_corrupt_files_without_creating_them() {
        let dir = scratch();
        std::fs::create_dir_all(&dir).expect("directory");
        let missing = dir.join("missing.db");
        let report = check_database(&missing, 1);
        assert_eq!(report.status, DatabaseHealth::Missing);
        assert!(!missing.exists());

        let corrupt = dir.join("corrupt.db");
        std::fs::write(&corrupt, b"not sqlite").expect("corrupt file");
        let report = check_database(&corrupt, 2);
        assert_eq!(report.status, DatabaseHealth::Corrupt);
        assert_eq!(report.issue_code.as_deref(), Some("database_open_failed"));
        assert!(!report.issue_code.unwrap().contains(dir.to_string_lossy().as_ref()));
        let _ = std::fs::remove_dir_all(dir);
    }
}
