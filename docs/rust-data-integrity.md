# Rust data integrity and recovery

This workblock adds independent integrity checks around the native SQLite database and backup containers. The checks are deliberately read-only; an audit never repairs, deletes or rewrites user files.

## Database health

The core API is socdof_core::database_health::check_database(path, checked_at).

- Opens an existing file with SQLite read-only flags; a missing file is never created as a side effect.
- Runs PRAGMA quick_check and captures every result row.
- Reports schema version and file size when available.
- Distinguishes healthy, missing and corrupt.
- Returns stable issue codes, not the full path or raw SQLite error text.
- Reports presence of SQLite WAL/SHM sidecars as non-fatal observations.

The desktop state exposes this through the Tauri database_health command. The returned database_name is only the basename, so a report can be shown or copied without disclosing the user's home directory.

## Backup archive audit

The core API socdof_core::backup::audit_backups(folder) inspects every .socdofbak file:

- Validates archive magic, supported format, metadata, declared payload length and CRC.
- Counts valid and invalid archives and sums their file sizes.
- Returns basename-only entries and a stable validation code.
- Ignores unrelated file extensions.
- Never deletes damaged files or changes the folder.

The Rust Settings → Backup tab includes an Audit backups action. It presents inspected/valid/damaged counts and lists invalid filenames with their validation code. The same report is available to the Tauri layer through backup_audit.

## Backup creation and restore hardening

- A backup is parsed and verified in memory before it is published.
- The complete archive is written to a unique sibling temporary file, flushed, and then renamed into place.
- Replacing an existing archive first preserves it under a rollback name; a failed publish attempts to restore the prior file.
- The SQLite snapshot is cleaned up even when reading its bytes fails.
- Payload lengths are converted with a checked integer conversion.
- Trailing bytes after the declared archive payload are rejected.
- Restore stages the database and runs SQLite PRAGMA quick_check before moving the live database.
- A previous live database is kept until the validated staged database is installed; failed installation attempts roll back.
- WAL/SHM sidecars are removed only after successful replacement.

## Release version comparison

The Rust update comparator now follows SemVer precedence for prerelease identifiers:

- numeric identifiers compare numerically without integer overflow;
- numeric identifiers sort below text identifiers;
- prerelease identifier lists compare left-to-right, then by list length;
- a final release sorts above its prerelease;
- build metadata does not affect precedence;
- leading v and shortened numeric core versions remain accepted for existing release feeds.

Regression cases cover alpha/beta/rc ordering, numeric suffixes, build metadata and very large numeric identifiers.

## Verification boundary

Unit tests were added for healthy/missing/corrupt databases, backup audit, trailing archive data, safe replacement, invalid SQLite payload restore, and SemVer ordering. This session did not execute Cargo locally. GitHub Actions must be green before merging; these changes are not described as runtime-tested until that happens.


## Settings surface

The native Settings → Backup storage panel also offers a database health check. It uses the store's backing path, runs the read-only core checker and displays a translated status plus SQLite's result/issue code. It does not repair or migrate the database; migration remains the normal Store startup responsibility.
