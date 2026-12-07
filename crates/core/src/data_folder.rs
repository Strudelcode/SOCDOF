//! Moving the application data to another folder (portable mode, external drive, network share).
//!
//! The database of a running host cannot simply be moved: the file is open and, on Windows, locked.
//! A move therefore copies every file of the data folder into the target, verifies the sizes, and
//! then writes a small pointer file next to the *default* data folder. The next start resolves that
//! pointer and opens the database in the new folder. The old folder keeps its files, so a failed or
//! interrupted move can never lose data: at worst both folders hold a copy.
//!
//! A pointer that no longer resolves (folder deleted, drive unplugged) is ignored by
//! [`crate::data_paths`], which then falls back to the default folder.
//!
//! Nothing here deletes user data. [`clear_location`] only removes the pointer, so the application
//! returns to the default folder on the next start and leaves both copies on disk.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Name of the pointer file inside the default data folder.
pub const LOCATION_FILE_NAME: &str = "location.json";
/// Prefix of a temporary copy that is renamed into place once it is complete.
const PARTIAL_PREFIX: &str = ".socdof-part-";
/// File the writability probe writes and removes again.
const PROBE_FILE_NAME: &str = ".socdof-write-probe";
/// Longest folder path accepted by the interface; keeps accidental paste garbage out.
pub const MAX_PATH_LEN: usize = 400;

/// Why a target folder cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderProblem {
    /// The path is empty.
    Empty,
    /// The path is not absolute (`C:\…`, `/…`).
    Relative,
    /// The path is not a usable folder path (control characters, too long, `..`).
    Malformed,
    /// The path is the folder the application already uses.
    Same,
    /// The folder cannot be created or written to.
    NotWritable,
    /// The path points to a file instead of a folder.
    NotAFolder,
    /// Copying the data failed; everything copied so far was removed again.
    CopyFailed,
}

impl FolderProblem {
    /// Catalogue key of the message shown in the interface.
    pub fn message_key(self) -> &'static str {
        match self {
            Self::Empty => "settings_folder_error_empty",
            Self::Relative => "settings_folder_error_relative",
            Self::Malformed => "settings_folder_error_malformed",
            Self::Same => "settings_folder_error_same",
            Self::NotWritable => "settings_folder_error_not_writable",
            Self::NotAFolder => "settings_folder_error_not_a_folder",
            Self::CopyFailed => "settings_folder_error_copy",
        }
    }
}

/// Result of a successful move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveReport {
    /// Folder the data was copied to.
    pub target: PathBuf,
    /// Number of copied files.
    pub files: usize,
    /// Number of copied bytes.
    pub bytes: u64,
    /// Whether the previous folder still holds its files (always true; kept as a backup).
    pub source_kept: bool,
}

/// Pointer file content: the folder the application should use.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Location {
    data_dir: String,
}

/// Path of the pointer file inside `default_dir`.
pub fn location_file(default_dir: &Path) -> PathBuf {
    default_dir.join(LOCATION_FILE_NAME)
}

/// Folder the pointer file names, if it exists and is readable.
pub fn read_location(default_dir: &Path) -> Option<PathBuf> {
    let raw = fs::read_to_string(location_file(default_dir)).ok()?;
    let location: Location = serde_json::from_str(&raw).ok()?;
    let path = PathBuf::from(location.data_dir.trim());
    if path.as_os_str().is_empty() {
        return None;
    }
    Some(path)
}

/// Writes the pointer file, creating `default_dir` when needed.
pub fn write_location(default_dir: &Path, target: &Path) -> io::Result<()> {
    fs::create_dir_all(default_dir)?;
    let location = Location {
        data_dir: target.to_string_lossy().to_string(),
    };
    let json = serde_json::to_string_pretty(&location)?;
    let mut temporary = location_file(default_dir);
    temporary.set_extension("json.part");
    fs::write(&temporary, json.as_bytes())?;
    // Renamed so a power loss cannot leave a half-written pointer behind.
    match fs::rename(&temporary, location_file(default_dir)) {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = fs::remove_file(&temporary);
            Err(error)
        }
    }
}

/// Removes the pointer, so the next start uses the default folder again.
pub fn clear_location(default_dir: &Path) -> io::Result<()> {
    match fs::remove_file(location_file(default_dir)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// Validates the shape of a requested folder without touching the file system.
///
/// Hosts that cannot write files (the browser keeps its data in IndexedDB) still share these rules,
/// so the messages of both editions agree on an empty, relative, escaping or unchanged path.
pub fn validate_path_text(current_dir: &Path, requested: &str) -> Result<PathBuf, FolderProblem> {
    let raw = requested.trim();
    if raw.is_empty() {
        return Err(FolderProblem::Empty);
    }
    if raw.len() > MAX_PATH_LEN || raw.chars().any(char::is_control) {
        return Err(FolderProblem::Malformed);
    }
    if raw.split(['/', '\\']).any(|part| part == "..") {
        return Err(FolderProblem::Malformed);
    }
    if !looks_absolute(raw) {
        return Err(FolderProblem::Relative);
    }
    let target = PathBuf::from(raw);
    if same_folder(current_dir, &target) {
        return Err(FolderProblem::Same);
    }
    Ok(target)
}

/// Checks a requested folder and returns it normalised.
///
/// The check really writes: the folder is created when it is missing and a probe file is written
/// and removed again, so a read-only folder, a full drive or a path without permission fails here
/// instead of halfway through the copy.
pub fn check_target(current_dir: &Path, target: &Path) -> Result<PathBuf, FolderProblem> {
    let target = validate_path_text(current_dir, &target.to_string_lossy())?;
    if target.exists() && !target.is_dir() {
        return Err(FolderProblem::NotAFolder);
    }
    if fs::create_dir_all(&target).is_err() {
        return Err(FolderProblem::NotWritable);
    }
    let probe = target.join(PROBE_FILE_NAME);
    if fs::write(&probe, b"socdof").is_err() {
        return Err(FolderProblem::NotWritable);
    }
    if fs::remove_file(&probe).is_err() {
        return Err(FolderProblem::NotWritable);
    }
    Ok(target)
}

/// Copies the data folder into `target` and points the next start at it.
///
/// Every file is copied as a temporary `.socdof-part-*` file and renamed once it is complete, so a
/// reader of the target folder never sees a truncated database. If anything fails, the files this
/// call created are removed again and the pointer stays untouched; the source keeps all of its
/// files in every case.
pub fn migrate(
    current_dir: &Path,
    target: &Path,
    location_dir: &Path,
) -> Result<MoveReport, FolderProblem> {
    let target = check_target(current_dir, target)?;
    let mut copied: Vec<PathBuf> = Vec::new();
    let mut files = 0usize;
    let mut bytes = 0u64;

    let result = copy_tree(current_dir, &target, &mut copied, &mut files, &mut bytes);
    if result.is_err() {
        rollback(&copied);
        return Err(FolderProblem::CopyFailed);
    }

    if write_location(location_dir, &target).is_err() {
        rollback(&copied);
        return Err(FolderProblem::NotWritable);
    }

    Ok(MoveReport {
        target,
        files,
        bytes,
        source_kept: true,
    })
}

/// Copies `source` into `target` recursively, recording every file it created.
fn copy_tree(
    source: &Path,
    target: &Path,
    copied: &mut Vec<PathBuf>,
    files: &mut usize,
    bytes: &mut u64,
) -> io::Result<()> {
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let name = entry.file_name();
        let name_text = name.to_string_lossy();
        if name_text == LOCATION_FILE_NAME || name_text.starts_with(PARTIAL_PREFIX) {
            continue;
        }
        // A running host holds the instance lock; copying it would lock the new folder.
        if name_text == crate::lock::LOCK_FILE_NAME {
            continue;
        }
        let from = entry.path();
        let to = target.join(&name);
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            fs::create_dir_all(&to)?;
            copy_tree(&from, &to, copied, files, bytes)?;
            continue;
        }
        if !file_type.is_file() {
            continue;
        }
        let mut partial = to.clone();
        partial.set_file_name(format!("{PARTIAL_PREFIX}{name_text}"));
        if let Err(error) = fs::copy(&from, &partial) {
            let _ = fs::remove_file(&partial);
            return Err(error);
        }
        copied.push(partial.clone());
        let source_len = fs::metadata(&from)?.len();
        let copied_len = fs::metadata(&partial)?.len();
        if source_len != copied_len {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the copied file differs in size",
            ));
        }
        fs::rename(&partial, &to)?;
        copied.push(to);
        *files += 1;
        *bytes += copied_len;
    }
    Ok(())
}

/// Removes every file this call created, newest first.
fn rollback(copied: &[PathBuf]) {
    for path in copied.iter().rev() {
        let _ = fs::remove_file(path);
    }
}

/// Whether a path is absolute on the host that typed it.
///
/// Checked as text on purpose: the browser build runs `std::path` of the wasm target, which does
/// not treat `/Portable/SOCDOF` as absolute, while the browser host uses exactly that form.
fn looks_absolute(raw: &str) -> bool {
    if raw.starts_with('/') {
        return true;
    }
    let bytes = raw.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
}

/// Whether both paths name the same folder (by text or, when possible, resolved).
fn same_folder(current: &Path, target: &Path) -> bool {
    if current == target {
        return true;
    }
    match (fs::canonicalize(current), fs::canonicalize(target)) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(label: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!(
            "socdof-folder-{label}-{}-{}",
            std::process::id(),
            crate::now_millis()
        ));
        fs::create_dir_all(&base).expect("scratch");
        base
    }

    fn seed(folder: &Path) {
        fs::create_dir_all(folder).expect("folder");
        fs::write(folder.join("SOCDOF.db"), b"database-bytes").expect("db");
        fs::create_dir_all(folder.join("backups")).expect("backups");
        fs::write(folder.join("backups/one.zip"), b"archive").expect("archive");
    }

    #[test]
    fn an_empty_relative_or_escaping_path_is_rejected_before_touching_anything() {
        let root = scratch("reject");
        let current = root.join("current");
        fs::create_dir_all(&current).expect("current");
        assert_eq!(
            check_target(&current, Path::new("   ")),
            Err(FolderProblem::Empty)
        );
        assert_eq!(
            check_target(&current, Path::new("relative/folder")),
            Err(FolderProblem::Relative)
        );
        let mut escaping = root.to_string_lossy().to_string();
        escaping.push_str("/../elsewhere");
        assert_eq!(
            check_target(&current, Path::new(&escaping)),
            Err(FolderProblem::Malformed)
        );
        assert!(!root.join("elsewhere").exists());
    }

    #[test]
    fn browser_style_absolute_paths_are_accepted_and_relative_ones_rejected() {
        let current = Path::new("/SOCDOF");
        assert_eq!(
            validate_path_text(current, "/Portable/SOCDOF"),
            Ok(PathBuf::from("/Portable/SOCDOF"))
        );
        assert_eq!(
            validate_path_text(current, "D:\\SOCDOF-Daten"),
            Ok(PathBuf::from("D:\\SOCDOF-Daten"))
        );
        assert_eq!(
            validate_path_text(current, "relativ/pfad"),
            Err(FolderProblem::Relative)
        );
        assert_eq!(
            validate_path_text(current, "/SOCDOF"),
            Err(FolderProblem::Same)
        );
    }

    #[test]
    fn a_file_is_not_a_folder() {
        let root = scratch("file");
        let current = root.join("current");
        fs::create_dir_all(&current).expect("current");
        let file = root.join("not-a-folder.txt");
        fs::write(&file, b"x").expect("file");
        assert_eq!(
            check_target(&current, &file),
            Err(FolderProblem::NotAFolder)
        );
    }

    #[test]
    fn the_active_folder_counts_as_same() {
        let root = scratch("same");
        let current = root.join("current");
        fs::create_dir_all(&current).expect("current");
        assert_eq!(check_target(&current, &current), Err(FolderProblem::Same));
    }

    #[test]
    fn a_writable_folder_is_created_and_probed() {
        let root = scratch("create");
        let current = root.join("current");
        fs::create_dir_all(&current).expect("current");
        let target = root.join("portable/nested");
        assert_eq!(check_target(&current, &target), Ok(target.clone()));
        assert!(target.is_dir());
        assert!(!target.join(PROBE_FILE_NAME).exists());
    }

    #[test]
    fn migrate_copies_the_database_and_points_the_next_start_at_it() {
        let root = scratch("migrate");
        let current = root.join("current");
        let target = root.join("portable");
        seed(&current);
        fs::write(current.join(LOCATION_FILE_NAME), b"{}").expect("pointer");
        fs::write(current.join(format!("{PARTIAL_PREFIX}leftover")), b"x").expect("partial");

        let report = migrate(&current, &target, &root).expect("move");
        assert_eq!(report.files, 2);
        assert_eq!(
            report.bytes,
            (b"database-bytes".len() + b"archive".len()) as u64
        );
        assert!(report.source_kept);
        assert_eq!(
            fs::read(target.join("SOCDOF.db")).expect("copied db"),
            b"database-bytes"
        );
        assert_eq!(
            fs::read(target.join("backups/one.zip")).expect("nested archive"),
            b"archive"
        );
        assert!(!target.join(LOCATION_FILE_NAME).exists());
        assert!(!target
            .read_dir()
            .expect("target")
            .flatten()
            .any(|entry| entry
                .file_name()
                .to_string_lossy()
                .starts_with(PARTIAL_PREFIX)));
        assert_eq!(read_location(&root), Some(target.clone()));
        // The source keeps its files, so a lost folder can never lose data.
        assert!(current.join("SOCDOF.db").exists());
    }

    #[test]
    fn clear_location_returns_to_the_default_folder() {
        let root = scratch("clear");
        let current = root.join("current");
        let target = root.join("portable");
        seed(&current);
        migrate(&current, &target, &root).expect("move");
        assert!(read_location(&root).is_some());
        clear_location(&root).expect("clear");
        assert_eq!(read_location(&root), None);
    }

    #[test]
    fn a_failed_copy_removes_what_it_created_and_keeps_the_pointer() {
        let root = scratch("rollback");
        let current = root.join("current");
        let target = root.join("portable");
        seed(&current);
        fs::create_dir_all(&target).expect("target");
        // A folder with the name of the database blocks that one rename.
        fs::create_dir_all(target.join("SOCDOF.db")).expect("blocker");

        let error = migrate(&current, &target, &root).expect_err("copy fails");
        assert_eq!(error, FolderProblem::CopyFailed);
        assert_eq!(read_location(&root), None);
        assert!(!target.join(format!("{PARTIAL_PREFIX}SOCDOF.db")).exists());
        assert!(current.join("SOCDOF.db").exists());
    }

    #[test]
    fn a_missing_pointer_is_not_an_error() {
        let root = scratch("missing");
        assert_eq!(read_location(&root), None);
        clear_location(&root).expect("clear");
    }
}
