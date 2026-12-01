# Native Autostart — lifecycle and acceptance contract

This document describes the native user-level startup registration introduced in the Rust application. It is an opt-in preference, not an installer default.

## Data flow

1. The setting is stored in the SOCDOF SQLite settings table as `native_autostart_enabled_v1`.
2. Missing, malformed or non-boolean values resolve to `false`. A clean install therefore never opts the user in silently.
3. `DesktopState::set_autostart_enabled` reads the previous state, applies the requested OS registration, and only then writes the setting.
4. If the SQLite write fails after the OS change, the service best-effort restores the previous OS state and returns the original persistence error.
5. The Tauri bridge exposes `autostart_enabled` and `set_autostart_enabled`; the bridge does not construct registry commands or startup files itself.
6. On launch, the desktop reconciles the stored preference with the OS registration. A reconciliation failure is logged and does not make the database or main window unavailable.

## Platform targets

| Platform | Scope | Registration |
|---|---|---|
| Windows | Current user only | `HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run`, written through `reg.exe` argument APIs |
| Linux | Current user only | XDG `~/.config/autostart/*.desktop` (or absolute `XDG_CONFIG_HOME`) |
| macOS | Current user only | `~/Library/LaunchAgents/*.plist` |

No elevated permission, system-wide daemon or service is installed. Executable path and arguments are kept as separate values until the platform renderer; no shell is invoked. Linux field codes and plist XML are escaped, and file-based registrations use a temporary sibling followed by rename.

## Failure behavior

- Invalid app identity, relative executable path and NUL/control-line inputs are rejected before registration.
- File deletion is idempotent when the entry is already absent.
- Windows Run-value deletion treats the documented missing-value exit code as an already-disabled state; other command failures remain errors.
- The application reports a failed reconciliation to stderr but still completes normal startup.
- Registration never creates, deletes or modifies business records.

## UI and release boundary

The backend preference and Tauri command contract are present. The visible control in the active Settings webview, installer checkbox/policy and live platform smoke tests are still open. Do not mark the feature 1:1 or claim platform CI success until those items are completed and the repository's required gates pass.

## Acceptance checklist

- [ ] Fresh database reads startup as disabled.
- [ ] Enable writes the current-user entry and persists `true`.
- [ ] Disable removes only the SOCDOF entry and persists `false`.
- [ ] Repeating enable/disable does not create duplicates or fail on an absent file/value.
- [ ] A failed OS write leaves the stored preference unchanged.
- [ ] A failed SQLite write triggers best-effort rollback of the OS entry.
- [ ] Windows, Linux and macOS launch the installed executable with the expected argument vector.
- [ ] The Settings control is translated and keyboard-accessible in de/en/fr/es.
- [ ] Installer behavior is explicit and matches the user's selected option.
- [ ] Windows/Linux/macOS CI and live smoke tests pass.
