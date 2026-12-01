//! Backup container.
//!
//! A backup is a single file with a small binary header and a JSON metadata block followed by a
//! consistent copy of the SQLite database:
//!
//! ```text
//! magic "SOCDOFBK" | format u32 | meta_len u32 | meta JSON | payload_len u64 | crc32 u32 | payload
//! ```
//!
//! The checksum covers the database payload only, so a damaged archive is detected before anything
//! is written over a live database.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::date::parse_iso8601;
use crate::error::{CoreError, CoreResult};
use crate::legacy;
use crate::store::Store;

const MAGIC: &[u8; 8] = b"SOCDOFBK";
const HEADER_LEN: usize = MAGIC.len() + 4 + 4;

/// Layout version of the container. Bump when the header changes.
pub const FORMAT_VERSION: u32 = 1;

/// Metadata stored inside every archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupMetadata {
    /// Container layout version.
    pub format_version: u32,
    /// Creation time in milliseconds since the Unix epoch.
    pub created_at: i64,
    /// Schema version of the contained database.
    pub schema_version: i64,
    /// Application version that wrote the archive.
    pub app_version: String,
}

/// Result of writing a backup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupInfo {
    /// Metadata written into the archive.
    pub metadata: BackupMetadata,
    /// Size of the archive file in bytes.
    pub archive_bytes: u64,
    /// Size of the contained database in bytes.
    pub database_bytes: u64,
}

/// A parsed archive.
#[derive(Debug, Clone)]
pub struct Backup {
    /// Metadata of the archive.
    pub metadata: BackupMetadata,
    /// Raw SQLite database bytes.
    pub payload: Vec<u8>,
}

/// A valid backup archive in a folder, as shown by the settings screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupFile {
    /// Full path of the archive.
    pub path: std::path::PathBuf,
    /// Metadata stored inside the archive.
    pub metadata: BackupMetadata,
    /// Size of the archive file in bytes.
    pub archive_bytes: u64,
}

/// One backup file found by a non-destructive audit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupAuditEntry {
    /// File name only; no full user path is returned.
    pub file_name: String,
    /// File size in bytes.
    pub bytes: u64,
    /// Whether all native archive integrity checks passed.
    pub valid: bool,
    /// Metadata is present only for a valid native archive.
    pub metadata: Option<BackupMetadata>,
    /// Stable error code for an invalid archive.
    pub issue_code: Option<String>,
}

/// Summary of native backup containers in a folder, including damaged files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupAuditReport {
    /// Files inspected.
    pub inspected: usize,
    /// Files passing all native archive checks.
    pub valid: usize,
    /// Files with invalid headers, truncated data or failed checksums.
    pub invalid: usize,
    /// Sum of the sizes of inspected archive files.
    pub total_bytes: u64,
    /// Audit results, newest file name first.
    pub entries: Vec<BackupAuditEntry>,
}

/// Audits every file with the native backup suffix. Invalid files are reported, never deleted.
pub fn audit_backups(folder: &Path) -> CoreResult<BackupAuditReport> {
    let mut entries = Vec::new();
    if folder.is_dir() {
        for entry in std::fs::read_dir(folder)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|value| value.to_str()) != Some("socdofbak") {
                continue;
            }
            let bytes = entry.metadata().map(|metadata| metadata.len()).unwrap_or(0);
            let name = path.file_name().and_then(|value| value.to_str()).unwrap_or("backup.socdofbak").to_string();
            match read_backup(&path) {
                Ok(backup) => entries.push(BackupAuditEntry {
                    file_name: name,
                    bytes,
                    valid: true,
                    metadata: Some(backup.metadata),
                    issue_code: None,
                }),
                Err(error) => {
                    let issue_code = match error {
                        CoreError::Validation(code) => code,
                        _ => "backup_read_failed".to_string(),
                    };
                    entries.push(BackupAuditEntry {
                        file_name: name,
                        bytes,
                        valid: false,
                        metadata: None,
                        issue_code: Some(issue_code),
                    });
                }
            }
        }
    }

    entries.sort_by(|left, right| right.file_name.cmp(&left.file_name));
    let valid = entries.iter().filter(|entry| entry.valid).count();
    let total_bytes = entries.iter().fold(0_u64, |sum, entry| sum.saturating_add(entry.bytes));
    let inspected = entries.len();
    Ok(BackupAuditReport {
        inspected,
        valid,
        invalid: inspected.saturating_sub(valid),
        total_bytes,
        entries,
    })
}

/// Lists the valid `.socdofbak` archives in `folder`, newest first.
///
/// A missing folder is an empty list, not an error: the settings screen shows the empty state
/// before the first backup. Files that are not valid backup archives are skipped.
pub fn list_backups(folder: &Path) -> CoreResult<Vec<BackupFile>> {
    if !folder.exists() {
        return Ok(Vec::new());
    }

    let mut backups = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("socdofbak") {
            continue;
        }
        let Ok(backup) = read_backup(&path) else {
            continue;
        };
        let archive_bytes = entry.metadata().map(|metadata| metadata.len()).unwrap_or(0);
        backups.push(BackupFile {
            path,
            metadata: backup.metadata,
            archive_bytes,
        });
    }

    backups.sort_by(|left, right| {
        right
            .metadata
            .created_at
            .cmp(&left.metadata.created_at)
            .then_with(|| left.path.cmp(&right.path))
    });
    Ok(backups)
}

/// Writes a consistent copy of the open store into a backup archive.
///
/// The database is snapshotted with `VACUUM INTO`, so the archive never contains a half-written
/// transaction, even while the application is running.
pub fn create_backup(
    store: &Store,
    archive_path: &Path,
    app_version: &str,
    now: i64,
) -> CoreResult<BackupInfo> {
    if let Some(parent) = archive_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let snapshot = std::env::temp_dir().join(format!("socdof-snapshot-{}.db", Uuid::new_v4()));
    if let Err(error) = store.snapshot_to(&snapshot) {
        let _ = std::fs::remove_file(&snapshot);
        return Err(error);
    }
    let payload_result = std::fs::read(&snapshot);
    let _ = std::fs::remove_file(&snapshot);
    let payload = payload_result?;

    let metadata = BackupMetadata {
        format_version: FORMAT_VERSION,
        created_at: now,
        schema_version: store.schema_version()?,
        app_version: app_version.to_string(),
    };
    let meta_bytes = serde_json::to_vec(&metadata)?;
    let mut archive = Vec::with_capacity(payload.len() + meta_bytes.len() + HEADER_LEN + 12);
    archive.extend_from_slice(MAGIC);
    archive.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    archive.extend_from_slice(&(meta_bytes.len() as u32).to_le_bytes());
    archive.extend_from_slice(&meta_bytes);
    archive.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    archive.extend_from_slice(&crc32(&payload).to_le_bytes());
    archive.extend_from_slice(&payload);

    let parsed = parse_archive(&archive)?;
    if parsed.metadata != metadata || parsed.payload.len() as u64 != payload.len() as u64 {
        return Err(CoreError::Validation("backup_write_verification_failed".to_string()));
    }
    atomic_replace(archive_path, &archive)?;

    Ok(BackupInfo {
        metadata,
        archive_bytes: archive.len() as u64,
        database_bytes: payload.len() as u64,
    })
}

/// Atomically publishes a complete file in the destination directory. Existing data is held
/// under a rollback name until the new archive has been installed successfully.
fn atomic_replace(destination: &Path, bytes: &[u8]) -> CoreResult<()> {
    let parent = destination.parent().filter(|path| !path.as_os_str().is_empty()).unwrap_or(Path::new("."));
    std::fs::create_dir_all(parent)?;
    let temporary = parent.join(format!(".socdof-backup-{}.tmp", Uuid::new_v4()));
    let write_result = (|| -> std::io::Result<()> {
        let mut file = std::fs::File::create(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok(())
    })();
    if let Err(error) = write_result {
        let _ = std::fs::remove_file(&temporary);
        return Err(CoreError::Io(error));
    }

    if !destination.exists() {
        if let Err(error) = std::fs::rename(&temporary, destination) {
            let _ = std::fs::remove_file(&temporary);
            return Err(CoreError::Io(error));
        }
        return Ok(());
    }

    let previous = parent.join(format!(".socdof-backup-{}.previous", Uuid::new_v4()));
    if let Err(error) = std::fs::rename(destination, &previous) {
        let _ = std::fs::remove_file(&temporary);
        return Err(CoreError::Io(error));
    }
    match std::fs::rename(&temporary, destination) {
        Ok(()) => {
            let _ = std::fs::remove_file(previous);
            Ok(())
        }
        Err(error) => {
            let _ = std::fs::remove_file(destination);
            let restore = std::fs::rename(&previous, destination);
            let _ = std::fs::remove_file(&temporary);
            if let Err(restore_error) = restore {
                return Err(CoreError::Validation(format!(
                    "backup_publish_failed_restore_failed: {}; {}",
                    error, restore_error
                )));
            }
            Err(CoreError::Io(error))
        }
    }
}

/// Reads and validates an archive. Nothing is written.
pub fn read_backup(archive_path: &Path) -> CoreResult<Backup> {
    let bytes = std::fs::read(archive_path)?;
    parse_archive(&bytes)
}

/// Restores an archive over an existing database file.
///
/// The store must be closed by the caller before restoring; afterwards the file is replaced
/// atomically and stale `-wal`/`-shm` sidecars are removed.
pub fn restore_backup(archive_path: &Path, database_path: &Path) -> CoreResult<BackupMetadata> {
    let backup = read_backup(archive_path)?;

    if let Some(parent) = database_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let temporary = database_path.with_extension(format!("restore-{}.db", Uuid::new_v4()));
    std::fs::write(&temporary, &backup.payload)?;

    // CRC proves transport integrity, not that the payload is a usable SQLite database. Run
    // SQLite's integrity check against the staged file before touching the live database.
    let validation = (|| -> CoreResult<()> {
        let connection = rusqlite::Connection::open(&temporary)?;
        let mut statement = connection.prepare("PRAGMA quick_check")?;
        let result: String = statement.query_row([], |row| row.get(0))?;
        if result != "ok" {
            return Err(CoreError::Validation("backup_database_integrity_failed".to_string()));
        }
        Ok(())
    })();
    if let Err(error) = validation {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }

    let previous = database_path.with_extension(format!("restore-{}.previous", Uuid::new_v4()));
    if database_path.exists() {
        if let Err(error) = std::fs::rename(database_path, &previous) {
            let _ = std::fs::remove_file(&temporary);
            return Err(CoreError::Io(error));
        }
    }

    if let Err(error) = std::fs::rename(&temporary, database_path) {
        let _ = std::fs::remove_file(&temporary);
        if previous.exists() {
            if let Err(restore_error) = std::fs::rename(&previous, database_path) {
                return Err(CoreError::Validation(format!(
                    "backup_restore_failed_restore_failed: {}; {}",
                    error, restore_error
                )));
            }
        }
        return Err(CoreError::Io(error));
    }

    let _ = std::fs::remove_file(previous);
    for suffix in ["-wal", "-shm"] {
        let sidecar = format!("{}{suffix}", database_path.display());
        let _ = std::fs::remove_file(sidecar);
    }

    Ok(backup.metadata)
}

/// File suffix of the legacy archive: the JSON document the TypeScript application writes.
pub const LEGACY_SUFFIX: &str = ".socdof.json";

/// Document version of the legacy exporter. The TypeScript app writes `version: 2`.
pub const LEGACY_DOCUMENT_VERSION: u64 = 2;

/// Which container a file on disk uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveKind {
    /// Native container with the `SOCDOFBK` header, metadata and checksum.
    Container,
    /// Legacy document written by the TypeScript exporter.
    LegacyJson,
}

impl ArchiveKind {
    /// Stable name for logs and the CLI.
    pub fn as_str(self) -> &'static str {
        match self {
            ArchiveKind::Container => "container",
            ArchiveKind::LegacyJson => "legacy-json",
        }
    }
}

/// Header of a legacy archive, as the TypeScript application writes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LegacyMetadata {
    /// Application marker of the document (`SOCDOF_Enterprise_Local_ERP`).
    pub app: String,
    /// Document version of the exporter.
    pub document_version: u64,
    /// `exported_at` in milliseconds since the Unix epoch.
    pub created_at: i64,
    /// `backup_owner` of the document.
    pub owner: String,
    /// Contacts in the document.
    pub contacts: usize,
    /// Products in the document.
    pub products: usize,
    /// Invoices in the document.
    pub invoices: usize,
    /// Purchase orders in the document.
    pub purchases: usize,
}

/// A legacy archive on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyArchive {
    /// Full path of the document.
    pub path: PathBuf,
    /// Header read from the document.
    pub metadata: LegacyMetadata,
    /// Size of the file in bytes.
    pub archive_bytes: u64,
}

/// An archive of either format.
#[derive(Debug, Clone)]
pub enum Archive {
    /// Native container.
    Container(BackupFile),
    /// Legacy `.socdof.json` document.
    Legacy(LegacyArchive),
}

impl Archive {
    /// Path of the archive.
    pub fn path(&self) -> &Path {
        match self {
            Archive::Container(file) => &file.path,
            Archive::Legacy(file) => &file.path,
        }
    }

    /// Format of the archive.
    pub fn kind(&self) -> ArchiveKind {
        match self {
            Archive::Container(_) => ArchiveKind::Container,
            Archive::Legacy(_) => ArchiveKind::LegacyJson,
        }
    }

    /// Creation time in milliseconds since the Unix epoch.
    pub fn created_at(&self) -> i64 {
        match self {
            Archive::Container(file) => file.metadata.created_at,
            Archive::Legacy(file) => file.metadata.created_at,
        }
    }

    /// Size of the archive file in bytes.
    pub fn archive_bytes(&self) -> u64 {
        match self {
            Archive::Container(file) => file.archive_bytes,
            Archive::Legacy(file) => file.archive_bytes,
        }
    }
}

/// Result of restoring an archive.
#[derive(Debug)]
pub enum Restore {
    /// A container replaced the database file; the metadata is its header.
    Container(BackupMetadata),
    /// A legacy document was imported into the database.
    Legacy {
        /// Header of the restored document.
        metadata: LegacyMetadata,
        /// Counts of the imported records.
        report: legacy::LegacyImportReport,
    },
}

/// True when the path names a legacy archive (`*.socdof.json`).
pub fn is_legacy_path(path: &Path) -> bool {
    path.to_string_lossy()
        .to_ascii_lowercase()
        .ends_with(LEGACY_SUFFIX)
}

/// Detects the archive format from the first bytes of a file.
///
/// The native container starts with its magic, the legacy document with `{`. Everything else is
/// rejected before any database is touched.
pub fn inspect_bytes(bytes: &[u8]) -> CoreResult<ArchiveKind> {
    if bytes.starts_with(MAGIC) {
        return Ok(ArchiveKind::Container);
    }
    match bytes.iter().find(|byte| !byte.is_ascii_whitespace()) {
        Some(b'{') => Ok(ArchiveKind::LegacyJson),
        Some(_) => Err(CoreError::Validation("backup_invalid_format".to_string())),
        None => Err(CoreError::Validation("backup_truncated".to_string())),
    }
}

/// Reads the header of a legacy archive from its bytes.
///
/// The document is the one `exportDatabaseToJson` writes: `app`, `version`, `exported_at`,
/// `backup_owner`, `data_summary` and the record arrays. The counts come from the arrays, so a
/// stale `data_summary` cannot report records the document does not contain.
pub fn legacy_metadata(bytes: &[u8]) -> CoreResult<LegacyMetadata> {
    let document: Value = serde_json::from_slice(bytes)
        .map_err(|_| CoreError::Validation("backup_invalid_format".to_string()))?;
    let object = document
        .as_object()
        .ok_or_else(|| CoreError::Validation("backup_invalid_format".to_string()))?;

    if let Some(app) = object.get("app").and_then(Value::as_str) {
        if app != legacy::LEGACY_APP {
            return Err(CoreError::Validation("backup_invalid_format".to_string()));
        }
    }

    let document_version = match object.get("version") {
        Some(value) => value
            .as_u64()
            .ok_or_else(|| CoreError::Validation("backup_invalid_format".to_string()))?,
        None => LEGACY_DOCUMENT_VERSION,
    };
    if document_version != LEGACY_DOCUMENT_VERSION {
        return Err(CoreError::Validation(
            "backup_unsupported_version".to_string(),
        ));
    }

    for required in ["contacts", "products", "invoices"] {
        if !object.get(required).is_some_and(Value::is_array) {
            return Err(CoreError::Validation("backup_invalid_format".to_string()));
        }
    }

    let created_at = match object.get("exported_at").and_then(Value::as_str) {
        Some(text) => parse_iso8601(text)
            .ok_or_else(|| CoreError::Validation("backup_corrupt".to_string()))?,
        None => 0,
    };

    Ok(LegacyMetadata {
        app: legacy::LEGACY_APP.to_string(),
        document_version,
        created_at,
        owner: object
            .get("backup_owner")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        contacts: array_len(object.get("contacts")),
        products: array_len(object.get("products")),
        invoices: array_len(object.get("invoices")),
        purchases: array_len(object.get("purchase_orders")),
    })
}

/// Reads the header of a legacy archive from disk.
pub fn read_legacy_archive(path: &Path) -> CoreResult<LegacyArchive> {
    let bytes = std::fs::read(path)?;
    let metadata = legacy_metadata(&bytes)?;
    Ok(LegacyArchive {
        path: path.to_path_buf(),
        metadata,
        archive_bytes: bytes.len() as u64,
    })
}

/// Inspects an archive of either format from disk.
pub fn inspect_archive(path: &Path) -> CoreResult<Archive> {
    let bytes = std::fs::read(path)?;
    let archive_bytes = bytes.len() as u64;
    match inspect_bytes(&bytes)? {
        ArchiveKind::Container => {
            let backup = parse_archive(&bytes)?;
            Ok(Archive::Container(BackupFile {
                path: path.to_path_buf(),
                metadata: backup.metadata,
                archive_bytes,
            }))
        }
        ArchiveKind::LegacyJson => Ok(Archive::Legacy(LegacyArchive {
            path: path.to_path_buf(),
            metadata: legacy_metadata(&bytes)?,
            archive_bytes,
        })),
    }
}

/// Lists every archive in `folder`, newest first.
///
/// Both `.socdofbak` containers and `.socdof.json` documents are returned; files that are neither
/// or that fail validation are skipped, so a stray file never hides the valid backups.
pub fn list_archives(folder: &Path) -> CoreResult<Vec<Archive>> {
    if !folder.exists() {
        return Ok(Vec::new());
    }

    let mut archives = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        let native = path.extension().and_then(|value| value.to_str()) == Some("socdofbak");
        if !native && !is_legacy_path(&path) {
            continue;
        }
        if let Ok(archive) = inspect_archive(&path) {
            archives.push(archive);
        }
    }

    archives.sort_by(|left, right| {
        right
            .created_at()
            .cmp(&left.created_at())
            .then_with(|| left.path().cmp(right.path()))
    });
    Ok(archives)
}

/// Restores an archive of either format into `database`.
///
/// A container replaces the database file atomically, as [`restore_backup`] does. A legacy document
/// is imported through [`legacy::import_json`] into the database, so its contacts and products
/// become live records and its invoices stay preserved in the raw document.
pub fn restore_archive(archive: &Path, database: &Path) -> CoreResult<Restore> {
    let bytes = std::fs::read(archive)?;
    match inspect_bytes(&bytes)? {
        ArchiveKind::Container => Ok(Restore::Container(restore_backup(archive, database)?)),
        ArchiveKind::LegacyJson => {
            if let Some(parent) = database.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let metadata = legacy_metadata(&bytes)?;
            let store = Store::open(database)?;
            let report = legacy::import_json(&store, &bytes)?;
            Ok(Restore::Legacy { metadata, report })
        }
    }
}

fn parse_archive(bytes: &[u8]) -> CoreResult<Backup> {
    if bytes.len() < HEADER_LEN {
        return Err(CoreError::Validation("backup_truncated".to_string()));
    }
    if &bytes[..MAGIC.len()] != MAGIC {
        return Err(CoreError::Validation("backup_invalid_format".to_string()));
    }

    let mut cursor = MAGIC.len();
    let format_version = read_u32(bytes, &mut cursor)?;
    if format_version != FORMAT_VERSION {
        return Err(CoreError::Validation(
            "backup_unsupported_version".to_string(),
        ));
    }

    let meta_len = read_u32(bytes, &mut cursor)? as usize;
    let meta_bytes = read_slice(bytes, &mut cursor, meta_len)?;
    let metadata: BackupMetadata = serde_json::from_slice(meta_bytes)
        .map_err(|_| CoreError::Validation("backup_corrupt".to_string()))?;

    let payload_len = usize::try_from(read_u64(bytes, &mut cursor)?)
        .map_err(|_| CoreError::Validation("backup_truncated".to_string()))?;
    let expected_crc = read_u32(bytes, &mut cursor)?;
    let payload = read_slice(bytes, &mut cursor, payload_len)?;

    if cursor != bytes.len() {
        return Err(CoreError::Validation("backup_trailing_data".to_string()));
    }

    if crc32(payload) != expected_crc || metadata.format_version != FORMAT_VERSION {
        return Err(CoreError::Validation("backup_corrupt".to_string()));
    }

    Ok(Backup {
        metadata,
        payload: payload.to_vec(),
    })
}

fn array_len(value: Option<&Value>) -> usize {
    value.and_then(Value::as_array).map_or(0, Vec::len)
}

fn read_slice<'a>(bytes: &'a [u8], cursor: &mut usize, len: usize) -> CoreResult<&'a [u8]> {
    let end = cursor
        .checked_add(len)
        .ok_or_else(|| CoreError::Validation("backup_truncated".to_string()))?;
    if end > bytes.len() {
        return Err(CoreError::Validation("backup_truncated".to_string()));
    }
    let slice = &bytes[*cursor..end];
    *cursor = end;
    Ok(slice)
}

fn read_u32(bytes: &[u8], cursor: &mut usize) -> CoreResult<u32> {
    let slice = read_slice(bytes, cursor, 4)?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_u64(bytes: &[u8], cursor: &mut usize) -> CoreResult<u64> {
    let slice = read_slice(bytes, cursor, 8)?;
    Ok(u64::from_le_bytes([
        slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
    ]))
}

/// CRC-32 (IEEE 802.3), enough to detect damaged or truncated archives.
fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::contact::{Contact, ContactKind};
    use crate::now_millis;
    use std::path::PathBuf;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("socdof-backup-{tag}-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn rejects_trailing_bytes_in_a_backup_container() {
        let dir = temp_dir("trailing");
        let store = Store::open_in_memory().expect("store");
        let archive = dir.join("valid.socdofbak");
        create_backup(&store, &archive, "1.0.0", 10).expect("write valid archive");
        let mut bytes = std::fs::read(&archive).expect("read archive");
        bytes.extend_from_slice(b"trailing bytes");
        std::fs::write(&archive, bytes).expect("append data");
        let error = read_backup(&archive).expect_err("reject trailing bytes");
        assert!(matches!(error, CoreError::Validation(code) if code == "backup_trailing_data"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn replacing_existing_backup_keeps_the_published_file_valid() {
        let dir = temp_dir("replace");
        let store = Store::open_in_memory().expect("store");
        let archive = dir.join("repeat.socdofbak");
        create_backup(&store, &archive, "1.0.0", 10).expect("first");
        create_backup(&store, &archive, "1.0.1", 11).expect("replace");
        let parsed = read_backup(&archive).expect("valid published file");
        assert_eq!(parsed.metadata.app_version, "1.0.1");
        assert_eq!(parsed.metadata.created_at, 11);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn backup_audit_reports_valid_and_corrupt_archives_without_deleting_them() {
        let dir = temp_dir("audit");
        let store = Store::open_in_memory().expect("store");
        create_backup(&store, &dir.join("healthy.socdofbak"), "1.0.0", 10).expect("backup");
        std::fs::write(dir.join("damaged.socdofbak"), b"broken").expect("corrupt archive");
        std::fs::write(dir.join("not-a-backup.txt"), b"ignore").expect("unrelated file");

        let report = audit_backups(&dir).expect("audit");
        assert_eq!(report.inspected, 2);
        assert_eq!(report.valid, 1);
        assert_eq!(report.invalid, 1);
        assert!(report.total_bytes > 0);
        assert!(dir.join("damaged.socdofbak").exists());
        assert_eq!(report.entries.iter().find(|entry| entry.file_name == "damaged.socdofbak").unwrap().issue_code.as_deref(), Some("backup_truncated"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn crc32_matches_the_reference_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn roundtrips_a_database_through_an_archive() {
        let dir = temp_dir("roundtrip");
        let database = dir.join("socdof.db");
        let archive = dir.join("backup.socdofbak");

        {
            let store = Store::open(&database).expect("store");
            let mut contact = Contact::new(ContactKind::Company, now_millis());
            contact.company_name = Some("Strudelcode".to_string());
            contact.city = Some("Bozen".to_string());
            store.insert_contact(&contact).expect("contact inserted");
        }

        let info = {
            let store = Store::open(&database).expect("store");
            create_backup(&store, &archive, "0.1.0", 1_700_000_000_000).expect("backup created")
        };
        assert_eq!(info.metadata.schema_version, crate::store::SCHEMA_VERSION);
        assert_eq!(info.metadata.app_version, "0.1.0");
        assert!(info.archive_bytes > info.database_bytes);
        let listed = list_backups(&dir).expect("listed");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].path, archive);
        assert_eq!(listed[0].metadata, info.metadata);

        // Destroy the live database to prove the restore really brings the data back.
        std::fs::write(&database, b"this is not a database").expect("database destroyed");

        let metadata = restore_backup(&archive, &database).expect("restored");
        assert_eq!(metadata.created_at, 1_700_000_000_000);

        let store = Store::open(&database).expect("store reopened");
        let contacts = store.list_contacts().expect("list");
        assert_eq!(contacts.len(), 1);
        assert_eq!(contacts[0].company_name.as_deref(), Some("Strudelcode"));
        assert_eq!(contacts[0].city.as_deref(), Some("Bozen"));

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn refuses_crc_valid_non_sqlite_backup_without_destroying_live_database() {
        let dir = temp_dir("invalid-sqlite");
        let database = dir.join("live.db");
        std::fs::write(&database, b"preserve existing live data").expect("live database");
        let archive = dir.join("bad.socdofbak");
        let metadata = BackupMetadata {
            format_version: FORMAT_VERSION,
            created_at: 5,
            schema_version: 1,
            app_version: "test".into(),
        };
        let meta = serde_json::to_vec(&metadata).expect("metadata");
        let payload = b"not a sqlite database";
        let mut bytes = Vec::new();
        bytes.extend_from_slice(MAGIC);
        bytes.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
        bytes.extend_from_slice(&(meta.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&meta);
        bytes.extend_from_slice(&(payload.len() as u64).to_le_bytes());
        bytes.extend_from_slice(&crc32(payload).to_le_bytes());
        bytes.extend_from_slice(payload);
        std::fs::write(&archive, bytes).expect("archive");
        let error = restore_backup(&archive, &database).expect_err("invalid sqlite");
        assert!(matches!(error, CoreError::Validation(code) if code == "backup_database_integrity_failed"));
        assert_eq!(std::fs::read(&database).expect("still live"), b"preserve existing live data");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn removes_stale_wal_and_shm_sidecars() {
        let dir = temp_dir("wal");
        let database = dir.join("socdof.db");
        let archive = dir.join("backup.socdofbak");

        {
            let store = Store::open(&database).expect("store");
            let mut contact = Contact::new(ContactKind::Company, now_millis());
            contact.company_name = Some("Wal Reste".to_string());
            store.insert_contact(&contact).expect("contact inserted");
            create_backup(&store, &archive, "0.1.0", now_millis()).expect("backup created");
        }

        // Leftovers of a writer that was killed while the database was in WAL mode.
        std::fs::write(dir.join("socdof.db-wal"), b"stale wal").expect("wal leftover");
        std::fs::write(dir.join("socdof.db-shm"), b"stale shm").expect("shm leftover");

        restore_backup(&archive, &database).expect("restored");

        assert!(!dir.join("socdof.db-wal").exists());
        assert!(!dir.join("socdof.db-shm").exists());

        let store = Store::open(&database).expect("store reopened");
        assert_eq!(store.contact_count().expect("contacts"), 1);
        assert_eq!(
            store.schema_version().expect("version"),
            crate::store::SCHEMA_VERSION
        );

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn rejects_damaged_archives() {
        let dir = temp_dir("damaged");
        let database = dir.join("socdof.db");
        let archive = dir.join("backup.socdofbak");

        {
            let store = Store::open(&database).expect("store");
            create_backup(&store, &archive, "0.1.0", now_millis()).expect("backup created");
        }

        let original = std::fs::read(&archive).expect("archive read");

        let mut damaged = original.clone();
        let last = damaged.len() - 1;
        damaged[last] ^= 0xFF;
        std::fs::write(&archive, &damaged).expect("damaged archive written");

        let error = restore_backup(&archive, &database).expect_err("must be rejected");
        assert!(matches!(error, CoreError::Validation(code) if code == "backup_corrupt"));

        // The database must be untouched when the archive is rejected.
        let store = Store::open(&database).expect("store still usable");
        assert_eq!(
            store.schema_version().expect("version"),
            crate::store::SCHEMA_VERSION
        );

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn rejects_foreign_and_truncated_files() {
        let dir = temp_dir("foreign");
        let archive = dir.join("foreign.bin");
        let database = dir.join("socdof.db");

        std::fs::write(&archive, vec![0u8; 128]).expect("foreign file");
        let error = restore_backup(&archive, &database).expect_err("must be rejected");
        assert!(matches!(error, CoreError::Validation(code) if code == "backup_invalid_format"));

        std::fs::write(&archive, b"SOCDOFBK\x01\x00").expect("truncated file");
        let error = restore_backup(&archive, &database).expect_err("must be rejected");
        assert!(matches!(error, CoreError::Validation(code) if code == "backup_truncated"));

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn reads_the_legacy_header_from_the_document() {
        let document = br#"{
            "app": "SOCDOF_Enterprise_Local_ERP",
            "version": 2,
            "exported_at": "2026-11-07T12:00:00.000Z",
            "backup_owner": "Yuri",
            "data_summary": { "contacts_count": 99 },
            "contacts": [{}],
            "products": [],
            "invoices": [{}, {}],
            "purchase_orders": [{}]
        }"#;

        let metadata = legacy_metadata(document).expect("header");
        assert_eq!(metadata.document_version, 2);
        assert_eq!(metadata.owner, "Yuri");
        assert_eq!(metadata.created_at, 1_794_052_800_000);
        // Counts follow the arrays, not the (deliberately wrong) summary.
        assert_eq!(metadata.contacts, 1);
        assert_eq!(metadata.products, 0);
        assert_eq!(metadata.invoices, 2);
        assert_eq!(metadata.purchases, 1);
        assert_eq!(
            inspect_bytes(document).expect("kind"),
            ArchiveKind::LegacyJson
        );
        assert!(is_legacy_path(Path::new("socdof-2026-11-07.socdof.json")));
        assert!(!is_legacy_path(Path::new("socdof-2026-11-07.socdofbak")));
    }
}
