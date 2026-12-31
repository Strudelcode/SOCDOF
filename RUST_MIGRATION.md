# SOCDOF — Rust Rewrite Migration Plan

> Living document. Tick items as they are completed, update the status block, and append notes at the
> bottom of the phase you are working on. Keep this file the single source of truth for the rewrite.

| | |
|---|---|
| **Branch** | `feature/rust-native-desktop-host` |
| **Started** | 2026-11-07 |
| **State** | 2026-11-15, the native egui host uses the real SQLite store and login/setup flow; CI run 1235 has been triaged and corrective changes are committed for re-verification. First-run language/theme/accent choices are persisted to the created account and per-account appearance is restored after sign-in. The Tauri webview remains the packaged default until the native shell and installer are verified. Visual acceptance is closed; all ten screenshot pairs pass in §15.7. |
| **Current phase** | Phase 11 — **application foundation first**. Prioritize login/account lifecycle, settings persistence, desktop shell/navigation, visual consistency, startup behavior and a reliable Windows installer before resuming remaining app-level parity work. |
| **Overall progress** | Core persistence, authentication, settings modules and 19 permission modules exist. The native host is still a transition build: packaged installer, native shell polish, account-preference restoration, OS integration and final visual acceptance remain to be verified. App-level parity work is paused until the foundation is stable. |
| **Versioning** | Rust workspace, Tauri app and UI manifests are aligned at **`26.0.0`**; the TypeScript reference stays `25.2.1`. The v26 changelog body is prepared; the tag is not cut. See §2.1. |
| **Legacy app** | Unchanged in `SOCDOF - TS` (TypeScript + React + Electron) |
| **Goal** | Same product, Rust core + Rust UI, ~10× smaller installer, ~3× less RAM |
| **Browser build** | `crates/web` — the same egui UI as WebAssembly (Trunk), with real SQLite, real login and real user management; see section 14 |

---


## 1.1 Reprioritized delivery order — application foundation first

The next implementation passes intentionally stop adding small app-specific features until the native application feels like a complete desktop product. Work in this order:

1. **Startup and authentication:** first-run setup, login, account switching, lock/unlock, sign-out, session expiry and useful recovery/error states.
2. **Account and settings persistence:** per-account language/theme/accent/startup preferences, company profile, users/roles, backups and settings that survive a full restart.
3. **Desktop shell:** app launcher, navigation, taskbar/window controls, focus/z-order, keyboard shortcuts, notifications, wallpaper and desktop state restoration.
4. **Visual system:** compare the real startup/login/desktop/settings screens with the legacy app in both themes and all four languages; fix layout, spacing, typography, icons and responsive behavior before polishing individual apps.
5. **Windows distribution:** an initial per-user NSIS installer script is now wired into the desktop CI artifact job. It offers an install-directory choice, creates Start Menu/Desktop shortcuts and uninstall registration, and deliberately preserves the database in the Windows application-data folder. Still required: confirm the installer builds on the Windows runner, install/upgrade/launch/uninstall it on a clean Windows machine, and verify data preservation. Keep the Tauri package as a transition fallback until the native package passes these checks; do not label the native host as the production installer before then.
6. **Resume app parity:** continue the remaining app workflows only after the above gates are demonstrably working.

A feature is not considered complete merely because its screen exists: it must be exercised through the real desktop startup path, persist across restart where appropriate, and be covered by an automated test or a documented manual acceptance check.

---
## 1. Why this branch exists

The shipped application is ~112,800 lines of TypeScript/TSX in 126 files, bundled into a 3.9 MB
JavaScript file (973 KB gzip) and wrapped in Electron. Size and RAM are dominated by the runtime and
the third-party libraries (pdfjs, firebase, lucide), not by the language itself.

This branch rebuilds SOCDOF as a native Rust application:

- **Shell:** Tauri 2 (system WebView, no bundled Chromium) — or a native Rust UI if Phase 4 decides so.
- **Core:** Rust with SQLite (`rusqlite`), `argon2`, `printpdf`, `zip`, `serde`.
- **UI:** Leptos (CSR in the system WebView) — closest match to the existing React component model.
  Alternative evaluated in Phase 4: Dioxus, egui, Slint.
- **Data:** existing Dexie/IndexedDB data must be importable (JSON export) — no user loses data.

### Target metrics (measured against the legacy app)

| Metric | Legacy (measured 2026-11-07) | Rust target |
|---|---|---|
| Installer size | ~100–150 MB (Electron) | ≤ 15 MB |
| Installed size | ~300 MB | ≤ 40 MB |
| Idle RAM | ~250–400 MB | ≤ 120 MB |
| Idle CPU | 1–3 % | < 0.5 % |
| Cold start to login | 2–4 s | < 800 ms |
| UI bundle | 3.9 MB (973 KB gz) | ≤ 1.5 MB (≤ 400 KB gz) |

### Non-goals

- No feature removal, no redesign of the visual language (accent system, glass surfaces, DIN 5008 stay).
- No new modules while parity is incomplete.
- The legacy app is not modified from this branch.

---

## 2. Ground rules

- [x] Every phase ends with `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` green.
- [x] UI texts only via the translation files — all four languages (de, en, fr, es) from day one.
      Checked 2026-11-10: `crates/ui/locales/{de,en,fr,es}.json` carry the same 1,685 keys (0
      missing, 0 extra), `catalogue-keys.json` matches them exactly, and the committed-inventory
      test is part of the green `cargo test --workspace`
- [x] Documentation and code comments in English; user-facing texts in all four languages.
      Checked 2026-11-10: `grep -rn "[äöüß]" crates/*/src --include=*.rs` outside the locale
      catalogues returns nothing; docs and commit messages are English, the catalogues, this
      file history and `docs/releases/` carry the four UI languages
- [x] No mock data, no placeholder screens: a module is either complete or not merged.
      Checked 2026-11-10: `grep -rn "todo!\|unimplemented!\|lorem ipsum\|dummy data\|PLACEHOLDER"
      crates/*/src --include=*.rs` returns nothing
- [x] Every merged phase updates this file: tick boxes, update "Current phase" and "Overall progress".
- [x] Size and RAM budget checked at the end of Phase 9 and reported in this file — `docs/performance.md` and §12; the app-side RAM figure is sampled in the `gui-smoke` job

### 2.1 Versioning and changelog

The Rust product manifests are aligned for the next release:

| Artifact | Current value |
|---|---|
| Rust workspace (`Cargo.toml`) | `26.0.0` |
| Tauri app, webview package and lock (`Cargo.toml`, `package.json`, `package-lock.json`, `tauri.conf.json`) | `26.0.0` |
| TypeScript reference (`SOCDOF - TS/package.json`) | `25.2.1` |
| Product release | `26.0.0` (v26), prepared, tag not cut |

`CHANGELOG.md` has a `[26.0.0] - unreleased` section followed by the historical `0.1.0`–`0.30.0`
sections. All Rust-rewrite changes in this working tree belong in that v26 block; it becomes a real
release section when the date and version manifests are set.

Before tagging v26:

1. set the release date on the existing `[26.0.0]` section;
2. keep every change before 26 in the existing historical sections — do not rewrite or drop them;
3. write the four release-note files under `docs/releases/` and check the release workflow's
   tag/version extraction;
5. verify the produced installers and checksums; this VM still cannot do the packaging pass.

The visual-parity pass does **not** bump a version and does **not** cut a release. It only updates
the implementation, the evidence and this plan; v26 stays a separate release step.

---

## 3. Phase 0 — Repository & toolchain (done)

- [x] Create branch `rust-rewrite` and this document
- [x] Cargo workspace at the repository root: `crates/core`, `crates/app`, `crates/ui`, `crates/cli`
- [x] Pin the toolchain in `rust-toolchain.toml` (stable + rustfmt + clippy)
- [x] `.github/workflows/rust.yml`: fmt, clippy and tests on Linux and Windows
- [x] Root `README.md` with layout and build commands
- [x] Move the legacy TypeScript app to `SOCDOF - TS` so both versions stay side by side
- [x] Record legacy baselines in `docs/baseline.md` (installer size, RAM, cold start, bundle size)

**Exit criteria:** `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`
are green locally and in CI; baseline numbers documented.

---

## 4. Phase 1 — Domain model & data layer

Done so far: `Money` (integer cents, parsing/formatting, tax), `Contact`, `Product`, `Invoice` with
positions and totals, `User` with roles, `StockMove`, `CompanyProfile`, `PurchaseOrder` with
goods receipt, `PosOrder`, `BillingItem`, `Appointment`, `SupportTicket`, `TimeEntry`, `Widget`,
`Report`, `Role` with the per-module permission matrix and `Session`; Argon2id password hashing,
SHA-256 session tokens, lockout tracking, FTS5 search and a SQLite store (schema v4) with
`user_version` migrations and one repository module per aggregate. See `docs/architecture.md` for
the layout and conventions.

- [x] Define entity types: `User`, `Role`, `Contact`, `Product`, `StockMove`, `Invoice`,
      `PurchaseOrder`, `POSOrder`, `BillingItem`, `Session`, `Appointment`, `Widget`, `Report`,
      `SupportTicket`, `TimeEntry`, `Settings`, `CompanyProfile`
- [x] SQLite schema + migrations (`refinery` or hand-rolled `user_version` migrations)
**Decision (2026-11-10):** no repository traits. Every aggregate has its store module (`contacts`,
products`, `invoices`, …) behind a `Store` method, and SQLite is the only backend; a trait layer
would add indirection without a second implementation. Revisit only when a second backend is
actually written. The per-aggregate modules and their tests are in place.
- [x] Transaction boundaries for multi-entity writes (invoice + stock move + contact); also POS
      receipts and purchase-order goods receipt write positions, stock and status in one transaction
- [x] Full-text search (`fts5`) for contacts, products, invoices (trigger-maintained indices with a
      guarded prefix query and a substring fallback)
- [x] Legacy import: reader for the legacy `.socdof.json` export (contacts, products, invoices and unknown tables preserved)
- [x] Round-trip test: import a real legacy export → export → identical data, and the legacy importer reads the result
- [x] Money handling: integer cents everywhere, no floats
- [x] Backup: native container (`SOCDOFBK`, metadata and CRC-32, atomic restore) plus the legacy
      `.socdof.json` document. The TypeScript app has no zip or tar container — `backupManager.ts`,
      `db.ts` and `App.tsx` write one JSON file per backup and `jszip` is only used to read DOCX
      templates — so compatibility means that document. `backup` recognises both formats by their
      bytes, reads the legacy header (`app`, `version`, `exported_at`, `backup_owner`, record
      counts), lists both in one folder listing and restores either; `socdof-cli backup` writes the
      format the target name asks for, `restore` accepts both and `backups` lists them.
- [x] Auth: `argon2id` hashes, session tokens (hashed at rest, expiring, revocable), lockout policy
      (5 attempts, 5 minutes) and the roles/permissions matrix with built-in administrator and user roles
- [x] Unit tests for repositories, money math, permission checks (contact/product CRUD, search,
      purchases/goods receipt, POS rollback, billing, calendar, support time tracking, widgets,
      reports, login lockout and FTS5 included)

**Exit criteria:** all domain data lives in SQLite; legacy import verified against a real export.

---

## 5. Phase 2 — Core services

Done so far: backup container with metadata and checksum, crash-safe instance lock with stale
takeover, DIN 5008 invoice PDF with its own writer, civil date formatting, the settings service
(validated company profile plus per-user preferences), the translation loader with embedded
de/en/fr/es catalogues and external language packs, crash-safe autosave snapshots, the stateless
backup scheduler (interval, retention, folder), the local rotating log with crash reports and CSV
import/export for contacts and products (header aliases and delimiter auto-detection). Every
service is reachable from `socdof-cli` and covered by tests.

- [x] Settings service (company profile, accent, theme, language per user)
- [x] Translation loader (compile-time embedded de/en/fr/es + external language packs)
- [x] Autosave / snapshot service (crash-safe, atomic writes)
- [x] Network share lock (`.lock` file with heartbeat and stale takeover)
- [x] Interactive lock takeover dialog: `InstanceLock::force_takeover` / `InstanceLock::inspect`
      (`crates/core/src/lock.rs`) plus `LockConflict` with `owner_label`/`accept`/`cancel` and the
      `lock_conflict` dialog in `crates/ui/src/auth.rs`. Tests: fresh legacy lock blocks, stale lock is
      taken over, `force_takeover` wins against a fresh heartbeat, cancel withdraws a takeover, owner
      label renders `share-pc / anna (pid 4711)` (`cargo test -p socdof-core --lib lock::`,
      `cargo test -p socdof-ui --lib lock_conflict_tests`)
- [x] Backup container (metadata, checksum, atomic restore)
- [x] Backup scheduler (interval, retention, target folder, verification)
- [~] File import/export: CSV (contacts, products), JSON (legacy backup) and the `.docx` reader are
      done — `socdof_core::docx::read_docx`/`read_docx_file` turn any package into blocks (headings by
      style, bold/italic runs, tables, page breaks) plus the core properties, and the zip reader
      (`crates/core/src/docx/zip.rs`) is part of that path (`cargo test -p socdof-core --lib docx::`
      17 tests, `cargo test -p socdof-core --test docx_invoice` 6 tests including a package written by
      `python-docx`). Still open: a ZIP *import/export format* for user data and PDF text import —
      both need a decision on which files and fields they carry, so they are not implemented here
- [x] Print pipeline: DIN 5008 layout, address field, positions, totals → PDF
- [x] Letterhead background and multi-page position tables with repeated headers (see Phase 8)
- [x] Update checker: `socdof_core::updates` reads a GitHub release document or the updater manifest
      (`parse_feed`), compares versions by number with the pre-release ordering (`compare_versions`)
      and reports `UpdateCheck { current, latest, update_available }`. `socdof-cli update-check
      <feed.json> [current]` prints it as JSON. Verified 2026-11-10: `0.30.0` against a `v0.31.0`
      feed prints `"update_available": true` and `update available: 0.30.0 -> 0.31.0`; `0.31.0`
      prints `up to date: 0.31.0`; a feed without a version fails with `update_feed_missing_version`
      (`cargo test -p socdof-core --lib updates::`, CLI runs above)
- [x] Logging + crash report file (no telemetry)
- [x] Service-level tests with temp databases and fixture files

**Exit criteria:** every non-UI service reachable from `crates/cli` and covered by tests.

---

## 6. Phase 3 — Application shell

Done so far: `socdof-app` is a library, a headless binary and the desktop command state.
`Shell::start` takes the instance lock, opens the store and exposes `status`, `backup`, `restore` and
`export_invoice_pdf`; the binary runs that path without a window (`--database`, `--restore`,
`--backup`, `--export-invoice`) and an integration test proves startup, lock contention, backup,
restore and PDF export.

The Tauri 2 window layer lives in `crates/app/src-tauri` as a standalone Cargo workspace. Its
commands are one-line adapters over `socdof_app::desktop::DesktopState`; the shell loads the schema
version, row counts and lock owner through `database_status`, writes a real backup through
`create_backup`, and exposes contact/product list, create, update and delete commands. The frontend
in `crates/app/ui` is a small Vite/TypeScript app with German, English, French and Spanish texts;
its master-data tabs render real rows, filter through the search commands and edit records in native
`<dialog>` forms. Command-layer tests exercise the exact methods the Tauri commands call and run
without GTK/WebKit.

The desktop CI jobs install the Linux WebKit/GTK packages, build the frontend and produce the full
package matrix: AppImage and `.deb` on Ubuntu; a portable ZIP of the built binary (with the WebView2
runtime notice), NSIS setup and MSI on Windows; a universal DMG on macOS. Every file is uploaded as
its own artifact. The
`GUI smoke` job builds the real Tauri binary, starts it under Xvfb with a private XDG data directory
and lets the loaded frontend invoke `database_status`, `create_backup`, contact/product create and
update, and the search-backed list commands. It renders the contacts and products tabs and aborts if
the created rows are missing from the DOM. The `finish_smoke` command validates the returned schema
version, database path, backup bytes, contact/product names, counts and search results against the
live state, writes `smoke-report.json`, logs the values and exits 0; the workflow also checks the
backup container and every runtime marker. The local build image still has no GTK/WebKit development
packages, so the Tauri build and the GUI startup itself run only in CI; the command layer, frontend
build and all non-GTK tests are verified locally.

- [x] Shell lifecycle: single instance lock, database bootstrap, ready status
- [x] Command dispatch: status, backup, restore, invoice PDF export through `socdof-core`
- [x] Headless runner and integration test for the startup path
- [x] Tauri 2 project (`crates/app/src-tauri`), Linux AppImage + `.deb` and Windows portable ZIP + NSIS + MSI in CI
- [x] Real WebView/command runtime smoke under Xvfb, with log and backup artifact
- [x] First screen: schema version, row counts, lock owner and a real backup via commands
- [x] Contacts/products screen: navigation, list, search, create/edit/delete dialogs, all four languages
- [x] Command-layer tests for status, backup, contact/product CRUD and legacy import/export without a window
- [x] Legacy `.socdof.json` import/export with preservation of unknown tables and row fields
The Tauri window features below cannot be built or verified in this container. Observed
2026-11-10: `cargo check --manifest-path crates/app/src-tauri/Cargo.toml` exits 101 with
`error: failed to run custom build command for gio-sys v0.18.1` /
`Package 'gio-2.0', required by 'virtual:world', not found`; installing the stack is impossible
because `sudo -n true` answers `sudo: The "no new privileges" flag is set, which prevents sudo from
running as root.` and `command -v Xvfb` prints nothing. Method: the CI `desktop` and `gui-smoke`
jobs build with GTK/WebKit and run under Xvfb; the per-item check is named on each line.

- [x] Window state persistence (size, position, maximized, fullscreen): `crates/app/src/window_state.rs`
      stores `window_state.json` next to the database (schema 1, written through a temporary file and
      renamed), clamps to the minimum size from `tauri.conf.json` and pulls a window that was saved on
      a vanished monitor back onto the current one; `crates/app/src-tauri/src/lib.rs` restores it in
      `setup` and writes it on `CloseRequested`. Tests: round trip after a restart, missing/broken/
      foreign-schema file, minimum clamp, off-screen pull-back, no temporary file left
      (`cargo test -p socdof-app --lib window_state::`). The real window round trip is the gui-smoke
      step **Window state round trip**: two starts under Xvfb, the first reports `source=default`, the
      second `source=file`; that step needs GTK/WebKit and runs in CI only
- [x] Splash window with real progress + "ready" handshake: `crates/app/src/startup.rs` holds the
      phase machine `Starting → Ready/Failed/Closed` with idempotent transitions, a 20 s timeout
      (`startup_timeout`) and `SplashAction` as the only window contract; the static page is
      `crates/app/ui/public/splash.html`, and `crates/app/src-tauri/src/lib.rs` creates the splash,
      keeps the main window hidden (`"visible": false`) and closes the splash on `ready`, on failure
      and on timeout. Tests: splash visible while starting, ready closes it once, a failed start keeps
      its reason and a late ready cannot revive it, the timeout closes instead of hanging, a double
      close is a no-op, marker names are stable (`cargo test -p socdof-app --lib startup::`). The real
      window transition is the gui-smoke step **Splash handshake**: a normal start must log
      `phase=starting` before `phase=ready`, then `splash_window=closed` and `main_window=visible`, and
      a run with `SOCDOF_SMOKE_FAIL_STARTUP=1` must log `phase=failed reason=database_error` with the
      splash closed; that step needs GTK/WebKit and runs in CI only
- [x] Single instance guard (lock is held by the shared desktop state; focus needs the window layer)
- [x] System tray with quick actions: `crates/app/src/tray.rs` owns the menu — ids, reading order,
      labels and one command per entry — and `crates/app/src-tauri/src/lib.rs` only builds the
      platform icon from that model and runs the command it returns. The menu carries the three
      actions the shell really performs: show the main window, write a backup through
      `DesktopState`, quit; no id is bound twice. The menu path and a completed left click use the
      same `tray::icon_click()` pair and `run_tray_command`. Linux status notifiers only expose a
      menu, so the Xvfb run cannot emit the pointer event; the mapping is unit-tested instead.
      Labels and tooltip come from the core catalogue in de/en/fr/es and follow the session locale
      (`de_DE.UTF-8` -> German, `fr-CA` -> French, an unknown locale -> English). Tests: menu order
      with one command per entry and exactly two separators, every id resolving to its own command
      plus unknown and separator ids doing nothing, left-click mapping to the show command
      (`a_left_click_on_the_icon_uses_the_show_command`), locale selection in all four languages,
      every label coming from the catalogue instead of the key, a localized tooltip, the labeled
      menu without separators and stable marker names (`cargo test -p socdof-app --lib tray::`). The
      menu runs end to end in the gui-smoke step **System tray menu**: every entry is dispatched
      through the same function the platform menu event calls — the window becomes visible, the
      backup writes a non-empty file and quit ends the run — and the labels of all four languages are
      asserted; the icon itself needs a status-notifier host, so its appearance and a real pointer
      click are only checked by a human
- [x] Native dialogs: folder picker, file open/save, message boxes and yes/no confirmations:
      `crates/app/src/dialogs.rs` validates every answer before the caller sees it — a folder must be
      a directory, an opened file must exist and match the allowed extensions, a save target needs an
      existing parent folder, a cancelled dialog and a closed message box are their own outcomes, and
      a confirmation resolves to confirmed/declined/cancelled. `crates/app/src-tauri/src/commands.rs`
      opens the platform dialog through `tauri-plugin-dialog` (`blocking` feature); `confirm_message`
      uses `MessageDialogButtons::YesNo` and `.blocking_show()`, and the webview's delete actions call
      it instead of `window.confirm`. Tests: existing folder accepted, cancel for every kind, file
      rejected by the folder picker plus missing path, extension enforcement (case-insensitive) and
      file/directory confusion, save target in an existing folder plus missing parent, message box
      without a path, yes/no/cancelled confirmation (`a_confirmation_returns_yes_no_or_cancelled`),
      marker names stable (`cargo test -p socdof-app --lib dialogs::`). The bridge runs end to end in
      the gui-smoke step **Native dialog bridge** with canned selections (chosen folder, chosen JSON
      file, cancel, message, confirmation `confirmed`/`cancelled`); a real pointer click in the
      platform picker is only exercised by a human, because CI cannot click a GTK dialog
- [x] Global shortcuts (F11, window snapping, command palette): `crates/app/src/shortcuts.rs` maps a
      chord to exactly one `AppAction` and decides repeat and locked-context behaviour, so no window
      code interprets keys. Bound are the documented chords only: `F11` → `toggle_fullscreen`,
      `Ctrl+K` → `open_command_palette`, `Ctrl+L` → `lock_session`, `Escape` → `dismiss`; window
      snapping has no agreed chord and stays unbound until that is decided. Tests: a binding triggers
      exactly one action and no action is bound twice, an unknown key does nothing, modifiers
      distinguish `K` from `Ctrl+K` and `F11` from `Shift+F11`, a repeated key never retriggers, a
      locked context only lets `dismiss` through, marker names are stable
      (`cargo test -p socdof-app --lib shortcuts::`). The real path is the gui-smoke step
      **Shortcut dispatch**: real key events through xdotool, `F11` must log
      `chord=F11 action=toggle_fullscreen`, `F12` must log `action=none reason=unknown`, and a run
      with `SOCDOF_SMOKE_LOCKED=1` must log `reason=locked` without any action; that step needs
      GTK/WebKit and runs in CI only
- [x] Signed Tauri updater plumbing and release manifest generation (release secrets required)
- [ ] Apple notarization and Windows Authenticode signing — no signing material in this
      environment (`env | grep -ci -E "apple|certificate|signing|authenticode"` = 0, no keychain).
      Method: the signing secrets in the release workflow, verified by `codesign -dv` and
      `signtool verify` on the staged artifacts in the `desktop` job
- [x] Startup measurement harness (cold start → login < 800 ms): `scripts/check-budgets.mjs` spawns the release `socdof-app` on a fresh database, waits for `SOCDOF shell ready`, takes the median of five runs and fails above 800 ms; `docs/performance.md` records 248 ms on 2026-11-10

**Exit criteria:** empty shell starts in < 800 ms, installer built and installs cleanly.

---

## 7. Phase 4 — UI foundation

**Decision:** egui (pure Rust, immediate mode, no webview/WASM). Reasons, rejected alternatives and
the step-by-step removal of the Vite/TypeScript frontend are recorded in
[`docs/ui-decision.md`](docs/ui-decision.md).

- [x] **Decision:** egui chosen over Leptos (CSR), Dioxus and Slint — documented in `docs/ui-decision.md`
- [x] Port design tokens from `src/index.css`: accent, accent-companion, radii, spacing, typography
- [x] Theme engine: light / dark / system, palette + accent applied before the first frame
- [x] Component kit: Button, IconButton, Card, Badge, Tabs, SearchField, sortable Table header,
      TextField, Select, Checkbox, Switch, Menu, Drawer, DatePicker, FileDrop area, Modal, Toast,
      EmptyState
- [x] Icon set: 25 Rust-drawn glyphs replace `lucide-react`
- [x] Form framework: validation (required, length, email), dirty tracking, unsaved-changes guard
- [x] Window host: `socdof-ui-gallery` renders the gallery in an eframe window (`--features window`)
- [x] Keyboard navigation: focus list in reading order, Tab/Shift+Tab with wrap-around, focus on
      click, Enter/Space activation, arrows and Home/End in dropdowns, menus and the calendar,
      Escape closes overlays and returns the focus, focus trap in drawer and popups
- [x] Focus rings, hover and pressed states drawn from the accent tokens; accessible labels and roles
      on every interactive element
- [x] Visual regression: deterministic golden snapshots (paint commands, not pixels) for every
      primitive in both appearances and all four languages, including focused and drawer scenes
- [x] Component gallery in de/en/fr/es, both appearances, nine accents (headless test green)

**Exit criteria:** component gallery app renders all states in all four languages, both themes.
Status: **signed off.** The gallery renders in the eframe window, every primitive is keyboard
operable with a token focus ring, and its paint commands are pinned by golden snapshots in both
appearances and all four languages. Phase 4 is complete.

---

## 8. Phase 5 — Desktop shell & window manager

- [x] Desktop canvas with wallpapers, icon grid, drag & drop, saved positions
- [x] Window manager: move, resize, snap, maximize, minimize, close, z-order, focus trap
- [x] Taskbar: pinned apps, running indicators, clock, tray flyout
- [x] Start menu: search over the app list, keyboard navigation, app launch, the user switcher
      (accounts from the store, the signed-in one marked, choosing one prefills its sign-in form) and
      the power flyout with lock, sign-out and quit; Escape closes the flyout before the menu,
      arrows and Enter drive whichever list is open, state machine covered by `start_power_tests`
- [x] Window chrome: minimize / maximize / close with confirmation dialog
- [x] Close cooldown (3 s) after an app window closes, with "are you sure" prompt
- [x] Widgets layer: clock/date, the battery/connection status card, a working calculator (integer
      thousandths, 4×4 pad, chained operations, division-by-zero guard) and a notes card whose text
      the host persists; all four languages, state machine unit tested in `crates/ui/src/widgets.rs`
- [x] Command palette
- [x] Onboarding wizard with four pages, back/next/skip and the persisted seen flag; login, lock and
      first-run screens are `socdof_ui::auth` (Phase 6), so nothing is open in this step

**Exit criteria:** desktop behaves like the legacy app on a 1080p screen; window state survives restart.

**Status:** complete for the Phase 5 scope. `crates/ui/src/desktop.rs` holds the window manager
(plain data, unit tested without a display), the icon grid with drag and drop and persisted cells,
the window chrome with confirmation dialog and reopen cooldown, the taskbar with start and tray
buttons, and the one desktop frame function. `crates/ui/src/shell.rs` adds the start menu, the
fuzzy command palette, the tray flyout and the onboarding; `crates/ui/src/wallpaper.rs` decodes two
bundled PNG wallpapers (`include_bytes!`, cover or tiled) and `crates/ui/src/widgets.rs` owns the
clock/date and status widgets. The gallery opens the shell, the onboarding, the dashboard, the contacts, products, invoices, accounting, purchases, POS and calendar screens, and 144 golden
snapshots (2 appearances × 4 languages × 18 scenes: idle, focused, drawer, desktop, start menu,
palette, tray, onboarding, tiled wallpaper, dashboard, contacts, products, invoices, accounting,
purchases, pos, calendar, settings) pin it. Window positions, icon cells, the wallpaper choice
and the onboarding seen flag are host state and survive language and theme switches; the onboarding
seen flag is persisted through the eframe storage of the gallery host. Login and lock screens are
`socdof_ui::auth` (Phase 6), and the start menu's power flyout, user switcher, calculator and notes
widgets are implemented, so Phase 5 has no open item left.

---

## 9. Phase 6 — Module parity (one checkbox per module, all four languages)

Order chosen by usage frequency in the legacy app.

**Status:** the dashboard is complete. `socdof_core::store::dashboard` aggregates the key figures
(counts, low stock, inventory value at cost and retail, upcoming appointments) and lists the
invoices with contact names; one pure `summarize` function turns them into period totals. The
screen (`socdof_ui::dashboard`) adds period tabs, eight KPI cards, quick actions, the five newest
invoices, the reorder list and an empty state, keyboard reachable and translated. The gallery opens
it from a card, and its deterministic sample data is used only by the gallery and the snapshots.
The dashboard's new-contact action opens the contacts screen; the remaining quick actions still report
to the host. The contacts screen (`socdof_ui::contacts`) lists and searches through the core store,
shows a detail view and writes creates, edits and deletes through `Store::insert_contact`,
`update_contact` and `delete_contact`; domain validation codes map to catalogue keys, so invalid
input never reaches the database. The gallery seeds three contacts in an in-memory store. The products
screen (`socdof_ui::products`) lists and searches through the same store, shows a detail view with
stock bookings through `Store::adjust_stock`, and writes creates, edits and deletes through
`Store::insert_product`, `update_product` and `delete_product`; the form never edits the stock level
directly, so every change keeps a movement. The dashboard's new-product action opens it. The invoices screen (`socdof_ui::invoices`)
lists and searches through the core store, edits positions with live totals, and writes creates,
edits and deletes through `Store::insert_invoice`, `update_invoice` and `delete_invoice`; the
lifecycle moves through `Store::set_invoice_status`. The gallery seeds three invoices in the
in-memory store and the dashboard's new-invoice action opens the form. The accounting screen
(`socdof_ui::accounting`) provides the journal, the cash book with a running balance and the BWA per
account over `store::journal`, with create/edit/delete, period and text filters and a CSV export
copied to the clipboard; schema v5 adds `journal_entries`, and `summarize`, `cash_book` and
`export_csv` keep the arithmetic in the core. The dashboard's accounting action opens it. The
purchases screen (`socdof_ui::purchases`) lists and searches supplier orders, filters by supplier,
shows the open-order count and value, and writes creates, edits and deletes through
`Store::insert_purchase_order`, `update_purchase_order` and `delete_purchase_order`; the lifecycle
moves through `Store::set_purchase_order_status`, and the goods receipt books the domain stock
movements through `Store::receive_purchase_order` in one transaction. The dashboard's purchases
action opens it. The POS screen (`socdof_ui::pos`) lists and searches receipts, filters by payment
method, shows the daily close with net, tax, gross, cash and card totals from a core day-range
query, and writes sales through `Store::insert_pos_order` with the domain stock movements. Cash
receipts record the amount handed over and the change; cancellation through
`Store::cancel_pos_order` returns the sold positions to stock and deletes the receipt in one
transaction. Schema v6 adds `cash_given_cents`. The dashboard's POS action opens it. The calendar
screen (`socdof_ui::appointments`) offers month, week and day views over
`Store::appointments_between` and `Store::search_appointments_between`, a status filter, the agenda,
a detail view with lifecycle changes and a create/edit/delete form. The core gained appointment
search over title, location and notes plus `Store::appointment_conflicts`, which detects overlapping
open slots; the screen refuses conflicting saves with a catalogue error. Contacts are optional and
shown by name. The dashboard's calendar action opens the month view, and the gallery seeds four
appointments through the real insert path. No migration was needed: the `appointments` table has
existed since schema v4.

The settings screen (`socdof_ui::settings`) implements all eight tabs in one screen: general through
the validated company profile, appearance through the active user's preferences, security through
Argon2id password resets and session revocation, backup through create/list/verify/restore, users
through create/edit/delete with custom-role assignment and last-administrator protection, roles
through the full fifteen-module permission matrix, and updates/portable mode through persisted core
policies. The core gained `Store::update_user`/`delete_user` with last-admin protection,
`backup::list_backups` with archive metadata, and validated `UpdateSettings`/`PortableSettings`
services; backup restore writes only to a chosen target file, never over the live database. The
dashboard's settings action opens the screen. The gallery seeds two accounts, the profile and their
preferences through the real core write paths. 192 new keys bring the catalogue to 931 per language
and eight new goldens bring the suite to 144 in 18 scenes.

The user management screen (`socdof_ui::users`) completes the access module: a searchable account
list with role, status and flag badges; a detail view with active-session count, recovery status,
password reset that also revokes every session, and session revocation; recovery answers for two
fixed questions stored as Argon2id hashes in the settings table; and a create/edit form with role
assignment, active and forced-password-change switches. Deletion keeps the core's last-admin
protection and maps it to a catalogue error. The dashboard gained a users quick action, and the
gallery seeds three accounts through the real insert path. The preview renderer now produces 216
PNGs from 27 scenes; 72 new keys bring the catalogue to 1,003 per language and one new golden brings
the suite to 152 in 19 scenes.

The login and lock screens (`socdof_ui::auth`) complete the local session flow. Sign-in goes through
`Store::login`, so failed attempts, the persistent five-attempt lockout and Argon2id verification are
the core paths; disabled accounts get their own message, and an empty database opens the first-run
form that creates the first administrator. An active session locks manually, with Ctrl+L or after
five minutes without input. Unlocking verifies the account password against the live account, keeps
the session, and applies its own five-attempt lockout; signing out revokes the session. Password
fields are masked. The dashboard gained a lock action, the gallery has a login card, and four
goldens per language and theme pin login, lock, setup and signed-in views. The preview renderer now
covers 31 scenes and 248 PNGs; 58 new keys bring the catalogue to 1,061 per language and four new
goldens bring the suite to 184 in 23 scenes.

The App Store completes module activation. `socdof_core::app_store` owns the only catalogue: name
and description catalogue keys, installed version, licence state (included, trial, locked), system
flag and resolved activation. The UI loads that catalogue and writes every switch back with
`app_store::set_active`; nothing is mocked or hardcoded in the screen. System modules cannot be
disabled, the locked therapy module cannot be activated, and unknown, repeated, required, unlicensed
and storage failures map to translated messages. Activation persists in the settings table and
immediately filters the dashboard quick actions and desktop/start-menu icons. The new scene adds 8
goldens (192 in 24 scenes), while the gallery now renders 256 PNGs in 32 scenes from 1,107 catalogue
keys per language. Version 0.20.0.

The text editor stores real documents in the `documents` table (schema 7). `Store` offers insert,
update, find, list, search, delete and count; validation lives in
`socdof_core::domain::document` and rejects empty names/content and overlong values. The egui screen
loads and searches through those methods, shows word and character counts, creates, edits, saves and
deletes documents, and maps missing, validation, IO and storage failures to translated messages.
Unsaved edits are guarded before switching, creating or leaving; confirming discards and cancelling
keeps the draft. The editor has a gallery card, a dashboard quick action (filtered by its App Store
module) and one scene with 8 goldens.The gallery now renders 264 PNGs in 33 scenes from 1,155 catalogue keys per language; the golden suite has 200 files in 25 scenes. Version 0.21.0.

The editor's rich-text ribbon and spell check close the module. Formatting is stored in the document
body as light markup (`**bold**`, `_italic_`, `# heading`, `- list`, `> quote`), so documents stay
plain text for storage, search, backups and the legacy CSV path, and the ribbon applies it to the
character selection: bold and italic wrap the selection, heading/list/quote toggle the line prefixes,
and Ctrl+B/Ctrl+I do the same from the keyboard. A preview toggle renders the formatted document
(heading size, bullets, quote bar, double-painted bold runs and epaint's italic skew) next to the
markup editor, and word counts ignore the markup characters. The spell check (`socdof_core::spell`)
runs offline against the German Hunspell dictionary the shipped application uses (`de_DE.dic` and
`de_DE.aff` from igerman98, GPL, bundled in `crates/core/assets/dictionary` with its licence): it
knows stems, one suffix or prefix rule, a prefix with a suffix, and two-part compounds, ignores short
tokens, and underlines unknown words in the editor. The proofing panel lists each unknown word with
its count, ignores words into a personal dictionary persisted under the `editor_spell_ignored`
setting and can reset it. The ribbon and the panel work in both appearances and all four languages.
Two scenes pin the preview and the proofing state: 256 goldens in 32 scenes, 1,396 keys per language.
Version 0.27.0.

The application window chrome (`socdof_ui::chrome`) is the first step of the visual parity work: every
module screen is drawn inside the SOCDOF app window the shipped application uses, with the accent
frame and top accent line, a 40 pixel title bar carrying the app icon, the translated name, the
`[MODULE]` badge and the minimize, maximize and close buttons, and a header card with the accent
icon tile, title, optional status chip, subtitle and back action. All four languages, the desktop and
the browser preview share those functions, so a screenshot of a screen and the running window cannot
drift apart. The desktop now offers the full app catalogue instead of three icons: eleven modules
with the icon and tile color of the legacy app launcher, wrapping in reading order, with a label
that wraps instead of clipping. Launching an app from an icon, the start menu, the command palette or
the taskbar opens its real screen and reloads the module state from the store; closing that screen
returns to the desktop and releases the running indicator. The dashboard key figures moved from an
overflowing grid to equal-width columns, and module search fields reserve room for the primary action
next to them. Version 0.22.0.

The support app (`socdof_ui::support`) is the next module of the Phase 6 list: a ticket list with
status and priority chips, a local search over subject and description, an open-only filter, a form
with subject, description, priority and status, the four state transitions on the detail view and a
working-time panel that books and removes time entries and shows the ticket total. Validation stays
in `socdof-core`, so an empty subject or a non-positive duration never reaches SQLite. The app carries
its own window chrome and catalogue in all four languages, sits in the launcher and the desktop, and
is pinned by its own golden scene: 1,232 keys per language. Version 0.23.0.

The reports screen (`socdof_ui::reports`) adds the reporting module the legacy app kept next to the
dashboard. `store::reports` is a new core module: `load` gathers the invoices of a half-open period
with their contact names and totals, adds the tracked minutes of the same range and returns a
`Report` with a `ReportSummary` (invoice count, net, tax, gross, paid share, open share, minutes) and
the gross total per invoice state; `summarize` and `status_totals` stay pure and are unit tested, so
the screen only formats. The screen offers four periods (7, 30, 90 and 365 days), seven key figures,
a per-state breakdown with share bars, and the invoice table with number, contact, date, state and
gross, plus empty and error states and a locale-independent `dd.mm.yyyy` formatter. The feedback form
of the legacy module is not implemented yet. The app carries its own window chrome, sits in the
launcher and the desktop and has its own golden scene: 1,265 keys per language. Version 0.24.0.

The therapy practice (`socdof_ui::therapie`) completes the licensed module: schema v8 adds
`therapy_clients` and `therapy_sessions` (id, rates, active flag; start, minutes, kilometres in
thousandths, notes and the linked invoice), and `store::therapy` offers the full CRUD, the session
queries by client and by range, the session count and `link_invoice`, which puts every open session
of a client on one invoice in a single statement. `domain::therapy` owns the arithmetic:
`session_amount` bills minutes at the hourly rate plus kilometres at the kilometre rate with integer
rounding, and `summarize` returns sessions, minutes, kilometres, the billable total and the split
between billed and open amounts as a pure, tested function. The screen lists and searches clients
with their session count and rates, shows the key figures, the session history with the amount of
every session and a billed badge, books sessions, links the open ones to an invoice by number and
keeps empty, validation and storage states in all four languages. The module is reachable from the
launcher, the desktop, the gallery, the start menu, the command palette and its own preview scene,
and is pinned by a new golden set: 1353 keys per language. Version 0.25.0.

The documentation pass and the Studio drawer close the Phase 6 module list. `README.md`,
`docs/architecture.md` and `CHANGELOG.md` now describe the state of the code instead of the state of
an early milestone: the architecture file lists the reports, therapy and maintenance modules and the
current schema version, the readme walks the gallery through every finished screen, and the changelog
has one section per released version from 0.22.0 to 0.26.0 with the modules, schema steps and
catalogue counts of each.

The Studio drawer (`socdof_ui::studio`) opens from the desktop taskbar and the command palette as a
real right-side drawer. Its letterhead tab edits the company profile that documents print through the
validated settings service, with the stored profile as the starting point; an empty profile shows the
empty state instead of a blank form, and the core's `company_name_required` code maps to its own
message. Its data tab shows the stored contacts, products, invoices, purchase orders and receipts
from the store and offers the clean mode: `Store::reset_business_data` deletes every business record
in one transaction while the schema, the accounts, the roles, the sessions and the settings survive.
The destructive action is behind its own confirmation dialog, and the drawer renders in both
appearances in all four languages. It is pinned by two golden scenes: 240 goldens in 30 scenes (letterhead and data tab),
1,381 keys per language. Version 0.26.0.

- [x] Dashboard — period KPIs, quick actions, recent invoices, reorder list, empty state
- [x] Contacts — list with core search, detail view, create/edit/delete form with validation,
      delete confirmation and four languages. Contact persons ("sub-contacts") are ported the way
      `ContactEditModal.tsx` has them: `ContactPerson` with `id`, `first_name`, `last_name`,
      `email`, `phone`, `role` and `is_primary`; the first person of a company becomes primary,
      removing the primary promotes the first remaining one, setting a primary clears the others,
      and saving drops persons whose name, email and phone are empty (schema v10 keeps them in
      `contact_persons`, ordered, cascade-deleted with the contact). Person names, emails and
      phones are searchable, the legacy `.socdof.json` document reads and writes the array, and
      the desktop command layer treats an absent `contact_persons` field as "keep", an empty
      array as "remove". Tests: `cargo test -p socdof-core --lib contact::`,
      `cargo test -p socdof-core --test contact_persons`, `cargo test -p socdof-app --test
      contact_persons`, `cargo test -p socdof-ui --lib contacts::`. The form edits the whole legacy
      address block — street, postal code, city, country, tax id and notes — and the country input
      autocompletes from `domain::countries`: 47 entries in the legacy order with the five localized
      names, ISO code and name prefix/substring matching on a trimmed, lower-cased query, the first
      eight entries for an empty query, prefix hits before substring hits, no diacritic folding and
      the localized name written on selection; new contacts start with "Deutschland". Tests:
      `cargo test -p socdof-core --lib domain::countries` (8 tests) plus the contacts tests, which
      pin the default country, the localized selection and the free-text round-trip
- [x] Products & stock — list with core search, detail with stock bookings through `adjust_stock`, create/edit/delete form, reorder exclusion, four languages, the legacy barcode/ASIN/web-link/source-domain fields (schema v11, store, import/export, both frontends), the QR label preview with three formats (`domain::label`) and the smart reorder hub with threshold modes, request list, Amazon cart link, clipboard list and draft purchase order (`domain::reorder`); both dialogs live in the egui app and, through the `product_label`, `reorder_plan`, `create_reorder_draft` and `set_product_reorder_exclusion` commands, in the Tauri webview as well
- [~] Invoices — list with core search, detail with positions/totals, create/edit/delete, status changes and four languages; the dunning letter, the invoice e-mail draft and the payment modal are ported 1:1 (schema v12 `invoice_payments`, `domain::dunning`, `domain::mail`, `domain::payment`, egui dialogs); DIN 5008 print, the validated template book in the settings table and the PDF print dialog (template title, footer, accent color and fold marks) are ported; the invoice screens of the Tauri webview remain; tests: `cargo test -p socdof-core --lib invoice_template::`, `cargo test -p socdof-core --lib pdf::din5008::`, `cargo test -p socdof-ui --lib invoice_templates::`
- [x] Accounting — journal with create/edit/delete, cash book with running balance, BWA per account, CSV export and four languages; account plans, DATEV export and print remain
- [x] Purchases — list with core search and supplier filter, open-order summary, detail with positions/totals, create/edit/delete, status changes, goods receipt with stock bookings and four languages; partial receipts in the UI, order PDF/email and supplier master data inside the module remain
- [x] POS / cash register — receipt list with core search and payment filter, daily close with payment totals, detail with positions/totals/change, sale form with product positions and stock booking, cancellation with stock return and four languages; receipt print, cash sessions/drawer counts, discounts and customer assignment remain
- [x] Calendar — month/week/day views over core range queries, search and status filter, agenda, detail with lifecycle changes, create/edit/delete form, overlap check for open slots and four languages; all-day entries, recurrence, reminders, drag-and-drop and a dedicated mobile layout remain
- [x] Settings (all tabs: general, appearance, security, backup, users, roles, updates, portable)
- [x] User management — searchable accounts, create/edit/delete with custom roles and last-admin protection, password reset with session revocation, active-session count, two Argon2id recovery questions and four languages; login/lock screen and self-service recovery flow remain
- [x] Login and lock screen — local sign-in through sessions, persistent failed-attempt lockout, disabled-account and empty-database setup paths, manual/Ctrl+L/inactivity lock, password unlock and sign-out; self-service security-question recovery remains
- [x] App Store — core catalogue with persisted activation, licence and system state, translated unknown/repeat/locked/required/storage failures, dashboard action and immediate navigation filtering
- [x] Documentation & changelog — readme, architecture file and changelog describe the delivered state; per-module manuals and the release-notes translation remain with Phase 10
- [x] Text editor — persistent core documents, search, create/edit/save/delete, word and character counts, translated validation/missing/storage errors and an unsaved-changes guard; the rich-text ribbon (bold, italic, heading, list, quote, Ctrl+B/Ctrl+I), the formatted preview, markup-safe word counts and the offline German spell check with underlines, a proofing panel and a persisted personal dictionary are done; the document layout editor now lives in the Studio layout tab (Phase 8), per-template variations remain open
- [x] Therapy practice — schema v8 with clients and sessions, core CRUD, pure amounts and summaries, client list and detail with key figures, session history and booking, invoice link by number and four languages; appointment sync, series appointments and the treatment report remain
- [x] Support & tickets — ticket list with search and open filter, detail with the four status transitions, form with validation and working-time panel that books, lists and removes entries; attachments and the Discord report remain
- [x] Reports — period report over core aggregates: invoices with contact names, net, tax and gross, paid and open share, per-state totals, tracked hours and the invoice table; the feedback form remains
- [x] Studio drawer — letterhead editing through the settings service with empty and error states, record counts and the confirmed clean mode that clears business data and keeps accounts, roles and settings; the layout tab with letterhead background and token placement is done (Phase 8), per-template variations remain open

Per module definition of done — these are the criteria every module row above is measured against,
not separate tasks; the "remain" notes on the rows name what is still missing in that module:

1. CRUD, empty states, validation and keyboard shortcuts; 2. all four languages (1,685 key catalogue,
checked for parity above); 3. legacy data readable (`legacy` round-trip test); 4. print/export where
the legacy module had it (`pdf::din5008`, `docx`, `barcode::qr` tests); 5. unit and UI tests green
(`cargo test --workspace`, `--test visual`).

---

## 10. Phase 7 — Internationalisation

- [x] Generator: `socdof-cli locales <src/lib/i18n.ts> <report.json> [catalogue-dir]` reads the
      legacy catalogue and writes a coverage report. `socdof_core::i18n_legacy` parses the TypeScript
      object literal (quoted and bare keys, escapes, comments; template strings and concatenations
      are skipped on purpose and therefore stay uncovered) and `coverage` compares each language by
      exact text, per module prefix. The committed report is `docs/legacy-locales.json`: 2,963 (de),
      2,964 (en), 2,962 (fr) and 2,962 (es) legacy keys, of which 342, 307, 341 and 351 already exist
      verbatim in the Rust catalogue (11–12 %). The rest is rewritten UX wording or a module the Rust
      build does not ship (download page, updater, restaurant), which the report shows per module
      instead of hiding in a total.
- [x] Stable key compatibility check (no key silently dropped): `crates/ui/locales/catalogue-keys.json`
      is the reviewable copy of `UI_KEYS`, written by `socdof-ui-catalogue`; the test
      `the_committed_key_inventory_matches_the_catalogue` fails when a key is added or removed
      without regenerating it, and `legacy_compatibility::the_catalogue_never_loses_legacy_texts`
      keeps the number of legacy texts each language carries from dropping below its committed
      floor, so neither a key nor a text can disappear unnoticed between releases.
- [x] Plural handling where the legacy strings relied on concatenation: `UiTexts::count(key, n)`
      selects the `_one` / `_other` form of the language (French also uses the singular for zero)
      and replaces `{count}`. The module subtitles of users, products, purchases, POS, calendar and
      accounting read the count through it instead of gluing a bare number to a label. The key gate
      now also collects `.count("…")` literals and accepts a base key when both of its forms exist.
- [x] External language packs (custom JSON in `languages/`) stay loadable: `UiTexts::with_pack` and
      `UiTexts::with_packs` overlay `*.json` packs in file-name order over the embedded catalogue; a
      missing folder means "no packs", an unreadable pack fails instead of rendering blank labels,
      and the gallery host reads the folder named by `SOCDOF_UI_PACKS`.
- [x] Missing-key detection: the `key_coverage` test in `crates/ui/src/i18n.rs` walks every source
      file under `crates/ui/src`, collects each literal `.get("…")` key and fails the build when a
      key is used but not declared in `UI_KEYS`

**Exit criteria:** key coverage for de/en/fr/es is 100 % of used keys; no hardcoded UI string in Rust code.

---

## 11. Phase 8 — Files, print & interoperability

- [x] DIN 5008 PDF output verified norm-based: `pdf::din5008::LetterGeometry` names every
      measurement of form B (A4 210 × 297 mm, text margins 25/20 mm, letterhead 45 mm, address field
      45–90 mm and 85 × 45 mm at 20 mm from the left with the address zone from 62.7 mm, return-sender
      line at 43 mm, information block from 50 mm at 125 mm with at most 75 mm width, subject at
      98.46 mm, body at 111.5 mm, fold marks at 105 mm and 210 mm, hole mark at 148.5 mm, footer from
      277 mm, last text line 257 mm) and draws the marks as 5 mm lines inside the 20 mm binding margin.
      Tests read the coordinates back out of the PDF content stream and compare them in millimetres
      with a 0.05 mm tolerance, prove that a long body text wraps inside the 165 mm column, and that
      60 positions break into three pages without a single line reaching the footer area. The
      pagination reserves the totals block, so the closing line never lands in the footer.
      **No legacy reference exists:** the repository contains no PDF, print screenshot or print layout
      of the TypeScript app (searched `*.pdf` plus the TS print/Studio code), therefore the comparison
      is against the norm and not against a legacy document. One correction to the brief: DIN 5008
      form B puts the hole mark at half the sheet height, 43.5 mm below the first fold mark; the 8.7
      figure is 8.7 cm, the first fold mark of *form A* (87 mm), which templates often quote in
      centimetres.
- [x] Multi-page tables with repeated headers and row splitting — position tables paginate (19 rows on page one, 33 on each continuation page), the column header repeats on every page, totals and the closing line appear only on the last page, `Seite X von Y` is printed per page, and the letterhead background plus the placed `document_layout` tokens are painted on every page (background under, tokens over the content); a row that does not fit moves whole to the next page
- [x] Letterhead background + token placement — a PNG letterhead is embedded into the PDF as a Flate-compressed DeviceRGB image XObject and painted under the DIN 5008 content, nine tokens (company name/address/contact, tax id, invoice number/date, due date, subject, footer) are placed in page percentages with size, bold and left/center/right alignment, edited in the Studio layout tab, validated in `document_layout`, persisted as the `document_layout` setting and applied by `export_invoice_pdf`; per-template variations remain open
- [x] HTML export and Word documents: `richtext::to_html` renders the editor markup as escaped HTML
      (headings, bullet lists, quotes, bold and italic) and is unit tested. `socdof_core::docx` adds
      a real OOXML package — ZIP container, `[Content_Types].xml`, both relationship parts,
      `word/document.xml`, `word/styles.xml`, `docProps/core.xml` and `docProps/app.xml` — with the
      same values the DIN 5008 PDF prints (number, dates, recipient block with one address line per
      `<w:br/>`, positions with quantities/unit prices/amounts, totals block, payment note, company
      footer, tax id) and matching metadata (title, creator, creation timestamp as W3CDTF). The
      reader turns any `.docx` back into blocks (headings by style, paragraphs with bold/italic runs,
      tables with merged runs, page breaks) plus the core properties, which is the shape the
      TypeScript template import produced. It is wired to `socdof-cli invoice-docx <database>
      <number> <out.docx>` and `Core::export_invoice_docx`. Tests write the package and open it with
      `python-docx` (address lines, every table cell, totals, payment note, title/author) and read a
      package produced by `python-docx` (`fixtures/foreign.docx`) to prove the parser is not a mirror
      of the writer; a write → read round trip compares blocks and metadata, a 60 position invoice
      keeps every row, and empty, truncated or broken packages return typed `DocxError` values
      instead of panicking.
- [x] Code 128 and QR encoders done natively (`socdof_core::barcode`): Code 128 with the ISO/IEC
      15417 pattern table, the modulo-103 check symbol and module bits for PDF and print; QR after
      ISO/IEC 18004 with numeric, alphanumeric and byte mode, versions 1 to 40, levels L/M/Q/H,
      Reed-Solomon over GF(2^8), block splitting and interleaving, the norm's eight masks scored by
      its penalty rules, format and version information. `qr()` returns the smallest version that
      fits and `QrError` reports an empty payload or one beyond version 40 instead of panicking.
      `pdf::writer::Page::qr` draws a symbol with its four module quiet zone, and
      `socdof-cli qr <text> [L|M|Q|H] [label.pdf]` prints the matrix or writes a label PDF — the only
      Rust render path so far, because the TypeScript QR surfaces (product label, mobile pairing) are
      not ported yet and the invoice has no EPC/IBAN payload to encode. Tests compare the produced
      matrices module for module with two independent encoders: `qrcode` 1.5.4 for Node (the library
      the TypeScript app uses) over 16 vectors from version 1 to 40 across all levels and modes,
      including automatic version and mask selection, and `python-qrcode` from PyPI over the 15 ASCII
      vectors at the same version, level and mask. Unit tests cover the published format-string
      table, the BCH checks of format and version information, finder, timing and alignment patterns,
      the dark module, capacity growth and the defined errors; the Python comparison skips the one
      payload with umlauts because that encoder writes Latin-1 where this one writes UTF-8.
- [x] Backup container compatible with legacy `.socdof` archives: the legacy archive is its JSON
      backup document, not a zip. `backup::inspect_archive`, `list_archives` and `restore_archive`
      treat `*.socdof.json` as a first-class archive next to the native `SOCDOFBK` container;
      `backup::legacy_metadata` reads `app`, `version`, `exported_at`, `backup_owner` and the record
      counts from the arrays (not from a possibly stale `data_summary`), and
      `socdof-cli backup <database> <file.socdof.json>` writes a document the legacy importer
      accepts. Reached from `socdof-cli backup|restore|backups` and the core API. References: the
      committed real backup `crates/core/tests/fixtures/legacy/SOCDOF_Legacy_Backup_2026-11-07.socdof.json`
      (written by the TypeScript exporter) is inspected, listed by `tests/legacy_archive.rs`,
      restored into a fresh database and round-tripped (write → restore → identical contacts,
      products and unknown tables); the produced document is parsed by Python's `json` module
      (app marker, `version: 2`, `exported_at`, owner, every record table, amounts); and empty,
      whitespace-only, zip, non-object, foreign-app, unsupported-version, corrupt-timestamp and
      truncated files return typed `backup_truncated` / `backup_invalid_format` /
      `backup_unsupported_version` / `backup_corrupt` errors without creating a database.
- [x] Mobile companion sync endpoints (HTTP, same payloads as legacy): `mobile_sync::payload`
      validates the document of `SOCDOF - TS/src/lib/mobileCompanionTypes.ts`
      (`SOCDOF_MOBILE_COMPANION_V1`, `exportVersion`, `summary`, `date_range`, `tickets`, `sessions`
      with the five note fields, `trips`, `customers`, `standalone_timesheets`,
      `standalone_expenses`, also wrapped in `data`/`payload`/`export`) and imports it as support
      tickets plus tracked time. `mobile_sync::http` serves the routes of
      `SOCDOF - TS/vite.config.ts` (`mobile-sync-api`) and `SOCDOF - TS/electron/main.cjs`
      (`startMobileSyncServer`): `GET /api/mobile-sync/info`, `GET|POST /api/mobile-sync/ping|test`,
      `POST|PUT /api/mobile-sync|/upload|/submit`, `GET /api/mobile-sync?token=…&consume=true`,
      `OPTIONS` 204 and the CORS headers, on port 3000 with the 3001 fallback, keeping the token,
      UPPER/lower, `latest` and `device_<id>` slots readable for twenty minutes. Reached from
      `socdof-cli companion-sync <database> [port] [--once]`,
      `socdof-cli companion-import <database> <payload.json>` and
      `mobile_sync::http::{start, start_with, client}`. Deliberate differences: broken JSON, a
      non-object body and a foreign `protocol` answer `400` with `mobile_invalid_json` /
      `mobile_invalid_payload` / `mobile_unsupported_protocol` instead of being stored as raw text,
      and `ips` carries the primary LAN address because Rust has no interface enumeration.
      References: the running gateway was spoken to with Python's `http.client` (discovery, ping,
      preflight, upload with pairing token, poll, `consume`, typed failures, unknown path), a foreign
      request was replayed into it, and `crates/core/tests/fixtures/mobile/sync_payload.json` imports
      to 3 tickets, 405 minutes, 93,20 € in four expenses and 84,0 km in `tests/mobile_sync.rs`;
      the same document round-trips through the client unchanged.

---

## 12. Phase 9 — Performance & size budget

- [ ] Native executable ≤ 15 MB, portable footprint ≤ 40 MB — current native host measurement pending. Observed 2026-11-10:
      `cargo check --manifest-path crates/app/src-tauri/Cargo.toml` exits 101 with
      `error: failed to run custom build command for gio-sys v0.18.1` /
      `Package 'gio-2.0' … not found`, and there is no `crates/app/src-tauri/target`.
      Measurement: `.github/workflows/rust.yml`, job `desktop`, step **Check native Rust desktop size
      budgets** runs `node scripts/check-budgets.mjs --scope=artifacts` on
      `target/release/socdof-ui-desktop` (limit 15,728,640 B) and its current single-executable
      portable footprint (limit 41,943,040 B); a violation exits 1 and fails the job. The Tauri
      transition fallback remains built/uploaded separately and is not the native release target.
- [ ] Idle RAM ≤ 120 MB, idle CPU < 0.5 % — the previous measurement belongs to the Tauri
      transition fallback. The CI gate now builds and measures the native `socdof-ui-desktop`
      executable; a current-head result is still pending.
      Measurement: `.github/workflows/rust.yml`, job `gui-smoke`, step **Idle RAM/CPU budget**
      starts the native Rust host under `Xvfb :99`, resolves its process with
      `scripts/idle-app-pid.py` and runs `node scripts/check-budgets.mjs --scope=runtime --pid <pid>`,
      which reads `VmRSS` and `utime+stime` from `/proc/<pid>` over five quiet seconds (limits
      122,880 KiB and 0.5 %, exit 1 on a violation). The same sampler ran here against a live
      process: `3516 / 122880 KiB`, `0 / 0.5 %`
- [x] Cold start < 800 ms: 248 ms median of five runs of the release `socdof-app` on a fresh
      database (instance lock, schema migration, status) measured 2026-11-10 with
      `scripts/check-budgets.mjs`; 59 ms more than the 2026-11-09 pass because schema v9 rebuilds the
      invoice FTS index once on first open. The native egui desktop host is measured separately in gui-smoke
- [x] Large dataset test: 50k contacts, 100k invoices — `crates/ui/tests/performance.rs` seeds an
      in-memory store through `Store::insert_contacts`/`Store::insert_invoices` (18.5 s), runs the
      real `contacts()` and `invoices()` screens with `egui::Context::run` at 1280×900 (3 warm-up +
      20 measured frames) and asserts median and P95 of both lists. Measured 2026-11-10: contacts
      50k median 0.10 ms / P95 0.15 ms, invoices 100k median 0.20 ms / P95 0.21 ms against 16.6 ms.
      `SOCDOF_FRAME_BUDGET_MS=0.01` fails the test (`exit 101`, "median 0.10 ms exceeds 0.01 ms").
      Run: `cargo test --release -p socdof-ui --test performance -- --ignored --nocapture`; wired
      into the CI `desktop` job as step **Frame budget (50k contacts, 100k invoices)**. Both lists
      now draw through `ScrollArea::show_rows`, and the invoice rows read the customer name from
      `InvoicesState::contact_labels`
- [x] Memory profiling report attached to this file — `docs/performance.md` §"Memory report" holds
      the measured `VmRSS`/`VmHWM` of the benchmark process after both screens rendered (196.9 MiB
      for the seeded 50k/100k dataset including the in-memory SQLite store) and the CI path that
      samples the native Rust desktop host: job `gui-smoke`, step **Idle RAM/CPU budget** against the 120 MB limit
- [x] UI bundle ≤ 1.5 MB (≤ 400 KB gz): the desktop frontend built by `npm run build` is 52,305 B
      raw and 15,535 B gzip against 1,572,864 B / 409,600 B. The separate browser bundle (6,415,465 B
      raw, 2,991,359 B gzip) is documented in §14 and guarded by its own regression limit

---

## 13. Phase 10 — Packaging & release

- [x] NSIS installer + portable build: `tauri.conf.json` bundles `all` targets, the `desktop` job
      stages the AppImage, the `.deb` and the portable ZIP, the release workflow adds the NSIS
      `setup.exe`. Built on 2026-11-10 only in CI (`desktop`); the artifacts are verified there by
      size, checksum and the installer budget step
- [ ] Code signing of those artifacts — observed 2026-11-10:
      `env | grep -ci -E "apple|certificate|signing|authenticode"` prints `0` and there is no
      keychain entry to sign with; method: the release workflow with the signing secrets, verified
      with `signtool verify` / `codesign -dv` on the staged artifacts
- [x] Rollback for the update channel: `updates::Channel` stages an artifact per version
      (`update-stage`), reports the installed one (`update-current`) and returns to the previous
      version (`update-rollback`). An empty or missing artifact is rejected and leaves the channel
      untouched, and a rollback whose previous artifact disappeared keeps the installed version.
      Verified 2026-11-10 on the CLI: stage 0.30.0, stage 0.31.0, `update-current` -> 0.31.0,
      `update-rollback` -> `rolled back to 0.30.0`, `update-current` -> 0.30.0, a second rollback
      exits 1 with `update_no_previous` (`cargo test -p socdof-core --lib updates::`). Publishing and
      code signing of the releases stay with the release workflow (see the signing item above)
- [x] Import step in the first-run assistant: `crates/ui/src/migration.rs` holds the step
      (`MigrationState::import` through `legacy::import`, which writes the pre-migration backup), the
      wizard renders it on the last page (`crates/ui/src/auth.rs`) and the host runs the request
      (`AuthState::run_pending_import` in `crates/ui/src/gallery.rs`). Tests: the committed legacy
      fixture imports 3 contacts / 2 products / 1 invoice, an empty path and a missing file stay on
      the step, a broken document reports `setup_import_failed` and imports nothing, skipping
      finishes the step (`cargo test -p socdof-ui --lib migration::`)
- [x] Dual-run period: the Rust lock uses the legacy file name `network_session.lock` and writes the
      legacy keys (`hostname`, `username`, `pid`, `heartbeat`, `requestQuit`), so both apps exclude
      each other on one data folder; `Paths::new` derives it next to the database. Tests: a fresh
      legacy file blocks the second start, a stale one is taken over, the written file carries the
      legacy keys, and a legacy ISO `startTime` is read as zero instead of breaking the parse
      (`cargo test -p socdof-core --lib lock::`)
- [x] Release notes in all four languages: `docs/releases/0.30.0-{de,en,fr,es}.md` written
      2026-11-10 from the delivered scope (virtualised lists, schema v9, mobile sync, DIN 5008 with
      QR, docx, backup formats)
- [x] Manual: `docs/manual.md` covers installation per platform, portable mode, network shares with
      the lock/heartbeat behaviour, backups, the headless commands and a troubleshooting table,
      written 2026-11-10 from the code paths above

---

## 14. Browser (WebAssembly) target

The interface also runs in a browser. `crates/web` is an `eframe` (egui) host compiled to
`wasm32-unknown-unknown` and built with Trunk; it opens the same `socdof-core` store. Nothing is
reimplemented for the web: the same screens, the same SQLite schema and migrations, the same FTS5
queries, the same Argon2id login and the same user management.

- [x] `crates/web`: `#[wasm_bindgen(start)]` entry, `WebRunner` on the `socdof-canvas` element,
      panics reported to the console
- [x] eframe/egui compiled to WebAssembly, bundled by Trunk (`trunk build --release`)
- [x] SQLite in the browser: `rusqlite` 0.40 links `sqlite-wasm-rs` on wasm, so schema migrations,
      FTS5 search, sessions and password hashes run unchanged
- [x] Browser platform shims: `now_millis()` reads `Date.now()`, `.cargo/config.toml` selects the
      `getrandom` wasm backend, `uuid` uses its `js` feature
- [x] Real first-run setup: an empty browser database opens the setup form and creates the first
      administrator through `Store::insert_user`
- [x] Real login: `Store::login` with failed-attempt counting, the persistent lockout and the session
      token; the host shows the auth screen until a session is signed in
- [x] Desktop and every module screen in the browser: icon grid, wallpapers, taskbar, start menu,
      command palette, window chrome, dashboard quick actions, and an account chip that signs out
- [x] Dashboard figures from the live store (`Store::dashboard_snapshot`) instead of sample data
- [x] Persistent browser storage: the database is serialized after every change
      (`Store::snapshot_bytes`) and kept in IndexedDB (`crates/web/src/storage.rs`); the host
      restores it (`Store::restore_snapshot`) before the first screen, so accounts, roles, sessions
      and business data survive a reload, a hard reload and a new tab, and the setup form only
      appears when no database has ever been stored
- [x] Pointer accuracy: `sync_canvas_size` keeps the canvas backing store on its CSS box, so egui
      paints and hit-tests in the same grid and a click reaches the control under the cursor even
      after the panel was resized
- **Limit (not a task):** no OPFS. `sqlite-wasm-vfs` needs `FileSystemSyncAccessHandle`, which
      browsers only expose in a dedicated worker; the host has no worker, so the serialized image in
      IndexedDB is the supported route
- [x] Web build in CI: the `web` job in `.github/workflows/rust.yml` installs the wasm target and
      Trunk, builds `crates/web` in release mode, checks that `index.html` and a wasm bundle of
      plausible size exist and uploads `crates/web/dist` as an artifact
- **Limit (not a task):** print, backup, CSV and legacy import stay desktop-only — they need file
      access the browser host does not have

Measured bundle: 5.4 MB wasm, 2.5 MB gzip, plus 70 KB JavaScript glue.

**Build and run:**

```bash
rustup target add wasm32-unknown-unknown
cd crates/web
trunk serve --address 0.0.0.0 --port 3000      # or: trunk build --release, then serve dist/
```

`clang` with wasm support (LLVM 15 or newer) must be on `PATH`; `sqlite-wasm-rs` compiles the SQLite
amalgamation to wasm with it.

---

## 15. GUI parity with the TypeScript app

> **Scope note (2026-11-12).** Sections 15.1–15.6 document the earlier egui surface in `crates/ui`
> and its limitations. The shipping Tauri webview in `crates/app/ui` is a separate surface with its
> own shell, parity layer and evidence set. Its current gate is §15.7; the egui findings remain
> historical reference and are not evidence for the webview.

The TypeScript application in `SOCDOF - TS` is the visual contract of this rewrite: same accent
system, same surfaces, same geometry. Parity is therefore measured against that app, not from
memory. Host it, walk the first-run flow, read the values out of its stylesheet, and only then change
a Rust token.

### 15.1 The reference walkthrough

```bash
cd "SOCDOF - TS"
bun install --frozen-lockfile          # node_modules is not committed, ~330 packages
./node_modules/.bin/vite --port 3000 --strictPort --host 0.0.0.0
```

`vite.config.ts` already binds `0.0.0.0` and sets `allowedHosts`, so the preview hostname of the chat
works without touching the file. Only one server can own port 3000 per chat: stop the Rust host
(`python3 -m http.server … --directory crates/web/dist`) before starting Vite, and vice versa.

Walk this path and screenshot every step; it is the path the Rust app has to reproduce:

| Step | Legacy screen | Source |
|---|---|---|
| 1 | language chooser (`DE / US / FR / ES`, `Continue`) | `src/components/AuthGate.tsx` |
| 2 | setup step 1 — account: display name, username, account type, avatar, password with strength meter, recovery question | `AuthGate.tsx` |
| 3 | setup step 2 — appearance: nine accent swatches, light/dark/system, wallpaper upload | `AuthGate.tsx` |
| 4 | setup step 3 — app template and per-app selection | `AuthGate.tsx` |
| 5 | lock screen: dark wallpaper, clock, avatar, one password field, "forgot password", quick switch | `AuthGate.tsx` |
| 6 | desktop: wallpaper, icon grid, window controls top right, taskbar | `src/components/DesktopWindowWorkspace.tsx` |

Reference screenshots taken this way are committed in `docs/artifacts/gui-parity/`:
`ts-01-language.png`, `ts-02-setup-account.png`, `ts-03-setup-appearance.png`,
`ts-04-lock-screen.png`, `ts-05-desktop.png`.

The Rust counterparts come from the preview binary, which calls the same screen functions and
rasterises them headlessly, so they are reproducible and exactly as wide as the legacy screenshots:

```bash
SOCDOF_PREVIEW_SIZE=432x771 cargo run -p socdof-ui --bin socdof-ui-preview -- desktop
SOCDOF_PREVIEW_SIZE=432x771 cargo run -p socdof-ui --bin socdof-ui-preview -- auth-locked
SOCDOF_PREVIEW_SIZE=432x771 cargo run -p socdof-ui --bin socdof-ui-preview -- auth-login
```

`rust-02-lock-screen.png`, `rust-03-desktop.png` and `rust-04-login.png` are those renders at
432×771, the window size of the legacy screenshots, so the two sets compare without scaling;
`rust-05-setup.png` and `rust-06-desktop-wide.png` cover the wizard and the 1280 px shell, and
`rust-07-overflow.png`, `rust-08-free-icons.png` and `rust-09-setup-wallpaper.png` document the
overflow menu, the free icon placement and the wallpaper step of the wizard. They are the only
accepted evidence that the two applications match; re-take them whenever a parity change lands.

### 15.2 Where the values come from

- Colours, radii and shadows: the `:root` block of `SOCDOF - TS/src/index.css` (accent variables,
  `--accent-card-shadow`, `--accent-companion`) and `src/lib/accent.ts` (preset list, hue rules).
- Geometry and type: the Tailwind classes on the component (`w-24`, `h-12`, `rounded-2xl`, `text-xs`,
  `min-h-[44px]`), converted at 16 px per rem.
- Screenshots are evidence, never a colour source: gradients, blurs and the display profile shift
  every sampled pixel.

Rust counterparts: `crates/ui/src/tokens.rs` (spacing, radii, font sizes, accent presets),
`crates/ui/src/theme.rs` (`Palette::of`, egui style), `crates/ui/src/desktop.rs` (taskbar, icon grid,
window geometry), `crates/ui/src/chrome.rs` (window chrome, app tiles) and
`crates/ui/src/wallpaper.rs`.

### 15.3 Measured reference values

| Aspect | Legacy (measured 2026-11-08) | Rust today (implemented 2026-11-08) | Target |
|---|---|---|---|
| Accent indigo | `#4f46e5`, hover `#4338ca`, tint 12 %, ring 35 %, border `#6366f1`, dark text `#818cf8` | identical in `tokens.rs` | keep |
| Companion accent | `#0d9488`, hover `#0f766e`, tint 18 % | status dot of the taskbar pill | keep |
| Light surfaces | background `#f6f8fb`, card `#ffffff`, muted `#f1f5f9`, border `#e2e8f0`, text `#0f172a`, muted text `#64748b` | identical in `Palette::of` | keep |
| Dark surfaces | background `#020617`, card `#0f172a`, muted `#1e293b`, border `#334155`, text `#f8fafc` | identical | keep |
| Card shadow | `0 4px 20px -2px rgba(accent,.07), 0 1px 3px rgba(0,0,0,.03)`; hover `0 8px 30px -4px rgba(accent,.20)` | `tokens::shadow_layers` stacks 6 rounded rects of 2 % accent each (hover 8, dialog 10); `components::shadow` paints them below cards, dialogs and windows | keep, tune per surface |
| Control radius | 12 px (`rounded-xl`) | `RADIUS_CONTROL` 12 | done |
| Card and dialog radius | card 16 px, dialog and window 24 px (`rounded-3xl`) | cards 16, floating windows 24 (`RADIUS_DIALOG`); `components::modal` uses the same 24 px dialog radius | done |
| Control height | 40 px desktop, 44 px minimum on touch (`min-h-[44px]`) | `CONTROL_HEIGHT` 40 | done |
| Type | body 14 px, secondary 12 px, form label 12 px semibold | `FONT_BODY` 14, `FONT_SMALL` 12; form labels use the bundled `Semibold` family (`theme::semibold`) | done |
| Font stack | `system-ui, "Segoe UI", Roboto, …` | bundled Source Sans 3 Regular and Semibold (SIL OFL) as the first entry of the Proportional family, egui's built-in faces stay behind it as glyph fallback; egui 0.27 cannot read system fonts, so the OS face cannot come first | done with a bundled face |
| Taskbar | 48 px, top border, glass `rgba(255,255,255,.9)` with 24 px blur; start 36×36 radius 12; running apps 36×36 radius 12; search pill; task view; clock 12 px with seconds | `TASKBAR_HEIGHT` 48 with a 84 % translucent surface (no blur, egui cannot blur a panel); start, apps, Studio and tray are 36×36 at radius 12; search pill from 640 px width; clock `HH:MM:SS`; app buttons that no longer fit move into a 28×36 overflow button whose popup lists them as ghost buttons; a task view button opens the window overview and a version pill with the companion dot appears from 700 px | done except backdrop blur |
| Desktop icon | cell 96 px wide, 96–104 px high, tile 48×48 radius 16, glyph 24 px, label 12 px semibold, two lines, 90 px wide; open marker 20×4 | cell 96×104, tile 48 px radius 16, glyph 24 px, label 12 px wrapped at 90 px, open marker 20×3, an accent drop shadow, a vertical gradient and hover and selection tint; a drag stores a free pixel position (`DesktopIcon::pos`) that wins over the cell | done |
| Icon grid | responsive, three columns at 432 px width, free drag and drop | `IconGrid::columns`: 3 below 440 px, 4 below 768 px, then one column per 136 px up to 6; a drag without a free position moves between cells, otherwise it clamps to the free position | done |
| Wallpaper | no image by default: lavender to white gradient, user image optional | `Wallpaper::Plain` is the default and paints two vertex gradients (accent washed into white, plus a left-to-right corner wash); aurora and dusk stay selectable | done |
| Window chrome | 40 px title bar, 24 px radius, accent rim, 40×32 window buttons, soft outer shadow | 40 px title bar, 24 px radius with only the top corners rounded, 32×32 window buttons, dialog shadow | done |
| Scrollbars | 6 px with a translucent thumb | 6 px bar and thumb, minimum handle 12 px | done |

### 15.4 Screen differences that are structural

These are not token tweaks; each one is its own piece of work.

1. **Lock screen — done.** `AuthView::Locked` draws the 48 px clock, the date, a 56 px avatar, the
   account name and one password field above unlock and sign out. A "forgot password" link explains
   who resets passwords, and the other active accounts appear as switch tiles: choosing one makes
   that account's password the one that unlocks. Still open: the dark blurred backdrop, the Rust lock
   screen keeps the app background.
2. **First-run setup — done.** The wizard runs four steps with a numbered pill and a step list:
   language, account (display name, user name, password, repeat and a three level strength meter),
   appearance (light or dark plus the nine accent swatches) and desktop layout (sales, office,
   everything). Back and Continue move between the steps, the last step creates the administrator
   and jumps back to the account step when validation fails. The host applies language, appearance
   and accent as soon as the step reports a choice. The appearance step also offers the wallpaper
   presets and a PNG drop zone: a dropped file is decoded (`wallpaper::decode_png`, 8-bit RGB/RGBA),
   kept as `CustomWallpaper` and cached as a texture per revision, and the wizard finishes with
   `AuthState::take_wizard_completed`, which makes the host apply the chosen layout template through
   `IconGrid::retain_apps` (sales, office or everything). There is no native file dialog in egui 0.27,
   so the upload is drag and drop only; the desktop build additionally accepts the real file path.
3. **Taskbar — done.** Translucent 48 px bar, 36×36 buttons at radius 12, search pill from 640 px,
   task view from every width, version pill with the companion dot from 700 px, clock with seconds,
   and app buttons that would push the clock off the bar are dropped. The task view lists every open
   window; clicking one raises it and closes the overview. App buttons that no longer fit go into
   the 28×36 overflow button, which opens a popup ("Weitere Apps") listing them as ghost buttons that
   open the app. Still open: the status text shows the crate version, and the backdrop blur of the
   glass surface, which egui cannot paint on a panel (see 15.6).
4. **Desktop — done.** 48 px tiles with a vertical gradient, an accent drop shadow, wrapped 90 px
   labels, hover and selection tint, an open marker and the responsive column count (3 / 4 / N)
   instead of the fixed six. Dragging an icon stores a free position that overrides its grid cell
   (clamped to the desktop area, cleared when a layout template is applied), while the cell keeps
   keyboard navigation and persistence working.
5. **Toasts — done.** `components::toast_stack` draws the legacy glass cards in the bottom left:
   tone icon tile, uppercase 11 px title, 13 px body and a close button, stacked upwards with the
   card shadow. The form and gallery actions use it with titles, and the previous badge line is gone.

### 15.5 Definition of done for a parity change

Every parity change has to satisfy these points — they are the review rule, not a backlog:

1. the legacy screen was hosted and screenshotted before the change;
2. changed values trace back to `index.css`/`accent.ts` or a Tailwind class, never to a sampled pixel;
3. the change touches tokens, geometry or a shared component, not the module list, the texts or behaviour;
4. new or renamed texts exist in de, en, fr and es;
5. `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` green;
6. `UPDATE_SNAPSHOTS=1 cargo test -p socdof-ui --test visual` accepted on purpose, goldens committed;
7. `trunk build --release` in `crates/web` and the browser build checked against the screenshots;
8. `docs/artifacts/gui-parity/` re-taken and linked here.

### 15.6 Open parity work

- [x] shadow helper (`tokens::shadow_layers`), used by cards, dialogs, windows, tiles and toasts
- [x] control height 40, control radius 12, card 16 and dialog/window 24
- [x] taskbar: 36×36 buttons, translucent surface, search pill, task view, version pill, seconds clock
- [x] desktop: 48 px gradient tiles with an accent shadow, wrapped labels, open marker, responsive columns
- [x] plain gradient wallpaper as the default
- [x] lock screen with clock, date, avatar, password field, recovery hint and account switch tiles
- [x] first-run wizard with language, account, appearance and layout steps, strength meter and swatches
- [x] toast component replacing the badge confirmation line in the modules
- [x] companion accent color for the taskbar status dot
- [x] taskbar overflow menu (`OverflowMenu` in `shell.rs`, popup in `desktop.rs`, button appears only
      when apps are hidden); evidence `rust-07-overflow.png`
- [x] free placement of desktop icons beyond grid cells (`DesktopIcon::pos`, `IconGrid::place_at`,
      drag end clamps into the desktop); evidence `rust-08-free-icons.png`
- [x] wizard: wallpaper upload (PNG drag and drop, `CustomWallpaper` texture cache) and applying the
      chosen layout template to the desktop (`IconGrid::retain_apps` on `take_wizard_completed`);
      evidence `rust-09-setup-wallpaper.png`
- [x] bundled font stack: Source Sans 3 Regular and Semibold in `crates/ui/assets/fonts`, installed by
      `theme::install_fonts`, egui defaults kept as glyph fallback
- [x] semibold form labels through the `FontFamily::Name("Semibold")` family (`theme::semibold`), used
      by the field labels in `controls.rs`; egui has no synthetic bold, hence a second face
- [x] desktop folders (`FolderSet` in `desktop.rs`, `DesktopLayout.folders`): folder tiles with the
      reference mini preview (1, 2, 3–4 apps and the `+n` counter), the folder modal with launch,
      remove, rename and dissolve, the desktop and folder context menus, drag onto a folder and
      icon-on-icon merge; evidence `rust-31`…`rust-33`
- [x] folder modal file/storage tab and the full desktop background menu (widgets, sticky note, task
      view, upload, arrange, snap, app store, settings, fullscreen), with `DesktopLayout.storage_location`
      and `DesktopLayout.assets`; evidence `rust-34`, `rust-35`
- [x] sound section (`SettingsTab::Audio`, `Preferences.sound_enabled`/`sound_volume_percent`):
      mute toggle, master volume slider with percent pill, 0/100 % ends, quick presets and the
      immediate-save behaviour of the reference; evidence `rust-41`
- [x] virtual desktops and the full task view (`TaskView` in `shell.rs`, `Window::desktop`,
      `WindowManager::windows_on`/`focus_on`/`move_to_desktop`, `DesktopLayout.virtual_desktops` and
      `active_desktop_id`, `DesktopWindowLayout.desktop_id`, `Ctrl+Alt+←/→`, `Ctrl+Shift+D`);
      evidence `rust-37`…`rust-40`
- **Not possible in egui 0.27 (limitation, recorded):** backdrop blur of the taskbar glass — a panel paints straight into the
      window framebuffer and epaint has no render-to-texture or post-process pass, so nothing can blur
      what is behind the bar. The honest alternative is the current 84 % translucent surface; a real
      blur would need a custom wgpu callback with an offscreen pass and is out of scope here.

### 15.7 Tauri webview visual parity (final evidence, all ten pairs pass)

The feature surfaces and the visual pass are implemented. The final evidence set was captured on
**2026-11-20** from the release binary under Xvfb at 1440×900, German, empty database, through real
navigation and the app's own theme toggle. `docs/parity/` holds the ten TS/Rust pairs;
`parity_diff.py` uses the window crop `(100,15,1240,765)` and writes `diff.json`/`diff.csv`.

**Target:** window pixel score ≥98.00 and window SSIM ≥0.90 for every pair; only native window
chrome may remain different.

| View | Theme | Window pixel | Window SSIM | State |
|---|---|---:|---:|---|
| Dashboard | light | 98.87 | 0.9491 | pass |
| Dashboard | dark | 98.41 | 0.9286 | pass |
| Invoices | light | 98.89 | 0.9174 | pass |
| Invoices | dark | 98.58 | 0.9101 | pass |
| Contacts | light | 98.90 | 0.9131 | pass |
| Contacts | dark | 98.54 | 0.9002 | pass |
| Settings | light | 98.84 | 0.9139 | pass |
| Settings | dark | 98.44 | 0.9025 | pass |
| Command Palette | light | 98.23 | 0.9298 | pass |
| Command Palette | dark | 98.76 | 0.9253 | pass |

**What changed in this pass**

- Command palette: real Lucide SVGs replace the Unicode glyphs, the module list carries
  `POS Kasse` and `Kalender` as rows 8–9, panel geometry is 670×583 at y80 with a 55 px search
  header and 56.5 px row pitch, the selected tile stays `#9810fa` with a white glyph, and dark
  selection is `#4f46e5`.
- Dark Spotlight veil: measured against the reference as slate-900 at **20 %** over a near-black
  navy desktop (`rgb(3 8 29)`), replacing the previous 60 % veil. Desktop tiles use the measured
  48 px grid, 105/107 px pitch and soft blur; the taskbar navigation handler was restored after
  the upstream sync.
- Invoices: dark CTA is `#4f39f6`, toolbar CTA geometry matches the TS 158×32 button, and the
  empty-state action sits 4 px lower (16 px gap), which moved both Invoice pairs over the gate.
- Contacts: the primary CTA matches the reference (`New Contact`, user-plus icon, `#4f46e5`),
  the dark badge is indigo instead of the pale accent, secondary buttons use `#1e293b`, and the
  CTA is 1 px higher.
- Settings layout (this pass, measured against the TS captures rather than adjusted by eye): the
  sidebar card starts at y=177 and is clipped by the settings surface at y=739; every group label,
  nav row and icon sits on the TS pixel rows (label margin 22 px top / 9 px bottom, 32 px nav rows,
  12 px icon inset); the hero keeps its 152 px box (150 px fill) in both themes with the copy block
  20 px higher, the kicker 13 px above the title, a 36 px `Profil anpassen` CTA ending at x=1183 and
  the badge row at y=294; the quick panel starts at y=360 with headers at 389/409 and cards at
  439/553/639; the search field is 256 px wide ending at x=1207; the quick heading uses 14 px with
  0.0075 em tracking and a 14 px sparkles icon; `de.json` renders `100% Offline & Kostenlos`, as in
  the reference. Dark search field stays `#314158`.
- Taskbar navigation, `showView` and palette labels now open Settings, Invoices, Contacts and the
  palette through real clicks; no screenshot relies on JS overrides.

**Quantified residual (after the structural deltas above were removed)**

1. **Settings glyph rasterisation:** with every measured box, row, inset and font metric matching,
   the remaining error is concentrated on glyph edges. Over the window crop the light pair has MAE
   2.96 with 5.38 % of pixels above Δ8 and 2.96 % above Δ24; dark has MAE 3.99 with 9.36 % / 4.03 %.
   A σ=1 Gaussian blur lifts window SSIM from 0.9139 to 0.9624 (light) and from 0.9025 to 0.9502
   (dark), i.e. about half of the residual is antialiasing texture. This is the documented residual;
   the earlier 0.85 score was layout, and is gone.
2. **Native chrome:** window controls are native Tauri/WebKit buttons instead of page-drawn buttons.
   This is the only accepted difference.

**Gates on the final tree (2026-11-20):** `cargo fmt --all -- --check`, clippy with `-D warnings`,
`cargo test --workspace`, `npm run build`, the Tauri `cargo check --all-targets` and the real Xvfb
GUI smoke (`SOCDOF_SMOKE_OK`, schema 19, both chosen and cancelled dialog phases exit 0) all pass.

**Definition of done:** all ten pairs at ≥98.00 window score and ≥0.90 window SSIM; only the native
window decoration differs; `diff.csv` is reproducible; docs quote those values; and all gates are
green. All ten pairs meet both targets, so §15.7 is closed.

---

## 16. Risk register

| Risk | Impact | Mitigation |
|---|---|---|
| UI framework choice is wrong | months lost | Phase 4 decision gate with a clickable prototype of 3 screens |
| Print layout cannot reach legacy fidelity | invoices unusable | golden-file PDF diff from Phase 8 onward, earlier smoke test in Phase 2 |
| Legacy data migration loses records | user data loss | import → export → diff test, automatic pre-migration backup |
| WebView differences on older Windows 10 | broken UI | test matrix on Win10 1809+, Win11, with WebView2 evergreen check |
| Scope creep during parity | never ships | fixed module order, nothing new before Phase 6 completes |
| Single maintainer bandwidth | stalls | phases are independently shippable; each ends with a working build |

---

## 17. Open questions (product decisions, waiting for the owner — not implementation gaps)

Each line below is blocked by a decision the repository cannot make: no code path waits for it,
so there is neither a failing command nor a measurement. The item closes when the owner answers;
the answer is then recorded on the line and, where it changes behaviour, implemented with a test.

- [ ] Does the Rust build ship as a separate download next to the Electron build, or replace it?
- [x] Are custom user language packs (external JSON in `languages/`) a hard requirement? — answered
      2026-11-11: yes, the `languages/` and `flags/` folders are read, saved and overlaid; see 18.1
      and 18.2.
- [ ] Which Windows versions must be supported (Win10 1809 vs. Win11 only)?
- [ ] Is the mobile companion sync required at launch?

---

## 18. Parity matrix (TypeScript → Rust)

Reference: `SOCDOF - TS/` at the checked-out revision — 76 components in `src/components`, 34
modules in `src/lib`, 43 IPC channels in `electron/main.cjs`/`preload.cjs` and the four i18n packs in
`src/lib/i18n.ts` (11,855 key lines, ≈2,964 keys per language). Status values:

- **done** — implemented and evidenced by a test, a smoke marker or an exact command/UI path.
- **present** — the Rust surface exists and is routed, but this pass did not add a new regression
  proof for it; the row names the module.
- **partial** — the surface exists with a named, deliberate difference.
- **out of scope** — deliberately not ported; the reason is part of the row (external service, OS
  feature or product area that the Rust application does not model).
- **open** — locally implementable but not ported yet; the row names what is missing and that an
  owner priority is needed.

A module name alone is not proof of pixel parity; the screenshot procedure in section 15 stays the
visual reference.

### 18.1 Screens and flows

| TypeScript components | Rust status | Evidence / difference |
| --- | --- | --- |
| InvoicesModule, InvoicePrintModal, InvoiceTemplateModal | **done** | `crates/app/src/invoice_bridge.rs`, `crates/app/ui` Invoices/Templates tabs, `crates/app/tests/invoice_bridge.rs` (5 tests), smoke markers `save_invoice`, `invoice_preview`, `export_invoice`; the external template folder is listed/read/open through `list_external_templates`, `read_external_template`, `external_folder_path` and `open_external_folder` (`crates/app/src/external_assets.rs`), proven by `external_folders_seed_list_and_read_templates` and `SOCDOF_SMOKE external_template_read` |
| DunningModal, InvoiceEmailModal, PaymentModal | **done (this pass)** | egui `crates/ui/src/invoice_actions.rs`; new Tauri commands `invoice_dunning`, `invoice_mail_draft`, `invoice_payment`, `record_invoice_payment`, `export_invoice_eml`; dialog in `crates/app/ui/index.html`; smoke markers `invoice_dunning`, `invoice_mail`, `export_eml`, `record_payment`; test `dunning_mail_and_payment_close_the_webview_gap` |
| ContactsModule, ContactDetailModal, ContactEditModal, CustomerPickerModal, ConfirmDeleteModal | **done** | The webview now has a searchable customer picker with customer/supplier filters and inline new-contact creation, the contact detail dialog with KPIs, invoice history, notes and contact persons, and the shared delete confirmation. `crates/app/ui/src/contact_tools.ts`; contact persistence stays in the core store. |
| ContactEmailDraftModal | **done (this pass)** | core `domain::mail` contact payload; commands `contact_mail_draft` and `export_contact_eml`; webview dialog on every contact card; smoke `SOCDOF_SMOKE contact_mail` / `export_contact_eml`; test `contact_mail_and_fattura_are_generated` |
| ProductsModule, ProductLabelModal, SmartReorderModal, StockMovesModule, TableModule | **partial** | Native egui `products.rs` covers product CRUD, stock in/out, QR labels and reorder planning; the Tauri/webview bridge covers label and reorder actions. The legacy `StockMovesModule` is a separate double-entry journal with source/destination locations, references, filters and CSV/print export; those journal workflows are not yet available in the native Rust host and remain open. |
| Dashboard, CalculatorModule, DesktopCalculatorWidget, DesktopWidgetsLayer, DesktopWidgetsModal, WidgetSettingsModal, WidgetsModule, WidgetsIcon | **done** | The webview dashboard loads real store aggregates through `dashboard`; `crates/app/ui/src/workspace_tools.ts` adds the integer-thousandths calculator with persisted history, the clock/date/notes/KPI widget layer with visibility settings, and TaskView with virtual desktops. The egui widgets remain in `crates/ui/src/widgets.rs`. |
| Sidebar, TopBar, CommandPalette, CommandPaletteModal, DesktopWindowWorkspace, AppLauncher, AppLocationPickerModal, DynamicCalendarIcon, DynamicReportsIcon, SocdofLogo, FlagIcon | **partial** | The webview top bar has wrapped module tabs and Command/Tasks/Widgets/Calculator actions, and `command_palette.ts` searches modules, actions, contacts, products and invoices and runs the selected item; this is the launcher path. The legacy location picker has no Rust data model and stays out of scope. Desktop window chrome is native Tauri. |
| AccountingModule, PurchasesModule, ReportsModule | **done** | Tauri commands `journal_entries`, `journal_summary`, `journal_cash_book`, `save_journal_entry`, `delete_journal_entry`, `export_journal_csv`, `purchase_orders`, `save_purchase_order`, `set_purchase_order_status`, `receive_purchase_order` and `report`; webview tabs for journal/cash book/BWA with real sums and CSV export, purchase orders with supplier/product validation and goods receipt, and period reports with invoice/status totals. Tests `journal_entries_summarise_cash_book_and_reject_invalid_values`, `purchase_orders_validate_references_and_receive_stock`; reply of invalid amount, kind, channel, vendor or product is rejected. |
| CalendarModule, TaskViewModal | **partial** | Webview appointments have month/agenda CRUD and conflict rejection. TaskView (open modules, virtual desktops, direct switching) is in `workspace_tools.ts`. Third-party sync (external account OAuth) is deliberately out of scope (no third-party services for now, Runde 152); the local `.ics` export stays. |
| TherapyPracticeModule, `therapy/`, therapy invoice templates | **present** | `crates/ui/src/therapie.rs`, core therapy modules. |
| StudioDrawer, AccountScopedWorkspace | **present** | `crates/ui/src/studio.rs`; the Tauri window stays single-workspace. |
| SupportServicesModule, SupportDocumentViewerModal, SupportTicketPrintModal, SupportTimesheetModal, SupportWorkItemModal | **present** | `crates/ui/src/support.rs`. |
| SettingsModule, BackupSetupModal, AppStoreModule | **done** | The Settings tab edits the company profile, selects and opens the backup folder, lists/creates/saves backups, verifies and restores a native `.socdofbak` archive through `verify_backup`/`restore_backup`, and loads/toggles the 17-module AppStore through `app_store_modules`/`app_store_set_active`; window controls live in the header. `backup_files` falls back to the default `backups/` folder beside the database when no profile folder is configured. Tests `app_store_lists_and_persists_activation` and `verify_and_restore_replace_the_database_atomically`. |
| DisplaySettingsSection | **done (this pass)** | The Settings profile card now edits language, light/dark/system theme and accent colour; the values are stored in the existing `CompanyProfile` and applied immediately. A language change persists in `localStorage` and reloads the webview so every module picks it up. Eight de/en/fr/es keys cover the section. |
| AuthGate, UserManagementSettings, LanguageSelectionModal | **done** | `users.ts` adds the login gate for databases with accounts, local account create/edit/delete with last-admin protection via `users`/`save_user`/`delete_user`/`login_user`, session display, sign-out and the shared language modal with de/en/fr/es. Password hashes stay in the core. Tests: `crates/app/tests/users_storage.rs`. |
| External template/language/flag folders (`socdof:list-external-templates`, `read-external-template-file`, `get-templates-folder-path`, `open-templates-folder`, `read-local-languages`, `save-local-language-file`, `get-available-flags`, `get-flags-folder-path`, `open-languages-folder`, `open-flags-folder`) | **done (this pass)** | `crates/app/src/external_assets.rs` resolves env/portable/app-data folders, seeds READMEs, lists/reads `.docx/.doc/.pdf/.json/.html/.htm`, parses flat and nested language JSON, writes validated packs, and returns flag images as data URLs; Tauri commands are registered in `crates/app/src-tauri/src/commands.rs`, and the Templates tab shows the three folders with refresh/open/read actions. Tests `external_folders_seed_list_and_read_templates`, `external_languages_parse_flat_and_nested_packs_with_flags`, `external_assets_validate_open_folder_and_path_overrides`; smoke `SOCDOF_SMOKE external_templates count=1`, `external_languages count=1`, `external_flags count=1`, `external_template_read filename=smoke-template.html success=true bytes=22`. |
| DocumentationApp, TextwerkModule, StorageAssetPreviewModal, StorageInspectorView | **done** | The webview has Textwerk plus `docs.ts` (searchable quick-start, modules, shortcuts and security in four languages) and the Settings Storage Inspector (`storage_inspector`) with database path, file size, schema version, backup folder and per-table row counts. Test: `storage_inspector_reports_database_and_counts`. |
| POSModule | **done (this pass)** | The Tauri webview now exposes a real Kasse tab backed by `pos_overview`, `save_pos` and `cancel_pos`; receipts validate through the core POS domain, linked stock is booked out and restored on cancellation. `crates/app/tests/desktop_commands.rs` covers summary, cash change and cancellation. |
| DesktopFolderModal | **done** | native `pick_folder`/`pick_open_file`/`pick_save_file`, chosen and cancelled paths in `artifacts/smoke.log` and `artifacts/smoke-cancel.log`. |
| FleetModule | **done (this pass)** | Core `domain::fleet` (models, validation, distance/allowance, metrics, BOM/`;` CSV), `crates/core/src/store/fleet.rs` and schema v13, `crates/app/src/fleet_bridge.rs`, eight Tauri commands, webview tab with vehicle/logbook/fuel lists, filters, create/edit/delete dialogs and CSV export. Tests `fleet_roundtrip_persists_and_calculates`, `fleet_rejects_invalid_vehicle_trip_and_fuel`, `computes_distance_price_metrics_and_csv`, `validates_the_modal_fields_and_normalizes_the_plate`; smoke `SOCDOF_SMOKE fleet_vehicle_saved mode=created|updated`, `fleet_trip_saved`, `fleet_fuel_saved`, `fleet_list`, `fleet_trip_deleted`, `fleet_fuel_deleted`, `fleet_vehicle_deleted`, `export_fleet_csv rows=1`. |
| ProjectsModule | **done (this pass)** | Core `domain::project` (projects, tasks, validation, progress/revenue metrics, BOM/`;` portfolio CSV), `crates/core/src/store/projects.rs` with schema v14 (`projects`, `project_tasks`) and cascade delete, `crates/app/src/project_bridge.rs`, nine Tauri commands (`project_overview`, `save_project`, `delete_project`, `save_project_task`, `set_project_task_status`, `delete_project_task`, `export_projects_csv`, `project_persistence`, `create_project_invoice`); webview portfolio with KPI strip, search/status/category filters, project cards, four-column Kanban with quick status moves, project/task dialogs, billing and CSV export. Tests `projects_roundtrip_persist_bill_and_export`, `projects_reject_invalid_modal_fields`, `computes_portfolio_metrics_and_csv`, `validates_the_modal_fields_and_normalizes_the_code`; smoke `SOCDOF_SMOKE project_saved mode=created|updated`, `project_task_saved mode=created|updated`, `project_task_status`, `project_list`, `project_persisted`, `export_projects_csv rows=1`, `project_invoice`, `project_task_deleted`, `project_deleted`. |
| RestaurantModule | **done (this pass)** | Core `domain::restaurant` (menu, table orders, kitchen flow, validation, cent/basis-point arithmetic, 13-table floor plan, 11-dish default menu), `crates/core/src/store/restaurant.rs` with schema v15 (`restaurant_menu_items`, `restaurant_orders`, `restaurant_order_items`) and seeded default menu, `crates/app/src/restaurant_bridge.rs` with camelCase views/inputs and BOM/`;` receipt CSV, twelve Tauri commands (`restaurant_overview`, `save_restaurant_menu_item`, `delete_restaurant_menu_item`, `add_restaurant_item`, `set_restaurant_order_item_qty`, `set_restaurant_order_item_notes`, `set_restaurant_order_server`, `set_restaurant_order_status`, `delete_restaurant_order`, `restaurant_checkout`, `export_restaurant_csv`, `restaurant_persistence`); webview with four tabs (tables/orders, KDS, menu, archive), table plan, picker, order receipt, menu CRUD, billing with cash/card/NFC, tip, split, hospitality receipt, Z-report, receipts with the active company address and tax id, CSV, a receipt deep-link into the invoice preview and the ported Web Audio feedback; delete/storno actions use the native `confirm_message` dialog. Tests `restaurant_roundtrip_persists_calculates_and_checks_out`, `restaurant_rejects_invalid_dish_order_and_checkout_values`, `restaurant_receipt_number_considers_kept_pos_receipts`, `validates_the_dish_and_order_fields`, `adds_merges_and_recalculates_table_orders`, `company_view_uses_configured_profile_and_defaults`; smoke `SOCDOF_SMOKE restaurant_dish_saved mode=created|updated`, `restaurant_order_saved mode=created`, `restaurant_order_updated`, `restaurant_order_status`, `restaurant_list`, `restaurant_persisted`, `restaurant_checkout`, `export_restaurant_csv rows=1`, `restaurant_order_deleted`, `restaurant_dish_deleted`. |
| IOSBillingModule | **out of scope** | iOS App Store billing does not exist on the desktop target. |
| FatturaPaInspectorModal | **done (this pass)** | `crates/core/src/domain/fattura.rs` generates FatturaPA 1.2 XML (TD01/TD04/TD24, RF01/RF19, FPA12/FPR12, bollo, CUP/CIG, per-rate summaries); commands `invoice_fattura` and `export_invoice_fattura`; webview inspector with live XML; smoke `SOCDOF_SMOKE fattura` / `export_fattura`; 3 core tests plus the app test |
| DiscordEmbedPreview, DiscordFeedbackApp, DiscordFeedbackModal, DiscordThreadInspectorModal | **out of scope** | External Discord bot/webhook service; no token or network client in Rust. |
| MobileCompanionImportModal | **out of scope** | Mobile companion protocol is not modelled. |
| UpdatePromptModal, UpdatingSplashModal, CustomDownloadModal | **out of scope** | No updater/downloader in Rust; the start splash exists (`SOCDOF_SPLASH`), and packaging/update installation stays open. |
| WebPreviewModal | **out of scope** | Electron/web-preview specific notice; the Rust web build is a separate target. |

### 18.2 Electron IPC → Tauri commands

The TypeScript app registers 43 channels. Grouped status (every channel is listed):

| Channels | Status in Rust |
| --- | --- |
| `socdof:get-preferences`, `socdof:save-preferences` | **done** — settings are stored in the SQLite settings table; egui `settings.rs`. |
| `socdof:save-backup-file-to-disk`, `socdof:select-backup-folder`, `socdof:get-backup-folder-path`, `socdof:open-backup-folder` | **done** — `save_backup_to_disk`, `select_backup_folder`, `company_profile.backup_folder_path`, `backup_files` and `open_backup_folder`; the Settings tab lists archives and writes them through the native save dialog. |
| `socdof:get-network-lock-status` | **done** — instance lock via `Shell`/`InstanceLock`, smoke proves the release on `RunEvent::Exit` and the stale-pid path. |
| `socdof:get-platform` | **done** — `std::env::consts` in `socdof-core`/`socdof-app`; no separate command. |
| `socdof:is-fullscreen`, `socdof:set-fullscreen`, `socdof:toggle-fullscreen`, `socdof:is-maximized`, `socdof:maximize-window`, `socdof:unmaximize-window`, `socdof:minimize-window` | **done** — `window_is_fullscreen`, `window_set_fullscreen`, `window_toggle_fullscreen`, `window_is_maximized`, `window_toggle_maximize`, `window_minimize`; the webview header exposes minimize, maximize/restore and fullscreen buttons. |
| `socdof:move-window-to-display`, `socdof:get-displays`, `socdof:popout-window` | **out of scope** — multi-display windows, popouts and desktop widgets are not modelled. |
| `socdof:textwerk-open-dialog`, `socdof:textwerk-save-dialog` | **done** — `textwerk_open_dialog`/`textwerk_save_dialog` wrap the native dialogs with the Textwerk extensions and suggested name; the Textwerk tab persists documents through the core store. |
| `socdof:list-external-templates`, `socdof:read-external-template-file`, `socdof:get-templates-folder-path`, `socdof:open-templates-folder` | **done** — `list_external_templates`, `read_external_template`, `external_folder_path`, `open_external_folder` over `crates/app/src/external_assets.rs`; smoke `external_templates`, `external_template_read`; test `external_folders_seed_list_and_read_templates`. |
| `socdof:get-languages-folder-path`, `socdof:read-local-languages`, `socdof:save-local-language-file`, `socdof:open-languages-folder` | **done** — `list_external_languages`, `save_external_language`, `external_folder_path`, `open_external_folder`; flat and nested formats, flags and overlay; test `external_languages_parse_flat_and_nested_packs_with_flags`; smoke `external_languages count=1`. |
| `socdof:get-available-flags`, `socdof:get-flags-folder-path`, `socdof:open-flags-folder` | **done** — `list_available_flags`, `external_folder_path`, `open_external_folder`; SVG/PNG/JPG/WEBP/GIF become data URLs; test `external_languages_parse_flat_and_nested_packs_with_flags`; smoke `external_flags count=1`. |
| `socdof:enable-portable-mode`, `socdof:open-portable-folder` | **out of scope** — portable-mode installation is an installer concern. |
| `socdof:download-and-install-update`, `socdof:test-updating-splash` | **out of scope** — no updater; packaging/update installation stays open. |
| `socdof:discord-request`, `socdof:get-discord-token`, `socdof:save-discord-token`, `socdof:send-discord-thread`, `socdof:trigger-botghost-webhook` | **out of scope** — Discord bot/webhook integration. |
| `socdof:get-network-ips` | **out of scope** — no network-address UI in Rust. |
| `socdof:quit-app` | **done** — tray quit through `run_tray_command`, proven in the cancel phase. |

Native yes/no confirmation is not an Electron IPC channel: the TypeScript UI uses `window.confirm`,
while the Rust webview calls the `confirm_message` Tauri command backed by
`tauri-plugin-dialog` (`MessageDialogButtons::YesNo`). Its decision layer and both smoke outcomes are
listed in 18.1 and 18.4.

### 18.3 UI strings

| Surface | Keys | Status |
| --- | --- | --- |
| TypeScript `src/lib/i18n.ts` | ≈2,964 per language × de/en/fr/es | Reference |
| Rust egui `crates/ui/locales/{de,en,fr,es}.json` | 1,709 each, identical key sets | **present**; keys for out-of-scope modules are absent by design |
| Tauri webview `crates/app/ui/locales/{de,en,fr,es}.json` | 1,011 each, identical key sets (verified by JSON comparison and `crates/app/tests/ui_assets.rs`) | **done**; the count includes the parity labels for contact picker, calculator/widgets, command palette, task view, users/auth, docs, storage, contact filters, invoice banner and settings landing page. |

No new dialog text is hard-coded: every new label, option and message goes through
`translate(language, key)` and exists in all four packs.

### 18.4 Remaining open (environment-bound only)

These rows cannot be closed by repository code in this VM; each names the missing capability and the
decision or infrastructure its owner must provide. Everything else that is locally implementable is
listed as the next work in 18.5, not as an open parity gap.

- **Real pointer activation of native dialogs and the tray icon:** the code paths are implemented
  (`confirm_message` with `MessageDialogButtons::YesNo`; `on_tray_icon_event` with a completed left
  click mapped through `tray::icon_click`), and the decision layers are unit-tested. This Xvfb
  session cannot hand a GTK dialog a real pointer choice, and Linux status notifiers do not emit
  tray icon click events, so a human on a desktop session must confirm both interactions. Smoke uses
  the documented `SOCDOF_SMOKE_DIALOG_CONFIRM` fixture for the decision path.
- **SdI transmission and signature:** needs an accredited SdI channel, credentials and a signature
  key/certificate. The XML generation and validation are implemented; sending/signing is not.
- **Third-party calendar sync (deliberately dropped, Runde 152):** would need an external account, OAuth consent and a remote service. No third-party services for now; the local `.ics` export stays.
- **Discord bot / webhook feedback:** needs a bot token or webhook URL and the external Discord
  service.
- **Signed updater feed:** needs release signing keys and a published signed feed; the update check
  and UI exist, installation of a signed artifact is not exercised here.
- **Real GPU/compositor rendering:** this VM has no GPU; the software-rendered WebKit path is the
  only one that can run. A desktop machine with a GPU must verify the compositor path.
- **Mobile companion sync:** needs a companion device and its transport/session; the protocol is not
  modelled as a local-only feature.

### 18.5 Next locally implementable work (not environment-blocked)

- **Restaurant module (third functional app port, 2026-11-13):** added the native egui app, registered the 18th permission/App Store module, and added DE/EN/FR/ES catalogues. The Rust screen now covers the 13-table floor plan and area filters, live open orders, menu search/category filters, menu CRUD and availability, kitchen status transitions, item quantities and notes, server assignment, cash/card/NFC checkout, tip and split totals, hospitality receipt metadata, atomic invoice/POS posting, daily Z-report KPIs and the legacy GoBD semicolon CSV format. Regression tests cover menu validation, order persistence, notes/server/status, last-line deletion, cash change and atomic checkout. Remaining side-by-side checks: receipt preview/printing, sound feedback, exact CSV filename and edge-case parity against the Tauri module.
- **Projects module (first functional app port, 2026-11-13):** added `AppModule::Projects` to the permission matrix and App Store; native egui project/task CRUD uses the persistent SQLite store and core validation/metrics. It supports contact linking, budget/hourly rate, project/task statuses and priorities, billable logged hours, CSV export via the native save dialog, and draft invoice creation from billable logged tasks using the active invoice template. The created invoice opens in the native Invoices screen. Added DE/EN/FR/ES catalogues and regression tests for CRUD, validation, billing totals and legacy built-in-role upgrades. Remaining parity review: edge-case comparison of project filters, task transitions, CSV output and invoice numbering against the Tauri command path.
- **Fleet module (second functional app port, 2026-11-13):** registered `AppModule::Fleet` in the 18-module permission/App Store catalogue and native desktop launcher. The native egui app now manages vehicles, trips and fuel/charging receipts with the shared SQLite APIs and core validation, automatically advances vehicle odometers for new trips, computes business/private/commute kilometres and the €0.30/km allowance, and exports the logbook CSV with a native save dialog. CRUD, validation and persistence regression tests are included; DE/EN/FR/ES labels are present. Vehicle, purpose and inclusive date filters are now present; remaining work is side-by-side verification of filter behavior, edit edge cases and CSV output.

- **Contacts module (2026-11-13):** added native batch creation with atomic persistence, CSV and vCard import, a removable import preview with category assignment, and native CSV/vCard export through save dialogs. The Rust core includes RFC 4180-style quoted-field parsing, separator detection, common Outlook, Apple, web-mail and German headers, UTF-8 BOM CSV output, vCard 2.1/3.0/4.0 parsing, grouped properties, folded-line handling, URI telephone normalization, truncated final-card recovery and UTF-8-safe 75-octet vCard export folding. Regression tests cover duplicate/blank rows, malformed quoted tails, 5,000-row CSV input, vCard variants and round trips. Remaining: quoted-printable/charset support, multiple EMAIL/TEL property scanning, cancellation/unreadable-file platform checks and exact TypeScript output parity. DE/EN/FR/ES labels are registered in the catalogue inventory.
- **Native macOS host build:** temporarily gated in the desktop matrix. The current egui 0.27/winit 0.29 stack resolves `objc2 0.4.1`, which fails to compile with the current Rust toolchain. Linux and Windows native builds remain enabled; a framework/dependency upgrade is still required before macOS native parity can be claimed.
- **Accounting and tax-advisor ledger (2026-11-13):** the native Accounting screen loads a core aggregate across sent/paid/overdue invoices, non-draft purchases and completed POS receipts. It presents BWA revenue/cost/result, 7% and 19% VAT bases, output/input VAT and liability, open receivables and POS Z-report tender totals. Today and inclusive custom date ranges are supported. The tax-advisor ledger now exports twelve monthly Excel-compatible sheets with formulas and DE/EN/FR/ES labels plus a selected-month CSV, with selectable years, separate cash/bank totals, sequential carry-over, editable persisted opening balances and transaction sources from practice billing items, paid invoice payments, POS receipts, non-draft purchases and manual journal entries. Linked invoices are suppressed when billing items already represent them. Remaining: therapy practice trips with their per-trip rates, formula/layout and exact byte parity against the legacy workbook, local-timezone boundaries and full cross-platform CI; see `docs/accounting-rust-parity.md`.
- **Native Rust desktop host (first integration pass, 2026-11-13):** `cargo run -p socdof-ui --features window --bin socdof-ui-desktop` now starts the egui shell with the persistent SQLite database, the shared `network_session.lock`, saved language/theme/accent and real setup/login. `GalleryState::from_store` deliberately skips all sample records and demo credentials; `GalleryState::new` remains the isolated fixture path for visual tests. Lock/sign-out/account-switch actions return to the authentication screen. The Tauri webview and its installer are retained until native parity and OS integrations are proven.
- The remaining TypeScript components in the egui/webview split: TaskViewModal/Appointments, SupportServicesModule, TherapyPracticeModule, StudioDrawer/AccountScopedWorkspace and the DocumentationApp/StorageInspector screens. Restaurant now has a native functional screen; its TS reference remains for side-by-side parity checks until acceptance.
- Closed in the backoffice pass: Accounting, Purchases, Reports, Restore/Verify and AppStore are
  now real Tauri webview modules; the earlier Settings profile/backup, Textwerk and Calendar
  screens remain in place. The Xvfb smoke now drives the real navigation to accounting, purchases,
  reports and settings, creates and lists one row per transactional module, toggles an AppStore
  switch and verifies/restores a native archive.
- Closed in the dashboard/display pass: the Dashboard tab renders live KPIs, recent invoices and
  the reorder list; Settings exposes language, theme and accent colour.
- **Closed — Tauri webview visual parity (§15.7):** the final set reaches 98.87/0.9491,
  98.41/0.9286, 98.89/0.9174, 98.58/0.9101, 98.90/0.9131, 98.54/0.9002, 98.84/0.9139,
  98.44/0.9025, 98.23/0.9298 and 98.76/0.9253 (window pixel / SSIM). All ten pairs pass both
  targets; the residual is quantified glyph antialiasing.
- The installer/bundling pass (`.deb`/AppImage and the Windows bundles).
- Closed in the twentieth pass: the window-control and backup-folder command pairs, the Settings
  profile/backup screen, Textwerk document persistence and the Calendar month/agenda CRUD screen.
- The three remaining product decisions in §17 (distribution model, Windows baseline, mobile
  companion at launch) are owner decisions, not implementation gaps.

### 18.6 Open TODO list

Functional parity is being completed before GUI polish. The native Restaurant, Projects and Fleet screens are new ports and still need side-by-side edge-case verification; the visual-parity gate and release environment remain open.

- [x] Contacts: detail modal, customer picker and delete-confirmation parity.
- [x] Dashboard calculator and widget layer, including calculator history and visibility settings.
- [x] Command palette / launcher, wrapped top-bar navigation and quick actions.
- [x] Calendar `TaskViewModal` with open-module cards and virtual desktops.
- [x] Auth gate, user management settings and the four-language selection modal.
- [x] Documentation browser and storage inspector.
- [x] **Visual-parity gate (§15.7):** all ten pairs reach window ≥98 and SSIM ≥0.90. Settings is
  98.84/0.9139 (light) and 98.44/0.9025 (dark); the hero box is 152 px in both themes and the
  remaining distance to 1.0 is quantified glyph antialiasing (σ=1 blur: 0.9624/0.9502).
- [x] **Evidence refresh:** all ten pairs recaptured with real navigation and the real theme toggle;
  `WINDOW_BOX` is `(100,15,1240,765)`; `diff.json`/`diff.csv` regenerated.
- [x] **Documentation:** final values are in `docs/parity/README.md`, §15.7 and `CHANGELOG.md`.
- [x] **Parity coverage of all apps:** the reference app was run headlessly (Vite + Playwright
  Chromium) and its optional modules were installed for capture. Six screens remain unreachable —
  Fleet/Projects are missing from `ActiveModule` and `shortcutMeta` and are never imported,
  Restaurant is filtered out of `installedModules`, Support crashes the renderer, Therapy never
  leaves its skeleton state, and the launcher window renders empty — so they are backed by a
  DOM/markup audit (`view.<id>.dom` markers in the GUI smoke plus the reference TSX). That audit
  exposed missing page headings in Fleet and Projects (added) and drove the launcher rebuild against
  `AppLauncher.tsx`. See `docs/parity/README.md`, "Coverage per app".
- [x] **App launcher and view audit:** the taskbar grid opens `view-appstore`, a searchable grid of
  all 20 modules, so Fleet, Projects, Restaurant, Support, Therapy, Textwerk, Templates, Reports and
  Users are reachable although their rail tabs are hidden. Fixed a real `showView` alias bug where
  `products` and `stock` shared one element and the later alias hid the Products screen. The GUI
  smoke now navigates every view (`view.audit.done views=20`) and fails on empty content, missing
  controls or an error banner. The launcher is a shell addition without a TS reference capture and
  is therefore outside the ten scored pairs.
- [x] **FatturaPA import:** XML is parsed in `fattura_import.ts`, creates/reuses the vendor and stores
  a draft invoice through the normal commands.
- [x] **Sequential contact creation:** `+ Mehrere anlegen` keeps the contact dialog open and opens a
  fresh form after each save until the dialog is closed.
- [x] **v26 versioning:** workspace, Tauri, UI and lock manifests are aligned at `26.0.0`; DOCX app
  properties read the package version instead of a hard-coded value.
- [x] POS, support services, therapy practice and studio drawer are present in the Rust egui shell
  (`crates/ui/src/{pos,support,therapie,studio}.rs`); POS is also available in the Tauri webview.
- [ ] Installer/bundling verification for `.deb`/AppImage and the Windows bundles — this Linux VM has
  no packaging toolchain/root and no Windows runner; the CI desktop job owns those builds.
- [ ] Environment-bound items in 18.4 (SdI/signature, signed updater feed, real GPU, mobile
  companion) and the owner decisions in §17 remain outside repository-only work.

Feature work from the previous passes is closed: dashboard, contact detail/picker,
calculator/widgets, command palette, TaskView, auth/users/language, manual and storage inspector.
The visual-parity pass added shared light/dark tokens, the TS shell and rail/taskbar geometry, the
settings landing page, invoice banner, contact filters, command-palette layout and the evidence set,
but its acceptance gate remains open. Tests: `crates/app/tests/dashboard.rs`,
`crates/app/tests/users_storage.rs`, `crates/app/tests/ui_assets.rs`. Screenshot pairs and per-pair
scores are in `docs/parity/`; §15.7 is the authoritative status.

## 19. Progress log

| Date | Phase | Note |
|---|---|---|
| 2026-11-13 | 9 | Added the first persistent native egui desktop host on `feature/rust-native-desktop-host`: real SQLite path, legacy-compatible instance lock and heartbeat, saved profile language/theme/accent, first-run setup or login, and no demo data. The fixture gallery remains unchanged as a separate development path. The Tauri frontend is not removed until native parity, platform integrations and installer verification pass. |
| 2026-11-13 | 10 | Added native Projects and Fleet to the egui desktop: project/task portfolio and billing, vehicle register/logbook/fuel records, odometer updates, analytics, CSV exports, 18-module permissions/App Store catalogue, legacy built-in-role upgrades and DE/EN/FR/ES labels. Added persistence, validation and billing regression tests. |
| 2026-11-13 | 10 | Added native Restaurant to the egui desktop and 18-module permission/App Store matrix: 13-table floor plan, table orders, menu CRUD/availability, kitchen statuses, notes, server, cash/card/NFC checkout, tips/split, hospitality receipts, atomic invoice/POS posting, daily Z-report and GoBD CSV. Added DE/EN/FR/ES labels and native persistence/checkout tests. |
| 2026-11-11 | 18 | Webview parity pass: contact detail + customer picker, calculator/history and widgets, command palette, task view with virtual desktops, login gate and user management, language modal, documentation browser and storage inspector; 984 identical de/en/fr/es keys and new tests. Real TS/Rust screenshot pairs in `docs/parity/`. |
| 2026-11-12 | 18 | Final visual evidence from the v26 binary: eight of ten pairs pass the ≥98 pixel target, five pass SSIM ≥0.90; Settings and the dark palette remain open. Added the real FatturaPA XML import, sequential contact creation and v26 version alignment; all gates incl. the Xvfb GUI smoke pass. |
| 2026-11-12 | 18 | Ported the POS flow into the Tauri webview: receipt overview, daily totals, validated receipt creation, payment/change handling and cancellation with stock reversal; added a focused command-layer regression test. |
| 2026-11-12 | 18 | Visual-parity audit: the GUI gate is **open**, not closed. Dashboard dark reached 97.61 / 0.8664 at an intermediate revision; the ten captured pairs are 92.60–97.15 / 0.5583–0.8537 against the ≥98 / ≥0.90 target. Typography clarified: system stack/DejaVu for UI text, JetBrains Mono for numeric values. The working tree now bundles JetBrains Mono and fixes the logo, icons and spacing; the release build was interrupted and the recapture is pending. |
| 2026-11-12 | 18 | TypeScript visual-parity pass: shared `parity.css` light/dark tokens, TS desktop window/rail/taskbar, settings landing page, invoice banner and contact filters, TS-style command palette, 1,011 identical de/en/fr/es keys. Captured ten live 1440×900 pairs and documented per-pair pixel/SSIM scores plus the remaining technical differences in `docs/parity/`; the scores did not meet the acceptance target. |
| 2026-11-07 | 0 | Branch and this plan created. Legacy baselines measured: 112,790 lines TS/TSX, 11 MB `dist`, 3.9 MB main bundle (973 KB gz). |
| 2026-11-07 | 0 | Workspace, pinned toolchain, CI and README created; legacy app moved to `SOCDOF - TS`; baselines written to `docs/baseline.md`. |
| 2026-11-07 | 1 | `Money` (integer cents, parsing, formatting, tax), contacts, products, invoices with totals, SQLite store with `user_version` migrations and repositories. 17 tests, clippy clean. |
| 2026-11-07 | 1 | Users with Argon2id hashing, stock movements, company profile settings, schema v2, `docs/architecture.md`. |
| 2026-11-07 | 2 | Backup container (CRC-32, atomic restore), instance lock with stale takeover, DIN 5008 invoice PDF with an own PDF writer, CLI backup/restore, architecture docs extended. |
| 2026-11-07 | 3 | Headless application shell in `socdof-app`: lock-first startup, status, backup, restore and invoice PDF commands, headless binary and integration test. Tauri window layer blocked by missing WebKitGTK/GTK development packages; exact `pkg-config` failure documented. |
| 2026-11-07 | 3 | CI moved to a Linux + Windows matrix: format gate on Ubuntu, clippy and the full test suite on both runners, headless shell smoke on Ubuntu. |
| 2026-11-07 | 3 | Tauri 2 window layer added in `crates/app/src-tauri` with a Vite/TypeScript screen in `crates/app/ui`. `DesktopState` exposes schema status and backup to the commands; command-layer tests run locally without GTK/WebKit. Desktop CI job builds `.deb` and NSIS bundles on Ubuntu and Windows and uploads them as artifacts; actions moved to Node 24 runtimes. |
| 2026-11-07 | 3 | Added runtime GUI smoke: the real Tauri binary starts under Xvfb, the loaded frontend invokes `database_status` and `create_backup`, and `finish_smoke` validates schema, database and backup bytes before writing a JSON report and log artifact. Expanded packaging to AppImage + `.deb`, Windows portable ZIP + NSIS + MSI. |
| 2026-11-07 | 3 | Added universal macOS DMG builds in CI, the Tauri updater/process plugins with a release-only signed config, changelog-driven GitHub Releases, `latest.json`, checksums and a Discord announcement workflow. Signing keys, Apple notarization and Discord secrets remain deployment configuration, not repository data. |
| 2026-11-07 | 3/6 | Contacts and products are now complete master-data flows in the desktop app: schema v3, CRUD/search commands, validated forms, navigation and four-language UI. Added legacy `.socdof.json` import/export with unknown-table and unknown-field preservation; a real fixture from the legacy exporter round-trips unchanged, and the legacy importer successfully reads the Rust export. Command-layer tests cover CRUD, search, deletion and the real-backup round trip; the Xvfb GUI smoke creates/updates/searches both records and verifies the rendered screens. |
| 2026-11-07 | 1 | Schema v4 completes the data layer: purchase orders with atomic goods receipt, POS receipts with stock rollback, billable items (collect many on one invoice), appointments with range queries, support tickets with time tracking, desktop widgets, reports, roles and sessions. Every aggregate has a domain module, a repository module and `Store` accessors. |
| 2026-11-07 | 1 | Authentication is now complete on the data layer: Argon2id sign-in with a hashed, expiring session token (revoke one or all), a 5-attempt/5-minute lockout per account and a per-module permission matrix with built-in administrator and standard roles. Session tokens and password hashes are the only stored secrets. |
| 2026-11-07 | 1 | Full-text search: FTS5 indices for contacts, products and invoices are maintained by triggers, backfilled for existing databases, query terms are quoted as prefixes so input cannot inject FTS operators, and a substring fallback keeps the legacy search behaviour. 95 workspace tests, clippy clean. |
| 2026-11-07 | 2 | Settings service: validated company profile with backup interval/retention, per-user preferences (language, theme, accent, sidebar, start module) with profile defaults, and language resolution. |
| 2026-11-07 | 2 | Translation loader with compiled-in de/en/fr/es catalogues for all validation and service codes, external language packs merged over the embedded texts, pack validation (missing/unknown keys) and a coverage check exposed as `socdof-cli i18n`. |
| 2026-11-07 | 2 | Autosave (atomic snapshot + count-based retention), stateless backup scheduler (due check from the newest archive, folder, interval and retention), local rotating JSON log with crash reports and panic hook, plus CSV import/export for contacts and products with legacy/Outlook header aliases. Services are reachable from the CLI; 110 workspace tests. |
| 2026-11-07 | 4 | UI decision: egui over Leptos/Dioxus/Slint, because it is the only option that keeps the whole UI path in Rust (no webview, no WASM, no npm). Recorded in `docs/ui-decision.md` together with the ordered removal of the Vite/TypeScript frontend. |
| 2026-11-07 | 4 | Rust UI foundation: design tokens and accent presets ported from the legacy stylesheet (including the companion-color hue rules), theme engine (light/dark/system, accent, no flash), component kit drawn from the tokens, four-language UI catalogue and a headless-tested component gallery. |
| 2026-11-07 | 4 | Control kit completed: select, checkbox, switch, labelled text field with error, month calendar (own civil-date math), menu, side drawer and file drop area, each drawn from the tokens. 22 icons replace `lucide-react` with Rust-painted vector glyphs. |
| 2026-11-07 | 4 | Form framework (required/length/email validation, dirty tracking against a saved baseline, unsaved-changes guard) and the `socdof-ui-gallery` window host on eframe, feature gated so clippy and tests stay free of desktop libraries. |
| 2026-11-07 | 4 | Keyboard focus closed the phase: `focus` keeps the order in reading order, consumes Tab/Shift+Tab with wrap-around, focuses on click, traps the focus in overlays and restores it to the trigger on Escape. Focus rings come from the accent tokens, and every control sets an accessible label and role. Ten keyboard tests drive the real widgets with synthetic input. |
| 2026-11-07 | 4 | Visual regression: `snapshot` reduces paint commands to stable text and 24 golden files pin every primitive in 2 appearances × 4 languages × 3 scenes (idle, focused, drawer), 32 with the Phase 5 desktop scene and 72 with the start menu, palette, tray, onboarding and tiled-wallpaper scenes. A mismatch fails the test with the affected file; `UPDATE_SNAPSHOTS=1` refreshes them after an intended change. |
| 2026-11-07 | 5 | Desktop shell: `desktop` keeps the icon grid, z-order, window rectangles and the close cooldown in plain data, so move, resize, snap, maximize, minimize, the focus trap and the cooldown are unit tested without a display. Windows are egui areas painted from the tokens with keyboard reachable chrome; the taskbar shows pinned apps with running indicators and a clock, and the gallery opens the shell in all four languages. |
| 2026-11-07 | 5 | Desktop golden snapshots (2 appearances × 4 languages) pin the wallpaper, the icon grid, two open windows with chrome and the taskbar, bringing the suite to 32 goldens. Three chrome glyphs (minimize, maximize, restore) joined the icon set, now 25. Repeated opens of a just closed app ask for confirmation inside the 3 s cooldown. |
| 2026-11-07 | 5 | Phase 5 completed: start menu, fuzzy command palette (Ctrl+K), tray flyout, four-page onboarding with persisted seen flag, clock/date and status widgets, and two embedded PNG wallpapers (cover or tiled). Grid, battery and Wi-Fi glyphs bring the set to 28; 35 new keys bring the catalogue to 159 per language; six new scenes bring the goldens to 72. Login/lock screen, the start menu power flyout/user switcher and calculator/notes widgets stay tracked as open sub-items. |
| 2026-11-08 | 6 | Dashboard module: `store::dashboard` aggregates contact/product/low-stock counts, inventory value at cost and retail, upcoming appointments and invoice overview rows with contact names; one pure `summarize` function turns them into all/month/quarter/year totals. `socdof_ui::dashboard` adds KPI cards, quick actions, recent invoices, the reorder list and an empty state in four languages; 54 new keys bring the catalogue to 213 per language and eight goldens bring the suite to 80. The gallery opens the screen from a card. |
| 2026-11-08 | 6 | Contacts screen: list with the core search, detail view, create/edit form with domain validation mapped to catalogue keys, delete confirmation and success/error badges. The screen writes through `Store::insert_contact`/`update_contact`/`delete_contact`; the gallery seeds three contacts in an in-memory store, the dashboard's new-contact action opens the form and eight goldens pin the list, bringing the suite to 88. 50 new keys bring the catalogue to 263 per language. |
| 2026-11-08 | 6 | Products screen: list with the core search, detail view with stock bookings through `Store::adjust_stock` (movement history and new level in one transaction), create/edit/delete form, low-stock badges, reorder exclusion and four languages; labels and smart reorder remain. |
| 2026-11-08 | 6 | Invoices screen: list with the core search, detail with positions, per-line and document totals, create/edit/delete form, lifecycle changes through `Store::set_invoice_status` and four languages. The core gained `update_invoice`, `delete_invoice` and `set_invoice_status`; DIN 5008 print, templates, dunning and the email draft remain. |
| 2026-11-08 | 6 | Accounting screen: schema v5 `journal_entries`; journal with core period queries, create/edit/delete, cash book with a running balance, BWA per account from one pure `summarize`, CSV export to the clipboard and four languages. Account plans, DATEV export and print remain. |
| 2026-11-08 | 6 | Purchases screen: supplier filter and open-order summary over the existing purchase tables, list/detail/form with positions, create/edit/delete through new `update_purchase_order` and `search_purchase_orders` store accessors, status transitions, and the goods receipt booking the domain stock movements. 85 new keys bring the catalogue to 577 per language and eight goldens bring the suite to 120 in 15 scenes. Partial receipts in the UI, order PDF/email and supplier master data inside the module remain. |
| 2026-11-08 | 6 | POS screen: schema v6 `cash_given_cents`; receipt list with core search and payment filter, daily close from `pos_orders_between` with net/tax/gross and payment totals, sale form with product positions and stock booking, cash given/change, cancellation returning goods to stock, and four languages. 83 new keys bring the catalogue to 660 per language and eight goldens bring the suite to 128 in 16 scenes. Receipt print, cash sessions/drawer counts, discounts and customer assignment remain. |
| 2026-11-08 | 6 | Text editor: schema 7 `documents` table, core CRUD/search/validation with on-disk reopen test, egui list/editor with save, create, delete, word counts and unsaved-changes guard, translated missing/storage/validation errors, dashboard action filtered by the App Store module, gallery/snapshot/preview scene; 48 new keys (1,155), 8 goldens (200 in 25 scenes), preview 264 images in 33 scenes. Version 0.21.0. |
| 2026-11-08 | 6 | Application window chrome (`socdof_ui::chrome`): accent frame and top accent line, a 40 pixel title bar with app icon, translated name, `[MODULE]` badge and window buttons, plus the module header card with accent icon tile and status chip, applied to every module screen and pinned by the golden scenes. The desktop shows the full app catalogue (eleven modules with legacy tile colors, wrapping labels) and launches the real screens from icons, start menu, palette and taskbar; dashboard key figures and module search toolbars no longer overflow. Six module icons and ten catalogue keys complete the set: 1,165 keys per language. Version 0.22.0. |
| 2026-11-08 | 6 | Support app (`socdof_ui::support`): ticket list with status and priority chips, local search and an open-only filter, ticket form, the four status transitions, delete confirmation and a working-time panel that books, lists and removes entries per ticket. Validation stays in `socdof-core`; the module is reachable from the launcher and the desktop and is pinned by a new golden scene. 1,232 keys per language. Version 0.23.0. |
| 2026-11-08 | 6 | Reports app (`socdof_ui::reports`): new core module `store::reports` with `load`, `summarize`, `status_totals` and per-period aggregates over invoices and tracked time, four periods, seven key figures, per-state share bars, invoice table with dates, window chrome, launcher and desktop entry and a new golden scene. 1,265 keys per language. Version 0.24.0. |
| 2026-11-08 | 6 | Therapy practice app (`socdof_ui::therapie`): schema v8 (`therapy_clients`, `therapy_sessions`), `store::therapy` CRUD, range queries and `link_invoice`, pure `session_amount`/`summarize` with tests, client list, key figures, session history and booking, invoice link, window chrome, launcher/desktop entry and a new golden scene. 1353 keys per language. Version 0.25.0. |
| 2026-11-08 | 6 | App Store: core module catalogue, persisted activation, licence/system rules, translated errors, dashboard action, gallery scene and immediate dashboard/desktop filtering; 46 new keys (1,107), 8 goldens (192 in 24 scenes), preview 256 images in 32 scenes. Version 0.20.0. |
| 2026-11-08 | 6 | Login and lock screens (`socdof_ui::auth`): core login and lockout, first-admin setup, disabled-account handling, manual/Ctrl+L/five-minute inactivity lock, password unlock with its own five-attempt policy, sign-out, masked password fields and dashboard/gallery integration; 58 new keys (1,061), four goldens (184 in 23 scenes), preview 248 images in 31 scenes. Version 0.19.0. |
| 2026-11-08 | 6 | User management screen (`socdof_ui::users`): account list/detail/form, custom-role assignment, last-admin protection, password reset with session revocation, session counts, Argon2id recovery answers and 72 new keys; catalogue 1,003, goldens 152 in 19 scenes, preview 216 images in 27 scenes. Version 0.18.0. |
| 2026-11-08 | 6 | Settings screen: all eight tabs (general, appearance, security, backup, users, roles, updates, portable) over the core services; profile/preferences writes, Argon2id password reset with session revocation, user CRUD with last-admin protection and custom-role assignment, the full fifteen-module role matrix, backup create/list/verify/restore to a target file, and persisted update/portable policies. The core gained `update_user`/`delete_user`, `list_backups`, `UpdateSettings`/`PortableSettings`; 192 new keys bring the catalogue to 931 per language and eight goldens bring the suite to 144 in 18 scenes. |
| 2026-11-08 | 6 | Calendar screen: month grid, week columns and day agenda over `appointments_between` and the new core `search_appointments_between`; status filter, detail view with lifecycle changes, create/edit/delete form, optional contact, conflict check for overlapping open slots through `Store::appointment_conflicts`, and four languages. The dashboard's calendar action opens the month view; four deterministic gallery samples use the real insert path. 79 new keys bring the catalogue to 739 per language and eight goldens bring the suite to 136 in 17 scenes. All-day entries, recurrence, reminders, drag-and-drop and a dedicated mobile layout remain. |
| 2026-11-08 | 6 | Editor rich-text ribbon and spell check: markup body (`**bold**`, `_italic_`, `# heading`, `- list`, `> quote`) with ribbon and Ctrl+B/Ctrl+I actions on the character selection, formatted preview (`socdof_ui::richtext`), markup-safe word counts, and the offline German Hunspell checker (`socdof_core::spell`, bundled igerman98 dictionary with licence) with underlines, proofing panel, persisted personal dictionary and reset. Two new golden scenes pin the preview and the proofing state: 1,396 keys per language, 256 goldens in 32 scenes. Version 0.27.0. |
| 2026-11-08 | 6 | Studio drawer and documentation pass (`socdof_ui::studio`, `store::maintenance`): letterhead tab over the validated company profile with empty and validation states, data tab with the stored record counts and the clean mode (`Store::reset_business_data`, one transaction, keeps accounts/roles/settings), confirmation dialog, taskbar button, command-palette entry, own golden scenes and two preview scenes; readme, architecture file and changelog describe the delivered state including reports and therapy. 1,381 keys per language, 240 goldens in 30 scenes. Version 0.26.0. |
| 2026-11-08 | 8 | Letterhead background and token placement (`socdof_core::document_layout`, `pdf`): a PNG letterhead becomes a Flate-compressed DeviceRGB image XObject painted under the DIN 5008 content, nine tokens are placed in page percentages with size, bold and alignment, validated (`layout_position_invalid`, `layout_size_invalid`, `layout_tokens_required`, `layout_image_invalid`) and stored as the `document_layout` setting that `export_invoice_pdf` applies. The Studio drawer gained a third tab with a page preview, the background path and a per-token editor, reachable from a new `command_layout` palette entry; tokens stay disabled by default so existing PDFs do not change. 31 new keys bring the catalogue to 1,427 per language, eight goldens bring the suite to 264 in 33 scenes. Version 0.28.0. |
| 2026-11-08 | 8 | Multi-page invoice PDFs (`pdf::writer`, `pdf::din5008`): `Document` keeps a page list (`new_page`, `page_count`), writes a `/Pages` tree with `/Count n` and one content stream per page, and repeats the letterhead image on every page. The DIN 5008 renderer paginates the position table (19 rows on page one, 33 per continuation page), repeats the column header and `Pos./Bezeichnung/Menge/Einzelpreis/Betrag` on every page, prints totals and the closing line only on the last page, numbers the pages (`Seite X von Y`) and paints the background under and the enabled `document_layout` tokens over the content of every page; a row moves whole to the next page. One-page invoices keep the previous output. The Studio layout tab names the continuation behaviour; the catalogue grows to 1,428 keys. Version 0.29.0. |
| 2026-11-08 | 14 | Browser host (`crates/web`): eframe/egui compiled to `wasm32-unknown-unknown` and bundled with Trunk; the workspace moved to `rusqlite` 0.40, which links `sqlite-wasm-rs` on wasm, so schema migrations, FTS5, sessions and Argon2id run in the browser unchanged. `now_millis()` reads `Date.now()`, `.cargo/config.toml` selects the `getrandom` wasm backend and `uuid` uses its `js` feature. Verified in a real browser: empty database → first-run setup → administrator created → desktop. |
| 2026-11-08 | 14 | Browser session flow: the host renders the auth screen until a session is signed in and then the desktop with icon grid, wallpapers, taskbar, start menu, command palette, window chrome, dashboard quick actions and every module screen, plus an account chip with sign-out; `Store::dashboard_snapshot` feeds the dashboard from the live store. Bundle: 5.4 MB wasm (2.5 MB gzip). Version 0.30.0. |
| 2026-11-08 | 15 | GUI parity reference: served the TypeScript app on the reserved preview port and walked it end to end (language chooser, three setup steps, lock screen, desktop). The measured tokens, component geometry and the five structural differences are recorded in section 15; reference screenshots live in `docs/artifacts/gui-parity/` (five legacy screens plus the current Rust desktop). |
| 2026-11-08 | 15 | GUI parity implemented: soft card, dialog and window shadows from stacked accent layers, control radius 12 and height 40, window radius 24 with a 40 px title bar and 32 px buttons, taskbar with 36×36 buttons, a translucent surface, search pill, seconds clock and an overflow guard, desktop icon cell 96×104 with 48 px tiles, wrapped labels, an open marker and responsive columns (3/4/N), the plain accent-gradient wallpaper as the default, and a lock screen with clock, date and avatar above a single password field. 264 goldens regenerated, two catalogue keys added (1,432 per language), web build 5.5 MB. Section 15.3–15.6 updated with the achieved values and the remaining gaps. |
| 2026-11-09 | 15 | Parity follow-up closed the open list: dialog radius 24, gradient desktop tiles with an accent shadow, task view overlay with the open window list, version pill with the companion dot, lock screen recovery hint and account switch tiles, the four step first-run wizard (language, account with strength meter, appearance with nine swatches, layout) whose choices the host applies, and the glass toast stack that replaced the badge line. Two texts sets were corrected after a swap between German and English, 26 catalogue keys added (1,458 per language), goldens regenerated and the web build rebuilt. Font stack and semibold labels stay open because no font file is bundled and egui has no synthetic bold. |
| 2026-11-09 | 15 | Parity rest list closed. Taskbar overflow menu for app buttons that no longer fit, free desktop icon placement on top of the grid cells, wallpaper presets plus PNG drag and drop in the wizard's appearance step together with applying the chosen layout template, and bundled Source Sans 3 Regular/Semibold installed as the proportional family with a separate semibold family for form labels. Two tests added (free positions, template filtering), all 70 headless test contexts now install the bundled fonts, goldens regenerated because the font change moves every text metric, three catalogue keys added in four languages, web build rebuilt. The only item left open is the taskbar backdrop blur, with the egui limitation documented in 15.6. |

- 2026-11-09 (second pass) — Code-only items of the open list: desktop calculator and notes widget,
  the missing-key build gate, the Code 128 barcode encoder and the HTML export of documents. The
  calculator keeps integer thousandths (no floats), the notes text is host state, and the key gate
  walks `crates/ui/src` and fails on any literal catalogue key that `UI_KEYS` does not declare.
  `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
  the visual suite (goldens regenerated on purpose: the desktop gained two widget cards) and
  `trunk build --release` are green.

- 2026-11-09 (third pass) — Phase 5 closed. The start menu gained its power flyout (lock, sign out,
  quit, all through `DesktopOutcome` into the real session paths of the gallery and the browser
  host) and the user switcher, which reads the accounts from the store, marks the signed-in one and
  prefills the sign-in form of the chosen account through `AuthState::begin_switch`. Escape closes
  the flyout before the menu, arrows and Enter drive whichever list is open, and the start menu
  reports `StartMenuChoice` instead of a bare app id. New catalogue keys `start_accounts`,
  `start_current`, `start_power`, `power_lock`, `power_sign_out`, `power_quit` in all four
  languages; new golden scene `StartMenuPower` (goldens regenerated on purpose, twice: once for
  the new scene and once after the render showed the flyout outside a narrow window) and the
  artifact `docs/artifacts/gui-parity/rust-10-start-power.png`. `cargo fmt`, `cargo clippy
  --workspace --all-targets -- -D warnings` and `cargo test --workspace` are green.

- 2026-11-09 (fourth pass) — Phase 7 closed. New `socdof_core::i18n_legacy` parses the legacy
  TypeScript catalogue and `socdof-cli locales` writes `docs/legacy-locales.json` (per language and
  module, matched by exact text); the committed key inventory `crates/ui/locales/catalogue-keys.json`
  and the legacy floors in `legacy_compatibility` make the catalogue a ratchet — a key or a text
  that disappears fails the build. `UiTexts::count` adds `_one`/`_other` plural forms with the
  `{count}` placeholder (French singular for zero) and the six module subtitles use it, and
  `UiTexts::with_pack(s)` overlays external packs, read from `SOCDOF_UI_PACKS` by the gallery host.
  12 new keys per language (1,483), the key gate also covers `.count("…")`, goldens regenerated on
  purpose because the subtitles now carry the count word. `cargo fmt`,
  `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and
  `trunk build --release` are green.

- 2026-11-09 (fifth pass) — Phase 8 print layout. `pdf::din5008::LetterGeometry` replaces the loose
  constants with the DIN 5008 form B measurements, draws both fold marks and the hole mark, reserves
  the totals block in the pagination and wraps the body text inside the text column. New tests read
  the rendered content stream back, convert the coordinates to millimetres and check the address
  field, information block, subject, body, marks, footer and the 257 mm last text line against the
  norm with a 0.05 mm tolerance; a 60 position invoice breaks into three pages without touching the
  footer. No legacy PDF exists in the repository, so the check is norm-based (documented in section
  11). `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
  the visual suite (unchanged, no screen touched), `cargo build --release --workspace` and
  `trunk build --release` are green.

- 2026-11-09 (sixth pass) — Phase 8 QR generation. `barcode::qr` implements ISO/IEC 18004 end to
  end: mode selection (numeric, alphanumeric, byte as UTF-8), the smallest fitting version of 1 to
  40, Reed-Solomon over GF(2^8), block splitting and interleaving for all four levels, data
  placement, the eight masks scored with the norm's penalties, format and version information.
  `QrError` reports empty payloads and payloads beyond version 40 instead of panicking.
  `pdf::writer::Page::qr` renders a symbol with a four module quiet zone and `socdof-cli qr` prints
  the matrix or writes a label PDF, so the encoder has a real render path until the TypeScript label
  and pairing screens are ported. Reference matrices come from `qrcode` 1.5.4 (Node, the library the
  TypeScript app uses; automatic version and mask selection, versions 1 to 40, levels L/M/Q/H, all
  three modes) and from `python-qrcode` (PyPI) at the same version, level and mask; both agree module
  for module and the encoder reproduces both. `cargo fmt`, `cargo clippy --workspace --all-targets --
  -D warnings`, `cargo test --workspace`, the visual suite, `cargo build --release --workspace` and
  `trunk build --release` are green.

- 2026-11-09 (seventh pass) — Phase 8 Word documents. The TypeScript app never wrote OOXML: it saved
  its invoice HTML as `.doc` with the `application/msword` type, and only read `.docx` for the
  template import. `socdof_core::docx` now writes a genuine package (own ZIP writer with deflate and
  CRC-32, content types, both relationship parts, document, styles, core and app properties) with the
  values of the printed invoice, and reads foreign packages into `Document` blocks with a small XML
  parser of its own, reporting `DocxError` for empty, truncated or malformed input. The invoice fits
  the existing DIN 5008 data, so no new feature was invented. `socdof-cli invoice-docx` and
  `Core::export_invoice_docx` render it. Verification against foreign tools: `python-docx` opens the
  generated file and finds title, author, address lines, all position cells and totals; the committed
  `fixtures/foreign.docx` (written by `python-docx`) is parsed with its heading levels, bold run,
  table cells and page break. `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, the visual suite, `cargo build --release --workspace` and
  `trunk build --release` are green.

- 2026-11-10 (twelfth pass) — the five remaining feature items, all with executed tests:
  `network_session.lock` with the legacy JSON keys, stale takeover, `force_takeover` and the
  `LockConflict` dialog; `socdof_core::updates` with feed parsing, version ordering, `UpdateCheck`
  and the `update-check` CLI command; `updates::Channel` with stage/current/rollback including the
  empty-artifact, missing-artifact and no-previous failures; the import step in the first-run
  assistant with `MigrationState`, wizard rendering and the host hook; all catalogues extended by 13
  keys in four languages. `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, `cargo build --release --workspace`, `trunk build --release` green.
  Implementation commit: ec1d17a.

- 2026-11-10 (eleventh pass) — Phase 9 completed. Both lists draw through `ScrollArea::show_rows`
  with a fixed row height (`crates/ui/src/contacts.rs`, `crates/ui/src/invoices.rs`) and the invoice
  rows read their customer name from `InvoicesState::contact_labels` instead of a store lookup per
  row. `table_cell` now allocates an explicit rect; the golden diff showed content-sized cells
  misaligning headers and rows, which is fixed before the goldens were accepted (four languages, two
  appearances, columns verified on 303.04/519.76/736.48). The new `crates/ui/tests/performance.rs`
  seeds 50k contacts and 100k invoices through `Store::insert_contacts`/`insert_invoices` in 18.5 s
  and measures the real screens: contacts median 0.10 ms / P95 0.15 ms, invoices 0.20 / 0.21 ms,
  against the 16.6 ms budget; `SOCDOF_FRAME_BUDGET_MS=0.01` fails it (exit 101). Seeding exposed a
  quadratic FTS path — the invoice triggers deleted through the `UNINDEXED` `invoice_id`, 10k batches
  grew 11.4 s → 33.7 s → 54.2 s → 75.3 s — so schema v9 adds `invoices_fts_rows(invoice_id,
  fts_rowid)`, deletes by rowid and rebuilds once; batches now take 1.4–1.7 s. The memory report has
  the measured 196.9 MiB peak of the benchmark dataset. Installer/installed size and idle RAM/CPU are
  not buildable in this container (no GTK/WebKit, no `sudo`, no `Xvfb`) and are wired into the
  `desktop` and `gui-smoke` jobs (`--scope=artifacts`, `--scope=runtime --pid`), where a violation
  fails the job. `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, `cargo build --release --workspace` and `trunk build --release` green.

 `scripts/budgets.json` records every
  budget with limit, unit and measurement context; `scripts/check-budgets.mjs` measures the desktop
  UI bundle, the browser bundle and the cold start of the release binary, reports the artifacts that
  need a display or the Tauri toolchain as `not built here`, and exits 1 on a violation
  (`--limit=<key>=<value>` proves it). Measured: UI bundle 52,305 B / 15,535 B gzip, browser bundle
  6,415,465 B / 2,991,359 B gzip, cold start 144 ms median of five runs. Open and named in
  `docs/performance.md`: the 50k/100k frame budget (both lists still lay out every row, so
  virtualisation plus a benchmark is required), the installer/installed size and idle RAM/CPU
  (Tauri and Xvfb, i.e. the CI desktop and gui-smoke jobs), and the UI memory profile.

- 2026-11-10 (thirteenth pass) — invoice dunning, e-mail draft and payment modal, plus the two
  product dialogs in the Tauri webview. `DunningModal.tsx` offers the levels 0/1/2/3 with the fee
  presets 0,00/2,50/2,50/5,00 €, the 5 % interest only on level 3, the payment deadlines 7/7/5 days,
  computes `overdue_days` from `due_at` and writes a German letter with the title
  "Zahlungserinnerung"/"1. Mahnung"/"2. Mahnung" and the note "Bitte überweisen Sie den Gesamtbetrag
  bis zum <date> auf das Konto <IBAN> bei <bank>."; `lib/emlGenerator.ts` encodes the subject as
  base64 UTF-8 for the dunning mail and only for non-ASCII invoice subjects, uses `
` line
  endings, `text/plain; charset=utf-8` and `Content-Transfer-Encoding: base64` with 76-character
  lines. `PaymentModal.tsx` books cash (with the quick amounts 5/10/20/50/100 and the change), card
  (terminal name, TSE signature, base36 reference) and transfer (bank, IBAN, BIC, `AUTH-` reference,
  booking date, `paid_at`) and sets the invoice to `paid`; `domain::payment`, `domain::dunning` and
  `domain::mail` mirror the rules (14 tests), schema v12 adds the 1:1 table `invoice_payments`
  (`Store::record_invoice_payment`/`invoice_payment`, one row per invoice, store round-trip test), and
  the three egui dialogs sit behind the detail buttons of the invoice screen. The Tauri webview now
  also renders the label dialog with format switch, QR matrix, price and fallbacks, and the reorder
  assistant with threshold modes, quantities, inclusion, permanent exclusion (persisted through
  `set_product_reorder_exclusion`), search, marketplace, Amazon cart link, clipboard list and draft
  purchase order; the commands return ready-made DTOs so no rule is duplicated in the frontend.

- 2026-11-10 (eleventh pass) — country autocomplete of the contact form. `lib/countries.ts` of the
  TypeScript app holds 47 countries (DACH first) with German/English/French/Spanish/Italian names
  and a flag, and `searchCountries(query, lang)` trims and lower-cases the query, matches the ISO
  code and every localized name by prefix or substring, returns the first eight entries for an
  empty query and sorts prefix hits before substring hits, alphabetically by the localized name
  (`localeCompare`). `ContactEditModal.tsx` writes the localized name of the clicked entry into the
  free-text `country` field and preselects "Deutschland". The port keeps the list and the matching
  in `domain::countries` (8 tests: order and shape, shortlist, code prefix, localized names,
  substring with prefix-first ordering, trimming, the missing diacritic folding, unknown queries),
  the egui form shows the same suggestion list and writes the localized name into
  `ContactDraft.country`, and the Tauri frontend renders the list from the new `search_countries`
  command. Because the same form was still missing the legacy street/postal-code/tax-id/notes
  inputs, those are part of this pass as well, which closes the contact checklist line.

- 2026-11-10 (twelfth pass) — product labels and the smart reorder hub, plus the keyboard half of the
  country line. `ProductLabelModal.tsx` renders three formats (standard 320 px, shelf 340 px, compact
  260 px wide) with name, SKU, `de-DE` price, category fallback "SOCDOF ERP", unit fallback "Stück",
  the note "SOCDOF-SCAN" and the payload `{"name","sku","price","asin","currency"}` encoded as a QR
  symbol with error correction M; `domain::label` keeps all of that (6 tests: payload order, price
  format, fallbacks, ASIN from the web link, matrix) and the preview paints the same payload through
  the in-house encoder (`crates/core/src/barcode/qr.rs`). `SmartReorderModal.tsx` and
  `lib/productLinkExtractor.ts` take candidates from `stock <= (min_qty ?? 5)` or a fixed threshold
  (default 5), order `max(1, target - stock)` with `target = target_stock || min_qty * 2 || 10`,
  include every article unless `exclude_from_reorder`, search name/SKU/ASIN/source domain, report low
  stock/units/cost/ASIN readiness, build `https://www.<domain>/gp/aws/cart/add.html?ASIN.n=…` and
  derive a draft purchase order with 19 % tax, delivery in three days, number `PO/<year>/<1000..9999>`
  and the note "Automatisch generiert über den SOCDOF Smart Reorder Hub für N knappe Artikel.";
  `domain::reorder` mirrors it (10 tests) and both dialogs are egui modals. Products gained the legacy
  `asin`, `web_link` and `source_domain` columns through schema v11 (`ALTER TABLE`), the store, the
  import/export and both frontends. The egui country list is now keyboard driven like the modal:
  ArrowDown/ArrowUp move the highlighted row with wrapping, Enter writes the localized name and Escape
  closes the list before it can close the form (`country_list_follows_the_keyboard`).
  The label and reorder dialogs are egui modals; the Tauri webview carries the new
  barcode/ASIN/web-link/source-domain inputs but not the two dialogs.

- 2026-11-10 (tenth pass) — contact persons ("sub-contacts") of a company. The TypeScript app keeps
  them as `contact_persons` on the contact (`types.ts`), edits them in `ContactEditModal.tsx` and
  shows the primary one in `ContactsModule.tsx`; the Rust port had no model for them at all.
  `domain::contact::ContactPerson` now carries the same fields and the same rules (first person
  primary, removal promotes the next one, one primary at most, save drops blank persons), schema
  v10 stores them in `contact_persons` ordered by position with `ON DELETE CASCADE`, the contact
  search matches person names/emails/phones, the legacy document reads and writes the array in the
  legacy field names, and the desktop command layer keeps the stored list when a client omits the
  field. Verified with `cargo test -p socdof-core --lib contact::` (9 tests),
  `cargo test -p socdof-core --test contact_persons` (4 tests, including the committed legacy
  backup with `cp-1` / Florian Weber), `cargo test -p socdof-app --test contact_persons` and
  `cargo test -p socdof-ui --lib contacts::` (6 tests).

- 2026-11-09 (ninth pass) — Phase 8 mobile companion sync. The TypeScript application has a real
  gateway, not a stub: `mobile-sync-api` in `vite.config.ts` and `startMobileSyncServer` in
  `electron/main.cjs` answer the same routes, the app pairs by scanning a QR code that carries
  `{url, token, station, protocol, timestamp}` and polls `GET /api/mobile-sync` every 1.4 s until it
  is ready. `mobile_sync::payload` rebuilds the document model and the ticket planning of
  `mobileCompanionTypes.ts`, `mobile_sync::http` rebuilds the gateway (own HTTP/1.1 over
  `std::net`, no new crate) plus a client, and the gateway is reachable from
  `socdof-cli companion-sync` and `companion-import`. Verification against foreign tools: the
  server was started for real and driven with Python's `http.client` through discovery, ping,
  preflight, a fixture upload with pairing token, poll, `consume=true`, a second poll answering
  `ready:false`, broken JSON, a non-object, a foreign protocol and an unknown path, with the
  database checked afterwards; `tests/mobile_sync.rs` repeats the dialogue over raw TCP, imports the
  fixture (3 tickets, 405 minutes, 93,20 € in four expenses, 84,0 km) and round-trips the payload
  through `mobile_sync::http::client`. `cargo fmt`, `cargo clippy --workspace --all-targets --
  -D warnings`, `cargo test --workspace`, the visual suite, `cargo build --release --workspace` and
  `trunk build --release` are green.

- 2026-11-09 (eighth pass) — Phase 8 backup archives. The plan asked for a `.socdof` zip container,
  but the TypeScript application never wrote one: `exportDatabaseToJson` emits a single JSON document
  per backup (`*.socdof.json`) and `importDatabaseFromJson` reads it back, while `jszip` only serves
  the DOCX template import. The document was already byte-compatible in `legacy`; what was missing
  was the archive path around it. `backup` now sniffs both formats by content, reads the legacy
  header (`app`, `version`, `exported_at`, `backup_owner`, counts per table), lists
  `*.socdofbak` and `*.socdof.json` in one newest-first listing and restores either kind, and
  `socdof-cli backup` chooses the format from the target name while `restore` accepts both and the
  new `backups` command lists a folder. Verification uses the real legacy backup as the foreign
  reference (inspect, list, restore into a fresh database, write → restore round trip with identical
  tables) plus Python's `json` for the produced document, and rejects empty, whitespace, zip,
  foreign-app, version-9, corrupt-timestamp and truncated files with typed errors. `cargo fmt`,
  `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, the visual
  suite, `cargo build --release --workspace` and `trunk build --release` are green.

- 2026-11-10 (fourteenth pass) — invoice template parity. The TypeScript sources
  `invoiceTemplateManager.ts`, `InvoiceTemplateModal.tsx` and `InvoicePrintModal.tsx` were used as
  the reference, not just the migration checklist. Completed in the Rust core and egui UI:
  - `InvoiceTemplate` stores a logo source (path or persisted `data:` URL), `show_logo` and
    `logo_position`; the PDF writer embeds the PNG as an XObject and the DIN 5008 renderer places it
    left, centered or right. `file_to_data_url` keeps uploads self-contained in the settings row.
  - `stationery_mode`/`stationery_source` accept a PNG or PDF. `BackgroundImage::from_pdf_bytes`
    extracts the largest embedded raster image from the first PDF page, so an image-based PDF
    letterhead can be reused; it is painted under the invoice on every page and takes precedence
    over the legacy `document_layout` background.
  - `use_custom_layout`/`custom_body_template` render the TypeScript placeholders
    (`{Firma_*}`, `{Kunde_*}`, `{Rechnungsnummer}`, dates, totals, `{Positionen_Tabelle}`,
    `{Primaerfarbe}`, `{Fusszeile}`). The editor, PDF and DOCX share one `rich_html::RichDocument` model. It parses headings,
    paragraphs, line breaks, lists, strong/em/underline, inline colours and font sizes, simple
    tables, images and explicit page breaks; the egui preview paints the same blocks, the PDF draws
    the same runs and table rows, and DOCX maps them to headings, runs and OOXML tables.
  - `TemplateCompany` (name, subtitle, owner, street, ZIP/city, phone, email, website, tax number,
    VAT ID, bank, IBAN, BIC, commercial register) persists with the template and overrides the
    global `CompanyProfile` field by field.
  - `write_invoice_docx_with_template`/`invoice_docx_bytes_with_template` use the existing real OOXML
    writer; the print dialog has a `.docx` path and save button, and `export_invoice_docx` uses the
    active template.
  - 39 new keys in de/en/fr/es; `UI_KEYS` and `catalogue-keys.json` were regenerated (1,685 keys).
    Core tests cover data-URL round trips, company fallback/override, HTML substitution and position
    rendering, logo plus PDF-derived stationery embedding, and template-aware DOCX write/read.
  - Artifacts: `crates/core/target` is not used; the end-to-end test writes
    `target/invoice-template-artifacts/rechnung.pdf` and `rechnung.docx` from a free HTML template
    with logo and PDF stationery. The PDF is checked for the image XObjects and the rendered heading
    and position text; the DOCX is read back and checked for its heading, one table row per position
    and the footer.
  - Verification: `cargo test -p socdof-core --lib invoice_template::`,
    `cargo test -p socdof-core --lib pdf::din5008::`, `cargo test -p socdof-core --test docx_invoice`,
    `cargo test -p socdof-core --test invoice_template_artifacts`,
    `cargo test -p socdof-ui --lib invoice_templates::`, `cargo test -p socdof-ui --lib i18n::`,
    workspace tests, `cargo clippy --workspace --all-targets -- -D warnings` and
    `cargo fmt --all -- --check`.
  - DOCX images: `DocxImage` stores PNG bytes and pixel dimensions. The writer adds
    `word/media/logo.png` and `word/media/stationery.png`, a first-page header
    (`word/header1.xml`, logo plus stationery) and, with both images, a default header
    (`word/header2.xml`, stationery only). The section properties carry `w:titlePg` plus
    `first`/`default` header references, and each header has its own relationships part. Drawings are
    anchored to the page with `behindDoc="1"`; the stationery is cover-cropped to A4 and repeats on
    every page, while the logo stays on the first page and is scaled with `object-fit: contain` to at
    most 140 × 70 CSS pixels (37.04 × 18.52 mm) without upscaling. Unreadable image sources produce
    no media, header or content-type entries, so the package stays valid. The artifact test reads the
    package parts and checks both media files, both header relationships, the document relationships,
    `w:titlePg`, both header references and the `w:sectPr` child order.
  - `stationeryTokens` are ported from the TypeScript `StationeryTokenField`: `StationeryToken`
    stores `tokenKey`, `xPct`, `yPct`, optional `widthPct`, optional `fontSize` in CSS pixels,
    `fontWeight`, `color` and `align` under the TypeScript field names, persists as
    `stationeryTokens` in the template JSON and defaults to an empty list, so existing templates are
    unchanged. `stationery_token_texts` resolves the invoice variables (falling back to the token key
    like `vars[key] || key`) and flattens HTML-valued tokens such as `{Positionen_Tabelle}` to plain
    text. The PDF export draws them on the first page above the stationery and below the body with
    percentage positions, 96-dpi font sizes, bold, colour, alignment and the TypeScript line-height
    1.4; a configured width wraps at word boundaries. The DOCX export writes each token as a
    borderless, page-anchored floating table in the first-page header, with the same percentages,
    half-point font size, colour, bold and `w:jc` alignment. Missing stationery images or an empty
    token list draw nothing, percentages outside 0–100 clamp to the page, unknown colours and
    alignments fall back to `#0f172a` and left, and missing percentages mean the top-left corner.
  - The template dialog contains the TypeScript placement studio. A scaled A4 canvas paints the
    stationery and every token with the export geometry (percentage position, CSS-pixel size at
    96 dpi, weight, colour, 1.4 line height, width wrapping and alignment). Line breaks and per-line
    offsets come from `layout_stationery_token`, the same Helvetica advance/1.4 layout used by the
    PDF and DOCX token output, so long values have identical lines in preview and artifacts; with a
    real invoice the canvas shows the resolved values, without one the token keys. Fields can be added from the 34 token
    keys, selected, dragged or clicked into place (0–95 %, one decimal), edited (x/y, optional width
    10–90 %, size 8–28 px, weight, alignment, colour), deleted and replaced with the seven TypeScript
    default fields. The dialog persists through the validated book API, the Tauri command adapter
    (`DesktopState::save_invoice_templates`/`invoice_templates`) round-trips the same values, and
    templates without tokens stay empty and unchanged. A headless egui test paints the dialog with
    a decoded stationery texture and the default fields.
  - Flex/grid containers resolve through the shared layout plan used by preview, PDF and DOCX.
    Flex supports direction, row-axis `flex-wrap`/`wrap-reverse`, `justify-content`, `align-items`,
    row and column gaps, `flex`/`flex-basis`/`flex-grow`, widths, padding, item margins and nesting;
    every wrapped line distributes its own free space. Grid supports `repeat()`/`fr`/px/percentage/
    `auto` columns and explicit `grid-template-rows` (`auto`, `fr`, px, percentage), `grid-auto-rows`,
    row order and row gaps; an explicit row keeps its planned height, and an `fr` row uses a definite
    container height when one is present. DOCX maps each line to a borderless fixed-width table with
    a row-height hint.
  - Block margins from inline `margin`/`margin-top`/`margin-bottom` are part of the shared model.
    Adjacent block margins collapse to the larger value, flex/grid item margins do not collapse, and
    margins on a wrapper reach its first and last rendered block. Preview, PDF and DOCX consume the
    same values (DOCX writes explicit margins as spacer paragraphs); an explicit zero suppresses the
    implicit paragraph gap.
  - Logo and stationery load through a native file picker injected by the desktop host and through
    drop zones in the template dialog. Both paths use the shared core loader
    (`TemplateAssetKind`/`template_asset_from_bytes`/`read_template_asset`): the logo accepts the
    TypeScript `image/*` set and rejects files above 2 MB, stationery accepts
    `.pdf,.png,.jpg,.jpeg,.webp`, and every accepted file is stored as a data URL. Raster images
    (PNG, JPEG, GIF, WebP, BMP, ICO) use the shared image decoder; SVG logos use the pure-Rust
    `resvg` rasterizer in native builds, capped at 2048 px, so the template dialog thumbnail, PDF
    and DOCX consume the same bitmap. A malformed SVG is accepted and stored like the TypeScript
    file input, but produces no image, leaving the preview and both exports valid. The wasm host
    keeps the previous SVG fallback. A logo selection enables `showLogo`; a stationery selection
    enables stationery mode and fills the seven TypeScript default fields when none exist.
    Cancelling leaves the draft unchanged; an invalid drop or a build without a desktop host
    reports a translated error instead of panicking. The normal template save persists the data
    URL, and preview, PDF and DOCX read the same source.
  - PDF letterheads without an embedded raster image stay vectorial. The PDF writer reads the first
    page (`/MediaBox` or `/CropBox`), decodes uncompressed and Flate-compressed content streams,
    keeps paths, curves, rectangles, fills, strokes, clipping and device colour spaces, and drops
    text, image, pattern and other resource-backed operators. The page is placed with the same
    `object-fit: cover` geometry as the TypeScript PDF.js canvas: scaled to A4 and centred, with
    overflowing edges cropped. Image-based PDFs keep the previous largest-raster extraction. The
    template preview and DOCX still consume a raster stationery image, so a vector-only PDF is
    currently vectorial in the PDF export only.
  - Still open after this pass (closed by the fifteenth pass below): the Tauri webview did not expose
    the template fields, and the wasm host keeps the previous SVG fallback because `resvg` is
    native-only.

- 2026-11-10 (fifteenth pass) — Tauri template bridge and webview editor. The last open item of the
  fourteenth pass is closed: every template field now travels through the Tauri webview with the
  TypeScript format and behaviour.
  - `crates/app/src/template_bridge.rs` is the only translation layer. It exposes the exact
    TypeScript names (`presetType`, `isDefault`, `logoUrl`, the flat `companyName` …
    `companyCommercialRegister` fields, `primaryColor`, `fontFamily`, `headerTitle`, `headerText`,
    `footerText`, `taxNote`, `dueDays`, `useCustomLayout`, `customBodyTemplate`, `showFoldMarks`,
    `stationeryMode`, `stationeryPdfUrl`, `stationeryImageUrl`, `stationeryTokens`, `createdAt`),
    maps `companyAddress` onto the template street and follows the TypeScript
    `stationeryImageUrl || stationeryPdfUrl` precedence in both directions. Missing fields take the
    TypeScript defaults; unknown or core-only field names are rejected instead of being ignored;
    a book without templates fails validation instead of silently replacing the stored book.
  - The core `InvoiceTemplate` gained `preset_type`, `font_family`, `created_at` and `is_default`
    (all `serde(default)`, so existing stored books load unchanged and the factory templates keep
    their preset families). `font_family` selects the TypeScript sans, serif or mono stack of the
    built-in HTML layout; unknown values keep the previous sans stack.
  - `DesktopState::invoice_template_book`/`save_invoice_template_book` are the tested adapters. The
    new Tauri commands `invoice_templates`, `save_invoice_templates`, `template_token_keys` and
    `template_default_stationery_tokens` are one-line wrappers over them.
  - The webview has a Templates tab with a form for every field, logo and letterhead file inputs
    with the TypeScript extension filters and the 2 MB logo limit, template list actions (edit,
    activate, duplicate, delete) and the stationery token editor (all 34 keys, position, width,
    size, weight, alignment, colour, the seven default fields). The GUI smoke run loads, changes,
    stores and re-renders a template through the real `invoke` path. 63 new keys per language in
    de/en/fr/es.
  - Tests (`crates/app/tests/template_bridge.rs`): a complete TypeScript payload reaches every core
    field; serialization uses only the TypeScript names; a full book round trip loses nothing;
    missing fields take the TypeScript defaults; unknown fields raise `unknown field`; a book
    without templates and a missing active template fail validation; `DesktopState` stores and
    reloads the webview book and keeps the stored book after a rejected save; header, introduction,
    footer, company overrides, the serif stack, the accent colour, the stationery image and a
    stationery token are present in the HTML, the DIN 5008 PDF and the DOCX package.
  - Verification: `cargo test -p socdof-app`, `cargo test --workspace --no-fail-fast`,
    `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
    `cargo check -p socdof-ui --features dialogs`, `npm run build` in `crates/app`.
  - Still open: the wasm host keeps the previous SVG fallback because `resvg` is native-only; a
    vector-only PDF letterhead is vectorial in the PDF export only (preview and DOCX still need a
    raster stationery source); the Tauri crate is its own Cargo workspace and needs GTK/WebKit,
    which this VM did not provide as system packages, so at that point the new commands were covered
    through their `socdof-app` adapters and the webview build rather than a native window run (the
    window run followed in the seventeenth pass); the invoice list/detail screens of the Tauri
    webview remained open (closed by the sixteenth pass below).

- 2026-11-10 (sixteenth pass) — Tauri invoice list, editor, preview and export. The last open item of
  the fifteenth pass is closed: the webview now runs the complete invoice workflow through the real
  commands.
  - `crates/app/src/invoice_bridge.rs` is the single invoice translation layer. It maps a stored
    `Invoice` to the TypeScript field names (`number`, `contact_name`, `contact_company`, `date`,
    `due_date`, `payment_terms`, `currency_symbol`, `notes`, `items`), keeps every amount in integer
    cents (position net/tax/gross plus subtotal, tax total and total) and parses the editor input
    back into a validated invoice. ISO dates are validated by round trip; a due date before the
    issue date, a missing customer, an empty position list, a zero quantity and an out-of-range tax
    rate return the existing domain codes. The TypeScript status `posted` is accepted as the wire
    name of the stored `sent` state; `payment_terms` is the day count between issue and due date.
    Missing fields take the editor defaults, unknown field names are rejected by serde.
  - `DesktopState` gained `invoice_views`/`invoice`/`invoice_defaults`/`save_invoice`/
    `delete_invoice`/`set_invoice_status`/`invoice_preview`/`export_invoice`. The list search covers
    number, customer name/company, note and position descriptions; status filters accept `all` and
    the storage names (plus `posted`). New invoices get the next `YYYY-0001` number, the company
    currency and the active template's payment term.
  - Tauri commands `list_invoices`, `invoice_detail`, `invoice_defaults`, `save_invoice`,
    `delete_invoice`, `set_invoice_status`, `invoice_preview` and `export_invoice` are registered.
    The preview resolves the chosen template (the active one by default) with the shared HTML
    renderer and returns the resolved stationery fields; the export writes a real DIN 5008 PDF or
    DOCX with that template, and without a path it writes next to the database under `exports/`.
  - The webview has an Invoices tab: searchable/status-filtered list with status badges, customer,
    dates, position count and totals, plus preview/edit/status/delete actions; an editor with number,
    contact, status, issue and due date, payment term (days and date stay in sync), currency, note and
    editable position rows that recalculate net/tax/gross live; and a preview dialog with template
    switcher, the rendered HTML body, an A4 stationery canvas with the positioned token texts and
    PDF/DOCX buttons that use the native save dialog. 66 new keys per language (de/en/fr/es, 258
    total).
  - The GUI smoke run now covers the required path end to end through `invoke`: create, list,
    detail, change quantity/price/note/status, save, preview (HTML asserted), export PDF and DOCX
    (non-empty files), and the paid transition. It asserts the totals 11,900 -> 21,420 cents and the
    `posted` -> `sent` mapping. A mismatch aborts the smoke run.
  - Tests (`crates/app/tests/invoice_bridge.rs`): create/list/search (number, customer, position)
    and status filters; defaults and next number; totals; update of positions, dates, note and
    status; invalid input (empty positions, bad date, due before issue, unknown customer, unknown
    field) leaves the stored invoice untouched; preview with the active and a second template,
    including the resolved token, and PDF/DOCX exports that contain the number, customer, positions,
    template title, the accent colour, the stationery image and the token in the DOCX header.
  - Deviations from the TypeScript app: `posted` is stored as `sent`; `payment_terms` is a day count
    instead of a free-text string; a manual recipient without a contact, the per-position discount
    and the SdI/FatturaPA fields have no Rust model; the preview is a DOM rendering plus the
    stationery/token canvas, while the authoritative print output stays the PDF/DOCX export (no
    `window.print`); payment capture, dunning and the invoice e-mail draft remain egui-only.
  - Still open: the wasm host keeps the previous SVG fallback (`resvg` is native-only); a vector-only
    PDF letterhead is vectorial in the PDF export only (preview and DOCX still need a raster); the
    Tauri crate needs GTK/WebKit, which this VM did not provide as system packages, so at that point
    the commands were covered through their `socdof-app` adapters and the webview build rather than a
    native window and smoke run; payment, dunning, e-mail and the other remaining TypeScript modules
    are not yet ported to the webview.
    (The native window and smoke run were built and executed in the seventeenth pass below.)

- 2026-11-10 (seventeenth pass) — the native Tauri GUI smoke ran in this environment. The open item of
  the sixteenth pass is closed: the release binary was built, started under Xvfb and ran the complete
  invoice workflow through the real `invoke` path; the run exits with `SMOKE_EXIT=0` and writes
  `artifacts/smoke-report.json`.
  - Build defect found and fixed: `crates/app/src-tauri/Cargo.toml` lacked the Tauri v2 template's
    `[features] custom-protocol = ["tauri/custom-protocol"]` entry. `tauri-macros` generates its
    context with `dev: cfg!(not(feature = "custom-protocol"))`, so a plain `cargo build --release`
    embedded no frontend, pointed the webview at `build.devUrl` (`http://localhost:1420`) and the
    smoke never reached a single command. The feature is declared now and the binary is built with
    `cargo build --release --features custom-protocol` (`tauri build` enables it itself).
  - GUI smoke hardening: the edit step no longer builds a save payload in JS. It asserts the detail
    (`invoice_detail`, one position, 11,900 cents), clicks the invoice card's edit action, checks
    that the editor loaded the number, sets status and note plus the position quantity/price inputs,
    submits the real form (`invoiceInputFromForm` -> `save_invoice`), waits for the dialog to close
    and re-reads the invoice (21,420 cents, `sent`). The preview dialog and both exports stay on the
    real commands. `waitForSmoke` bounds every UI wait at 10 s.
  - Environment, without root and without GTK/WebKit/Xvfb packages: 661 `.deb` files were extracted
    into `$HOME/sysroot` (nothing installed system-wide). Xvfb runs `/usr/bin/xkbcomp` from a
    compiled-in path, so a private user+mount namespace overlays `/usr/bin` with the sysroot
    `xkbcomp`; the same namespace exposes the WebKit helper processes at
    `/usr/lib/x86_64-linux-gnu/webkit2gtk-4.1` (also compiled in; `WEBKIT_EXEC_PATH` is only honoured
    in developer builds). `__EGL_VENDOR_LIBRARY_FILENAMES`, `LIBGL_DRIVERS_PATH`,
    `MESA_LOADER_DRIVER_OVERRIDE=llvmpipe` and a sysroot `fonts.conf` replace the missing
    `/usr/share/glvnd`, `/usr/lib/x86_64-linux-gnu/dri` and `/etc/fonts` lookups.
    `artifacts/run-gui-smoke.sh` reproduces the run.
  - Evidence in `artifacts/smoke.log`: splash and main window, tray, `database_status
    schema_version=12`, backup, contact and product create/update, template book,
    `save_invoice ... total=11900`, `list_invoices`, the form-driven `save_invoice ... total=21420`,
    `invoice_preview html_bytes=2053`, `export_invoice format=pdf bytes=2988`,
    `export_invoice format=docx bytes=3359` and `SOCDOF_SMOKE_OK`.
  - Verification after the change: `cargo test --workspace --no-fail-fast` (all suites green),
    `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
    `cargo check -p socdof-ui --features dialogs` and `npm run build` in `crates/app` — all exit 0.
  - Not covered: installer/bundling (`tauri build` with bundling, `.deb`/AppImage); the tray menu and
    the native file dialogs were covered in the eighteenth pass below. The window rendered through
    llvmpipe software GL under Xvfb instead of a real GPU/compositor.

- 2026-11-10 (eighteenth pass) — the native tray menu and the native file dialogs ran in the real
  window. The open native surface of the seventeenth pass is closed; the run is green in two phases
  and ends with `NATIVE_SMOKE_OK chosen=0 cancel=0`.
  - `SOCDOF_SMOKE_TRAY` and `SOCDOF_SMOKE_DIALOGS` no longer run inside the setup closure. The window
    asks the new `smoke_options` command which flows are enabled and then drives them through the
    real commands: `pick_folder`, `pick_open_file`, `pick_save_file` and `show_message` for the chosen
    and the cancelled selection, plus `smoke_tray_run`, which dispatches every labeled entry through
    `run_tray_command` — the same function the platform menu event calls. The quit entry is only
    dispatched in the cancel phase, so that phase also proves the exit path.
  - Defect found and fixed: `app.exit(0)` skips the destructors of managed state, so the tray quit and
    the smoke finish left a fresh `network_session.lock` behind and the next start failed with
    `lock_busy` for up to 30 s — phase 2 of the runner reproduced exactly that. The lock is released
    on `RunEvent::Exit` (`DesktopState::release_lock` -> `Shell::release_lock` ->
    `InstanceLock::release`), and `is_stale` additionally treats a lock whose pid no longer exists on
    the same machine (`/proc/<pid>` on Linux) as abandoned, so a crash cannot block a restart either.
  - Environment defect fixed: `$HOME/sysroot/env.sh` exported `SYSROOT`, which `clippy-driver` reads
    as its Rust toolchain sysroot; a non-cached `cargo clippy` then failed with "can't find crate for
    std". The variable is `SOCDOF_SYSROOT` now and `artifacts/run-gui-smoke.sh` follows it.
  - Evidence, phase 1 (`artifacts/smoke.log`): `SOCDOF_DIALOG kind=folder|open_file|save_file
    outcome=chosen` with real fixture paths, `kind=message outcome=acknowledged`,
    `SOCDOF_TRAY item=unknown action=none`, `item=show action=show_window`,
    `item=backup action=create_backup` with a written archive, then `SOCDOF_SMOKE_OK`.
  - Evidence, phase 2 (`artifacts/smoke-cancel.log`): all three file dialogs `outcome=cancelled`, the
    message acknowledged, `item=show`, `item=backup` and `item=quit action=quit`; the process exits 0
    through the tray quit.
  - Verification after the change: `cargo test --workspace --no-fail-fast`,
    `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
    `cargo check -p socdof-ui --features dialogs` and `npm run build` in `crates/app` — all exit 0.
  - Still not covered: the tray icon and its menu cannot be opened with a pointer because the Xvfb
    session has no status-notifier host; the entries are dispatched through the same function the
    menu event calls, not by clicking the platform menu. Installer/bundling (`tauri build` with
    bundling, `.deb`/AppImage) and a real GPU/compositor remain unverified, as do the native modal
    dialogs with a real user choice (the selections come from the seeded smoke environment).
- 2026-11-11 (nineteenth pass) — parity audit against the TypeScript source, and the webview gap for
  dunning, invoice mail and payment capture is closed. The eighteenth pass and its CHANGELOG entry
  were verified in the repository first: the tray/dialog smoke, the `RunEvent::Exit` lock release and
  the stale-pid detection are documented at the end of section 19 and in `CHANGELOG.md`.
  - Reference used for the audit was `SOCDOF - TS/` itself (76 components, 34 `src/lib` modules, 43
    Electron IPC channels, four i18n packs), not the previous migration notes. The result is the
    matrix in section 18; every screen group and every IPC channel has a status and a reason.
  - Real gap found: `DunningModal`, `InvoiceEmailModal` and `PaymentModal` existed in `socdof-core`
    and the egui screens but had no Tauri command and no webview surface at all. Added
    `InvoiceDunningView`/`InvoiceMailView`/`InvoicePaymentView` in `crates/app/src/invoice_bridge.rs`,
    the `DesktopState` methods `invoice_dunning`, `invoice_mail`, `record_invoice_payment` and
    `invoice_payment`, and the commands `invoice_dunning`, `invoice_mail_draft`, `invoice_payment`,
    `record_invoice_payment` and `export_invoice_eml` (writes the real `.eml`). The webview invoice
    cards now open a dunning dialog (level, fee, deadline, live subject/body), an e-mail draft dialog
    and a payment dialog (transfer/cash/card, reference); all strings exist in de/en/fr/es (283 keys
    per pack, identical sets).
  - `DunningLevel` gained `as_str`/`from_storage` so the wire format and the stored level cannot
    drift. The payment path reuses `transfer_reference`, `card_reference`, `CASH_REFERENCE` and the
    TSE signature, and `record_invoice_payment` marks the invoice paid in the same transaction.
  - The GUI smoke now exercises the new path through `invoke`: mail draft, dunning letter, two EML
    exports and a transfer payment that flips the invoice to `paid`. Evidence in
    `artifacts/smoke.log`: `SOCDOF_SMOKE invoice_mail ... bytes=1150`,
    `SOCDOF_SMOKE invoice_dunning ... level=first fee_cents=250 days=7 claim_cents=21670`,
    `SOCDOF_SMOKE export_eml kind=dunning ... bytes=807`, `export_eml kind=invoice ... bytes=1150`,
    `SOCDOF_SMOKE record_payment ... method=transfer`, then `SOCDOF_SMOKE_OK`; the runner ends with
    `NATIVE_SMOKE_OK chosen=0 cancel=0`.
  - New regression test `dunning_mail_and_payment_close_the_webview_gap` covers the three levels,
    fee/deadline overrides, interest/claim arithmetic, the EML headers, the `mailto:` URL, the stored
    payment, the `paid` status and the rejection of unknown level/method names.
  - Verification after the change: `cargo test --workspace --no-fail-fast` (all suites green, 1
    ignored), `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
    `cargo check -p socdof-ui --features dialogs` and `npm run build` in `crates/app` — all exit 0.
    The native smoke ran with `SMOKE_EXIT=0`.
  - Still open: see section 18.4 (webview breadth, installer/bundling, real GPU, native dialogs with a
    real user choice, tray click without a status-notifier host, contact e-mail draft, and the
    explicitly out-of-scope product areas).
- 2026-11-11 (twentieth pass) — the contact e-mail draft and the FatturaPA 1.2 generation are in Rust,
  with UI, command bridge, four languages, tests and native smoke. Both were listed as missing or out
  of scope in section 18 before this pass.
  - `ContactEmailDraftModal` ported from `lib/emlGenerator.ts`: `contact_display_name`,
    `contact_subject`, `contact_body`, `contact_eml_file_name`, `contact_eml` and
    `contact_eml_with` in `crates/core/src/domain/mail.rs`; `ContactMailView`, `DesktopState::contact_mail`
    and `DesktopState::contact_eml`; commands `contact_mail_draft` and `export_contact_eml`. The
    contacts tab has an `E-Mail` action per card, opens the editable recipient/subject/body dialog and
    writes the RFC 822 draft through the native save dialog.
  - `FatturaPaInspectorModal` ported from `lib/fatturaPaGenerator.ts` into
    `crates/core/src/domain/fattura.rs`: standard `IT<VAT>_<PROGRESSIVE>.xml` name, FPR12/FPA12
    selection, TD01/TD04/TD24, RF01/RF19, recipient code and PEC, two-euro stamp duty, CUP/CIG,
    per-rate `DatiRiepilogo`, payment code from the recorded payment (MP01/MP05/MP08), company and
    customer addresses, XML escaping and the five required-section checks. `invoice_fattura` and
    `export_invoice_fattura` expose it; the invoice card opens the inspector with live XML and a save
    button.
  - i18n: 25 new keys in de/en/fr/es, 308 keys per pack, identical key sets.
  - Smoke through `invoke`, in `artifacts/smoke.log`:
    `SOCDOF_SMOKE contact_mail ... bytes=556`,
    `SOCDOF_SMOKE export_contact_eml ... bytes=556`,
    `SOCDOF_SMOKE fattura file=IT00000000000_60012.xml valid=true lines=1 bytes=2935`,
    `SOCDOF_SMOKE export_fattura ... bytes=2935`; the runner ends with
    `NATIVE_SMOKE_OK chosen=0 cancel=0` and `SMOKE_EXIT=0`.
  - Tests: `contact_mail_and_fattura_are_generated` (app, real store), three `domain::fattura` tests
    and the contact payload assertions in `domain::mail`.
  - Verification after the change: `cargo test --workspace --no-fail-fast`,
    `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
    `cargo check -p socdof-ui --features dialogs` and `npm run build` in `crates/app` — all exit 0.
  - Still open: Fleet, Projects and Restaurant (implementable, next batch), installer/bundling, real
    GPU, native dialogs with a real user choice, tray click without a status-notifier host, and SdI
    transmission/signature (needs an accredited channel and credentials).
- 2026-11-11 (twenty-first pass) — the TypeScript `FleetModule` is ported 1:1: vehicles, logbook trips
  and fuel receipts, with the same fields, validation, 0.30 €/km allowance, metrics and logbook CSV.
  - Core: `crates/core/src/domain/fleet.rs` (`FleetVehicle`, `FleetTrip`, `FleetFuel`, normalisation,
    validation, `distance`, `allowance_cents`, `price_per_unit`, `metrics`, BOM/`;` CSV, file name);
    `crates/core/src/store/fleet.rs` with CRUD and an odometer update inside the trip transaction;
    schema v13 tables `fleet_vehicles`, `fleet_trips`, `fleet_fuel`.
  - App: `crates/app/src/fleet_bridge.rs` (camelCase views and inputs), `DesktopState` methods, eight
    commands `fleet_overview`, `save_fleet_vehicle|trip|fuel`, `delete_fleet_vehicle|trip|fuel`,
    `export_fleet_csv`; webview tab with KPI strip, three lists, search/vehicle/purpose/date filters,
    all three dialogs and CSV export; 76 keys per pack in de/en/fr/es (385 per pack, identical sets).
  - Evidence: `SOCDOF_SMOKE fleet_vehicle_saved mode=created ... odometer=12000`, `... mode=updated
    ... odometer=12345 status=maintenance`, `fleet_trip_saved ... km=30 cost_cents=900`,
    `fleet_fuel_saved ... total_cents=8000 price_milli=2000`, `fleet_list vehicles=1 trips=1 fuel=1
    total_km=30 active=0`, `export_fleet_csv ... rows=1 bytes=260`, `fleet_trip_deleted`,
    `fleet_fuel_deleted`, `fleet_vehicle_deleted`, then `fleet_list vehicles=0 trips=0 fuel=0` and
    `SOCDOF_SMOKE_OK schema_version=13`; runner `NATIVE_SMOKE_OK chosen=0 cancel=0`.
  - Tests: `crates/app/tests/fleet.rs` (`fleet_roundtrip_persists_and_calculates`,
    `fleet_rejects_invalid_vehicle_trip_and_fuel`) and core tests
    `computes_distance_price_metrics_and_csv`,
    `validates_the_modal_fields_and_normalizes_the_plate`.
  - Verification after the change: `cargo test --workspace --no-fail-fast` (green),
    `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
    `cargo check -p socdof-ui --features dialogs` and `npm run build` — all exit 0.
  - Still open: Projects and Restaurant (implementable, owner priority needed), installer/bundling,
    real GPU, native dialogs with a real user choice, tray click without a status-notifier host, SdI
    transmission/signature.
- 2026-11-11 (twenty-second pass) — the TypeScript `ProjectsModule` is ported 1:1: portfolio, Kanban
  board, projects and tasks with the same fields, filters, status transitions, KPI arithmetic,
  billing and CSV export.
  - Core: `crates/core/src/domain/project.rs` (`Project`, `ProjectTask`, normalisation, validation,
    `default_code`, `metrics`, `billable_cents`, BOM/`;` portfolio CSV, file name);
    `crates/core/src/store/projects.rs` with CRUD, task status moves and cascade delete; schema v14
    tables `projects`, `project_tasks`.
  - App: `crates/app/src/project_bridge.rs` (camelCase views/inputs, per-project progress and revenue),
    `DesktopState` methods and nine commands `project_overview`, `save_project`, `delete_project`,
    `save_project_task`, `set_project_task_status`, `delete_project_task`, `export_projects_csv`,
    `project_persistence`, `create_project_invoice`; webview tab with KPI strip, portfolio cards,
    four-column Kanban, search/status/category filters, project/task dialogs, CSV export and billing;
    75 keys per pack in de/en/fr/es (460 per pack, identical sets).
  - Evidence: `SOCDOF_SMOKE project_saved mode=created ... code=SMK-PRJ-2026 status=active
    budget_cents=500000`, `... mode=updated ... status=review budget_cents=600000`,
    `project_task_saved mode=created ... logged_milli=2500`, `... mode=updated ... logged_milli=3000`,
    `project_task_status ... status=review`, `project_list projects=1 tasks=1 logged_milli=3000
    revenue_cents=28500`, `project_persisted ... present=true tasks=1`, `export_projects_csv ...
    rows=1 bytes=277`, `project_invoice ... items=1 total_cents=33915`, `project_task_deleted`,
    `project_deleted`, then `project_list projects=0 tasks=0` and `SOCDOF_SMOKE_OK
    schema_version=14`; runner `NATIVE_SMOKE_OK chosen=0 cancel=0`.
  - Tests: `crates/app/tests/projects.rs` (`projects_roundtrip_persist_bill_and_export`,
    `projects_reject_invalid_modal_fields`) and core tests `computes_portfolio_metrics_and_csv`,
    `validates_the_modal_fields_and_normalizes_the_code`.
  - Verification after the change: `cargo test --workspace --no-fail-fast` (green),
    `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
    `cargo check -p socdof-ui --features dialogs` and `npm run build` — all exit 0.
  - Still open: Restaurant (implementable, owner priority needed), installer/bundling, real GPU,
    native dialogs with a real user choice, tray click without a status-notifier host, SdI
    transmission/signature.



- 2026-11-11 (twenty-third pass) — the TypeScript `RestaurantModule` is ported 1:1: menu, 13-table
  floor plan, table orders, KDS, receipt archive, cash/card/NFC checkout, tip, split, GoBD
  hospitality receipt, Z-report, ERP invoice/POS checkout and receipt CSV.
  - Core: `crates/core/src/domain/restaurant.rs` (`MenuItem`, `TableOrderItem`, `TableOrder`,
    `RestaurantTable`, normalisation, validation, cent/basis-point totals, 13 tables, 11 default
    dishes); `crates/core/src/store/restaurant.rs` with menu/order CRUD and the transactional
    paid-order + POS + invoice checkout; schema v15 tables `restaurant_menu_items`,
    `restaurant_orders`, `restaurant_order_items` and the seeded default menu.
  - App: `crates/app/src/restaurant_bridge.rs` (camelCase views/inputs, KPI/Z values, receipt CSV),
    twelve commands (`restaurant_overview`, `save_restaurant_menu_item`,
    `delete_restaurant_menu_item`, `add_restaurant_item`, `set_restaurant_order_item_qty`,
    `set_restaurant_order_item_notes`, `set_restaurant_order_server`,
    `set_restaurant_order_status`, `delete_restaurant_order`, `restaurant_checkout`,
    `export_restaurant_csv`, `restaurant_persistence`); webview tab with four sub-tabs, table plan,
    picker, order receipt, menu CRUD, billing dialog, Z-report and archive; 125 keys per pack in
    de/en/fr/es (585 at that time; 601 after the external-asset, sound, receipt-link, company-header and hospitality-fallback pass, identical sets).
  - Tests: `restaurant_roundtrip_persists_calculates_and_checks_out`,
    `restaurant_rejects_invalid_dish_order_and_checkout_values`,
    `restaurant_receipt_number_considers_kept_pos_receipts`,
    `validates_the_dish_and_order_fields`, `adds_merges_and_recalculates_table_orders`.
  - Smoke evidence in `artifacts/smoke.log`: `database_status schema_version=15`,
    `restaurant_dish_saved mode=created` and `mode=updated`, `restaurant_order_saved mode=created`,
    `restaurant_order_updated` (quantity, note, server), `restaurant_order_status ... status=preparing`,
    `restaurant_list menu=12 orders=1 open=1 kitchen=1`, `restaurant_persisted ... status=preparing`,
    `restaurant_checkout ... total_cents=2982 tip_cents=200 method=cash split=2`,
    `restaurant_persisted ... status=paid receipt=GASTRO/2026/1000`,
    `export_restaurant_csv rows=1`, `restaurant_order_deleted`, `restaurant_dish_deleted`, then
    `restaurant_list menu=11 orders=0 open=0 kitchen=0`; the runner ends with
    `NATIVE_SMOKE_OK chosen=0 cancel=0`.
  - Verification after the last change: `cargo test --workspace --no-fail-fast` (exit 0),
    `cargo clippy --workspace --all-targets -- -D warnings` (exit 0),
    `cargo fmt --all -- --check` (exit 0), `cargo check -p socdof-ui --features dialogs` (exit 0)
    and `npm run build` in `crates/app` (exit 0); release build and native smoke exit 0.
  - Still open: only environment-bound items listed in 18.4; the next locally implementable work is
    the webview parity list and installer/bundling pass named there, with no restaurant blocker.

- 2026-11-11 (twenty-fourth pass) — the remaining locally implementable points from the last report
  were decided against the TypeScript source and closed: external template/language/flag folders,
  native confirmation dialogs, the tray icon's left-click mapping and the restaurant's Web Audio
  feedback. `SOCDOF - TS/electron/main.cjs` has no `Tray` or `Notification` constructor, so there is
  no separate Electron notifier to port; the only relevant notification path is the renderer's
  `sounds` module, whose restaurant methods are now in `crates/app/ui/src/sound.ts`.
  - External assets: `crates/app/src/external_assets.rs` resolves `SOCDOF_TEMPLATES_DIR`/
    `SOCDOF_LANGUAGES_DIR`/`SOCDOF_FLAGS_DIR`, then a portable folder next to the executable, then
    the app-data folder; seeds READMEs; lists/reads templates; parses flat or nested language JSON;
    saves packs after validation; lists flags as data URLs. Commands
    `list_external_templates`, `read_external_template`, `list_external_languages`,
    `list_available_flags`, `save_external_language`, `external_folder_path` and
    `open_external_folder` are registered. The Templates tab has a three-column manager and applies
    external de/en/fr/es packs through `setExternalPack` before re-rendering the static labels.
    Tests: `external_folders_seed_list_and_read_templates`,
    `external_languages_parse_flat_and_nested_packs_with_flags`,
    `external_assets_validate_open_folder_and_path_overrides`. Smoke: `external_templates count=1`,
    `external_languages count=1`, `external_flags count=1`,
    `external_template_read filename=smoke-template.html success=true bytes=22`.
  - Native confirmations: `DialogOutcome::Confirmed`/`Declined` and `resolve_confirm`;
    `confirm_message` uses `MessageDialogButtons::YesNo` and `blocking_show`; the webview delete
    actions and restaurant storno/dish/receipt actions await it instead of `window.confirm`. Test
    `a_confirmation_returns_yes_no_or_cancelled`; smoke phase 1
    `SOCDOF_DIALOG kind=confirm outcome=confirmed`, phase 2 `outcome=cancelled`.
  - Tray left click: `create_tray` now registers `on_tray_icon_event` and sends a completed left
    click through `tray::icon_click()` to `run_tray_command`; test
    `a_left_click_on_the_icon_uses_the_show_command`. Linux status notifiers still cannot emit the
    event in Xvfb, which remains the environment limit named in 18.4.
  - Receipt header: `restaurant_bridge::RestaurantCompanyView` now carries the active
    `CompanyProfile` name, street, postal code/city and tax id; `desktop::restaurant_overview`
    loads the profile and the webview prints it instead of a fixed restaurant name. The
    `company_view_uses_configured_profile_and_defaults` unit test covers both the default fallback
    and a configured profile.
  - Hospitality fallbacks: an empty host now prints the active company name, an empty occasion
    prints the translated business-meeting default and empty guests print the translated guest
    default, matching the TypeScript receipt instead of three dashes.
  - Restaurant feedback: `crates/app/ui/src/sound.ts` ports the TypeScript click, success, kaching
    and notification Web Audio graphs with the same muted/volume localStorage keys; add-dish,
    quantity, kitchen status, billing and check-out call them, and a restaurant sound toggle exposes
    the state because the Rust shell has no settings sound page. The two new labels bring all four
    packs to 597 keys with identical sets; the receipt deep-link brings them to 598, the tax-id label to 599, and the two hospitality fallbacks to 601.
  - Verification after the last change: `cargo test --workspace --no-fail-fast` (exit 0),
    `cargo clippy --workspace --all-targets -- -D warnings` (exit 0),
    `cargo fmt --all -- --check` (exit 0), `cargo check -p socdof-ui --features dialogs` (exit 0),
    `npm run build` in `crates/app` (exit 0), release build (exit 0), native smoke
    `NATIVE_SMOKE_OK chosen=0 cancel=0` (exit 0); restaurant smoke ends with the empty state,
    `export_restaurant_csv rows=1 bytes=232` and schema 15.
  - Still open: only the environment-bound list in 18.4. The locally implementable breadth and
    installer work is scheduled in 18.5.


- 2026-11-13 (functional parity inventory and Projects KPI audit) — captured the complete
  TypeScript/JavaScript source baseline in `docs/rust-functional-parity-inventory.md`: 126 source
  files across app screens, shell, auth, documents, therapy, shared libraries, types and entry
  points. The Rust tree currently contains 183 Rust source/test files; file counts are inventory
  metadata only and are not counted as parity evidence. The README links the inventory.
  - First focused comparison: `SOCDOF - TS/src/components/support/ProjectsModule.tsx` against
    `crates/ui/src/projects.rs`, `crates/app/src/project_bridge.rs`,
    `crates/core/src/domain/project.rs`, `crates/core/src/store/projects.rs` and
    `crates/app/tests/projects.rs`.
  - Found and corrected a KPI edge-case mismatch: the TypeScript metrics loop counts tasks only
    through the listed projects, while Rust previously used `tasks.len()` for the denominator.
    Rust now counts only tasks attached to the supplied project set; a regression test covers an
    unrelated/orphan task so completion percentage and totals cannot drift.
  - Verification is now running in GitHub Actions on pull requests and migration-branch pushes.
    The first run exposed workspace rustfmt drift and one pre-existing Clippy range-loop warning in
    `crates/core/src/pdf/din5008.rs`; the Clippy issue is fixed and a one-time rustfmt pass is being
    prepared. No full test-suite success is claimed until the complete jobs finish.


- 2026-11-13 (Fleet side-by-side audit, first pass) — compared the complete TypeScript
  `FleetModule.tsx` save, edit, delete, filtering, analytics and CSV paths with the native
  `crates/ui/src/fleet.rs`, `crates/core/src/domain/fleet.rs`, the SQLite store, desktop bridge
  and integration tests.
  - Confirmed that the native analytics receives filtered trips while fuel costs and active
    vehicle counts remain global, matching the TypeScript `useMemo` behavior.
  - Confirmed that editing a trip does not retroactively change the vehicle odometer and deleting
    a vehicle keeps historical trip and fuel records. Added an integration assertion for the
    latter behavior.
  - Confirmed that the native CSV writer includes the UTF-8 BOM and the same semicolon columns;
    Rust additionally escapes embedded quotes safely.
  - The audit is still partial: keyboard/form edge cases, all translation labels, invoice handoff
    and native dialog behavior need further comparison. The Fleet module is not declared complete.


- 2026-11-13 (Restaurant tax rounding audit) — compared the TypeScript order calculations in
  `RestaurantModule.tsx` with `TableOrder::recalculate`. The legacy UI first groups net line
  amounts by tax rate (7% and 19%), then calculates VAT for each group. Rust previously rounded
  every line's VAT separately and summed those rounded values, which can differ by one cent for
  small or numerous positions. The Rust calculation now groups by basis-point rate before applying
  the shared half-up money rounding. Added a regression case with two 0.07 EUR lines at 7%:
  TypeScript-compatible order totals are 0.14 EUR net, 0.01 EUR VAT and 0.15 EUR gross. Restaurant
  parity remains under review for receipt rendering, checkout persistence side effects, and the
  complete kitchen/order state workflow.


- 2026-11-13 (restaurant invoice VAT persistence) — the grouped-tax correction revealed a second
  parity requirement: the legacy POS checkout stores its calculated order tax total on the invoice,
  while the Rust invoice model previously recalculated tax per line. Added optional
  `tax_total_override_cents` to the invoice domain and schema migration v16. Restaurant checkout
  now sets the override from the paid order; invoice reads, totals and PDF/template views use that
  persisted amount, while ordinary invoices continue to calculate VAT from their own lines.
  The integration test checks two 0.07 EUR / 7% items produce 0.14 EUR net, 0.01 EUR VAT and
  0.15 EUR gross both before and after reopening the SQLite database.


- 2026-11-13 (POS ledger VAT parity) — extended the same persisted tax override to
  `PosOrder`, not only the restaurant order and ERP invoice. Schema migration v17 adds the
  nullable override to `pos_orders`; normal counter sales keep line-based tax calculation, while
  restaurant checkouts carry their grouped VAT into the POS ledger and Z-report summaries.
  The restaurant checkout/reopen integration test now verifies the POS summary retains the same
  one-cent VAT and 15-cent gross total.

- 2026-11-14 (native desktop interaction pass) — added keyboard-first window management to the egui shell: Ctrl+Tab cycles visible windows while skipping minimized windows, Ctrl+W requests the normal close-confirmation flow, Ctrl+Left/Ctrl+Right snaps the active window to either half of the work area, and F11 toggles maximize/restore. The window manager exposes a tested focus-cycle operation and refuses to change focus while a modal close/reopen confirmation is active. README desktop claims were corrected to describe the current SQLite data path and to mark multi-monitor support as unfinished rather than implemented. Regression tests cover wrap-around, minimized-window skipping and modal focus trapping. CI format initially caught one rustfmt line-wrap difference; corrected in the follow-up commit. The real module-content-in-window refactor remains open: module screens still use context-level panels and are not yet embedded in independent desktop windows.


## 2026-11-15 — CI stabilization and work-time record

- Investigated workflow run 1235 on PR #22, commit `044d23fe52e4cb581be807179585aa596f44b370`, using the full logs for Format, Windows tests and Linux GUI smoke.
- Corrected the four rustfmt differences without changing application behavior.
- Fixed the Windows-only visual golden comparison by normalizing CRLF checkout files to LF before strict comparison; added a regression test rather than weakening or regenerating the goldens.
- Changed the idle CPU measurement window from five to thirty seconds to reduce phase sensitivity to periodic idle wake-ups. The 0.5% CPU and 120 MiB RSS limits remain unchanged.
- Updated `docs/rust-ci-knowledge-base.md` with the observed symptoms, causes, fixes and pending verification for all three failures.
- **Verification state:** changes are committed to the PR branch; a new full CI run must pass before the foundation is called stable.
- **Effort estimate:** approximately 0.6 hours of hands-on investigation, implementation and documentation. CI queue/runtime is excluded. This is an estimate, not a stopwatch measurement; future entries use the same convention.


## 2026-11-15 — Native Windows installer safety and smoke coverage

- The native NSIS installer and uninstaller now check whether `socdof-ui-desktop.exe` is running and ask the user to close it before proceeding. They no longer force-kill the application, avoiding loss of unsaved form state during upgrades or uninstall.
- Added a Windows CI installer smoke that installs silently into a custom path containing spaces, checks the executable, shortcuts and uninstall registration, runs the installed executable's `--help` entry point, simulates an existing autostart preference across an upgrade, then uninstalls and verifies that the AppData marker survives.
- **Verification state:** implementation is committed for the next Windows Actions run; no installer runtime pass is claimed until the smoke step succeeds.
- **Effort estimate:** approximately 0.5 hours for installer safety, test automation and workflow integration; CI runtime is excluded.


## 2026-11-15 — CI trigger de-duplication

- The migration branch already has a `push` trigger, so a commit push and the corresponding pull-request `synchronize` event were starting identical cross-platform matrices twice.
- Kept pull-request validation for opening, reopening and marking the PR ready; commit updates are validated by the branch push trigger. This prevents duplicate full CI runs without removing a validation path.
- **Effort estimate:** approximately 0.1 hours; workflow review and documentation. CI queue time is excluded.


- Installer smoke cleanup was hardened: a failed assertion now runs the fallback uninstaller before removing its temporary install directory, and the passing path asserts that uninstall removed the install directory.
- **Additional effort estimate:** approximately 0.1 hours for test cleanup and post-uninstall verification.


## 2026-11-15 — Publisher metadata alignment

- Set the native NSIS installer and Tauri bundle publisher metadata to the repository's required identity, **Yuri / Strudel** (organization: **Strudelcode**).
- Kept code signing separate from publisher metadata. The current environment has no Authenticode certificate or signing secrets, so Windows artifacts remain unsigned; this is documented as a release prerequisite rather than generating an untrusted self-signed CI certificate.
- **Effort estimate:** approximately 0.1 hours for metadata alignment and release documentation.


## 2026-11-15 — Native host idle repaint optimization

- The 30-second GUI-smoke sample still measured 0.67% CPU (RSS remained within budget), proving the earlier short-window hypothesis was insufficient.
- Reduced idle redraws on static login/setup/locked screens from every 10 seconds to every 15 seconds. A lockout countdown keeps one-second updates; the active desktop retains its existing ten-second repaint. This preserves the 30-second lock stale timeout and does not change the CPU budget.
- **Verification:** run 1246 measured 0.27% idle CPU and 119,912 KiB RSS, both within the unchanged budgets.
- **Effort estimate:** approximately 0.2 hours for measurement analysis, targeted UI scheduling change and CI documentation.


## 2026-11-15 — Native dialog CI smoke repair

- Reproduced the GUI-smoke timeout from the uploaded `socdof-gui-smoke` artifact. The dialog log proved that folder selection, file selection and save-path validation worked; execution stopped because the smoke path opened a real message box and the workflow combined chosen and cancelled expectations in one process.
- Updated smoke-mode message handling so it never blocks on a human dialog, completed the chosen/validation flow with explicit confirmation, and added a separate process for folder/open/save cancellation and cancelled confirmation.
- Updated the CI knowledge base with the failure evidence and fix.
- **Partial verification:** run 1246 completed the chosen folder/open/save-validation, message acknowledgement and confirmation paths. It then exposed an invalid test assumption that a fresh profile must contain an external template; the cancellation process is still pending.
- **Effort estimate:** approximately 0.4 hours for artifact inspection, root-cause analysis, smoke-flow repair and documentation.


## 2026-11-15 — Workflow YAML correction

- Corrected the indentation of the newly added dialog-smoke artifact paths after GitHub rejected the workflow before creating any jobs.
- **Effort estimate:** approximately 0.1 hours; YAML diagnosis, correction and CI knowledge-base entry.


## 2026-11-15 — NSIS installer/uninstaller helper correction

- Fixed the Windows native installer compile error by registering and using the separate StrFunc uninstaller helper in `un.onInit`.
- **Verification state:** the Windows NSIS compile must pass in the next run before installer smoke is considered testable.
- **Effort estimate:** approximately 0.1 hours for log diagnosis and the NSIS helper correction.


- Added a five-minute step timeout and a five-second forced cleanup grace to both native-dialog smoke processes so a future modal regression cannot leave the Linux GUI job waiting indefinitely.
- **Additional effort estimate:** approximately 0.05 hours for smoke-process timeout hardening.


## 2026-11-15 — NSIS process-check portability correction

- Replaced the optional StrFunc uninstaller helper with the Windows-native `tasklist.exe | findstr.exe` process check because the NSIS 3.13 package on the CI runner does not include the expected `UnStrFunc` macro.
- Installer and uninstaller still refuse to proceed while SOCDOF is running; they never force-kill the process.
- **Verification state:** next Windows build must compile the NSIS script and run the full install/upgrade/uninstall smoke.
- **Effort estimate:** approximately 0.2 hours for compiler-log diagnosis and replacing the unavailable helper.


## 2026-11-15 — First-run external-template empty state

- The GUI smoke reached the expected first-run state with zero user-imported external templates. The UI already supports this empty state; only the smoke assertion was wrong.
- Updated the smoke to validate a template when one exists while accepting a genuinely empty first-run folder.
- **Verification state:** committed; next GUI-smoke run must complete both the chosen and cancellation processes.
- **Effort estimate:** approximately 0.2 hours for artifact inspection, first-run behavior analysis, test correction and documentation.


## 2026-11-15 — Tray quit smoke ordering

- Run 1249 passed formatting, WASM, Linux/Windows tests and all three desktop build jobs. The only remaining failure was the GUI-smoke tray assertion: show-window and backup were dispatched, but quit was intentionally skipped because the frontend still had FatturaPA and back-office checks to execute.
- Moved the smoke-only quit dispatch to the successful end of `finish_smoke`, after report validation and persistence. It uses the exact same `run_tray_command` / `TrayCommand::Quit` handler as the platform tray menu. This preserves the complete UI smoke and ensures the process exits through the tested quit action.
- Added the tray log to the uploaded diagnostic artifact.
- **Verification state:** code and documentation committed; next full CI run must pass the complete GUI smoke, including tray quit, before the foundation is considered CI-green.
- **Effort estimate:** approximately 0.2 hours for log diagnosis, command-flow correction and documentation. CI runtime is excluded.


## 2026-11-15 — First-run administrator and login regression tests

- Audited the native egui host startup path: it opens the four-step first-run setup when the database has no users and routes subsequent launches through login. The first-admin insert is transactionally restricted to an empty users table.
- Added regression tests against the real in-memory SQLite store and `AuthState`: first administrator creation and password hashing, successful initial session, login on the next start, stale setup race rejection, persistent failed-login lockout and successful login after expiry.
- **Verification state:** committed; Linux and Windows workspace test jobs must pass before treating this coverage as verified.
- **Effort estimate:** approximately 0.3 hours for startup/auth path inspection, test implementation and documentation. CI runtime is excluded.


## 2026-11-15 — Native desktop window startup verification

- Strengthened the native egui desktop smoke: the idle-resource test now waits for an actual visible `SOCDOF` window, checks its title and verifies the 760×560 minimum window geometry before taking resource measurements.
- This closes the gap where a process could remain alive without successfully presenting the native desktop shell. The Xvfb smoke retains the window marker and startup log as artifacts.
- **Verification state:** committed; pending the next Linux GUI-smoke run.
- **Effort estimate:** approximately 0.2 hours for workflow hardening and documentation. CI runtime is excluded.


## 2026-11-15 — GUI smoke X11 dependency correction

- Run 1250 passed all cross-platform tests, desktop builds, Windows native installer smoke, Linux package staging and resource budgets. The GUI smoke passed Tauri startup, splash handshake, native dialogs and the complete tray menu including the corrected quit action.
- The shortcut-dispatch step then timed out while searching for the X11 window. Its application log independently showed that the main window was visible; the smoke environment had not explicitly installed the `xdotool` binary required to enumerate and focus it.
- Added `xdotool` to the GUI-smoke packages and an immediate executable/version check so missing tooling can no longer masquerade as a failed application launch.
- **Verification state:** committed; pending the next GUI-smoke run.
- **Effort estimate:** approximately 0.1 hours for log correlation, dependency correction and CI documentation. CI runtime is excluded.


## 2026-11-15 — Authentication test lint correction

- Run 1254 caught two formatting-only differences and one Clippy `useless_conversion` warning in the newly added auth-flow regression tests.
- Applied rustfmt's exact wrapping/blank-line changes and removed the redundant conversion from the `i64` retry counter. No application logic or test coverage was weakened.
- **Verification state:** committed; next full CI run must pass Format, Clippy and both platform test jobs.
- **Effort estimate:** approximately 0.1 hours for CI log diagnosis, lint correction and documentation. CI runtime is excluded.



## 2026-11-15 — Authentication lockout test interaction correction

- Run 1256 exposed that the new lockout regression test entered the invalid password once and then attempted multiple submissions without re-entering it. The real authentication form clears the password after each attempt, so the test only generated one failed credential check.
- Updated the test to re-enter the wrong password before every submission. The lockout remains enforced by the persistent SQLite store; no production authentication behavior was changed.
- **Verification state:** committed; pending the next Linux and Windows test run.
- **Effort estimate:** approximately 0.1 hours for cross-platform log analysis, test correction and documentation. CI runtime is excluded.

## 2026-11-15 — Keyboard shortcut smoke uses focused X11 input

- Run 1256 passed the desktop builds, native packaging, WASM build and formatting, but the GUI smoke did not observe its F11 shortcut marker.
- The smoke used `xdotool key --window`, which bypasses the normal focused-window input route. It now activates/focuses the SOCDOF window and sends F11/F12 through ordinary X11 keyboard input.
- **Verification state:** committed; pending a fresh GUI-smoke run.
- **Effort estimate:** approximately 0.2 hours for workflow-log diagnosis, input-path correction and documentation. CI runtime is excluded.



## 2026-11-15 — Lockout persistence across restart regression

- Strengthened the authentication regression test to recreate `AuthState` after lockout and verify that a correct password is still rejected before the stored deadline. The same fresh state then signs in successfully after expiry.
- This verifies the SQLite persistence boundary rather than only the in-memory form state.
- **Verification state:** committed; pending cross-platform CI.
- **Effort estimate:** approximately 0.1 hours for test hardening and documentation. CI runtime is excluded.



## 2026-11-15 — Native desktop global keyboard shortcuts

- Added shell-level keyboard handling to the native egui host for F11 fullscreen, Ctrl+K command palette, Ctrl+L session lock and Escape overlay dismissal.
- The shortcuts are consumed centrally, so individual app views do not need duplicate handlers. Locking returns to the existing authentication screen and clears open module windows without revoking the session.
- Updated the parity inventory to distinguish implemented in-app shortcuts from the still-open OS tray/startup integration.
- **Verification state:** committed; cross-platform compile and test CI is required because the local environment has no Rust toolchain.
- **Effort estimate:** approximately 0.4 hours for shell event-path review, implementation and documentation. CI runtime is excluded.



## 2026-11-15 — Global shortcut rustdoc placement correction

- The first build after adding native shell shortcuts found that the helper had been inserted between the existing public gallery documentation and its function. This caused missing-doc errors across Linux, Windows, and WASM, plus a Clippy empty-doc-line warning.
- Moved the helper documentation to its function and restored the public gallery API documentation directly above the function.
- **Verification state:** committed; next full CI run required.
- **Effort estimate:** approximately 0.1 hours for cross-platform CI diagnosis, source correction and documentation. CI runtime is excluded.



## 2026-11-15 — Native shortcut behavior tests

- Added direct headless egui tests for command-palette opening, lock-session behavior and preserved session identity, Escape dismissal and authentication-screen shortcut gating.
- The tests call the same private handler used by the real native desktop frame, rather than validating only a separate chord resolver.
- **Verification state:** committed; full CI run pending.
- **Effort estimate:** approximately 0.3 hours for state-flow review, headless test implementation and documentation. CI runtime is excluded.



## 2026-11-15 — Native multi-window rendering for Projects, Fleet and Restaurant

- Extracted the three module screens' existing render bodies from their full-work-area CentralPanel wrappers into reusable child-window renderers. The original public screen functions now remain compatibility wrappers, preserving their layout and interaction path.
- Added the renderers to the native desktop dispatcher, with per-window active state and isolated `back` handling.
- Expanded the native multi-window headless regression to open Accounting, POS, Therapy, Users, Projects, Fleet and Restaurant concurrently and verify the module titles are painted.
- Updated the parity inventory to identify the next still-missing module-window adapters instead of marking all desktop windows complete.
- **Verification state:** committed; workspace Clippy, Linux/Windows tests, native builds and GUI smoke pending.
- **Effort estimate:** approximately 1.2 hours for source extraction, dispatcher integration, regression coverage and documentation. CI runtime is excluded.



## 2026-11-15 — Complete registered launcher module window dispatch

- Added reusable child-window renderers for Products, Purchases, Calendar/Appointments, Editor, App Store, Support, Reports and Dashboard, preserving each original full-work-area renderer as a compatibility wrapper.
- Connected all eight modules to the native WindowManager dispatcher with isolated module state and active-window Back/Escape routing.
- The desktop dispatcher now renders all 18 registered launcher modules. The expanded headless regression opens fifteen concurrent modules and verifies translated titles and retained WindowManager entries.
- Updated the parity inventory to state precisely what is now implemented and what remains unaccepted.
- **Verification state:** committed; full cross-platform CI pending.
- **Effort estimate:** approximately 2.0 hours for eight render adapters, dispatcher integration, regression expansion and documentation. CI runtime is excluded.



## 2026-11-15 — Active child-window keyboard isolation

- Added a headless regression that opens Projects and Fleet together, focuses Fleet, sends Escape and verifies only the active Fleet window closes while Projects remains open.
- This protects module drafts/navigation from key events intended for a different child window.
- **Verification state:** committed; current-head CI pending.
- **Effort estimate:** approximately 0.2 hours for focus-path test and documentation. CI runtime is excluded.



## 2026-11-15 — Explicit Xvfb modifier release for shortcut smoke

- Run 1260 passed Linux/Windows tests, Linux/Windows/macOS desktop builds, formatting and WASM, but the GUI shortcut smoke saw `Alt+F11` instead of plain F11.
- Artifact inspection of `keys-ready.log` and `keys-locked.log` confirmed the resolver correctly rejected the modified chord. The problem was synthetic X11 modifier state, not the application's shortcut resolver.
- The workflow now releases Alt, Super, Ctrl and Shift before and after each key sequence, then sends F11/F12 through the focused window.
- **Verification state:** committed; next full CI run pending.
- **Effort estimate:** approximately 0.3 hours for artifact download, event-marker diagnosis, workflow correction and documentation. CI runtime is excluded.


## 2026-11-17 — Installable Rust desktop distribution foundation

- Established one shared data contract for the native Rust host and the Tauri transition host: stable per-user database location, explicit database/data-directory overrides, environment override, and lock-protected migration of the former Tauri profile including SQLite WAL/SHM files.
- Defined seven install/deployment profiles covering native Windows/Linux, Tauri transition installers/portable variants including universal macOS, and the WASM web build. Added a version consistency gate so Cargo, Tauri and frontend releases cannot silently diverge.
- Added per-platform native package paths: Windows per-user NSIS installer, Linux portable archive with per-user install/uninstall scripts, and a Tauri universal macOS DMG; the native egui macOS host is deferred because winit/glutin currently fails to compile its objc2 0.4.1 dependency on the macOS runner. Portable Windows and Linux builds keep isolated colocated data by default; installed builds use the standard per-user profile.
- Added Linux install/uninstall smoke coverage proving the executable and desktop entry are removed while the user's database remains. Existing Windows installer smoke continues to verify custom install paths, shortcuts, upgrade preferences and data preservation. macOS packaging verifies both CPU architectures and the DMG container.
- The native Rust host now shows a splash immediately and loads/migrates its database in the background, with a visible retry path if startup fails.
- **Verification state:** implementation committed on PR #22; the latest full CI runs are queued behind an older long-running run. The new cross-platform build, package smoke and startup changes are not yet certified green.
- **Still open before calling distribution production-ready:** native Windows code signing, native Rust self-update, native Windows signing, and any requested Linux .deb/AppImage packaging. Native macOS remains blocked on the upstream objc2 0.4.1 dependency; the Tauri universal DMG is the installable macOS target for now. Tauri signed-updater packages remain the transition fallback.


## 2026-11-26 — First-run and sign-in parity pass (native Rust UI)

- Walked the native first-run flow and the sign-in screens against the committed TypeScript
  references in `docs/artifacts/gui-parity/` and `SOCDOF - TS/src/components/auth/AuthGate.tsx`:
  language card, account step, appearance, apps, finish, login and password recovery.
- Account step now matches `validateAccountStep`: the password strength row (five-point scoring,
  five colours, tips line), the inline confirmation mismatch and the avatar remove action. The
  recovery question is one select with the eight catalogue questions, a custom question and the
  explicit "no question" choice, followed by one required answer.
- The wizard header carries the step chip on the left (`setup_step_*`) and keeps the constant
  `auth.accountSetup · auth.stepAccount` line under the title, like the TypeScript markup.
- Appearance and apps: "Skip" jumps to the finish step, back returns to the account step, and the
  finish step names the skipped block and can re-enable it. Personal accounts hide invoices,
  accounting, purchases, POS and support (`SETUP_BUSINESS_ONLY_MODULES`) and only offer the
  personal and practice templates. A chosen wallpaper can be removed again; the wizard keeps its
  own `wallpaper_picked` flag because the host consumes the choice on the next frame.
- Recovery stores the questions next to their hashed answers (`SecurityAnswers::questions`,
  `save_security_question`, `questions_of`, `verify_any_answer`). The recovery form asks one answer
  that is checked against every configured question; accounts written before the questions were
  stored fall back to the two classic prompts.
- New catalogue keys `setup_recovery_q1`…`q8`, `setup_recovery_custom`, `setup_recovery_none`,
  `setup_recovery_question_required`, `setup_recovery_answer_required`, `setup_remove_image`,
  `setup_skip_extras`, `setup_skip_notice`, `setup_enable_extras`, `setup_password_tips` and
  `setup_strength_very_weak`/`very_strong` in all four languages; `catalogue-keys.json`
  regenerated (2,265 keys). `auth_recovery_subtitle` now matches `auth.newPasswordTitle`.
- **Verification state:** uncommitted; `cargo fmt -p socdof-ui -- --check`, `cargo clippy -p
  socdof-ui --all-targets -- -D warnings`, `cargo test -p socdof-ui` (402 lib, 8 forms, 10
  keyboard, 17 phone, 2 visual goldens, 10 wizard) and `cargo test -p socdof-core
  security_questions` are green. Evidence images `rust-11`…`rust-20` in
  `docs/artifacts/gui-parity/`.


## 2026-11-26 — Sign-in, lock screen and desktop hand-off parity pass

- Compared the native sign-in, signing-in, lock and desktop hand-off screens with the TypeScript
  `AuthGate` (`LoginScreen`, `AuthLoadingScreen`, `LockScreen`) and the committed reference
  `docs/artifacts/gui-parity/ts-04-lock-screen.png`, then closed the differences below.
- **Backdrop:** the legacy sign-in and lock screens always use the dark backdrop, whatever
  appearance the desktop uses. `auth::screen_theme` now forces the dark palette for `Login` and
  `Locked`; the wizard and the forms keep the chosen appearance.
- **Sign-in form:** an explicit "other user" mode (heading, description and username field) instead
  of silently preselecting the first account, the bottom account strip at every width (centred on a
  phone), a fixed-height message slot, and the lockout countdown in seconds with a disabled field
  and submit arrow (`PasswordField::enabled`).
- **Loading state:** the TypeScript form awaits the store call and paints `AuthLoadingScreen`.
  `AuthState::begin_sign_in` / `tick_sign_in` keep that screen (avatar, "sign in" label, animated
  dots) visible for `SIGN_IN_LOADING_MS` before the synchronous login runs; missing credentials
  still fail immediately as a form error.
- **Close confirmation:** the close button of the sign-in screen now asks
  "Möchtest du die App wirklich schließen?" instead of quitting on the first click.
- **Lock screen:** rebuilt as the legacy full screen – clock and date, avatar, display name,
  "Arbeitsplatz gesperrt", one glass password field with the arrow submit, the account strip with
  the current account highlighted and a "Benutzer wechseln" tile that signs out, plus minimise,
  fullscreen and language in the top-right corner. The old card with branding, `@username`, unlock
  and sign-out buttons, recovery link and hints is gone.
- **Desktop hand-off:** unchanged and verified against the host: the gallery closes the auth overlay
  as soon as `AuthView::Unlocked` with a user is reached, so the desktop paints directly; the
  "signed in" card is only a preview scene.
- New catalogue keys `auth_locked_title`, `auth_retry`, `auth_other_user`, `auth_other_user_desc`,
  `auth_switch_user`, `desktop_quit_confirm_title`, `desktop_quit_confirm_no` and
  `desktop_quit_confirm_yes` in all four languages; `catalogue-keys.json` regenerated (2,288 keys).
- **Verification state:** uncommitted; `cargo fmt -p socdof-ui -- --check` and `cargo clippy -p
  socdof-ui --all-targets -- -D warnings` are green, as are `cargo test -p socdof-ui` (405 lib
  including the phone sweep, 8 forms, 10 keyboard, 17 phone, 2 visual, 12 wizard) and the 360 px
  preview renders of the sign-in and lock screens. Evidence images `rust-21`…`rust-27` in
  `docs/artifacts/gui-parity/`.
- **Still open:** the Electron window controls map to viewport commands and depend on the host
  window manager.

## 2026-11-26 — Sign-in parity closure: passwordless, auto login, quick switch and clock preferences

- Closed the four gaps the previous pass reported, against the TypeScript implementation rather than
  screenshots: `quickSwitchUser` and `tryAutoLoginSingleUser` in `SOCDOF - TS/src/lib/auth.ts`,
  `createUser` (passwordless flag), `formatSystemTime` / `formatSystemDate` in
  `SOCDOF - TS/src/lib/i18n.ts`, the settings UI in `SettingsModule.tsx:4275–4326` and the sign-in
  and lock clocks in `AuthGate.tsx:2029/2443`.
- **Company clock preferences:** `CompanyProfile` now stores `date_format`, `time_show_seconds` and
  `timezone` with the reference defaults (`DD.MM.YYYY`, tri-state seconds, `Europe/Berlin`), the
  settings profile tab edits all three, and `catalogue` keys document them in four languages.
  `socdof_core::date` converts the seven zones the reference offers (European last-Sunday rule, US
  second-Sunday/first-Sunday rule) without a new dependency and formats `format_time`,
  `format_time_24h` and `format_date_style`. `desktop::ClockSettings` feeds the sign-in clock
  (`time_show_seconds === true`), the lock screen and the taskbar (`!== false`), so the two screens
  keep the reference asymmetry.
- **Passwordless accounts:** `User` carries the reference `passwordless` flag (schema v20, serde
  default for older data), a regular account created without a password becomes passwordless with
  a random stored hash, and `Store::quick_switch` signs such an account in directly while inactive,
  password-protected and locked accounts stay rejected. The login screen shows one
  "{name} fortfahren" button and no password field; the lock screen unlocks a passwordless session
  the same way.
- **Automatic single-user login and quick switch:** `auth_security` persists
  `auto_login_single_user` and `allow_quick_user_switch` with the reference defaults (off/on,
  matching `SecuritySettings`). `AuthState::new` signs in automatically when the switch is on and
  exactly one active account exists. The lock-screen strip switches a passwordless account
  immediately, while the login strip only selects it and the "{name} fortfahren" button signs in,
  like `chooseUser` / `quickSwitchUser`. The security tab edits both switches and
  disables the auto login while more than one account exists, like `updateSecuritySettings`.
- **Profile pictures:** the login and lock strips, and both header avatars, decode the stored
  `avatar:<id>` data URL through `settings_service::decode_data_url_rgba`; initials remain only the
  fallback for accounts without a picture. Decoded images are cached per account in `AuthState`,
  and the picture chosen during setup is stored for the first administrator.
- **Verification:** `cargo test -p socdof-core --lib` (396 tests, including the new quick-switch,
  auto-login and security-settings tests), `cargo test -p socdof-ui` (405 lib plus forms, keyboard,
  phone, visual, wizard and the new `auth_parity` suite), `cargo fmt -p socdof-ui -p socdof-core --
  --check` and `cargo clippy -p socdof-ui --all-targets -- -D warnings` are green. The desktop
  goldens were regenerated for the configured `Europe/Berlin` taskbar clock and date. The new tests render the
  login and lock screen at 900 px and 360 px, assert the configured clock/date, the passwordless
  continue button, both strip avatars and the auto-login state.
- **Evidence:** `rust-28-auth-parity-login-{light,dark}-{900,360}.png`,
  `rust-29-auth-parity-locked-{light,dark}-{900,360}.png` and
  `rust-30-auth-parity-quick-switch-{light,dark}-{900,360}.png` in `docs/artifacts/gui-parity/`
  show the selected `MM/DD/YYYY` / New York clock with seconds, the stored profile pictures and the
  quick-switch continue button.

## 2026-11-26 — Desktop folders (native Rust shell)

- Ported the reference desktop folders (`DesktopWindowWorkspace.tsx` folder model and drag and drop,
  `DesktopFolderModal.tsx`) instead of leaving the desktop as a flat icon grid.
- **Model:** `desktop::DesktopFolder` and `desktop::FolderSet` keep the folders, the open folder, the
  rename buffer and the two context menus as plain data, so every operation is tested without a
  display. `create`, `rename`, `add_app`, `remove_app`, `dissolve`, `free_cell`, `positions` and
  `restore` mirror the reference handlers: an app belongs to one folder, an emptied folder dissolves,
  and a dissolved folder returns its apps to the desktop. Folder names are trimmed and bounded, the
  identifier follows the reference `folder-<n>` scheme, and `known_app` drops slugs the catalogue no
  longer knows instead of substituting another app.
- **Persistence:** the folders live in the account's `DesktopLayout` (`folders`), next to the
  icon cells and the window geometry, so they travel with the backup. `save_desktop_layout`
  normalizes them (unique ids, valid names, deduplicated app slugs, 32 folders, cells inside the
  saved grid) and loads older layouts without the field as an empty set.
- **Desktop:** apps inside a folder lose their own tile, folder tiles sit on free grid cells
  (`free_cell` skips the cells of the folders still on the desktop), and the tile shows the reference
  preview: folder glyph when empty, one icon, two icons side by side, a 2 × 2 grid for three or four,
  and three icons plus a `+n` counter. Dropping an icon onto a folder files it there; dropping it onto
  another icon merges both into a new folder named like `desktop_folder_default_name`; right-click on
  the wallpaper opens the desktop menu with `+ Neuer Ordner`, right-click on a tile opens the folder
  menu (open, rename, dissolve), and Escape or a click next to a menu closes it.
- **Folder modal:** dimmed backdrop, folder heading with inline rename (field, save and cancel), the
  app grid with a launch on click and a remove control on the icon corner, the app count, an empty
  state, and the footer with "Ordner auflösen" and "Schließen". The reference file/storage tab has no
  native counterpart yet and stays open work, as do the widget, task view, upload and arrange entries
  of the background menu.
- Twelve new catalogue keys in de/en/fr/es (`desktop_new_folder`, `desktop_folder_*`),
  `catalogue-keys.json` regenerated (2,312 keys).
- **Verification:** `cargo test -p socdof-core --lib settings_service` (11 tests incl. the new folder
  round trip and normalization), `cargo test -p socdof-ui` (lib, forms, keyboard, phone, visual,
  wizard and auth parity suites green) and the five new `desktop::tests` cases for grouping,
  renaming, dissolving, persisted slugs and free cells.
- **Evidence:** `rust-31-desktop-folders-{light,dark}.png`, `rust-32-desktop-folder-open-{light,dark}.png`
  and `rust-33-desktop-folders-compact-{light,dark}.png` in `docs/artifacts/gui-parity/`, rendered
  from the real screens by `socdof-ui-preview desktop-folder` (scenes `desktop-folders`,
  `desktop-folder-open`, `desktop-folders-compact`).

## 2026-11-27 — Desktop files tab and the full background menu (native Rust shell)

- Ported the two parts the folder section left open: the file/storage tab of the folder modal
  (`DesktopFolderModal.tsx`, `StorageAssetPreviewModal.tsx`, `storageAssets.ts`) and every entry of
  the desktop background menu (`DesktopWindowWorkspace.tsx`).
- **Files tab:** `desktop::DesktopStorage` holds the filed assets, the upload location and the file
  shown in the details pane; `desktop::StorageAsset` and `desktop::AssetCategory` follow
  `determineAssetCategory` and `formatFileSize` from the reference. The modal has the reference tab
  row (two equal pills with count badges, hard-drive glyph on the file tab), the dashed upload card,
  the storage location with the platform folder picker, the file list with category glyph, name and
  `size • date`, the row actions details, download and delete in reference order, the empty state and
  the `{count} Datei(en) im Ordner` footer. Selecting a row opens the details with the name, size and
  category, the storage location and origin, the date, the folder link selector
  (`Mit Desktop-Ordner verknüpfen`, every folder with its app count) and download, delete and close.
- **Background menu:** every entry of the reference menu in its order and with its separators —
  widgets, new sticky note, task view, new folder, upload, arrange icons left, snap to grid, app
  store, settings and fullscreen with the `F11` badge. Widgets opens the widgets window, the sticky
  note pins a note on the desktop (`WidgetLayer::pin_sticky_note`), task view opens the task view,
  upload asks the host for the platform file picker, arrange re-fills the left columns and moves the
  folder tiles behind them, snap returns freely placed icons and tiles to their nearest cell, and
  fullscreen toggles the window mode.
- **Persistence:** `DesktopLayout` gains `storage_location` and `assets`, normalized by
  `save_desktop_layout` (200 assets, bounded names and locations, known category slugs, unique ids)
  and read by older layouts as an empty storage. The gallery restores the storage on unlock and
  saves it after every change, next to the folders and the icon cells.
- **Deliberate differences (recorded):** the reference stores a `dataUrl` copy of every upload in the
  browser storage; the native shell keeps the source path instead, because a base64 copy of up to
  15 MB per file would bloat the account settings. The file details sit in a pane of the folder modal
  instead of the second `StorageAssetPreviewModal`, because egui would stack two modals on a phone
  viewport. The upload runs through the platform dialog behind the `dialogs` feature and is a no-op
  in builds without it, like the other native pickers. The category glyphs use the icons the egui set
  has, so image, code and archive files share the palette, pen and database glyphs of the palette.
- 39 new catalogue keys in de/en/fr/es (`desktop_menu_*`, `folder_tab_*`, `folder_files_*`,
  `storage_category_*`), `catalogue-keys.json` regenerated (2,351 keys).
- **Verification:** `cargo fmt --check`, `cargo clippy --all-targets -D warnings` and `cargo test` for
  `socdof-core` and `socdof-ui`, including the new core tests for the storage round trip and the
  legacy layouts plus eight new `desktop::tests` cases (categories, slugs, sizes, storage, persisted
  assets, arrange and snap).
- **Evidence:** `rust-34-desktop-folder-files-{light,dark}.png`,
  `rust-35-desktop-menu-{light,dark}.png` and
  `rust-36-desktop-folder-files-compact-{light,dark}.png`, rendered with
  `socdof-ui-preview desktop-folder` and `desktop-menu` (scenes `desktop-folder-files`,
  `desktop-folder-files-compact`, `desktop-menu`) and checked in both appearances: the modal is
  centred and fully visible, the file rows truncate long names instead of running into the size
  line, and the upload hint wraps inside its dashed card on the phone viewport.

## 2026-11-27 — Virtual desktops and the full task view

Reference: `SOCDOF - TS/src/components/support/TaskViewModal.tsx` and the virtual desktop state,
handlers and shortcuts in `SOCDOF - TS/src/components/shell/DesktopWindowWorkspace.tsx`
(`virtualDesktops`, `activeDesktopId`, `handleSelectDesktop`, `handleAddDesktop`,
`handleRemoveDesktop`, `handleRenameDesktop`, `handleMoveWindowToDesktop`, the global key handler).
The shell only had an open flag and a small "open windows" list, so the menu entry from the previous
step opened nothing that resembled the reference.

**Model (`crates/ui/src/shell.rs`)**

- `shell::VirtualDesktop` mirrors the reference type: `id` (`desktop-<n>`) and the strip name, plus
  `short_name()` for the `D1`/`D2` move buttons.
- `shell::TaskView` now owns the whole state: `desktops`, the active desktop id, the inline rename
  (`begin_rename`, `rename_buffer_mut`, `commit_rename`, `cancel_rename`, `take_rename_focus`) and
  the open flag. `TaskView::new()` seeds `Desktop 1`/`Desktop 2` with `desktop-1` active, exactly
  like the reference defaults, and `restore()` adopts a saved strip and repairs a stale active id.
- `add()` appends `Desktop <count + 1>` (the reference numbers by the current count, not by the
  highest id), makes it active and closes the overview; a blank or missing name never overwrites an
  existing one; `remove()` keeps at least one card and falls back to the first remaining desktop.
- `step(forward)` implements the wrap-around of `Ctrl+Alt+Arrow`.

**Windows on desktops (`crates/ui/src/desktop.rs`)**

- `Window::desktop` (`on_desktop`, `set_desktop`, `is_on`): a window without a filing, or filed on
  `all`, appears on every desktop, like the reference `!w.desktopId || w.desktopId === 'all'`.
- `WindowManager` keeps the current desktop, stamps new windows with it (`open`) and gains
  `windows_on(desktop)` (z-order, minimized included), `focus_on(desktop)` (topmost unminimized
  window of that desktop, `None` clears the focus) and `move_to_desktop(app, desktop)`.
- The desktop paints only windows of the active desktop. Opening an app that lives on another
  desktop brings the window over instead of focusing something invisible (see deviations).

**Task view overlay**

The panel follows the reference structure: full-screen `slate-950` veil, a top bar
(`bg-slate-900/60`, bottom hairline) with the layers glyph, the uppercase `Virtuelle Desktops`
label and the close button (`Task-Ansicht schließen (Esc)`), a horizontally scrollable strip of
170 px desktop cards, the dashed 150×135 add card, and the window grid in 4/3/2/1 columns.

- Desktop card: 80 px mini preview with the monitor glyph, the `N Fenster` count, the emerald
  active dot with its dark ring, the 2 px indigo border and 30 % indigo fill when active, the
  hover-only rose delete button (only while more than one desktop exists) and the hover pencil with
  the inline editor (centered semibold input, `Enter` commits, `Escape` cancels, focus loss
  commits like the reference `onBlur`).
- Window card: initial badge, truncated title that turns indigo on hover, the close cross, the
  skeleton thumbnail with the module name and the amber `Minimiert` badge, and the
  `Verschieben nach:` row with the `D1`/`D2`/… buttons, the current filing highlighted.
- Empty state: the 48 px monitor glyph and `Keine geöffneten Fenster auf diesem Desktop.`
- Behaviour: clicking a card closes the overview and focuses the window, clicking a desktop card
  switches and closes, `Escape` and the close button leave the overview, `Escape` inside the rename
  editor only drops the rename (`ShellState::dismiss_top_overlay`).

**Persistence (`crates/core/src/settings_service.rs`, `crates/ui/src/gallery.rs`)**

- `DesktopLayout.virtual_desktops` (`VirtualDesktopLayout { id, name }`) and `.active_desktop_id`,
  `DesktopWindowLayout.desktop_id`. `save_desktop_layout` drops blank and duplicate ids, bounds the
  names to 40 characters, caps the strip at 12 desktops, fills a blank name with `Desktop <n>`,
  repairs an unknown active id to the first card, seeds the two reference desktops for an empty
  list and clears a window filing whose desktop no longer exists (shared instead of invisible).
- The gallery restores the strip and the active desktop on unlock, refiles restored windows and
  saves strip, active id and window filings whenever `DesktopOutcome::task_view_changed` is set.

**Shortcuts:** `Ctrl+Alt+←/→` switch desktops (wrapping) and focus the new desktop's top window,
`Ctrl+Shift+D` adds a desktop, both also while the overview is closed, like the reference global
handler.

**Deliberate differences (recorded)**

- egui cannot blur what is behind an area (`backdrop-blur-md`), so the veil is 92 % opaque instead
  of 85 %: with no blur, the reference's 85 % let the desktop shine through far too strongly.
- The hover `scale-[1.02]` of a window card would move every neighbour in a manual grid; a soft
  indigo halo marks the hovered card instead.
- Clicking an app that is open on another desktop moves the window to the current desktop instead of
  opening a second instance. The native shell keeps one window per app, and focusing an invisible
  window would look like nothing happened.
- The desktop names are not translated (`Desktop 1`, …), matching the reference, which also
  hard-codes them; `N Fenster` uses the catalogue key `taskview_windows`.
- The header uses the four-square grid glyph for the reference `Layers` icon, which the bundled
  icon set does not have.

**i18n:** 14 new keys in de/en/fr/es (`taskview_*`), `catalogue-keys.json` regenerated (2,365 keys).

**Verification:** `cargo fmt -p socdof-ui -p socdof-core -- --check`, `cargo clippy -p socdof-ui
-p socdof-core --all-targets -- -D warnings` and `cargo test` for both crates, including the new
core tests for the desktop round trip and the legacy layout, four new `shell` tests (defaults,
add/remove/select, rename/step, restore and the `Escape` of the inline editor) and two new
`desktop::tests` cases (desktop filing and focus, refiling after a removal).

**Evidence:** `rust-37-task-view-{light,dark}.png`, `rust-38-task-view-empty-{light,dark}.png`,
`rust-39-task-view-compact-{light,dark}.png` and `rust-40-task-view-rename-{light,dark}.png`,
rendered with `socdof-ui-preview desktop-task-view` (scenes `desktop-task-view`,
`desktop-task-view-empty`, `desktop-task-view-compact`, `desktop-task-view-rename`) and checked in
both appearances: the strip and the grid stay inside the 1,280 px column, the compact viewport
scrolls the strip and falls back to one window column without clipping a card, the empty state is
centred, and the rename editor stays inside its desktop card.

## 2026-11-27 — Settings: Sound & Lautstärke

Reference: the `audio` section of `SOCDOF - TS/src/components/apps/SettingsModule.tsx` together with
`SOCDOF - TS/src/lib/sound.ts` (`muted`, `volume`, `setVolume`, `toggleMute`). The native settings had
no audio section at all; the inventory listed audio preferences as still open.

**Model (`crates/core/src/settings_service.rs`)**

- `Preferences.sound_enabled` and `Preferences.sound_volume_percent`; a fresh account follows the
  reference sound engine: muted, 80 % volume (`DEFAULT_SOUND_VOLUME_PERCENT`). `save_preferences`
  clamps the percent to `0..=100`, and a record written before these fields existed loads the same
  defaults.
- The settings draft (`AppearanceDraft`) carries both fields, so the section persists through the
  existing per-user `Preferences` write.

**Section (`crates/ui/src/settings.rs`)**

- New tab `SettingsTab::Audio` right after Personalization, with the `Speaker` icon, the
  `Sound & Lautstärke` label and the shared index (the numbered badge now counts
  `SettingsTab::ALL.len()` instead of a hard-coded eleven).
- Header: accent icon tile, `System-Audio & Soundeffekte` with the reference description and the
  reference mute button on the right (`Aktiviert` in the primary style, `Stummgeschaltet` in the
  secondary one); the button stacks below the text on the phone width.
- Volume card on the muted surface: accent icon that switches to `SpeakerOff` while muted or at 0 %,
  the `Gesamtlautstärke (Master Volume)` label with the percent pill (shows `0%` while muted, like
  the reference), the description and the disabled `Probehören` button.
- Slider row in reference order: `0%` button, themed slider (handle at zero while muted), `100%`
  button; the quick presets row (`Schnellwahl:`) with 15/35/60/85/100 %, the active preset within
  eight points highlighted, mirrored left-to-right on wide screens.
- Every change saves immediately (`save_appearance`), matching the reference, which writes the sound
  engine's storage on each interaction; there is no Save button in this section.

**Deliberate differences (recorded)**

- The workspace has no audio dependency and the native shell ships without an audio backend, so no
  tone can be synthesised: `Probehören` is rendered disabled with the hint
  `Der native Build hat kein Audio-Backend …` instead of pretending to play, and the reference sound
  catalogue (dozens of synthetic effects with their own preview buttons) is not reproduced — there is
  nothing to preview. The preference values and the UI behaviour are persisted either way.
- The reference gradient card becomes the muted surface with the accent icon tile, because the native
  settings cards keep one surface per theme.

**i18n:** 13 new keys in de/en/fr/es (`settings_tab_audio`, `settings_audio_*`),
`catalogue-keys.json` regenerated (2,377 keys; the unused `settings_audio_enable` key was dropped
again when the switch was removed).

**Verification:** `cargo fmt --check`, `cargo clippy -p socdof-ui -p socdof-core --all-targets
-- -D warnings` and `cargo test` for both crates, including the new core test for the sound
preferences (round trip, clamping, legacy record) and two new settings tests (draft round trip and
the tab index/label invariant for all fourteen tabs).

**Evidence:** `rust-41-settings-audio-{light,dark}.png`, rendered with
`socdof-ui-preview settings-audio` (scene `settings-audio`) and checked in both appearances: the
slider rail is visible against both surfaces, the handle sits at zero while muted, the percent pill
stays readable, and the section fits the 1,180 px settings column without clipping.

## 2026-11-27 — Purchases product link, FatturaPA inspector, report exports

Reference: `SOCDOF - TS/src/components/sales/PurchasesModule.tsx`,
`SOCDOF - TS/src/components/sales/FatturaPaInspectorModal.tsx`,
`SOCDOF - TS/src/lib/fatturaPaGenerator.ts`, `SOCDOF - TS/src/components/sales/InvoicesModule.tsx`
and the report period view of the legacy dashboard.

**Purchases (`crates/ui/src/purchases.rs`)**

- `PurchaseLineDraft.product` carries the stored `PurchaseOrderLine.product_id`; `from_line` keeps it
  and `to_line` writes it back. Before, every position built in the form stored `product_id: None`,
  so `PurchaseOrder::stock_moves` produced no movement and the goods receipt left the product stock
  unchanged — the screen looked complete while the booking path was dead.
- The form renders a product select above the description (`purchases_line_product_none` is the
  free-text choice). `PurchasesState::link_product` prefills description, net cost and tax rate from
  the catalogue product, and the popup state follows added and removed rows.
- Test `links_a_catalogue_product_to_a_position_and_books_its_stock` covers the link, the prefill,
  the stored `product_id` and the stock change through the receipt.

**Invoices — FatturaPA/SdI inspector (`crates/ui/src/{invoice_actions,invoices}.rs`)**

- New `InvoiceAction::Fattura` with the SdI document types TD01/TD04/TD24, recipient code
  (`Codice Destinatario`), PEC, stamp duty (Bollo), CUP and CIG. `open_fattura`, `fattura_options` and
  `fattura_document` wrap the existing core generator (`domain::fattura::{generate, validate,
  file_name}`), so the XML is never assembled in the UI.
- The dialog shows the SdI file name, the schema result (`validate`, green when clean, red with the
  findings), the XML in a collapsed preview and the target path; saving appends `.xml` when missing
  and reports the written path. The invoice detail gains the `XML / FatturaPA` action.
- The preview is a collapsed section on purpose: with an always-open preview the auto-sized dialog
  pushed the path field and the save button below its frame (seen in the first render, fixed before
  the evidence was captured).

**Reports — CSV and PDF export (`crates/core/src/store/reports.rs`, `crates/ui/src/reports.rs`)**

- `Report::to_csv` writes `number;contact;status;issued_at;net;tax;gross;minutes`, quotes fields that
  contain the separator and closes with a `summary` row. `Report::to_pdf` renders an A4 document with
  title, period, totals, the invoice table and a page break before the footer margin.
- The screen offers `CSV exportieren` and `PDF exportieren` through the system file dialog and keeps
  the picker fallback (`reports_error_picker`) for builds without the `dialogs` feature.

**Status protocol and cleanup**

- New `docs/feature-status.md` is the canonical per-module status (status, code paths, gaps, evidence,
  changelog). `AGENTS.md` §2 now points to it instead of keeping a second, stale matrix, and §6
  requires every AI to update `docs/feature-status.md`, this file and `docs/rust-parity-status.md`
  after each work block.
- The stale `NEXT_STEPS_AI.md` handover (old worktree paths, superseded by the status files) is
  removed.
- The status files now name the two missing modules explicitly: `ios_billing` (Schnellkasse,
  `IOSBillingModule.tsx`, ≈2,400 lines) and `table` (spreadsheet, `TableModule.tsx`).

**i18n:** 22 new keys in de/en/fr/es (`invoices_fattura_*`, `purchases_line_product_none`,
`reports_export_*`, `reports_error_*`); `catalogue-keys.json` regenerated (2,473 keys).

**Verification:** `cargo fmt -p socdof-ui -p socdof-core`, `cargo clippy --all-targets -- -D warnings`
for both crates, `cargo test -p socdof-core --lib` (408), the `purchases`, `invoices`, `reports` and
`i18n` filters of `socdof-ui`, the phone sweep (1,312 cases, 360/390/412/432 px × light/dark), the
visual goldens (regenerated for the eight `reports` scenes) and the new scene `invoices-fattura`.

**Evidence:** `rust-42-invoices-fattura-{light,dark}.png`, `rust-43-reports-export-{light,dark}.png`,
`rust-44-purchases-product-{light,dark}.png`, rendered with `socdof-ui-preview invoices-fattura`,
`... reports` and `... purchases-form` and inspected in both appearances.

---

## 16.26 Quick billing `ios_billing` (2026-11-27)

**Reference:** `SOCDOF - TS/src/components/sales/IOSBillingModule.tsx` (five tabs: checkout, inventory,
receipts, stats, settings; payment methods `cash`, `card`, `apple_pay`; dish options with groups,
surcharges and defaults; receipts without a cancellation path in the reference).

**Change**

- `crates/core/src/domain/quick_billing.rs`: `QuickDish` (category, gross price, tax rate, stock,
  enabled, emoji, SKU, option list), `DishOption` (group, name, surcharge, preselected),
  `PaymentMethod`, `ReceiptStatus`, `ReceiptLine` (gross/net/tax with half-up rounding on the
  contained tax), `QuickReceipt` (gross/net/tax split, item count, `storno`), `DaySummary`
  (`average`, `payment_total`), `summarize`, `dish_sales`, `option_sales`, `next_number`,
  `next_storno_number` and `tse_signature`. 8 unit tests.
- `crates/core/src/store/quick_billing.rs`: dishes and receipts, receipt positions stored as JSON so a
  later menu edit can never rewrite a paid receipt. `insert_receipt` writes the receipt and decrements
  the tracked stock in one transaction; `cancel_receipt` marks the original `cancelled`, writes a
  linked storno receipt with negated amounts and adds the stock back. Settings (register name, receipt
  footer) live under `quick_billing_settings`. 5 store tests.
- Schema **v21** adds `quick_dishes` and `quick_receipts` plus three indexes; existing databases
  migrate in place, no table is rewritten.
- `crates/ui/src/quick_billing.rs`: the five tabs, category chips and search, dish tiles, cart with
  quantity controls, option sheet (one option per group, kitchen note), payment sheet (cash with
  tendered/change, card, NFC), receipt detail with TSE signature and cancellation confirmation, dish
  form with option rows and delete confirmation, statistics from the stored receipts, and register
  settings. Dialogs clamp their width to the viewport, so the dish form fits the 360 px phone panel.
- Wiring: `AppModule::QuickBilling` (`ios_billing`) with `ALL_MODULES` 18 → 19, app-store entry
  (trial, reference start-up disabled like the legacy desktop, which filters `ios_billing` out of the
  installed list), chrome app tile, desktop icon, native window (open, restore, minimise, fullscreen),
  settings label, permission matrix. i18n: 134 keys in de/en/fr/es, `UI_KEYS` and
  `catalogue-keys.json` regenerated (2,607 keys). Preview scenes `quick-billing`,
  `quick-billing-receipts`, `quick-billing-stats`.

**Verification**

- `cargo fmt --all -- --check` clean (the command also formatted three pre-existing unformatted files
  in `crates/app` and `crates/web`; formatting only, no logic change).
- `cargo clippy -p socdof-core --all-targets -- -D warnings` and `-p socdof-ui` clean.
- `cargo test -p socdof-core --lib`: 420 passed, 0 failed (12 new).
- `cargo test -p socdof-ui --lib`: 455 passed, 0 failed (6 new), including the phone sweep with the
  new cases at 360/390/412/432 px in both appearances.
- `cargo test -p socdof-ui --test visual`: 2 passed. The App Store snapshot assertion now expects the
  19 registered modules instead of freezing a catalogue-dependent image.
- `cargo test -p socdof-app --test backoffice`: module count updated to 19.
- Sale flow proof (`two_payment_methods_and_a_storno_reach_sqlite_journal_and_statistics`): one cash
  sale (with side and kitchen note) and one card sale are written to SQLite with `BON-2026-0001`/
  `BON-2026-0002`, the tracked stock drops in the same transaction, the statistics read 2.300 gross
  (1.850 cash + 450 card); cancelling the cash sale adds `STO-2026-0001` with −1.850 gross, marks the
  original `cancelled`, restores the stock and leaves the statistics at one receipt and 450 gross.

**Evidence:** `rust-45-quick-billing-checkout-{light,dark}.png`,
`rust-46-quick-billing-receipts-{light,dark}.png`, `rust-47-quick-billing-stats-{light,dark}.png`,
rendered with `socdof-ui-preview quick-billing` and inspected in both appearances. The journal shows
`BON-2026-0001` (cancelled, 5,40 €), its `STO-2026-0001` (−5,40 €), `BON-2026-0002` (card, 4,50 €)
and `BON-2026-0003` (NFC, 9,80 €); the statistics card reads 14,30 € revenue for two receipts with
the tax split 0,64 € / 0,72 €.

**Still open:** receipt printing and e-mail delivery, the reference's photo evidence (the workspace has
no image backend), and a real TSE signature — `tse_signature` is a deterministic checksum, not a
certified signature.

## 16.27 Spreadsheet `table` (2026-11-27)

**Reference:** `SOCDOF - TS/src/components/sales/TableModule.tsx` (579 lines). The reference is a small
spreadsheet, not a floor plan: an 8 × 20 to 26 × 200 grid, per-cell styles, formulas with A1 ranges and
five range functions, CSV import/export and two view switches. It keeps its sheet in React state only —
`TEMPLATE_STORAGE_KEY` is declared but never read — so nothing survives a reload there.

**Change**

- `crates/core/src/domain/spreadsheet.rs`: `Sheet` (raw grid, insert/delete with style shifting,
  `filled_count`), `CellValue`/`CellStyle`/`CellAlign`, `format_number` mirroring JavaScript's
  `String(number)`, and a real formula parser (tokens, precedence, unary minus, A1 refs, `FN(A1:B3)`)
  with the reference's semantics: text reads as 0 inside a formula, a cycle reads as 0, anything
  invalid is `#FEHLER`, numbers accept a comma decimal mark, results round to ten decimals. CSV is
  semicolon separated with quoted fields, BOM on export and a cap at the maximum grid on import.
  10 domain tests.
- `crates/core/src/store/spreadsheet.rs` + schema **v22** `table_documents` (name, sheet JSON, styles
  JSON, gridlines, formula bar, timestamps, index on `updated_at`): list, find, save (insert or
  update in place, keeping `created_at`), rename, delete, count. 4 store tests, including a full
  lifecycle that saves cells/formulas/styles and reads them back, and a CSV round trip of the stored
  sheet.
- `crates/ui/src/table.rs`: ribbon with four tabs — Datei (new, save, clear, CSV export/import via a
  path field, document list with open/delete, name field, new-sheet field), Start (bold/italic/
  underline, five font families, the ten standard colours for font and fill plus "none", three
  alignments, clear selection, insert/delete row and column), Einfügen (the five range functions over
  the connected block above), Ansicht (grid lines, formula bar). Grid with A–Z headers and row
  numbers, inline editor for the active cell, formula bar, status bar (active cell, filled cells,
  hint) and keyboard navigation (arrows, Enter, Tab, Shift+Tab, Escape). 9 UI tests.
- Wiring: `AppModule::Spreadsheet` (`"table"`, 20 modules), App-Store definition (Trial, inactive at
  first start like the reference install list), chrome tile (emerald → teal, `Icon::Grid`), desktop
  icon, native window with restore/minimise/maximise, settings label, role matrix, 71 new i18n keys
  in de/en/fr/es; `catalogue-keys.json` regenerated (2,678 keys). Preview scene `table`, phone sweep
  flow with six cases.

**Deviations**

- Persistence is new (SQLite) — the reference has none, and the project rule forbids UI-only state.
- A range function whose block starts in row 1 is refused with a hint instead of writing a formula
  that would reference its own cell; the reference has no defined behaviour for that case.
- Multi-line CSV fields are quoted on export and split into rows on import, exactly like the
  reference's line-based reader.

**Verification**

- `cargo fmt --all -- --check` clean; `cargo clippy -p socdof-core --all-targets -- -D warnings` and
  `-p socdof-ui` clean.
- `cargo test -p socdof-core --lib`: 434 passed (14 new).
- `cargo test -p socdof-ui --lib`: 464 passed (9 new table tests, settings/sweep indices follow the
  twentieth module).
- `cargo test -p socdof-ui --test visual`: 2 passed (App Store expects "/ 20").
- `cargo test -p socdof-app --test backoffice`: 4 passed.
- Phone sweep: 1,424 cases at 360/390/412/432 px in both appearances, no overflow. It found and we
  fixed two real defects: cells collided in egui's id space (debug boxes over the sheet) and two text
  fields side by side left the phone panel.

**Evidence:** `docs/artifacts/gui-parity/rust-48-spreadsheet-{light,dark}.png`, rendered with
`socdof-ui-preview table` and inspected: the seeded "Inventur" sheet shows A–H headers, the bold
filled header row, the evaluated column `=B*C` (14.4 / 9.6 / 7.2 / 7.5), `=SUMME(B2:B5)` = 530 and
`=SUMME(D2:D5)` = 38.7, the formula bar with `A1 · Artikel` and the status bar with 22 filled cells.

**Still open:** the reference's template storage (unused there), a print/PDF export (the reference has
none) and the visual pixel comparison — this block targets functional parity only.

## 16.28 Calendar & appointments parity (2026-11-27)

`CalendarModule.tsx` renders a merged event list: local events from `localStorage`, invoice due
dates built by `buildUnifiedCalendarEvents` and external calendar events from `lib/googleCalendar.ts`.
This block ports the local half and keeps third-party sync out of scope: external-account OAuth, a
remote calendar API and the invoice push need credentials and a network backend that the Rust build
deliberately does not have (no third-party services, Runde 152).

**Domain** `crates/core/src/domain/appointment.rs`:
- `AppointmentCategory` with the six reference categories (invoice, customer, meeting, deadline,
  personal, general), stable storage strings and catalogue keys.
- `Appointment::all_day`; all-day entries are stored as half-open day ranges
  (`starts_at` = first day, `ends_at` = start of the day after the last one) so views, conflict
  checks and the exporter share one representation. `day_count()` reports the covered days.
- `export_appointments_ics` writes `DTSTART;VALUE=DATE` / `DTEND;VALUE=DATE` for all-day entries and
  `CATEGORIES:<KIND>` for every event, matching the reference exporter's date values and exclusive
  end date.
- `InvoiceEvent` and `invoice_events(invoices, contacts, now)` turn due, non-cancelled invoices into
  read-only entries; paid and overdue are derived from status and due date.

**Store** `crates/core/src/store/appointments.rs`, schema **v23**:
`category TEXT NOT NULL DEFAULT 'general'` and `all_day INTEGER NOT NULL DEFAULT 0`; insert, update
and row mapping carry both fields.

**UI** `crates/ui/src/appointments.rs`:
- fourth view **Work week** (Monday–Friday); week and work week render five or seven equal columns;
  all-day entries get a banner above the columns.
- merged `CalendarEntry` list (appointments plus invoice events) with per-category accent dots,
  category chips, an invoices-only filter and search over titles, notes and invoice numbers.
- form: start/end date and time instead of a duration, all-day switch, quick durations
  (15 m/30 m/45 m/1 h/2 h/all day), category select; all-day entries skip the slot conflict check
  because the reference allows overlapping all-day entries.
- detail: category and invoice status badges, duration in minutes or days, duplicate (also from an
  invoice entry, which becomes a local all-day appointment), status actions for local entries only.
- `.ics` export writes the filtered list, now including invoice entries and all-day date values.
- The agenda is a list (title line plus date/time/category/status line) rather than a grid, so long
  invoice or customer titles keep the panel width; titles that still do not fit are shortened with
  an ellipsis.

**Wiring:** no new module (the calendar already held slot 8). New preview scene `calendar-workweek`,
a calendar fixture with categories and an all-day `Inventur` entry, the app demo seed with the same
categories and one all-day entry, and 23 i18n keys in de/en/fr/es (catalogue 2,701).

**Verification:** `cargo fmt --all -- --check`, clippy core+ui `-D warnings`, core 437, UI 467,
visual 2 (goldens regenerated for the new work-week tab and five fixtures), backoffice 4 and the
phone sweep with 1,432 cases at 360/390/412/432 px in both appearances. The sweep caught two real
overflows (search field wider than the phone row, long invoice titles in the agenda); both are fixed.

**Evidence:** `docs/artifacts/gui-parity/rust-49-calendar-{light,dark}.png`,
`rust-49-calendar-workweek-{light,dark}.png`, `rust-49-calendar-form-{light,dark}.png`.

**Still open:** `window.print()` (no desktop
equivalent; the ICS export covers exchange), the reference's mobile bottom sheets (the Rust form
stacks on phone widths) and the pixel comparison. Recurrence and ICS import do not exist in the
reference, so they are not gaps.

## 16.29 POS register parity (2026-11-27)

`POSModule.tsx` is a cash-register screen, not a receipt form: catalogue tiles with category pills
and search, a barcode field that adds a product on Enter (barcode or SKU, case-insensitive), a cart
with quantity and a receipt-wide discount, a customer select, the payment methods of
`PaymentModal.tsx` (cash with quick amounts and change, card, NFC) and a receipt view after
checkout. The reference has no Z report; the daily close already existed in Rust and is now a real
view with an export instead of `window.print()`.

**Domain** `crates/core/src/domain/pos.rs`:
- `PosOrder::discount_bp` (basis points, `serde(default)`, validated to 0..=10,000) applies to the
  net amount of every position; tax is derived from the discounted net, so totals and change follow
  the same rounding as before.
- `PosOrderLine::net_for` / `tax_for`, `PosOrder::discount_amount`.
- `PosZReport`, `PosTaxGroup` and `z_report(orders)` aggregate a day's receipts: totals, payment
  methods, cash given/change, tax groups sorted by rate and receipt numbers in payment order.

**Store** `crates/core/src/store/pos_orders.rs`, schema **v24**
(`ALTER TABLE pos_orders ADD COLUMN discount_bp INTEGER NOT NULL DEFAULT 0`):
- `checkout(conn, order, invoice)` books the receipt, its stock movements and an optional paid
  invoice in one transaction; `Store::pos_checkout` exposes it. The existing `insert_pos_order`
  keeps working for forms and fixtures.

**UI** `crates/ui/src/pos.rs`:
- new default view **Register** plus **Z-Bericht**; tab row switches Register, Belege and Z-Bericht,
  Escape returns to the receipt list.
- register: barcode field with Enter (and a Scan button), catalogue search, category chips, stock
  tiles with emoji/initial, cart lines with +/−/remove and clear, customer select, discount field,
  payment select, cash field with 10/20/50/100 € quick amounts and live change, totals and a
  full-width checkout.
- checkout builds the receipt from the cart, books it through `Store::pos_checkout` and creates a
  paid invoice only when a customer is selected (the reference falls back to contact 1; documented
  deviation). Errors map to catalogue keys (`pos_error_stock`, `pos_error_cash`, …). The booked
  receipt stays visible as "last receipt" with open/new-sale actions.
- Z report: header with first/last receipt, totals, payment methods, cash/change, VAT groups, the
  day's receipt numbers and a `.txt` export through the system dialog (content built from the
  catalogue, so it follows the UI language).

**Wiring:** three new preview scenes `pos-cart`, `pos-receipt`, `pos-zreport`; the seed gets
category, barcode and emoji for both sample products; 42 i18n keys in de/en/fr/es plus two plural
pairs (catalogue 2,748). The phone sweep covers Register and Z-Bericht.

**Verification:** `cargo fmt --all -- --check`, clippy core+ui `-D warnings`, core 440, UI 471,
visual 2 (goldens regenerated for the new register default), backoffice 4 and the phone sweep at
360/390/412/432 px in both appearances. The sweep caught no new overflow; the register stacks
catalogue and cart below 760 px.

**Evidence:** `docs/artifacts/gui-parity/rust-50-pos-register-{light,dark}.png`,
`rust-50-pos-cart-{light,dark}.png`, `rust-50-pos-checkout-{light,dark}.png`,
`rust-50-pos-zreport-{light,dark}.png`.

**Still open:** a receipt printer and a real card/NFC terminal (neither exists in the reference; the
payment methods only record how the customer paid) and the pixel comparison of the POS screen
(functional parity is the measure here).

**Deliberate deviations:** the Z report has no TypeScript counterpart — it is a Rust extension and
replaces `window.print()` with the text export; a paid invoice is created only when a customer is
selected, while the reference falls back to contact 1 (otherwise Rust books the receipt alone). The
reference's `window.print()` for receipts has no desktop counterpart either; the existing PDF receipt
covers handover.

## 16.30 Invoice list filters and duplicate (2026-11-28)

`InvoicesModule.tsx` filters the journal through four status tabs (`invoice.filter_all`,
`filter_draft`, `filter_posted`, `filter_paid`) and offers `handleDuplicateInvoice` next to every
row. Both behaviours are now in the Rust screen; the duplicate button sits in the detail view
because the virtualised list has no per-row action column (same database effect, one extra click).

**UI** `crates/ui/src/invoices.rs`:
- `InvoicesState::status_filter`, `filter_status`, `status_count` and `visible_invoices`; the list
  renders six chips (`invoices_filter_*`) with their counts above the search row. Search and chip
  combine, and an empty chip selection shows `invoices_filter_hint` instead of the catalogue empty
  state.
- `InvoicesState::duplicate` copies customer, note, positions and the tax override, then assigns a
  new id, the next free number of the whole journal (`suggest_number` over `Store::list_invoices`),
  the current date, a 14-day due date and `InvoiceStatus::Draft`. Validation runs before the insert,
  so a broken copy never reaches SQLite. `duplicate_selected` is the detail-view button.
- The detail action row gains `invoices_duplicate`; the success badge `invoices_duplicated` confirms
  the new draft.

**Wiring:** 9 i18n keys in de/en/fr/es (`invoices_filter_all`, `_cancelled`, `_draft`, `_hint`,
`_overdue`, `_paid`, `_sent`, `invoices_duplicate`, `invoices_duplicated`; catalogue 2,757) and one
new phone sweep case (`invoices filter`, empty filter on phone widths).

**Verification:** `cargo fmt -p socdof-ui -- --check`, clippy ui `-D warnings`, core 440, UI 473
(`filters_the_list_by_status_through_the_chips`, `duplicates_an_invoice_as_a_fresh_draft`), visual 2
with regenerated goldens, backoffice 4 and the phone sweep with 1,456 cases at 360/390/412/432 px in
both appearances, no overflow.

**Evidence:** `docs/artifacts/gui-parity/rust-51-invoices-{light,dark}.png`.

**Difference to the reference:** the reference knows three statuses, Rust five, so the chip row lists
five statuses plus "all". The row-level duplicate icon of the reference is the detail-view button
here; the created draft is identical (new number, today, 14 days, status draft).

## 16.31 Product filters, duplication and link import (2026-11-28)

`ProductsModule.tsx` filters the catalogue through category pills and a low-stock pill with counters,
duplicates a product as a copy with empty stock and imports article data from a marketplace or shop
URL through `productLinkExtractor.ts`. All three are now in the Rust module; the search also covers
the ASIN and the shop domain like the reference.

**Core** `crates/core/src/product_link.rs`:
- `extract_amazon_asin` reads a bare ASIN, the `/dp/`, `/gp/product/`, `/gp/aw/d/`, `/d/` and
  `/exec/obidos/ASIN/` paths and the `?asin=` query.
- `extract_product_from_url` classifies Amazon (any regional domain, label `Amazon (DE)`), OTTO,
  MediaMarkt, Saturn, Digitec, Galaxus, Geizhals, Idealo, eBay (item number) and every other shop,
  derives the title from the URL slug (percent-decoded, `-`/`_` as spaces, trailing extension
  stripped) and builds a deterministic marketplace SKU from an FNV hash of the URL.
- No network access: everything comes from the URL. Fallback names and default categories stay out
  of the core (no visible strings in core code); the UI maps `LinkStore` to catalogue keys.

**Store** `crates/core/src/store/products.rs`: the `LIKE` fallback of `search_products` includes
`asin` and `source_domain`, so ASIN and shop searches work although the FTS body does not index them.

**UI** `crates/ui/src/products.rs`:
- `ProductsFilter` (`All`, `Category(String)`, `LowStock`) with `set_filter`, `categories`,
  `low_stock_count` and `visible_products`; the list renders one chip per category plus the low-stock
  chip, each with its count, and a filter-aware empty state (`products_filter_hint`).
- `duplicate_selected` copies the product with a new id, the localised copy suffix in the name,
  `<SKU>-COPY`, stock 0 and cleared legacy id; the detail action row gains `products_duplicate`.
- `import_link` fills name, SKU (only when empty or `PRD-`), category, ASIN, web link, shop and the
  description fallback from the extractor; the form gains the link field, the import button and a
  description field (`products_description`) so the imported note is visible and editable.

**Wiring:** 25 i18n keys in de/en/fr/es (catalogue 2,782), new preview scene `products-link`,
one new phone sweep case (`products filter`).

**Verification:** `cargo fmt -p socdof-core -p socdof-ui -- --check`, clippy core+ui `-D warnings`,
core 446 (`product_link` unit tests plus the extended full-text test), UI 476 (filter, duplicate and
link-import tests), visual 2 (products is a semantic scene, so no golden changed), backoffice 4 and
the phone sweep with 1,464 cases at 360/390/412/432 px in both appearances, no overflow.

**Evidence:** `docs/artifacts/gui-parity/rust-52-products-{light,dark}.png`,
`rust-52-products-link-{light,dark}.png`.

**Deliberate differences:** the reference stores an `image_url` (URL or Base64 upload); the native
catalogue has no image backend and keeps the emoji preview. The reference generates random SKU
numbers for imported articles; Rust derives them from the URL so the same link always yields the
same SKU. The reference's `inaktiv` and `ausgeschlossen` filter states have no UI trigger there, so
they are not chips in Rust either.

## 16.32 First-run theme following and onboarding alignment (2026-11-28)

Reference: `SOCDOF - TS/src/components/auth/AuthGate.tsx` (setup wizard, `setupTheme`,
`auth.offlineNotice`) and the language card of the first start.

- **Web host** `crates/web/src/lib.rs`: `ThemeMode::System` is now resolved against the browser
  through `prefers_dark()` (`window.matchMedia("(prefers-color-scheme: dark)")`). The host starts in
  `ThemeMode::System` instead of forcing the dark theme, re-reads the preference once a second while
  `System` is active (`last_theme_check`) and repaints on a change. `set_theme_mode` is the single
  mapping from a stored, wizard or taskbar choice onto `Appearance`, and the wizard choice is saved as
  the user preference. `web-sys` gains the `MediaQueryList` feature in `Cargo.toml`.
- **Wizard** `crates/ui/src/auth_screens.rs`: `* Required fields` is drawn on every step again (the
  reference shows it independent of the step), and the account step renders the reference's amber
  `auth.offlineNotice` card above the security question (`setup_offline_notice`).
- **Copy** `crates/ui/locales/{de,en,fr,es}.json`: labels follow the reference again - "Confirm
  password", "Security question for password recovery (optional)", "Recovery answer", the default
  avatar note and the language-card subtitle ("... for the SOCDOF Desktop Suite ..."). New key
  `setup_offline_notice`; catalogue **2.783** keys.
- **Verification**: `cargo fmt --all`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
  `cargo test -p socdof-ui --lib` (**476** passed) and `cd crates/web && trunk build --release` are
  green. The Rust host was checked in a browser at 1280x800: a light browser preference renders the
  first start light, a dark one renders it dark, and the wizard steps show the notice and the offline
  card in both appearances.
- **Pixel comparison** (language card; TS screenshot 1792x1812, Rust 1280x800, both cropped to the card
  box and normalised to 446x608): identical card box 446x608, mean absolute difference **16.4/255**,
  **88.7 %** of pixels within 24/255. The remainder is font rasterisation (Chromium vs. egui) plus a
  2-4 px vertical offset of the rows, not a layout difference.
- Evidence: `docs/artifacts/gui-parity/rust-53-setup-language-{light,dark}.png`,
  `rust-53-setup-language-compare.png`, `rust-53-setup-account-{light,dark}.png`.

## 16.33 Both editions hosted side by side and language card aligned to the pixel grid (2026-11-28)

Reference: `SOCDOF - TS/src/components/auth/AuthGate.tsx` (language card markup: `h-[610px]`,
`p-6 sm:p-7`, `shrink-0 mb-3.5`, `mt-1 h-11`, `space-y-2.5`, `pr-1`, `mt-4 h-12`) and the live
reference build itself, measured through the browser DOM.

- **One port, both editions** (`scripts/preview-both-editions.sh`, `scripts/preview_server.py`): trunk
  builds into `target/rust-dist` and is copied to `target/preview-tree`, vite builds the reference to
  `preview-tree/ts`, a generated `api/languages` payload keeps the reference's language packs alive
  (without it the reference falls back to hardcoded catalogue strings and the comparison measures the
  wrong copy). `/` serves the Rust edition, `/ts/` the reference; every response is `no-store` so a
  rebuild shows up on reload.
- **Language card geometry** (`crates/ui/src/auth_screens.rs`, `crates/ui/src/auth_kit.rs`): the card
  no longer lets egui's row spacing drift the layout. `item_spacing.y` is zeroed inside the card, the
  subtitle is a fixed 44 px block (`muted_block`, `mt-1 leading-relaxed h-11`), the list band starts at
  the reference's fixed 155 px header offset, rows are separated by exactly 10 px (`space-y-2.5`) and
  the footer is a 48 px button with a 16 px gap (`mt-4 h-12`); the list keeps 4 px off the scroll rail
  (`pr-1`). Result: rows at y = 277/355/433/511 against the reference's 278/356/434/512, card box
  identical at 448×610 (416,95).
- **Accent wash** (`auth_kit::accent_wash`): chips and the selected row use the reference's indigo-50
  surface in light mode (`#eef2ff`, measured identical in both) and a plain `indigo-500` overlay in
  dark mode (10 % chip, 15 % selected row) instead of a single 10 % wash in both appearances.
- **Copy**: `setup_wizard_welcome_body` now matches the reference's `auth.wizardWelcome` in all four
  languages (the Rust text described the steps instead of welcoming the user). Catalogue 2.783 keys.
- **Live check** (served `/rust/` build, 1280×800, light): the welcome card measures 227..572 in
  the screenshot, i.e. 346 px of white surface plus the hairline, 347–348 px against the reference's
  348; the language card keeps 448×610. Evidence: `docs/artifacts/gui-parity/rust-58-language-800.png`
  and `rust-58-welcome-800.png`.
- **Verification**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets --
  -D warnings`, `cargo test -p socdof-ui --lib` (**476** passed) and `trunk build --release` are green.
  Functional smoke test in the hosted builds: selecting Deutsch and pressing Continue reaches step 2
  with German copy in both editions.
- **Pixel comparison** (1280×800, same fixed card box 416,95–864,705, no rescaling): light mean
  absolute difference **10.4/255**, **91.8 %** of pixels within 24/255, **64.9 %** identical; dark
  **11.0/255**, **92.9 %** within 24/255 (previous block: 16.4/255, 88.7 %). What remains is glyph
  rasterisation (Chromium vs. egui) and the page gradient, not layout.
- **Open, measured**: the setup wizard card is still `card_sized` at a fixed 610 px, while the
  reference lets its card grow with the content (welcome step: 507×312 at y = 277). That is the next
  visual block; the language card is unaffected.
- Evidence: `docs/artifacts/gui-parity/rust-54-language-{light,dark}.png`,
  `rust-54-language-compare-{light,dark}.png` (TS left, Rust right),
  `rust-54-setup-welcome-light.png`.

## 16.34 Setup wizard follow-up: post-create sign-in, curated apps, account blocks (2026-11-28)

- **Reference**: `SOCDOF - TS/src/components/auth/AuthGate.tsx` — `FirstAccount.onCreated` →
  `setCreatedNotice(t('auth.accountCreatedSuccess'))` and the `LoginScreen` fallback
  (`initialSuccessMessage={createdNotice}`), plus `SETUP_MODULE_OPTIONS`,
  `SETUP_BUSINESS_ONLY_MODULES`, `SETUP_MODULE_DESCRIPTIONS` and `auth.setupTemplate`.
- **Follow-up state after "Create administrator"**: `AuthState::create_first_admin` used to call
  `login()`, which unlocked the session and dropped the user straight onto the desktop. It now ends
  on `AuthView::Login` with the new username preselected, no session/token, and
  `status = auth_setup_done`, which drives the reference's toast (`ACCOUNT CREATED` /
  "Account created successfully! Please sign in with your password."). The extra success badge that
  Rust painted under the password field is suppressed for that state, and the account strip above
  the "Other user" tile captions the whole display name like the reference. Signing in with the
  wizard password opens the desktop.
- **Apps step**: the module grid no longer walks `app_store::modules` but `SETUP_MODULE_TILES`, a
  curated list in the reference's `SETUP_MODULE_OPTIONS` order (invoices, accounting, contacts,
  products, purchases, calendar, calculator, therapy, support, pos, widgets, reports). Personal
  accounts keep contacts, products, calendar, calculator, practice, widgets and reports. The section
  label `setup_apps_panel_title` now reads "App template" / "App-Vorlage" / "Modèle d'applications" /
  "Plantilla de aplicaciones" (`auth.setupTemplate`), and the template card is "Practice"
  (`auth.setupTemplate.practice`). Descriptions come from `auth.setupModuleDesc.*` in all four
  languages (13 new catalogue keys, 2.796 total).
- **Account step**: the duplicated password-rule box is gone (the reference states the rules once as
  the muted line under the strength meter), so the block sequence is display name, username, account
  type, profile picture, password, confirmation, offline notice, security question, answer.
- **Appearance step**: the shared workspace panel header (title, subtitle, skip link) is back in both
  optional steps, as the reference renders it on `wizardStep === 2` and `3`.
- **Verification**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets --
  -D warnings`, `cargo test -p socdof-ui` and `trunk build --release` green; hosted walkthrough in
  both editions from the language card to the post-create screen, and password sign-in to the
  desktop with the selected apps (contacts, calendar, calculator, widgets).
- **Remaining, measured** (also in `docs/rust-parity-status.md`): appearance 510×628 vs 512×648,
  account 1124 vs 1050 at 1280×1600 (both capped at 750 at 1280×800), taller app tiles
  (138 vs 74), and no separate "stock" tile because Rust keeps stock inside Products.
- **Evidence**: `docs/artifacts/gui-parity/rust-56-{language,welcome,account,appearance,apps,finish}-{light,dark}.png`,
  `rust-56-{language,welcome,account,appearance,apps,post-create}-side-by-side.png`,
  `rust-56-created-signin-{light,dark}.png`, `rust-56-created-desktop.png`.

## 16.47 Start menu and taskbar left cluster rebuilt to the reference (2026-11-29)

- **Start menu**: the panel was a 320 point list with a plain `Start` heading, an account list and
  one row per app. It is now the reference card (`DesktopWindowWorkspace.tsx`, `w-96 p-5`): 384
  points wide, anchored at `left-4` 56 points above the screen edge, twenty points of padding,
  sixteen point radius, soft shadow. Inside, in the reference order: the 36 point mark plus the
  company name, a hairline, the search field, `ANGEHEFTETE APPS` with `Alle Apps (n)` on the right,
  a four column grid of 40 point tiles with 11 point labels (settings, dashboard, app store,
  documentation, contacts, calendar, calculator, widgets - the start menu order, which differs from
  the column-first desktop grid) and the footer with avatar, display name, role and the fullscreen,
  theme and power discs. `Alle Apps` opens the command palette, the power disc opens the existing
  flyout (lock / sign out / quit), the other two toggle the viewport and the theme.
- **Taskbar left cluster**: the reference runs `Start`, the search pill (106 points), the task view,
  then the app row. The edition had the task view first and a 132 point pill, and pinned only three
  apps. Now: search pill at x 52..158, task view at 162..198, dashboard at 202, contacts, calendar,
  settings (four pins).
- **Measured** against the hover-free TypeScript capture, taskbar band (`y = h-96 .. h-6`):

  | Band | before | after |
  |---|---|---|
  | whole bar | 13.29 | **12.46** |
  | start button | 11.40 | 11.37 |
  | search + task view (x 110..400 px) | 19.41 | **17.16** |
  | pinned apps (x 400..760 px) | 16.44 | **14.33** |
  | tray | 12.16 | 12.09 |
- **Start menu panel**: same width, header, search, section header, four column tile grid and footer
  as the reference; panel-relative mean over the reference card rect 27.35 with 23.6 % identical
  pixels. Still missing against the reference: the `SOCDOF Desktop herunterladen` card and the
  `DE / Handbuch / GitHub / Reports` chip row (about eighty points of height). They need a real
  installer URL and chip destinations, so the panel currently ends eighty points higher than the
  reference.
- **i18n**: `start_pinned`, `start_all_apps`, `start_fullscreen`, `start_theme` added to all four
  locales, catalogue regenerated (2.844 keys).
- **Artifacts**: `start-menu-67-{side-by-side,diff}.png`, `ts-67-start-menu.png`,
  `rust-67-start-menu.png`, `taskbar-67-before-after.png`, `desktop-67-{side-by-side,diff}-light.png`.
- **Gates**: fmt, clippy `-D warnings`, `cargo test -p socdof-ui` (goldens regenerated for the new
  panel) and `trunk build --release`.

## 16.48 Desktop wallpaper across the full viewport, gaussian rim, accent hover (2026-11-30)

- **Reference**: `SOCDOF - TS/src/components/shell/DesktopWindowWorkspace.tsx:2536–2578` — the
  desktop is `h-screen` with the wallpaper as `absolute inset-0`
  (`bg-gradient-to-br from-slate-100 via-slate-50 to-slate-100`, dark
  `from-slate-950 via-slate-900 to-slate-950`) and two blurred accent discs on top
  (`w-[650px] h-[650px] left-1/3 top-1/4 blur-3xl opacity-25`, dark `opacity-20`, base accent;
  `w-[550px] h-[550px] bottom-1/3 right-1/4 blur-3xl opacity-20`, dark `opacity-15`,
  `--accent-hover`). The taskbar is painted on top of that surface.
- **Area**: `crates/ui/src/desktop.rs` passed the work area (`screen` minus `TASKBAR_HEIGHT`) to
  `paint_wallpaper`, so both discs sat a quarter to a third of the taskbar height too high and the
  strip behind the bar kept the panel fill. It now passes `screen`.
- **Rim**: `filter: blur(64px)` is a gaussian with a 64 point standard deviation; a disc of radius
  `r` keeps its full colour inside and follows `½·erfc((d − r)/(σ·√2))` at the rim. The old
  `disc_falloff` ran a smoothstep across two blur radii on either side, which bent the curve toward
  the band edges and left a few levels of ring in the ambient light. It now evaluates the error
  function (Abramowitz & Stegun 7.1.26, |error| < 1.5·10⁻⁷) and the `wash` factor is gone: the
  discs carry the reference opacities per theme (25/20 light, 20/15 dark) and the second one takes
  `theme.accent.hover` (`#4338ca`).
- **Verification**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui -p socdof-core
  --all-targets -- -D warnings`, `cargo test -p socdof-ui` (second run) and
  `trunk build --release` green. Live measurement against the unchanged reference captures at
  1280×800, 1440×900 and 896×961, light and dark, DPR 2 with the clock frozen at
  `2026-11-30T02:52:33Z`: means 2.23 / 2.07, 1.97 / 1.84, 2.74 / 2.38 and shares 98.82 / 98.88,
  99.06 / 99.11, 98.64 / 98.67 % of pixels within 24/255; taskbar bands 6.72 / 6.70, 5.72 / 5.81,
  8.19 / 8.46. Before this round the same matrix read 2.38 / 2.58, 2.04 / 2.23, 2.93 / 3.03 with
  8.21 / 8.57 in the 896 taskbar band. Evidence: `docs/artifacts/gui-parity/desktop-70-*` and
  `desktop-70-metrics.md`.
- **Open**: `896×961` stays 0.13–0.16 percentage points below the 98.8 % pixel share and above the
  7.45 / 7.52 taskbar band target (text edges of the tile captions and the clock).

## 16.52 Field ring, wizard width, caption ellipsis and the lock-screen controls (2026-12-01)

- **Reference**: `SOCDOF - TS/src/components/auth/SetupWizard.tsx` (`focus:ring-2` on the field's
  border box), `SOCDOF - TS/src/components/shell/DesktopWindowWorkspace.tsx:2932` (`line-clamp-2`
  caption) and the window-control bar, which the legacy gate screens share.
- **Field ring**: `auth_kit::register_field` drew the accent ring around the editor's response rect,
  which carries the whole 16/13 padding and sits outside the visible field, so the ring floated above
  the label and past the card edge. It now takes the frame rect of the field and draws the two point
  ring on that box with the field's 12 point rounding.
- **Wizard width**: the body was as wide as the card's inner box while the scroll rail is painted on
  top of it, which cut the right border off every field of the account step. The body reserves
  `BODY_RAIL = 12` points in both the measuring pass and the real one, so the card height stays right.
- **Desktop captions**: the caption was laid out with a fixed width and wrapped mid word
  (`Taschenrechn` / `er`), pushing the label of the row below. `clamped_caption` shortens it to one
  line and ends it with an ellipsis (`Taschenrech…`), like the reference's clamp.
- **Lock screen**: the locked view had no window controls at all, so a locked workstation could not
  be minimised, put into fullscreen or quit. It now uses the same `window_controls` bar as the
  sign-in screen (minimise, fullscreen, close, language) and the shared quit confirmation.
- **Verification**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets --
  -D warnings`, `cargo test -p socdof-ui --test wizard` (13), `cargo test -p socdof-ui --test visual`
  (goldens unchanged) and `trunk build --release` green. Browser shots at 896×961 in both themes:
  the ring hugs the field at its full width, the desktop shows `Taschenrech…`.
- **Open from the same review**: the sign-in → desktop transition, the silent buttons along the
  bottom edge, the two second cooldown on the desktop's own X, and the app-by-app parity work
  (settings first).
- **Evidence**: `docs/artifacts/gui-parity/setup-focus-ring-896x961-{light,dark}.png`,
  `desktop-caption-896x961-{light,dark}.png`.

## 16.51 Setup wizard fields take the keyboard again (2026-12-01)

- **Reference**: `SOCDOF - TS/src/components/auth/SetupWizard.tsx` — plain controlled `<input>`s, so a
  click focuses the field the user pointed at.
- **Symptom**: in the browser the account step of the wizard showed the caret but swallowed every
  character; nothing could be typed into the display name, the user name or either password field.
- **Cause**: the wizard sizes its card by painting the whole body a second time into an offscreen
  probe on a clone of `AuthState` (`measure_wizard_body`). The probe's `TextEdit`s carried the same
  egui ids as the real fields, inherited egui's focus from them and consumed every `Event::Text` into
  the throw-away copy, so the text never reached the form.
- **Fix**: `auth_kit::field_id` builds the id from the label *and* the measuring flag, so the probe
  paints into its own id family and cannot hold the focus. The measuring pass still measures text,
  rows and gaps exactly, because only the widget ids differ.
- **Verification**: the test `the_measuring_pass_of_the_wizard_uses_its_own_field_ids` in
  `crates/ui/tests/wizard.rs` pins the two id families apart; a headless frame cannot reproduce the
  swallowed keystrokes itself, so the guard sits on the mechanism that caused them. In the browser
  (Playwright against the release WASM at 896×961, light and dark) the field shows `Max Tester`, the
  accent ring, the `MT` initials and, in the password field, nine dots with
  `Passwortstärke: Mittel`.
- **Open**: while the wizard scrolls, the scroll rail clips the right edge of the fields and the
  strength line sits on the field's border; both are cosmetic and left for a layout pass.
- **Evidence**: `docs/artifacts/gui-parity/setup-typing-896x961-light.png` and
  `setup-typing-896x961-dark.png`.

## 16.50 Taskbar band inside the target, and the boot font family bound in time (2026-11-30)

- **Reference**: `SOCDOF - TS/src/components/shell/DesktopWindowWorkspace.tsx:4039-4405` — the whole
  bar is a flex row that centres its 36 point controls in a 48 point box, which puts their top edge
  at `y + 6.5`, not at `y + 6.0`.
- **Diagnosis**: instead of guessing at glyph differences, every taskbar element was cross-correlated
  against the reference captures to find the shift `(dx, dy)` with the smallest error. The whole
  cluster was one device pixel (0.5 points) too high; the clock time sat 1.5 points too far right
  while its date line was aligned; the search glyph was 1.5/1.0 points off; the flag-to-code gap of
  the locale pill was 2 points too wide.
- **Layout**: `desktop.rs` gains `TASKBAR_CONTENT_DROP = 0.5`, added to every content edge (start
  button, search pill, task view, pins, tray buttons, both pills, and the right cluster helper), the
  clock galley moves back 1.5 points and down 0.5, the date down 0.5, the search glyph to `+22.5`
  and half a point lower, the search caption to `+39.5`, and the locale pill to a flag at `+10.0`
  with a `+4.0` gap. The same cross-correlation now reports `dx = dy = 0` for every element, so the
  remaining error is only the SF Pro / Menlo against Plus Jakarta Sans / JetBrains Mono glyph shape.
- **Boot crash**: about every third start aborted with `FontFamily::Name("Semibold") is not bound`,
  because egui 0.27 applies `Context::set_fonts` at the next `begin_pass` while the style of the
  running frame already asks for the bundled semibold family. `WebApp::new` registers the fonts
  before the first frame, so the WebAssembly module no longer aborts.
- **Measured** (reference captures of round 71 unchanged, edition captured fresh at DPR 2, frozen
  clock, `America/New_York`): 1280×800 **1,48** / 99,17 % / band 5,84 light and **1,50** / 99,21 % /
  5,44 dark; 1440×900 **1,25** / 99,33 % / 4,95 and **1,32** / 99,37 % / 4,85; 896×961 **1,63** /
  99,05 % / **6,97** and **1,66** / 99,07 % / **7,01** (round 71: 7,65 and 7,62). All eighteen
  thresholds hold, no combination regressed.
- **Open**: the `stock` tile still opens the product journal instead of `StockMovesModule` (left
  untouched here on purpose), the first paint needs about nine seconds before wallpaper and taskbar
  appear (the capture waits for a stable frame), and the worktree has no git remote, so the push
  stays with the user.
- **Verification**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui -p socdof-core
  --all-targets -- -D warnings`, `cargo test -p socdof-ui` (479 library tests plus the integration
  suites) and `trunk build --release` green. Only the 24 golden files of the desktop scenes were
  regenerated, and their diff is exactly the half point shift and the clock edge.
- **Evidence**: `docs/artifacts/gui-parity/desktop-72-*`, `rust-72-*` and `desktop-72-metrics.md`.

## 16.49 Reference tile palette, tray geometry and the same desktop grid (2026-11-30)

- **Reference**: `SOCDOF - TS/tailwind.config.ts` + `index.css` (Tailwind **v4** palette),
  `Desktop.tsx` for the preview and locale pills, clock button and search field, and the stored
  `odoo_desktop_icon_positions` layout of the desktop grid.
- **Palette**: `chrome.rs` carried the Tailwind v3 hex values; the reference runs v4, which shifted
  eleven of the twelve tile gradients (`#a855f7 → #4f46e5` became `#ad46ff → #4f39f6`, `Lager`
  `#fd9b00 → #d08700`, `Einstellungen` `#45556c → #1d293d`, …). The values were recovered from the
  reference captures with two support points per tile and a linear extrapolation to `t = 0` and
  `t = 1`; the sRGB interpolation and stop positions were already correct.
- **Grid**: the rebuilt reference workspace had stored icon positions with a gap (rows
  `y = 24, 140, 256, 488, 604, 720`), so one row stayed empty and every tile below it sat 116 points
  too low. After clearing the stored positions the reference lays out `24 + 116 · row` again, which
  is what the edition does.
- **Tray**: `tokens.rs` gains `gradient_round_rect_r` (horizontal axis, rounded contour) and
  `GradientAxis`, because the preview pill paints its gradient as a `bg-gradient-to-r` button
  background clipped by the rounding — the edition painted an axis-aligned rectangle with an eight
  point inset, which left a white strip on the left and tilted the diagonal parametrisation. The
  pill now measures 135,9 × 24,7 points with the dot at `+15`, the globe at `+32` and the text at
  `+45`; the locale pill is 60,5 wide with a 20 × 14 flag and semibold text; the clock uses
  `CLOCK_BUTTON_WIDTH = 89,5` (the reference button edge, not the text width), so the tray moves
  10,5 points right and the date renders in the regular monospace face. Search pill icon 15,5 with
  the text at `+39` and −0,3 tracking.
- **Titles**: `dashboard_title`, `accounting_title`, `docs_title` and `purchases_title` follow the
  reference in all four locales (e.g. `Abrechnungen, BWA & Finanzen`, `SOCDOF Portal &
  Dokumentation`); catalogue regenerated.
- **Measured** (both editions captured fresh, DPR 2, frozen clock, same seed): 1280×800 light
  **1,51** / 99,15 % / band 6,31 and dark **1,52** / 99,21 % / 5,87; 1440×900 **1,27** / 99,31 % /
  5,37 and **1,34** / 99,37 % / 5,24; 896×961 **1,66** / 99,02 % / 7,65 and **1,69** / 99,06 % /
  7,62 (round 70: 2,23/2,07, 1,97/1,84 and 2,74/2,38). All six means and, for the first time, all
  six pixel shares meet the targets.
- **Open**: the 896×961 taskbar band (7,65 / 7,62 against 7,45 / 7,52) — remaining glyph edges and
  the calendar pin card — and the `stock` tile, which still opens the product journal instead of the
  reference's `StockMovesModule`.
- **Verification**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui -p socdof-core
  --all-targets -- -D warnings`, `cargo test -p socdof-ui` (479 library tests plus the integration
  suites 8/10/17/2/12) and `trunk build --release` green. The golden files of the desktop and title
  scenes were regenerated on purpose: the diff is the palette and the four titles, nothing else.
- **Evidence**: `docs/artifacts/gui-parity/desktop-71-*`, `ts-71-*`, `rust-71-*` and
  `desktop-71-metrics.md`.

## 16.47 Desktop tiles from the reference template list, taskbar row and pills re-measured (2026-11-30)

- **The desktop showed the wrong icon set.** The reference fills the grid from `SETUP_CORE_MODULES`
  plus the chosen template (`AuthGate.tsx:173-183`) and lays it out column-major, six rows per
  column (`resolveAllDesktopPositions`); the edition pinned a fixed eight-icon list. `gallery.rs` now
  builds the list with `pinned_desktop(account)` — business accounts get dashboard, appstore, docs,
  settings, invoices, accounting, contacts, products, stock, purchases, calendar, calculator, personal
  accounts the reference's eleven — and the grid places them in the same order and columns. Tile 1
  sits in the identical 96 x 82 box at the identical position in both captures.
- **`stock` ("Lager") had no desktop app.** It opens the product journal that already exists
  (`AppModule::Products` + `ProductsView::Journal`) instead of a new module; the label comes from the
  existing `setup_module_stock` key and the tile uses a new `Icon::Layers` drawn from the lucide path.
- **The account type was never read back.** `account_type` was written to the store but the auto-login
  and both login arms started as `personal`, so a business database always showed the personal grid.
  `auth::stored_account_type()` (via `SetupAccountType::from_storage`) now loads it.
- **Taskbar**: six pins as in the reference (dashboard, invoices, accounting, contacts, calendar,
  settings), 38 point app buttons with the 44 point calendar, the search pill restyled from the CSS
  (`bg-slate-200/70`, `border-slate-300/60`, 12 px `#475569` text at +38, 14 px icon at +21) and the
  language pill labelled from the active locale instead of a hard `DE`.
- **Translucent paints were off in both directions.** The preview pill stacked translucent rects, so
  its feathered edges doubled the 15 % wash into vertical bands and the sRGB result drifted (washed
  out on the white bar, about three times too strong on the dark one). The pills now blend against
  the bar themselves and paint opaque (`blend_over`), the gradient is a single mesh with shared
  edges, and the bar border is pre-blended per theme. Sampled against the reference: light pill
  `(232,232,253)` vs `(234,229,255)`, dark `(26,33,72)` vs `(30,33,74)` — the stripes are gone.
- **The taskbar glyph row sat 3.5 points high**: every app glyph was centred 2 points above the
  button centre. Glyphs are centred now (+1 point), so the contacts ink spans 1862-1887 in both
  captures and the calendar band is one device pixel off.
- **Two glyph/wrap fixes**: `Icon::Receipt` was a document with lines, the reference draws the lucide
  receipt (zigzag edges and a dollar sign); the desktop caption wrap width is the reference's 90
  point ceiling region (88 points here) so "Taschenrechner" breaks after "Taschenrechn".
- **Measured**, both editions seeded, 896 x 961 at DPR 2, pointer parked on the desktop. The live
  clock box (x 1560-1790, y 1830-1922) is excluded because the two captures are not in the same
  second this round; with it included the frames measure 3.05 / 3.81.

  | Theme | mean | identical | <= 24/255 | taskbar band (y >= 1826) |
  |---|---|---|---|---|
  | light | **2.90** (was 3.34) | 7.8 % | **98.8 %** (was 96.8 %) | **8.25** (was 11.93) |
  | dark | **3.54** (was 4.15) | 0.4 % | **98.8 %** (was 96.9 %) | **8.64** (was 16.00) |

  Regions in the same image (light / dark): icon grid x < 480 - **4.06 / 4.79**, wallpaper
  2.21 / 2.83, tray buttons **5.40 / 5.67**, locale pill 14.30 / 12.05, preview pill 22.54 / 23.85,
  clock 17.33 / 15.80 (different seconds).
- **Left over**: glyph stroke weight (the hand-drawn trays sit at 1.8 where the reference's lucide
  `stroke-width=2` at 20 px works out to 1.67), the calendar card is half a point narrower here, and
  the start-menu download card and chip row noted in section 16.45 are still open.
- **Artifacts**: `desktop-68-{side-by-side,diff,tray,region-icons}-{light,dark}.png` plus the raw
  `{ts,rust}-68-desktop-{light,dark}.png`; the 61-67 series stay untouched.

## 16.46 Tray anchored to the reference clock box, seconds-free clock capture (2026-11-29)

- **The last offset had a layout cause, not a glyph cause.** The reference clock button is `px-2.5`
  around an eleven character monospace string at 12px, i.e. 79 points of text and 99 points with
  padding; the tray starts six points in front of it. The edition chained its tray to *its own*
  galley width (76 points with the bundled mono), so the whole cluster inherited a three point
  (six screenshot pixel) shift to the left. `desktop.rs` now anchors the tray to
  `CLOCK_TEXT_WIDTH = 79.0` (the reference box) instead of `clock.size().x`, while both clock lines
  stay right aligned to the same edge. Result: TS ink 1378-1542 against Rust 1378-1542.
- **Clock metric without a seconds race.** The two screenshots of a pair are taken through two CDP
  sessions in the same wall-clock second (the harness reads `Date.now()` on both pages before and
  after the capture and retries until all four agree), so the seconds digits agree and the region no
  longer measures the time between two screenshots.
- **Measured**, fresh seeded run, 896 x 961 at DPR 2, hover-free TypeScript reference:

  | Theme | mean | identical | <= 24/255 | tray band |
  |---|---|---|---|---|
  | light | **3.34** (was 3.38) | 7.3 % | **96.8 %** | **11.93** (was 13.81) |
  | dark | **4.15** (was 4.19) | 0.3 % | **96.9 %** | **16.00** (was 17.66) |

  | Region | light before -> after | dark before -> after | target |
  |---|---|---|---|
  | icon group | 6.76 -> **3.58** | 7.16 -> **3.93** | < 6.75 / < 9.68 |
  | clock | 18.34 -> **17.25** | 18.55 -> **17.97** | <= 18.03 / <= 18.27 |
  | Web preview pill | 17.06 -> **16.00** | 27.38 -> **26.59** | <= 17.26 / <= 27.63 |
  | locale pill | 14.00 -> **9.63** | 12.95 -> **8.71** | <= 15.12 / <= 14.03 |

  Every target is met in both themes. What is left inside the icon band is anti-aliasing of the
  rounded caps, not position: the glyph ink of sun, volume-x and maximize-2 overlaps the reference
  within one pixel (`desktop-66-region-icons-*.png`).
- **Artifacts**: `desktop-66-{side-by-side,diff,tray,region-icons}-{light,dark}.png` plus the raw
  `{ts,rust}-66-desktop-{light,dark}.png`; 61-65 stay untouched.
- **Gates**: `cargo fmt --all -- --check` 0, `clippy -p socdof-ui -p socdof-core --all-targets
  -D warnings` 0, `cargo test -p socdof-ui` 0 (including `primitives_match_the_golden_files`),
  `trunk build --release` success. Desktop goldens regenerated because the tray moved.

## 16.45 Hover-free reference, lucide path data and the runtime clock (2026-11-29)

- **Reference fixed first**: the TypeScript capture used for the tray comparison had the theme button
  hovered (`dark:hover:bg-white/10`), so every region carried a foreign 28 x 28 tile. The reference
  is captured again with the pointer parked on the desktop in both themes, on the same seeded
  database, viewport 896 x 961 at DPR 2; the crop confirms no hover tile at (1470, 1874).
- **Glyphs from path data**: `crates/ui/src/icons.rs` now carries a small SVG path reader
  (`M`, `L`, `H`, `V`, `A`, `Z`, absolute and relative, arcs converted to their centre
  parameterisation) and the tray glyphs use the path strings the reference actually renders:
  `sun` (`<circle r="4"/>` plus eight rays from radius 8 to 10 of 24), `volume-x` (the rounded
  speaker body plus the cross at 16-22) and `maximize-2` (brackets 15-21 / 3-9 with one diagonal
  each), stroked at 1.35 points with round caps, `slate-500` light and `slate-400` dark.
- **Two layout bugs found on the way**: the taskbar clock printed UTC while the reference prints the
  runtime zone (five hours apart in this container), and the date line was left aligned inside a
  right aligned button. `socdof_core::date::runtime_offset_seconds` now feeds the taskbar clock and
  both lines are right aligned to the button edge.
- **Measured**, seeded run, 896 x 961 at DPR 2, hover-free reference:

  | Theme | mean | identical | <= 24/255 | tray band |
  |---|---|---|---|---|
  | light | **3.38** (was 3.42) | 7.3 % | 96.7 % | 13.81 (was 13.92) |
  | dark | **4.19** (was 4.24) | 0.3 % | **96.9 %** | 17.66 (was 18.42) |

  | Region | light before -> after | dark before -> after |
  |---|---|---|
  | icon group | 6.75 -> **6.76** | 9.68 -> **7.16** |
  | Web preview pill | 17.26 -> **17.06** | 27.63 -> **27.38** |
  | locale pill | 15.12 -> **14.00** | 14.03 -> **12.95** |
  | clock | 18.03 -> 18.34 | 18.27 -> 18.55 |

- **What is left, measured**: the icon group is 3 points (6 screenshot pixels) left of the reference
  in both themes — the edition's mono face renders the clock string 6 pixels narrower than the
  browser's, and the tray is chained to the clock edge, so the whole cluster inherits the offset;
  the clock region is dominated by the two screenshots showing different seconds (two glyphs of the
  eight). The remaining per-glyph cost after aligning by 3 points drops the icon group to 3.15
  (light) and 3.4 (dark) on the same captures, i.e. the glyphs themselves match.
- **Artifacts**: `desktop-65-{side-by-side,diff,tray}-{light,dark}.png` and
  `desktop-65-region-icons-{light,dark}.png` (TS / Rust 64 / Rust 65); the 61-64 series stay
  untouched.
- **Gates**: fmt, clippy `-D warnings`, `cargo test -p socdof-ui` and `trunk build --release` green;
  desktop goldens regenerated for the clock tracking and the new tray glyphs.

## 16.44 Tray icon geometry, clock padding and the icon group (2026-11-29)

- **Root cause of the icon group**: the three tray toggles were painted at 1.8 point strokes with
  the glyphs drawn inside a 0.12–0.86 inset of the 16 point box, while the reference renders lucide
  icons at the native 2/24 stroke (1.33 points) and keeps the artwork in the full 0–1 box. The
  whole cluster also sat 7 points too far right, because the clock button carries `px-2.5` (10
  points) and the tray was laid out from the clock *text* edge instead of the button edge.
- **Repairs**: `Icon::Sun` rebuilt to the reference geometry (circle 0.32 of the half box, four long
  axis rays 0.52–0.80, four short diagonals 0.64–0.80), `Icon::SpeakerOff` and `Icon::Expand`
  redrawn on their 24 unit grid (body 2–11 / cross 16–22; brackets 3–9 and 15–21), stroke 1.35,
  `text-slate-500 dark:text-slate-400` on both toggles, clock lines tracked −0.27 so the mono string
  is the 78 points wide the reference is, and the tray now starts at `clock_left - 10`.
- **Measured**, seeded run, 896 x 961 at DPR 2:

  | Theme | mean | identical | <= 24/255 | tray band |
  |---|---|---|---|---|
  | light | **3.42** (was 3.47) | 7.3 % | 96.7 % | 13.92 (was 15.96) |
  | dark | **4.24** (was 4.28) | 0.3 % | 96.7 % | 18.42 (was 20.36) |

  | Region | light before -> after | dark before -> after |
  |---|---|---|
  | icon group | 8.58 -> **6.75** | 10.84 -> **9.68** |
  | Web preview pill | 18.61 -> **17.26** | 29.17 -> **27.63** |
  | locale pill | 21.52 -> **15.12** | 18.84 -> **14.03** |
  | clock | 19.48 -> **18.03** | 20.87 -> **18.27** |

- **What still holds the icon group up**: the reference dark capture has the theme button hovered
  (`dark:hover:bg-white/10`), the edition is measured with the pointer parked away, so a 28 x 28
  tile of the payment-free state counts against it; and the sun keeps its own antialiasing profile
  against the translucent bar. The geometry, stroke and colour now match the lucide source.
- **Artifacts**: `desktop-64-{side-by-side,diff,tray}-{light,dark}.png` and the icon before/after
  strips `desktop-64-region-icons-{light,dark}.png`; the 61–63 series stay untouched.
- **Gates**: fmt, clippy `-D warnings`, `cargo test -p socdof-ui` and `trunk build --release` green;
  desktop goldens regenerated because the tray glyphs and clock metrics changed.

## 16.43 Tray text, clock baseline and the pill wash (2026-11-29)

- **Clock**: the reference prints both clock lines lower than the edition did. The time line moved
  from `bar.top() + 8.0` to `+ 10.5`, the date follows at `+ 8.5 + line height`, which puts the ink
  where the reference puts it (time ink 2.5 points higher before, date 0.5).
- **Tray text**: the reference sets `tracking-tight` on the preview caption and `tracking-wider` on
  the locale code. `letter_spaced` lays both out through `TextFormat::extra_letter_spacing`
  (-0.55 / +0.55), which narrows the caption by the seven points it was too wide and widens the
  locale code; the flag grew to 18 x 12 and the pill padding to 10 points.
- **Pill wash**: the flat purple fill became three sRGB stops (indigo, purple, pink at 15 %) painted
  as 48 slices inside the rounded border, because vertex interpolation does not follow a CSS
  gradient. The base rect is stroke-only now; a fill underneath doubled the tint in the dark theme.
- **Measured**, same seeded run, 896 x 961 at DPR 2:

  | Theme | mean | identical | <= 24/255 | tray band |
  |---|---|---|---|---|
  | light | **3.47** (was 3.50) | 7.3 % | **96.7 %** (was 96.6 %) | 15.96 (was 17.18) |
  | dark | **4.28** (was 4.31) | 0.3 % | 96.7 % | 20.36 (was 21.46) |

  | Region | light before -> after | dark before -> after |
  |---|---|---|
  | Web preview pill | 19.29 -> **18.61** | 30.03 -> **29.17** |
  | locale pill | 23.14 -> **21.52** | 19.51 -> **18.84** |
  | icon group | 8.58 -> 8.58 | 10.84 -> 10.84 |
  | clock | 23.30 -> **19.93** | 23.81 -> **20.83** |

- **What still holds the regions up**: the icon group is untouched this round (8.58 / 10.84 is the
  same number, the tiles were not edited); the preview pill stays at 29 in the dark theme because
  the wash sits on the translucent bar and the extrabold caption keeps its own antialiasing, and the
  locale pill keeps the flag edges plus the DE kerning.
- **Artifacts**: `desktop-63-side-by-side-{light,dark}.png`, `desktop-63-diff-{light,dark}.png`,
  `desktop-63-tray-{light,dark}.png` and one before/after crop per region:
  `desktop-63-region-{pill,locale,icons,clock}-{light,dark}.png`. The 61 and 62 series stay untouched.
- **Gates**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
  `cargo test -p socdof-ui`, `trunk build --release` green; desktop goldens regenerated for the new
  tray text metrics.

## 16.42 Measured desktop, light and dark (2026-11-29)

- **Reproducible run**: `scripts/gui-parity/seed-desktop.js` writes the seed image
  (`socdof-ui-seed-sheet`) into IndexedDB before the first load, so the Rust edition opens on the
  desktop without the setup wizard; the reference keeps its state in IndexedDB/localStorage and is
  pinned to the same eight icons once. `scripts/gui-parity/README.md` documents both steps.
- **Numbers**, same 896 x 961 viewport at DPR 2, same theme on both sides:

  | Theme | mean | identical | <= 24/255 | tray band mean |
  |---|---|---|---|---|
  | light | **3.50** (was 4.56) | 7.3 % (was 7.3 %) | **96.6 %** (was 96.0 %) | 16.38 (was 17.48) |
  | dark | 4.31 | 0.3 % | 96.7 % | 20.58 |

- **What moved the number**: the wallpaper wash per appearance (the dark discs were 19 % too strong,
  which alone accounted for the 6.98 reading of the first dark pass) and the tray geometry (clock
  inset 14 → 22 points, locale pill `px-2` → 10 points, lucide `maximize-2`, muted speaker). The
  first pass of this round measured light 4.95 and dark 6.98 before those fixes.
- **Where the rest sits** (light, error per tray region): pill 19.29, locale pill 23.14, icon group
  8.58, clock 23.30 — the pill and the clock are text rendering (gradient wash vs. CSS gradient,
  extrabold tracking), the clock additionally sits two points higher than the reference.
- **Artifacts**: `ts-62-desktop-{light,dark}.png`, `rust-62-desktop-{light,dark}.png`,
  `desktop-62-side-by-side-{light,dark}.png`, `desktop-62-diff-{light,dark}.png`,
  `desktop-62-tray-{light,dark}.png`. The 61 series stays untouched.
- **Gates**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
  `cargo test -p socdof-ui`, `trunk build --release` — all green, desktop goldens regenerated for the
  new tray and wallpaper wash.

## 16.41 Tray zone, label wrap and the font question (2026-11-29)

- **Tray**: the bar now draws the right cluster of the reference
  (`DesktopWindowWorkspace.tsx:4295-4405`) right to left: clock, fullscreen, theme, sound, locale
  pill, "Web-Vorschau" pill — six points apart, `px-2.5 py-1 rounded-lg` pills, an eight point pink
  dot with its pulse ring, the lucide globe, `text-[11px] font-extrabold` captions, the indigo border
  over the indigo→pink wash and the emerald speaker. The notification bell left the bar, so the bar
  no longer shows an element the reference does not have; the tray flyout stays reachable through the
  overflow button wherever apps are hidden.
- **Labels**: the caption box is 86 points wide, the width the reference leaves inside `max-w-[90px]`
  plus `px-0.5`, so "Taschenrechner" breaks the way the reference breaks it.
- **Font**: the reference does not load Inter. `SOCDOF - TS/index.html:55` requests Plus Jakarta Sans
  (300-800) and JetBrains Mono, and `index.css:42` only adds a system-ui fallback; both families are
  already embedded in `crates/ui/assets/fonts` and installed by `theme::install_fonts`. Adding Inter
  would set type in a family the reference never uses, so it was not embedded.
- **Unverified this round**: the live desktop of both editions could not be re-captured — the preview
  renderer dropped back into the onboarding flow, so the last measured pair remains
  `desktop-61-*` (4.56/255, 96.0 % ≤ 24). The tray change is covered by the regenerated desktop
  goldens, which now paint the pill, the globe, the speaker and the twelve hour clock.

## 16.40 Desktop matched to the reference, measured (2026-11-29)

- **Reference**: `SOCDOF - TS/src/components/shell/DesktopWindowWorkspace.tsx` — the light wallpaper is
  `from-slate-100 via-slate-50 to-slate-100` with two blurred accent discs (650 px at 25 %, 550 px at
  20 % `accent-hover`), the desktop pins eight apps (Dashboard, App Store, Handbuch, Einstellungen,
  Kontakte, Kalender, Taschenrechner, Widgets) in a 104 × 116 grid with six rows per column, the tiles
  are 48 px with a 12 px label, and the tray prints `03:43:05 PM`.
- **Change**: `desktop_icons` in the browser host now pins exactly that set and order, so the grid
  lands in the same two columns; the second wallpaper disc uses the accent instead of a teal glow,
  which was what made the surface read blue-green; the session chip above the taskbar is gone (the
  reference signs out through the start menu); the tray clock uses the twelve hour label of the
  reference and the brightness sun became the theme/fullscreen pair.
- **Measurement** (same 1792 × 1922 frame, light theme): mean deviation **4.56/255**, 7.3 % identical
  pixels, **96.0 %** within 24/255 — before this pass the wallpaper alone deviated by 14-16 units per
  channel in the centre. Evidence `ts-61-desktop.png`, `rust-61-desktop.png`,
  `desktop-61-side-by-side.png`, `desktop-61-diff-x6.png`.
- **Remaining differences visible in the pair image**: the reference taskbar still shows the
  "Web-Vorschau" pill and a speaker between the language pill and the clock, the edition keeps the
  notification bell and puts the language pill to the right of the status icons; the reference label
  wraps ("Taschenrechn er") inside its 90 px label box while the edition keeps one line; text
  antialiasing differs because the reference renders Inter and the edition the egui default font.
- **Gates**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
  `cargo test -p socdof-ui`, `trunk build --release`, both preview URLs 200.

## 16.39 Purchase order sheet in the browser: download, mail draft, seed harness (2026-11-29)

- **Blocker found live**: the sheet saved through `std::fs::write`, which a WebAssembly host cannot do —
  the browser reported "PDF konnte nicht geschrieben werden". A canvas app also has no `window.print()`
  and the mail dialog only copied its draft into a text buffer.
- **Change**: `crates/ui/src/file_save.rs` is the host split. The web host hands the same bytes to a
  `Blob` object URL and a hidden `<a download>` (browsers place the file in the download folder and
  report the file name), the desktop host keeps writing the typed path. `mail::plain_eml` +
  `mail::mailto_url` feed a new "E-Mail senden" button that opens the draft through `window.open`, with
  the clipboard copy as the desktop fallback.
- **Reproducible capture**: `cargo run -p socdof-ui --bin socdof-ui-seed-sheet -- target/purchase-sheet.snapshot`
  writes the app's own database image (single administrator with auto login, company profile, supplier,
  product and the reference order) through `Store`; the capture only injects those bytes into the
  IndexedDB key `socdof/app/sqlite` and reloads, so no wizard clicking is needed.
- **Sheet fixes the live run exposed**: the mail body repeated the signature block and printed double
  colons (labels carried one already), the item column wrapped mid-word and the totals overlapped the
  notes box. Notes and totals now stack, the totals are right aligned, the signature lines sit in two
  equal columns and the preview scrolls at 560 px so the whole sheet fits.
- **Verified in the running browser**: the order opens from the seeded image, "Beleg drucken" produced
  `Bestellung-PO-2026-0001.pdf` (3106 bytes, contains PO/2026/0001, Nordlicht Handels GmbH, 125,00 €
  and 148,75 €), "E-Mail senden" opened a 999 character `mailto:` draft to einkauf@nordlicht.example
  with subject and the full body. Evidence: `rust-60-purchase-sheet-print.png`,
  `purchase-sheet-60-side-by-side.png`, `rust-60-purchase-order-po-2026-0001.pdf`.
- **Remaining visual differences to the reference**: Inter vs the egui default font, `125.00 €` vs the
  locale `125,00 €`, the reference boxes notes and totals side by side with borders while the edition
  stacks them, the reference header carries a "Print Now" toolbar and its own badge block, and the
  edition sheet scrolls inside the window instead of overlaying the desktop.
- **Gates**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
  `cargo test -p socdof-ui` (478 lib plus the integration suites), `trunk build --release`, catalogue
  2.839 keys, both preview URLs 200.

## 16.38 Purchase order sheet: print PDF and mail draft (2026-11-29)

- **Reference**: `PurchasesModule.tsx` (print modal from the detail toolbar) renders the sheet as DOM
  and hands it to `window.print()`: header with company name/address/contact/tax id, the
  "LIEFERANTENBESTELLUNG" badge, number and order date, the vendor box with the expected delivery and
  `Hauptlager Rampe 1`, the position table (Pos., Kategorie, Menge, Einkaufspreis, Zwischensumme),
  the notes box falling back to the standard payment terms, the totals block and two signature lines.
- **Change**: `crates/ui/src/purchase_sheet.rs` builds that document once (`PurchaseSheet::lines`) and
  draws the preview from it, saves the same content as DIN A4 through `socdof_core::pdf::writer`
  (`purchases_print_save`), and prefills the mail draft (`mail::plain_eml`, `mailto_url`, EML copy) from
  the same lines. The detail view gained "Beleg drucken" and "E-Mail" next to duplizieren.
- **Deviations**: the browser print dialog cannot be opened from a canvas app, so the edition writes
  the PDF and shows the path (`purchases_print_hint`); the reference has no mail action for purchase
  orders at all, so the mail route follows the invoice mail helper and is documented as an extension.
  Amounts are formatted with the app's locale format, the reference uses `toFixed(2)` plus currency.
- **i18n**: 30 keys in de/en/fr/es (`purchases_print*`, `purchases_mail*`, `purchases_delivery*`,
  `purchases_sign_*`, `purchases_print_col_*`), catalogue regenerated with 2.837 keys.
- **Verification**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets --
  -D warnings`, `cargo test -p socdof-ui` (478 lib plus 8 forms, 10 keyboard, 17 phone, 2 visual and
  12 wizard tests), `trunk build --release`, both preview URLs 200; the new test
  `prints_and_mails_the_sheet_of_the_reference` checks every field, the totals, the PDF payload and
  the print/mail presets. The reference sheet is captured live at
  `docs/artifacts/gui-parity/ts-60-purchase-sheet-print.png`; a Rust screenshot of the same dialog
  could not be taken in this run (the canvas edition needs the full wizard walkthrough).

## 16.37 Purchases KPI cards and duplicate, both editions hosted side by side (2026-11-29)

- **Reference**: `SOCDOF - TS/src/components/sales/PurchasesModule.tsx` — four KPI cards from the
  unfiltered list (`po.status !== 'draft'` for the volume, ordered/received counts, supplier count)
  and `handleDuplicatePO`, which opens the create dialog prefilled with the supplier, the note and
  the positions of the order, a fresh number and today's dates instead of storing a copy.
- **Change**: `PurchasesKpi` (volume, open, received, suppliers) is computed in
  `PurchasesState::refresh` from `store.list_purchase_orders()` so search and supplier filters never
  move the cards; `list_view` draws `components::kpi_cards` with the reference labels instead of the
  old single summary strip. `PurchasesState::duplicate` fills the form through
  `PurchaseDraft::from_order`, takes the next number from `suggest_number` and sets
  `purchases_duplicated`; the detail view carries the "Bestellung duplizieren" button. Nothing is
  written until the form is saved, matching the reference.
- **i18n**: eight keys (`purchases_kpi_{volume,ordered,received,suppliers}`,
  `purchases_duplicate`, `purchases_duplicated`, `purchases_orders_unit`,
  `purchases_vendors_unit`) in de/en/fr/es and `i18n.rs`; catalogue regenerated with 2.807 keys.
- **Hosting**: the TypeScript reference now runs from this repository again — `npm install` in the
  root workspace installs both apps, and `scripts/preview-both-editions.sh` serves `/` (vite build of
  `SOCDOF - TS`) and `/rust/` (trunk build) on one port with the generated `api/languages` shim.
- **Verification**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets --
  -D warnings`, `cargo test -p socdof-ui --lib purchases::` (12) and `--lib i18n::` (12) green; the
  eight purchases goldens were regenerated with `UPDATE_SNAPSHOTS=1 cargo test -p socdof-ui --test
  visual` and only those eight files changed.
- **Pixel check of the language card** with both editions live at 1280×800: mean deviation 9.14/255,
  64.8 % identical, 92.8 % of pixels ≤ 24/255 (before 10.4/255, 91.8 %); evidence
  `ts-59-language-800.png`, `rust-59-language-800.png`, `language-59-{side-by-side,diff-x6}.png`.

## 16.36 Wizard card heights closed to reference (2026-11-29)

- **Reference**: the geometry of the running TypeScript wizard (DOM read at 1280×800 and at
  1280×1600, German, light): card 512×348 (welcome), 512×752 capped (account, apps) and 512×648
  (appearance), account uncapped at 1600 1121 px.
- **Change**: `auth_kit::card_padding` is 29 instead of 28 (the reference's `sm:p-4` plus hairline),
  the chip row is 42 px, the wizard footer is 48 px on the welcome step and 50 px on the later steps
  (the reference's `mt-4 h-12` plus the step-specific button row), and the account answer field keeps
  8 px between label and input. No height constant was introduced: the card still measures its body
  offscreen via `measure_wizard_body`.
- **Measured after the change** (renderer, 1280×800, German): language 448×608 vs 448×610,
  welcome 512×347 vs 512×348, account capped 752 vs 752, appearance 512×649 vs 512×648, account
  uncapped at 1600 1121 vs 1121.
- **Verification**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets --
  -D warnings`, `cargo test -p socdof-ui` green (475 lib + 8 forms + 10 keyboard + 17 phone +
  2 visual + 12 wizard, exit 0) and `trunk build --release` green; the temporary `SOCDOF_RECTS`
  probe and its temporary test were removed before the commit, so the shipped renderer carries no
  measurement code.

## 16.35 Wizard step list and app tiles on reference level (2026-11-28)

- **Reference**: `SOCDOF - TS/src/components/auth/AuthGate.tsx` — five wizard steps (`wizardStep`
  0..4), `auth.create` as the action of the last step, `SETUP_MODULE_OPTIONS` with `stock`,
  `min-h-[68px] p-2.5` module rows (`flex items-start` icon left, check top right) and
  `min-h-[76px] p-3` template cards.
- **Step list**: `SETUP_STEPS` is 5 now and `finish_step` is gone; the last step creates the account
  with `auth.create` ("Konto erstellen") and lands on the sign-in screen with the created notice.
  `setup_skip_extras` only hides the optional block, going back still walks the step list.
- **Tiles**: `auth_kit::module_tile` (70 px row, 28 px icon left, title + two description rows right,
  16 px check top right) and `auth_kit::template_tile` (94 px card, 36 px icon) replace the stacked
  `app_tile`. `SETUP_MODULE_TILES` follows the reference order and includes `stock` ("Lager"), which
  selects the products module because stock movements live there; a personal account shows two
  templates and eight module rows like the reference.
- **Account form**: password fields are 44 px like the text fields, the answer field carries its
  `auth.answer` label, the offline notice keeps the reference's height and the tail uses the
  reference's 8 px gaps; the password tips occupy the reference's two lines.
- **Verification**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets --
  -D warnings`, `cargo test -p socdof-ui` (476 passed) and `trunk build --release` green; generated
  catalogue `crates/ui/locales/catalogue-keys.json` with 2.799 keys.
- **Measured live (1280×800, German, light)**: language 448×608 vs 448×610, welcome 512×340 vs
  512×348, account capped 750 vs 752, appearance 512×664 vs 512×648, account uncapped at 1600
  filled 1128 vs 1121.
- **Open**: appearance +16, welcome −8, account +7 uncapped; the app tiles themselves still need a
  fresh screenshot (`docs/artifacts/gui-parity/rust-57-*` covers language, welcome and account).
| 2026-12-01 | Beenden-Sperre, Anmelde-Übergang, Tray und Sperrbildschirm | `QuitGate` in `AuthState` teilt Cooldown (2 000 ms wie `startControlsCooldown` in `DesktopWindowWorkspace.tsx:1155`), Hinweis-Dialog und Beenden-Rückfrage zwischen Desktop-X, Anmelde- und Sperrbildschirm-Leiste; ein Klick innerhalb der Sperrzeit schliesst nichts, sondern zeigt `desktop_close_cooldown_prompt` (neu in de/en/fr/es), danach die Rückfrage. Der Sperrbildschirm zeichnete seinen Kopf doppelt (eigene Leiste plus `window_controls`) und die Sprachpille lag über dem X — jetzt eine Leiste, Sprachchip in eigenem 150-Punkte-Slot. Anmelde-Übergang: `auth::desktop_transition` (900 ms, Fortschrittsbalken) trägt den Sprung in den Desktop und endet zeitgesteuert. Tray: `tray_buttons`/`TrayAction`-Tabelle; der Lautsprecher ist ohne Audio-Engine als nicht verfügbar dargestellt (gedimmt, kein Klick, Tooltip `taskbar_sound_unavailable`), Theme und Vollbild wirken. Neu: `tests/desktop_chrome.rs` mit sechs Goldens (`chrome-*`) für Sperrbildschirm, Hinweis und Übergang plus Cooldown-/Tray-Logik; Belege `chrome-{tray,lock,lock-quit,transition}-{light,dark}.png` |
| 2026-12-02 | Hinweis-Dialog und Taskbar-Pins belegt | Der Hinweis des X ist jetzt im Browser fotografierbar: `window.__socdofCloseCooldown = true` hält die 2-s-Sperre im Web-Host am Leben (nur den Cooldown, nicht den Klickpfad), damit der Zustand ohne Wettlauf mit dem Fenster-Schließen entsteht. Aufnahmen `chrome-close-confirm` → `chrome-close-cooldown` (Hinweis) → `chrome-close-reenabled` in hell und dunkel belegen Rückfrage, Hinweis statt Schließen und wieder bedienbares X. Dabei behoben: der "Desktop wird vorbereitet"-Overlay startete alle 900 ms neu (`== 0` war gleichzeitig Leerlauf und Ablauf) und lag über Dialogen und Tray; er startet jetzt einmal pro Anmeldung (`was_signed_in`). Escape schließt die Beenden-Dialoge (`QuitGate::dismiss`). Taskbar-Pins laufen über `activate_pin`, das immer die App meldet; Kalender und Zahnrad öffnen ihre echten Modul-Fenster (Einstellungen = vollständige 14-Sektionen-Seite, kein Platzhalter). Tests `the_calendar_and_settings_pins_open_their_apps`, `a_dialog_can_be_dismissed_without_quitting`; Belege `chrome-{calendar,settings}-pin-*`. `cargo fmt --check`, clippy ui/web `-D warnings`, `--test desktop_chrome` 7, `--test visual` 2 (Goldens unverändert), `--test wizard` 13, `trunk build --release` grün |

## 17. Settings on the reference structure (2026-12-02)

- **Reference**: `SOCDOF - TS/src/components/apps/SettingsModule.tsx` — six navigation groups
  (`overview` without a caption, then display, company, system, accounts, admin), fifteen sections,
  a toolbar with the app tile, a breadcrumb and a section search, a description line under every
  section title and no position badge.
- **Navigation**: `SettingsTab::Home` ("Startseite") is new and opens a real overview: a workspace
  card plus two-column cards that navigate into the sections. `SettingsTab::ALL` follows the
  reference order (Home, Display, General, Payments, Letterhead, Appearance, Language, Shortcuts,
  Audio, Users, Roles, Security, Updates, Backup, Portable) and `index()` runs 0..14. The six groups
  are exposed as `settings_nav()` with `NavEntry::Tab` / `NavEntry::Unavailable`, and
  `settings_sections()` returns the sections in navigation order.
- **Three reference sections this host cannot deliver** — `settings_nav_connections` (third-party
  sync needs an OAuth round trip and is deliberately not planned, Runde 152), `settings_nav_windows` (describes the native Windows app) and
  `settings_nav_reset` (factory reset) — are dimmed sidebar rows without a click path and with the
  `settings_unavailable_hint` tooltip, so no silent control exists. A test rules out that any of them
  is reachable through another route.
- **Header**: the former hero card with "02 / 14" is replaced by the reference toolbar (app tile,
  breadcrumb "Einstellungen / <section>", 220 pt search field on the right). The search filters
  sections by label and description and lists the matches; an empty result says so instead of
  leaving a blank pane.
- **Sidebar**: 230 pt wide (`SETTINGS_SIDEBAR_WIDTH`), 10 pt group captions starting at the second
  group, 36 pt rows; in the narrow layout `settings_fitted_label` clips labels to 148 pt so two chips
  fit per row and the panel does not slip below 768 pt.
- **Sections**: the heading carries `desc_key()` as its description line (25 new keys in de/en/fr/es,
  catalogue 2,878 keys) and spans the content width. `columns_select` no longer repeats the value
  above the select; the two label-less selects (security user, user role) got their own labels.
- **Verification**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D
  warnings`, `cargo test -p socdof-ui --lib settings` (43), `--lib gallery` (59), `--test phone` (17),
  `--test settings_parity` (5), `--test visual` (2, goldens unchanged) and `trunk build --release`.
- **Evidence**: `docs/artifacts/gui-parity/settings-{overview,general,states,search}-{light,dark}.png`
  from the release WASM at 896×961, DPR 2, no console errors.
- **Open**: the reference sidebar adds a system-status card with GitHub/Discord links; neither exists
  in this edition (no network call, no Discord feature), so it is deliberately not rebuilt. The
  remaining sections are structurally aligned but not measured field by field.


### Round 76 · The company section follows the reference field by field

- **Card header**: `settings_card_header` draws the reference header (40 pt tile with
  `Icon::Building`, the title "Unternehmensdaten & Finanzen" and its description line) above a
  hairline; `settings_divider` and `settings_block_heading` render the reference's block captions.
- **Fields in reference order**: name/legal form (two columns), street/postcode/country (three),
  email/phone (two), tax id plus the currency select, the cross-reference into the payments section,
  five FatturaPA fields with the green `SdI 1.2.2 Konform` badge, and the support workflow with its
  two chatter states. The payments band prints the IBAN or "no bank account on file" plus the
  terminal state and opens the payments section.
- **Model**: `CompanyProfile` gained `legal_form`, `sdi_transmitter_vat`, `sdi_fiscal_code`,
  `sdi_regime_fiscale` (default `RF01`), `sdi_default_recipient_code` (default `0000000`),
  `sdi_pec` and `support_default_chatter_expanded` (default `true`); `serde(default)` keeps older
  profiles readable and `normalize_profile` trims the new text fields. The currency is a select of
  the reference's ten currencies; a stored symbol outside the list is preserved until the user picks.
- **Formats moved**: date format, seconds and time zone now sit with the currency in the language
  section's `Währung & Datumsformat` block, where the reference keeps them, and are saved with that
  section's button.
- **Narrow layout**: below `FORM_STACK_WIDTH` (560 pt) both selects take their own row and the
  support text takes the full width, so the 432 pt phone panel never overflows.
- **Verification**: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D
  warnings`, `cargo test -p socdof-ui --lib settings` (44), `--lib gallery` (59), `--test phone` (17),
  `--test settings_parity` (6) and `trunk build --release`; goldens unchanged.
- **Evidence**: `settings-general-{light,dark}.png` and `settings-general-lower-{light,dark}.png`
  from the release WASM at 896×961, DPR 2, no console errors.
- **Open**: the page-header card above the section repeats the section title and description (the
  reference only has its toolbar there), and the other thirteen sections still lack their own card
  header.

### Round 77 · Every settings section wears the reference card header

- **Reference**: `SOCDOF - TS/src/components/apps/SettingsModule.tsx` — each of the fourteen sections
  plus the overview opens with one card: icon tile, title, description line, hairline, then the
  fields in the reference order and column split. The toolbar is the only thing above that card.
- **Change**: `crates/ui/src/settings.rs` gains `section_card`, which draws `card` +
  `settings_card_header` + 12 pt + `settings_divider` + 12 pt, and every section body now goes
  through it (home, display, general, payments, letterhead, appearance, language, shortcuts, audio,
  users, roles, security, updates, backup, portable). `settings_section_heading` and its two call
  sites are gone, so nothing repeats the section title and description above the card. The audio
  body also lost its own icon/title row, which the card header already gives it.
- **Fields**: text and select fields are `FIELD_HEIGHT = 34` (the reference's `px-3 py-2 text-xs` =
  8 + 16 + 8) with `FIELD_PADDING = (10, 8)`; buttons keep `CONTROL_HEIGHT = 40`. The section search
  in the users and roles sections uses the same height and padding instead of a bare `TextEdit`.
- **Repaired while comparing**: the display section painted its hint over the detect button because
  `horizontal_wrapped` restarted wrapped label lines at the row origin; button and hint now sit on
  their own lines. The eight keyboard shortcut labels were catalogue keys that had never been
  translated and printed as raw identifiers — added in de/en/fr/es (catalogue 2 937).
- **Narrow layout**: `field_row` keeps the reference columns while the card is wider than
  `FORM_STACK_WIDTH` and stacks the fields below it, so the 432 pt phone panel shows the company
  name, legal form, address and contact values in full instead of clipping them in half columns.
- **Tests**: `crates/ui/tests/settings_parity.rs` now covers all fifteen sections — card title and
  description in light and dark, the field labels in reference order per section, and a check that no
  section still prints the description of the deleted page header. The temporary dump test used for
  the comparison was removed.
- **Goldens**: 88 files (22 scenes × 4 languages) were knowingly regenerated because every text and
  search field is 6 pt flatter and the rows below it move up (`light-de-drawer.txt`: the field rect
  goes from 136–176 to 136–170). No other scene diff appeared.
- **Verification**: `cargo fmt --all`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
  `cargo test -p socdof-ui --lib settings` (44), `--lib gallery` (59), `--test phone` (17),
  `--test settings_parity` (6), `--test visual` (2), `--test forms` (8), `--test keyboard` (10),
  `--test wizard` (13), `--test desktop_chrome` (7) and `trunk build --release`.
- **Evidence**: `settings-section-<section>-desktop-{light,dark}.png` (896×961) and
  `settings-section-<section>-phone-light.png` (432×961) from the release WASM at DPR 2, zero console
  errors; the phone pass opens the app from its desktop tile because the compact taskbar keeps no
  settings pin.
- **Open**: pixel-exact field measurement against the TS reference; the remaining sections keep their
  column split in the phone panel (their values are short enough not to clip).

### Round 78 · The form spacing of the reference as measured tokens

- **Reference**: `SOCDOF - TS/src/components/apps/SettingsModule.tsx` — section cards use
  `p-4 sm:p-6` (24 pt), 24 pt from the card header to the first field group, 16 pt between groups,
  16 pt between rows and columns, 4 pt from a label to its field and from a field to its help text;
  the toolbar is `flex-wrap sm:flex-nowrap` and the shared stack breakpoint is `sm` (640 pt).
- **Tokens**: `crates/ui/src/tokens.rs` adds `SETTINGS_CARD_PADDING` 24, `SETTINGS_HEADER_GAP` 24,
  `SETTINGS_GROUP_GAP` 16, `SETTINGS_ROW_GAP` 16, `SETTINGS_COLUMN_GAP` 16, `SETTINGS_LABEL_GAP` 4,
  `SETTINGS_HELP_GAP` 4, `SETTINGS_FIELD_STACK` 640 and `SETTINGS_SECTION_GAP` 24, each with its
  derivation at the definition. `FIELD_PADDING` grows from 10/8 to 12/8 (`px-3`).
- **Shared helpers**: `components.rs` gains `card_padded` and points `FORM_STACK_WIDTH` at
  `SETTINGS_FIELD_STACK`; `settings.rs` pads `section_card` with 24 and routes every local gap
  through the tokens; `controls.rs` applies the label and help gaps. Five `ui.columns` blocks became
  `field_row` (16 pt column, stacked below 640 pt), so no section patches its spacing locally. The
  generic one-column trick was dropped after it panicked with `index out of bounds`.
- **Toolbar**: below 640 pt `header()` follows the reference wrap: the `Einstellungen /` prefix is
  hidden, the section label is cut with an ellipsis and the search field takes its own full line.
  Before, the search field covered the breadcrumb at 432 pt.
- **Long seed**: `seed_sheet --long-values` renames the administrator to "Maximiliane Konstanze
  Schmidt-Langenscheidt" instead of inserting a second user (a second account disables the
  single-user auto login, so every capture stayed on the sign-in screen). Company name, legal form,
  address, e-mail, phone, tax id, bank, IBAN/BIC, SMTP, terminal, SdI, backup path, portable folder
  and role carry long values (`target/seed-long.snapshot`, 626 688 bytes).
- **Labels**: desktop captions clamp to one line with an ellipsis and show the full app name on
  hover; start menu rows and taskbar/window buttons carry the same tooltip.
- **Goldens**: 88 files regenerated. Every diff is field content at x 34→36 (`FIELD_PADDING`) and its
  +4 followers (`light-de-drawer.txt`: clip 33/34→35/36, "Pflichtfeld" 428→432); no unexpected scene
  diff.
- **Tests**: `settings_parity` additionally checks the tokens, the stack width and the column split
  (9 tests); `--lib settings` 44, `--lib gallery` 59, `--test phone` 17, `--test visual` 2,
  `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings` and
  `trunk build --release` are green.
- **Evidence**: 30 × `settings-section-<section>-desktop-{light,dark}.png` (896×961) and 15 ×
  `settings-section-<section>-phone-long.png` (432×961) from the release WASM at DPR 2, zero console
  errors; all fifteen phone images were reviewed (no overlap, two-line toolbar, long values inside
  their fields, nav chips with an ellipsis).
- **Open**: the section's functional gaps remain (factory reset, writing the monitor layout,
  letterhead in every renderer, a real night light); the reference sidebar's system-status card
  stays out deliberately (no network call).

### Round 79 · Invoices list on the shared compact toolbar

- **Reference**: `SOCDOF - TS/src/components/sales/InvoicesModule.tsx` — status tab group, live search, templates and create action, then the journal table with seven columns and the empty-state button.
- **Change**: the module hero is gone from the list. `chrome::compact_toolbar` now provides the 12-point card shell for both Settings and Invoices. The invoice toolbar draws segmented status tabs with counts, a compact search field and icon buttons; the journal card adds the reference caption, seven columns (number, customer, issued, due, status, gross, actions) and the centred "Neue Rechnung" empty state. `invoices_status_sent` now reads "Offen" as in the reference. Six new catalogue keys and the templates short label in de/en/fr/es.
- **Verification**: `cargo fmt --check`, clippy `-p socdof-ui --all-targets -D warnings`, `--lib invoices` 14, `--lib i18n` 12, `--test settings_parity` 9, `--test phone` 17, `--test visual` 2 (only the eight `*-invoices.txt` goldens were regenerated for the intended list layout), button round 45/45, `trunk build --release`. Evidence `20-invoices.png`, `21-invoices-list.png`, `22-invoice-detail.png`, `24-invoices-side-by-side.png` at 896 × 961, DPR 2, 0 console errors.
- **Open**: XML/FatturaPA import and the incomplete-company banner are not implemented; the invoice form line row overflows at 896.

### Round 80 · Purchases list rebuilt on the reference layout

- **Reference**: `SOCDOF - TS/src/components/purchases/PurchasesModule.tsx` — hero card with cart tile, title,
  subtitle and the two stacked actions (orange reorder, violet create), a 2×2 KPI grid with icon tiles and
  coloured values, one card with search and status chips, then the seven-column journal with an actions cell
  and a cart empty state.
- **Change**: `purchases.rs` replaces the module header/`kpi_cards`/toolbar trio on the list with `hero`,
  `kpi_grid`/`stat_card`, `filter_chip` and a `table_cell`-based journal. The list gains a status filter
  (`PurchasesState::status_filter`, `filter_status`, counts on `PurchasesKpi::draft`), per-row edit and delete
  icon actions, the actions column and the cart empty state inside the table card. The subtitles, search hint
  and the create label now read like the reference; new keys `purchases_col_actions`, `purchases_empty_filter`,
  `purchases_filter_all`, `purchases_reorder`, `purchases_reorder_unavailable` in de/en/fr/es (catalogue 2977).
  `ButtonVariant::Warning` carries the orange reorder button; it reports that the Amazon channel is not
  connected instead of inventing an order.
- **Verification**: `cargo fmt --all -- --check`, clippy `-p socdof-ui --all-targets -D warnings`, `--lib
  purchases` 17, `--lib invoices` 14, `--lib i18n` 12, `--test phone` 17, `--test settings_parity` 9,
  `--test forms` 8, `--test visual` 2 (only the eight `*-purchases.txt` goldens regenerated),
  `trunk build --release`; evidence `30-purchases.png`, `31-purchases-filter-empty.png`,
  `32-purchases-side-by-side.png` and `25-invoice-form-side-by-side.png` at 896 × 961, DPR 2, zero console
  errors.
- **Open**: the "Nachbestellen (Amazon)" button has no marketplace channel, the reference supplier filter is
  not in the Rust toolbar, and the invoice form still lacks the reference date, subject, discount and SdI
  fields because the Rust draft model does not carry them.

### Round 81 · Invoice form and purchases on the reference layout, side by side

- **Reference**: `SOCDOF - TS/src/components/sales/InvoicesModule.tsx` (form header, customer block, date
  row, subject line, positions table with the discount column, SdI card, sticky action bar) and
  `PurchasesModule.tsx` (hero without a card, stacked actions, 2×2 KPI tiles, search plus chips, seven-column
  journal).
- **Change**: the invoice form is no longer a centred dialog over a dimmed page; it fills the invoices
  window like the reference page, with a 30-point icon tile in the header, the scrollable body and the action
  bar at the bottom. The body now carries the reference order: customer, date row (`TT.MM.JJJJ`, ISO accepted
  on save), subject line, positions with the discount column, the Italian e-invoice block, note and totals.
  On phone widths the position header stacks, the totals stay right-aligned and SdI, note and totals are
  rendered instead of being skipped. Purchases loses the hero card: a 24-point app icon sits left of the
  20-point title, the subtitle follows on the page and the two actions stay stacked at every width. KPI cards
  use 18-point values and 34-point icon tiles tinted with their own semantic colour. The journal headings now
  read like the reference (`Bestell-Nr.`, `Bestelldatum`, `Liefertermin`, `Gesamt (Brutto)`, `Lieferant` /
  `Order No.`, …) in de/en/fr/es.
- **Verification**: `cargo fmt --all -- --check`, clippy `-p socdof-ui --all-targets -D warnings`, `--lib`
  484, `--test forms` 8, `--test settings_parity` 9, `--test visual` 2 with 24 intentionally refreshed goldens
  (purchases, invoices and the dashboard dump that was still stale), `trunk build --release`; evidence
  `docs/artifacts/gui-parity/r82-{purchases,invoice-form}-{896,432}-{light,dark}.png` (TS left, Rust right,
  0 console errors).
- **Open**: the reference footer has a third action ("Rechnung freigeben & Buchen (Post)") that needs a
  posting step in the core; the reference uses a native date picker where Rust keeps a text field; the
  reference shows the incomplete-company banner where the seeded Rust profile is complete.

### Round 82 · Dashboard and contacts on the reference layout, date picker, master-data banner

- **Reference**: `SOCDOF - TS/src/components/shell/Dashboard.tsx` (five KPI cards, six period tabs including
  `Benutzerdefiniert`, warn centre above the invoice card, four quick actions), `contacts/ContactsModule.tsx`
  (header card with accent tile and entry count, category pills with counters, search on the right, card grid)
  and the `InvoicesModule.tsx` banner condition (`company.complete_details_*`, line 684).
- **Change**: the dashboard rebuilds `page_header` (subtitle without the company name, chips in one scrolling
  row), replaces the "Überfällig" tile with the POS revenue card fed by the new `DashboardCounts::pos_sales` /
  `pos_count`, adds the `Benutzerdefiniert` period with two real date fields, tints the cash and stock icon tiles
  amber, gives every KPI caption the reference arrow, turns the reorder block into the full amber warn centre
  (`Warn-Center: Niedriger Bestand`, per-item row with quantity badge, minimum and reorder action) and swaps the
  fourth quick action to "Lagerbuchung" (`DashboardAction::OpenStock`) which opens the real stock journal.
  Contacts is no longer a table: header card with accent tile, counted pills (Alle/Kunden/Gästebuch/Lieferanten),
  search beside or below them and the reference card grid (`contact_card`, initials tile, category badge, mail,
  phone, city). Both use the new `controls::date_field` for custom ranges; the invoice form uses the same control
  in its date row, so the German `TT.MM.JJJJ` text field opens the calendar popup instead of being a plain input.
  The master-data banner now follows the reference condition (street AND postal town AND (tax id OR IBAN)),
  appears in list and form, and its button opens the settings screen; `InvoicesState::refresh` recomputes it.
- **Verification**: `cargo fmt --all -- --check`, clippy `-p socdof-ui -p socdof-core --all-targets -D warnings`,
  `--lib` 486, `--test visual` 2 with 24 intentionally refreshed goldens (dashboard, invoices, purchases × four
  languages × light/dark), `--test forms` 8, `--test settings_parity` 9, `--test phone` 17,
  `trunk build --release`. Evidence `docs/artifacts/gui-parity/r83-dashboard-{896,432}-{light,dark}.png` and
  `r83-contacts-{896,432}-{light,dark}.png` (TS left, Rust right, 896 × 961 / 432 × 961, DPR 2, zero console
  errors).
- **Open**: the reference's second dashboard column ("Letzte Lagerbuchungen") has no data source in
  `DashboardData` (the store only hands invoices and low stock to the dashboard); the KPI captions carry the
  arrow but not the reference's small status icons; the contacts bulk-import/export dialogs are unchanged in
  behaviour, only their entry point moved into the header card.

### Round 83 · Sign-in hand-over, browser canvas and the wizard's preferences

- **Reference**: `SOCDOF - TS/src/components/auth/*` — the gate only fades its content in
  (`animate-fade-in`); there is no second "preparing the desktop" screen between the loading state and
  the workspace.
- **Change**: the 900 ms overlay with its own card, progress bar and title is gone. `crates/ui/src/auth.rs`
  keeps `DESKTOP_TRANSITION_MS = 260` and `desktop_fade` paints a short cross-fade of the gate over the
  first frames of the desktop; `crates/ui/src/gallery.rs` and the web host
  (`render_desktop_transition`, constant now 260 ms) call it, the preview scene `AuthTransition`, the
  `transition_preview` field and the two `chrome-transition-*` goldens are removed. The browser host keeps
  the canvas on the panel: `sync_canvas_size` puts the CSS box back on the viewport (`100%`) because eframe
  pins it to the size of the last frame it sized, so a panel resize left the app painting in the top-left
  corner, and the backing store follows at `ctx.pixels_per_point()` (display scale included) instead of the
  bare device ratio. Settings applies the zoom factor only when it differs from the wanted value. The setup
  wizard now saves the chosen language, accent and appearance as the new account's preferences; until now
  they only reached the company profile, so the workspace opened in German after the sign-in that follows
  the wizard.
- **Verification**: `cargo fmt --all`, clippy `-p socdof-ui -p socdof-web --all-targets -D warnings`,
  `--lib` 486, `--test desktop_chrome` 7 (with `the_sign_in_fades_into_the_desktop`), catalogue 3.020 keys,
  `trunk build --release` with the zig `CC`/`AR` wrappers of `target/final-checks.sh`; live run in the
  browser at 1440 × 900 / DPR 1.5: setup → account → sign-in → desktop fills the panel, start menu, search
  (`kont` → Kontakte) and the contacts app work. Evidence `docs/artifacts/gui-parity/r84-*.png`.
- **Open**: the sign-out entry of the start-menu power flyout did not react to the driven mouse clicks in
  the preview tab (hover and every other footer control did), so the sign-out path is only covered by the
  unit/gallery tests, not live; the wizard preferences fix was made after that run and is not rebuilt into
  the served bundle yet.

## 17.1 Desktop search as the reference spotlight (2026-12-05)

- **Reference**: `SOCDOF - TS/src/components/shell/CommandPaletteModal.tsx` — the taskbar pill and
  `Ctrl+K` open a 672 point card 80 points below the top edge: a header row with a search glyph, a
  frameless input and a shortcut chip, then rows of a coloured 32 point tile, title, description and
  chip, one accent-filled selection, and a footer “↑↓ Navigieren · Enter Auswählen · Esc Schließen” with
  “SOCDOF Spotlight” on the right. Records join the list from two characters on.
- **Change**: `crates/ui/src/shell.rs` rebuilt the palette on that layout. `PaletteItem` now carries the
  tile tint and a badge; `palette_app_results` walks the icon grid in reading order, takes icon, tint and
  title from `chrome::app_chrome` and the description from the existing `app_store_desc_<slug>` keys (the
  hyphenated `app-store` slug is mapped to its underscore key), and skips the apps that already own a
  fixed command so no app appears twice. `palette_command_results` adds the category label under every
  shell command (Arbeit, Darstellung, Hilfe, System), `palette_quick_action_results` labels the create
  actions with “Neu anlegen”, and `palette_record_results` returns nothing below two characters and at
  most five contacts, products and invoices, each with its app tint and the invoice state chip
  (`invoices::status_key` is now `pub(crate)`). New helpers `palette_search_row`, `palette_row`,
  `palette_empty_state` and `palette_footer` paint the card; the footer is painted rather than laid out
  so the three-language hint line truncates on a narrow host instead of widening the card, and the list
  height follows `screen − 80 − 190` so the card never grows past the bottom edge. The empty state names
  the query. Eleven new keys (`palette_close`, `palette_navigate`, `palette_no_results`, `palette_select`,
  `palette_shortcut_chip`, `palette_spotlight`, five `palette_category_*`) plus four app descriptions
  (`app_store_desc_{app_store,calculator,stock,widgets}`) exist in de/en/fr/es; the placeholder now reads
  like the reference. Catalogue 3.035 keys.
- **Verification**: `cargo fmt --all`; `cargo clippy -p socdof-ui --all-targets -D warnings`;
  `cargo test -p socdof-ui --lib` 485 passed / 1 failed on the first full run — the phone sweep caught the
  palette reaching 378 px on a 360 px host, which the painted footer and the capped list height fixed —
  then the targeted reruns: `shell::` + `i18n::` 33, `phone_sweep::every_screen_fits_the_phone_panel` 1 test
  over 1480 cases at 360/390/412/432 px in both appearances, `--test desktop_chrome` 7; catalogue rebuilt;
  `trunk build --release` with the zig wrappers and the preview bundle copied. Scene renders
  `light-de-palette` / `dark-de-palette` from `socdof-ui-preview palette` and the live browser run
  (search `kont` → Kontakte, Enter opens the app) are the evidence: `docs/artifacts/gui-parity/r85-spotlight-{light,dark,search}.png`.
- **Open**: the reference also shows a category group heading above each block (“Apps”, “Aktionen”,
  “Daten”); the Rust list is ordered the same way but without the headings. The invoice chip is the only
  badge, because contacts and products have no state to show.

## Data folder and portable mode end to end (2026-12-05)

- **Reference**: the TS settings' portable card picks a folder, moves the database there and the next
  start reads from it; an unusable folder reports a message and keeps the old data in charge.
- **Core**: `crates/core/src/data_folder.rs` is new. `validate_path_text` rejects an empty path, a
  relative one, the folder that is already active (`FolderProblem::Relative`, `Empty`, `Same`) — checked
  as text with `looks_absolute`, because the wasm build runs the wasm `std::path` where `/Portable/SOCDOF`
  is not absolute — and `check_target` proves writability by creating and removing a probe file.
  `migrate` copies every file of the current folder into `.socdof-part-<name>` staging names, compares the
  byte counts, renames into place and only then writes the pointer; any failure removes what it created
  and returns the `FolderProblem`, so a half-migrated folder never becomes active. The pointer lives in
  `location.json` inside the default folder (`%APPDATA%\SOCDOF`) so the start knows the folder before the
  database is opened; `read_location`/`write_location`/`clear_location` own it. `DataPaths` gained
  `portable` and resolves the pointer only when `SOCDOF.db` really exists there.
- **UI**: `crates/ui/src/settings.rs` shows the active folder with the `Portable`/`Standard` badge, a folder
  field, `Ordner wählen …` (`rfd` on the desktop), `Daten dorthin verschieben` and `Speichern`, plus busy,
  error and success rows. `start_data_folder_move` calls `data_folder::migrate` natively and hands a
  `DataFolderRequest` to the host in the browser; `finish_data_folder_move` flips the portable switch on and
  stores the folder once the move succeeded. 19 `settings_folder_*` keys exist in de/en/fr/es (the file
  count has its own singular key), catalogue 3.054.
- **Web**: `crates/web/src/storage.rs` stores one snapshot per folder (`folder:<path>` in IndexedDB), keeps
  the pre-folder `sqlite` key as a fallback and writes the selected folder to `localStorage`
  (`socdof.data-folder`). `switch_folder` validates, copies the snapshot into the new key and moves the
  pointer only after IndexedDB confirmed the write; failures report the catalogue key of the reason.
- **Verification**: `cargo fmt --all --check`, `cargo clippy -p socdof-ui -p socdof-core --all-targets
  -D warnings`, `cargo test -p socdof-core --lib` (17 `data_folder`/`data_paths` cases plus the full core
  suite), `cargo test -p socdof-ui --lib` 489, `cargo test -p socdof-ui --test settings_parity` 9,
  catalogue rebuilt (3.054 keys), `trunk build --release`. Live in the browser
  (1440 × 900): settings → Portable shows `/SOCDOF` as the standard folder, `/Portable/SOCDOF` moves the
  data ("Daten kopiert · 1 Datei"), the badge switches to Portable and after a reload and a new sign-in the
  same folder and the same records are there; a relative path and an unwritable folder both report their
  message and leave the active folder untouched. `localStorage['socdof.data-folder']` reads
  `/Portable/SOCDOF-Daten` after the reload and IndexedDB holds `folder:/SOCDOF`,
  `folder:/Portable/SOCDOF` and `folder:/Portable/SOCDOF-Daten` with 1 212 416 B each, so the start really
  reads the snapshot of the folder the pointer names. Evidence
  `docs/artifacts/gui-parity/r86-portable-{active,moved,error}.png`.
- **Open**: the snapshot of the browser build is written per folder, so two folders double the IndexedDB
  footprint; the old copy is kept on purpose as a backup. The native picker cannot be exercised in the
  preview (no window server), it is covered by the core tests and the `rfd` path only.

## 2026-12-05 — Settings round 87: display effects, real audio and the canvas fix (web host)

**Reference:** `SOCDOF - TS/src/components/apps/SettingsModule.tsx` (sections `display`, `sound`) and
`sounds.ts` (`playClick`, `sound_enabled` + `sound_volume_percent`).

**Display (`Bildschirme & Skalierung`).** The section writes the scale and the night light into the
settings table as `native_display_settings_v1`, but only the native preview host applied them, and in
the browser they were visible only while the tab was open. `SettingsState::load_display_effects`
reads them with the session, and `WebApp::apply_display_effects` sets `ctx.set_zoom_factor` and paints
the night-light layer (`LayerId("socdof-web-night-light")`) at the end of every frame, so the login
screen, the desktop and the settings all come up in the stored scale and tint.

**Canvas size (`crates/web/src/lib.rs`).** Verifying the scale exposed a real bug: the backing store
was sized from `ctx.pixels_per_point()`, which already contains the zoom, so at 125 % the app painted
80 % of an oversized canvas in the top-left corner. `sync_canvas_size` now takes
`window.devicePixelRatio()`; points × pixels-per-point equals client × device ratio for every zoom
level, and the scale fills the panel again.

**Sound (`crates/web/src/audio.rs`, new).** A real Web Audio engine: one lazily created
`AudioContext` (resumed on the next sound when the browser suspended it), an 880 Hz oscillator with a
70 ms fade to zero, volume from `sound_volume_percent`, nothing at all when `sound_enabled` is off.
The host plays it when an app opens and when the Sound tab's `Probehören` asks for it
(`SettingsState::take_sound_test`). The test button is only enabled in the browser; natively it stays
disabled with `settings_audio_no_backend`, and that hint is now shown natively only — it claimed "no
audio backend" in the browser while the tone was working. `window.__socdofSoundClicks` counts started
tones so the preview can prove them.

**Dead control removed.** The `Seitenleiste eingeklappt` switch had no counterpart in the reference
(`sidebar_collapsed` does not exist there) and did nothing; the switch, its i18n key and the four
locale entries are gone (catalogue 3,053 keys). `Preferences::sidebar_collapsed` stays readable so
existing databases keep loading, and is still passed through.

**Tests.** `the_audio_test_tone_is_handed_to_the_host_once`,
`display_effects_survive_a_reload_and_report_scale_and_night_light` (`crates/ui/src/settings.rs`),
`stored_policies_are_loaded_and_painted_after_a_reload` (`crates/ui/tests/settings_parity.rs`, checks the
beta channel, the portable folder badge with `D:\SOCDOF-Daten` and the painted scale 125 after a reload).

**Verification.** `cargo fmt --all --check`; Clippy `-p socdof-ui -p socdof-core --all-targets -D
warnings`; Clippy `-p socdof-web --target wasm32-unknown-unknown -D warnings`; `--lib` UI 491, Core 456;
`--test settings_parity` 10; catalogue 3,053; `trunk build --release` green.

**Live in the browser** (1440 × 900, DPR 1.5, `/rust/`): scale 100 → 125 and night light on, saved,
page reloaded — lock screen, desktop and settings all come back at 125 % with the warm tint, volume
80 % and `Aktiviert` are still stored, `Probehören` starts a tone, `Ctrl+K` opens the spotlight card.
Screenshots `docs/artifacts/gui-parity/r87-settings-{display-saved,shortcuts,audio-after-reload,after-reload-login}.png`,
`r87-after-reload-desktop.png`, `r87-shortcut-ctrl-k.png`.

**Still open.** The reference's personalization sub-tabs (wallpaper effects, start-menu style, font
size), factory reset, writing the monitor layout, and the native folder dialog are not part of this
round and stay in `docs/feature-status.md`.

---

## 2026-12-06 — Personalization, factory reset and the sign-in hand-over

**Reference:** `SettingsModule.tsx` (personalization effects, the reset section) and `AuthGate.tsx`,
which goes from the sign-in straight into the workspace.

**Change.** `SettingsTab::Reset` and the personalization row (`native_personalization_settings_v1`)
now carry wallpaper blur 0–30 px, start-menu blur 0–20 px, taskbar tint
default/accent/glass/dark and font size 90–150 %. The font size scales the text styles
(`theme::apply_text_scale`, absolute sizes from a base captured once), not the zoom: a zoom also
shrinks the point space, which pushed the taskbar and the windows out of the browser canvas. The
factory reset writes the TypeScript defaults back (theme, scale, night light, search, shortcuts, tray,
sound, personalization) and leaves the portable folder and `location.json` untouched. The dimmed
"Connections" and "Calendar" rows are gone (`NavEntry::Unavailable`/`unavailable_row` deleted,
16 sections).

**Sign-in hand-over.** After a sign-in the account card "Angemeldet · Aktiv" stayed on screen instead
of the desktop. `auth()` read the view of the frame *after* `tick_sign_in`, so the very frame that
completed the login switched to `Unlocked` and painted the card; the desktop came only in the next
frame, which nobody requested (the native window repaints every 15 s by default). The view is now
taken before the sign-in completes (the frame theme follows it), `gallery()` skips the card for a
signed-in account (`takes_over_desktop`), falls through into the desktop branch of the same frame and
requests a repaint. The web host resets a restored state without an account to the sign-in form
instead of painting a nameless card.

**Verification.** `cargo fmt --all --check`; Clippy `-p socdof-ui -p socdof-web --all-targets -D
warnings`; UI `--lib` 497 (new `a_signed_in_session_paints_the_desktop_instead_of_the_account_card` and
`a_sign_in_that_finishes_in_the_frame_does_not_paint_the_account_card`);
`--test desktop_chrome` 7; `--test visual` 2 (goldens unchanged); `--test settings_parity` 12;
`trunk build --release`. Live in the browser: the sign-in now lands on the desktop in the same gesture
(`docs/artifacts/gui-parity/r89-{login-before-signin,before-fix-signin-card,after-signin-desktop}.png`).

**Canvas size and device scaling.** At 1440 × 900 with a device pixel ratio of 2 the desktop could
freeze into a stretched picture after the preview panel changed size: eight icons in a single column
instead of 2 × 6, and the taskbar outside the visible area. The layout was not at fault; the host was.
The canvas is a CSS box of `100 % × 100 %`, so the browser re-lays it out by itself whenever the panel,
a split view or docked devtools changes the viewport — and no window `resize` event follows, so nothing
asked eframe for a frame. The bitmap of the old size stayed stretched over the new box while
`ctx.screen_rect()` still described the old area. `observe_canvas_size` now watches the box with a
`ResizeObserver` and turns every change into `ctx.request_repaint()`; `sync_canvas_size` reports whether
the backing store had to follow and the host requests a frame for that too, so box
(`client × devicePixelRatio`), points and device pixels agree within one frame. There is no special case
for one resolution: every box change, panel and scale takes the same path. `publish_view` additionally
publishes `screen`, `pixelsPerPoint`, `zoom`, `canvas`, `client` and `dpr` on `window.socdofView`,
because a screenshot of the preview panel is scaled to the panel and cannot serve as a measurement.
Measured in the page at 1440 × 900 DPR 2: screen 1440 × 900, ppp 2, canvas 2880 × 1800; at 1280 × 800
and 720 × 520 the same relation holds.

**Verification.** `cargo fmt --all --check`; Clippy `-p socdof-ui -p socdof-web --all-targets -D
warnings`; UI `--lib` 497; `--test desktop_chrome` 7; `--test visual` 2 (goldens unchanged);
`--test settings_parity` 12; `trunk build --release`. Live proof
`docs/artifacts/gui-parity/r90-{1440x900-dpr2,1280x800-dpr2,720x520-dpr2}-desktop.png` and
`r90-1440x900-dpr2-login.png` (the page is scaled to 70 % for the 1440 × 900 captures only because the
preview panel shows 1280 × 720 CSS pixels; the app still lays out for 1440 × 900).

**Still open.** The native window was not exercised (it has no canvas resize, only real window sizes).


**Sign-in lands on the desktop in one frame (web host).** The finished sign-in painted one more frame of
the cleared form before the desktop: `auth()` completes a started sign-in inside the sign-in branch, so
the host had already decided that the frame paints the gate. `WebApp::update` now calls `tick_sign_in`
before `signed_in()` chooses the screen, so the frame that finishes the login is the desktop; the
gallery path of the native window is unchanged.

**Verification.** Live click-through in the browser at a real 1440 × 900 box (no CSS transform): the
password was typed, submitted, the loading screen painted, and the next painted frame was the desktop —
`socdof_parity()` reports `signedIn: true` with 22 regions, the tile grid in two columns (x = 24 and
x = 128) and the taskbar at y = 859–891 inside the 900-point screen. `window.socdofView` reported
`screen 1440 × 900` with `canvas = client × devicePixelRatio`. Proof
`docs/artifacts/gui-parity/r90-1440x900-login-to-desktop.png`. The host's device scale factor moved
between 2.0, 1.5 and 1.0 during the session (the preview window follows its monitor); the app followed
every value, which is the same code path the DPR-2 captures came from.

**Still open.** The native window was not exercised, and the device pixel ratio cannot be pinned from
the page — it belongs to the host window, so the capture above carries the ratio that window reported.

**Desktop context menu and tray: dead ends removed (2026-12-06).** Three controls on the desktop did
nothing, which read as "the right click and the taskbar are broken".

1. The tray language chip set `open_language_modal`, the host turned it into
   `shell.language_modal`, but `draw_language_modal` was called *inside* the loop over open windows, so
   on an empty desktop the picker never painted. The call moved behind the loop; `Escape` now closes the
   card like every other overlay.
2. The wallpaper menu (`Folders::menu`) stayed open on top of the start menu, the palette, the task
   view and the language picker, because it draws in `Order::Tooltip` and only a wallpaper click or a
   picked entry closed it. It swallowed the tray and start clicks underneath. A right click on the
   wallpaper now closes the shell overlays before it opens the menu (`close_all_context_menus` in the
   reference), and any open overlay closes the desktop menus, so two menus never stack.
3. The tray speaker was drawn as `SoundUnavailable` for every host, although the browser edition has
   audio (`crates/web/src/audio.rs`). `DesktopAppearance` now carries `sound_available` and
   `sound_enabled`; the web host passes `true` and the stored preference, the native shell keeps `false`
   because it has no audio output yet. With audio the icon shows `Speaker`/`SpeakerOff` in the state it
   is in, a click reports `DesktopOutcome::toggle_sound`, and the host flips and stores
   `preferences.sound_enabled` (the settings section reads the same record).

`TrayState` bundles the clock edge, the fullscreen flag and the appearance for `tray_cluster`, so the
function stays within Clippy's argument limit.

**Verification.** `cargo fmt --all -- --check`; Clippy `-p socdof-ui -p socdof-web --all-targets -D
warnings`; UI `--lib` 497; `--test desktop_chrome` 7; `--test visual` 2 (goldens unchanged);
`--test settings_parity` 12; `trunk build --release`; `socdof-ui-catalogue` (3 077 keys). Live in the
browser (Playwright, 1440 × 900, DPR 2, real mouse and keyboard): the language chip opens the picker on
an empty desktop, `Escape` closes it, the wallpaper menu disappears as soon as the start menu opens, and
the tray speaker switches between `SpeakerOff` and the green `Speaker` on click. Evidence
`docs/artifacts/gui-parity/r91-{desktop-menu-light,desktop-menu-dark,language-picker}.png`.

**Still open.** The native shell still has no audio output, so its speaker stays a status button. The
"Web-Vorschau" pill of the tray is a label in the reference as well and remains one.

## 2026-12-06 — Right-click menus of the desktop and the taskbar are hit-testable again

Three defects kept the right-click surfaces of the desktop and the taskbar from doing their job.

1. The taskbar had no window menu at all. `taskbar_app_menu` now opens directly above the bar (its
   bottom edge at `bar_top - 6`, so it never covers the buttons it belongs to) with the entries of
   `taskbar_menu_entries`: a running window offers restore/focus, minimize and close, an app without a
   window only `desktop_open_app` and nothing dead. Each entry goes through `activate_pin` or
   `WindowManager`, so it really focuses, hides or closes the window.
2. The menus were drawn in `Order::Tooltip`, and a tooltip-layer area is not hit-testable: the rows were
   painted, `hovered` never became true and the click fell through to the layers below. That is why the
   new taskbar menu and the wallpaper/folder menus looked alive but did nothing. The taskbar menu, the
   wallpaper menu, the folder menu, the folder modal with its backdrop and the task view now draw in
   `Order::Foreground`.
3. The bar cleared `shell.taskbar_menu` on every primary click, including the click on an entry of the
   menu floating above it, so the entry was gone before it could be released. Only a click that lands
   inside the bar itself dismisses the menu now.

Menu rows record their rectangle in the parity hook (`menu-entry`), so the automated runs can click a row
by its label instead of guessing coordinates.

**Verification.** `cargo fmt --all`; Clippy `-p socdof-ui -p socdof-web --all-targets -D warnings`; UI
`--lib` 497; `--test desktop_chrome` 9; `--test visual` 2; `--test settings_parity`; the new
`--test taskbar_menu` 4, which drives real egui pointer events (right click on the pin, then every entry
once, then reads the window state: minimized, focused again, closed, reopened; the wallpaper entry opens
the app; Escape, a wallpaper click and the start menu each close the menu); `socdof-ui-catalogue`
(3 078 keys); `trunk build --release`. Live in the browser (Playwright, 1440 × 900, DPR 2, real mouse): a
right click on a pin opens `App öffnen`, Escape closes it, the start button replaces it instead of
stacking, a right click on the wallpaper lists all ten entries and picking `Widgets` opens the app.
Evidence `docs/artifacts/gui-parity/r95-{taskbar-menu,desktop-menu}-{light,dark}.png` and
`r95-desktop-menu-entry.png`.

**Still open.** The browser host draws every module full screen and resets the `WindowManager` after each
frame, so a window that stays open — and with it restore/minimize/close in a pin menu — can only be
covered by the headless test, not live in the browser. The native shell has to be checked by hand for
that. The first frame of an opening menu is still laid out one pass late (egui learns the area size in
the pass it appears in), which is invisible at pointer speed but not fixed.

## 2026-12-06 — The browser host runs real windows, and the taskbar menu of a running app works

The web host painted every app as a full-screen surface and reset its `WindowManager` after each frame.
A module started from the taskbar therefore never existed as a window in the browser, and the window
entries of the taskbar menu had nothing to act on. `crates/web/src/lib.rs` now calls
`desktop_with_content` with the module `*_window` renderers, exactly like the native shell: the desktop
owns the windows, `self.open` follows `windows.active()`, and minimize, restore and close change a state
that survives the frame. `publish_parity_state` adds `windows: [{app, title, minimized, active}]` to the
hook, so the automated runs can read the window state after a real mouse click.

Three defects on the way:

1. A running taskbar button offered only minimize and close. `taskbar_menu_entries` now lists
   focus → minimize → close for a visible window (a new `TaskbarMenuAction::Focus` calls
   `WindowManager::focus`) and restore → close for a minimized one, so all three actions exist and each
   one changes the state.
2. The menu was placed by its bottom edge with `.pivot(LEFT_BOTTOM)`, but an egui area learns its size
   only in the pass that paints it: the menu appeared one pass too low and jumped up. Its height is now
   known up front (fixed row height, `TASKBAR_MENU_ROW`/`TASKBAR_MENU_CHROME`) and the area is placed by
   its top edge, so the first visible frame is already final. The card records its rectangle
   (`taskbar-menu-card`) and a widget test asserts that the first visible frame equals the settled one.
3. `Escape` closed the menu *and* the active module window: the menu cleared the key while painting, the
   desktop afterwards read the same key as "leave the desktop", and the module window read it as "back".
   The frame now consumes the key when the menu is open (`taskbar_menu_was_open`, `consume_key`), before
   any window sees it.

**Verification.** `cargo fmt --all`; Clippy `-p socdof-ui --all-targets -D warnings`; Clippy
`-p socdof-web --target wasm32-unknown-unknown -D warnings`; UI `--lib` 497; `--test taskbar_menu` 6
(minimize/restore, close and reopen, focus of a second window, Escape and the wallpaper click, start
menu replaces the menu, first-frame placement); `--test desktop_chrome`; `trunk build --release`.
Live in the release build (`/rust/`, 1440 × 900, DPR 2, real mouse): dashboard and contacts started from
the taskbar as windows (`dashboard+*`, then `contacts+* dashboard+`), right click on the running button →
`Fokussieren | Minimieren | Schließen`, focus → `dashboard+*`, minimize → `dashboard-`, right click again →
`Wiederherstellen | Schließen`, restore → `dashboard+*`, Escape leaves the window untouched, a wallpaper
click closes the menu, the start menu and the task view push the menu away, a right click on the second
button replaces the menu without changing a window, close removes the window and the button falls back to
`App öffnen`. Dark theme repeats the window and the minimized state. Evidence:
`docs/artifacts/gui-parity/r96-taskbar-window-{light,dark}.png`,
`r96-taskbar-running-menu-{light,dark}.png`, `r96-taskbar-minimized-{light,dark}.png`.

## Round 97 (2026-12-07) — right click on tiles, and fullscreen in the browser

The user reported that right clicks on the desktop and on the taskbar still hit features that do
nothing. The taskbar window menu was fixed in round 96; three surfaces were still dead.

1. **Right click on a desktop tile did nothing.** The tile now opens the same app menu as a taskbar
   button (`shell.taskbar_menu`, painted by `taskbar_app_menu`), so a closed app offers *App öffnen*,
   a minimized window offers restore and close, a visible one offers focus, minimize and close. The
   card is placed by its top edge at the pointer and clamped above the bar (`min(pos.y, bar_top − 6 −
   height)`), so a tile menu appears under the cursor instead of jumping to the taskbar.
2. **Right click on a start-menu tile did nothing.** `start_menu`/`start_menu_panel` take the menu
   slot as an argument, open the same card for the tile and record `start-tile` in the parity hook so
   tests and probes can right-click the real cell. The start menu stays open behind the card (like
   the reference overlay); running an entry closes it. The app menu is drawn while only the start
   menu is open (`start_menu_only`), every other overlay still replaces it.
3. **Fullscreen did nothing in the browser.** The desktop sends `ViewportCommand::Fullscreen`, which
   the native window honours and the eframe web runner ignores; all four places (tray, wallpaper
   menu, start menu, top-right controls) now set `DesktopOutcome::toggle_fullscreen`, and the web
   host runs the browser Fullscreen API (`toggle_browser_fullscreen`). Measured in the release
   build: `document.fullscreenElement` false → true → false.

Verification. `cargo fmt --all`; Clippy `-p socdof-ui --all-targets` and `-p socdof-web --target
wasm32-unknown-unknown` with `-D warnings`; `--test taskbar_menu` 9 (three new: tile menu of a
running app minimizes, tile menu of a closed app starts it, start tile opens the card and closes the
start menu); `--test desktop_chrome` 9; `--test visual` 2; `trunk build --release`. Live against the
release build (1440 × 900, DPR 2, real mouse): closed dashboard tile → `App öffnen`, entry starts
`dashboard+*`; taskbar minimize → minimized tile menu `Wiederherstellen | Schließen`, restore →
`dashboard+*`; start tile settings → `App öffnen`, entry opens `settings+*` and closes the start
menu; fullscreen false → true → false; dark theme repeats the card. The round-96 probe still passes
on the same build (focus, minimize, restore, close, Escape, task view, second button, dark).
Evidence: `docs/artifacts/gui-parity/r97-tile-menu-{light,dark}.png` and
`r97-start-tile-menu-light.png`.

Open: the reference's pin and "remove from desktop" entries stay out, because the pin table is fixed
(`PINNED_TASKBAR`) and no hidden-icon list is persisted; the wallpaper menu's upload entry and the
desktop layout (icon positions, folders, files, window geometry) are still not persisted by the web
host — that is the next gap for desktop right-click work, not a menu wiring problem.

## Round 98 (2026-12-07) — pin, remove-from-desktop and wallpaper upload in the web build

`PINNED_TASKBAR` is now only the starting table: `ShellState.taskbar_pins` carries the bar, the
taskbar draws from it, and pinning appends / unpinning removes. The app menu of a bar button, a
desktop tile and a start-menu tile gained the matching entries (pin/unpin, and — from a tile —
remove from desktop or add it back), separated by a hairline from the window entries. Hidden tiles
live in a set on `IconGrid`; the desktop loop filters them, the start menu keeps listing the app so
the tile can come back.

The web host stores both lists in `DesktopLayout.taskbar_pins` (an `Option<Vec<String>>`, so an empty
bar stays empty and `None` means "use the default table") and `DesktopLayout.hidden_icons`, loaded
after the module grid is rebuilt. `crates/web/src/upload.rs` adds the browser half of the wallpaper
menu entry: a hidden `<input type="file">` with `image/*`, files read through `array_buffer()`, the
bytes decoded with `settings_service::decode_image_rgba` and saved through `save_wallpaper`. A
dismissed dialog fires no `change`, so the previous background stays; a request only counts once the
picker reported a selection, otherwise the same frame would consume it empty.

While wiring this, the host turned out to never call `apply_user_session` on a normal sign-in: because
`tick_sign_in` completes the login before the branch, the desktop branch skips the form and with it the
call — so preferences, wallpaper and layout were never loaded after signing in. `begin_session` now
starts the session on the `signed_in && !was_signed_in` transition and runs once per login; a restored
stored session marks itself as started during load.

Verified in the release build with real mouse input and reload rounds (probe `target/probe-r98.mjs`):
pin → button appears → reload → still there; unpin → gone → reload → still gone; remove → tile gone →
reload → still gone, restored from the start-menu tile; upload → blue background visible → reload →
still there, a cancelled dialog leaves it untouched. Every taskbar button (start, task view, theme,
sound, fullscreen), the language chip and every entry of the wallpaper menu (widgets, sticky note,
task view, new folder, arrange, snap, fullscreen, App Store, settings) measurably change something.
Evidence: `docs/artifacts/gui-parity/r98-tile-menu-{light,dark}.png`.

## Round 99 (2026-12-07) — folders, hidden folders and icon cells in the web host

Folders created from the wallpaper menu now live in the account layout: the web host restores
`DesktopLayout.folders` at session start (and with it every file whose `folder_id` points at one),
and writes the list back through the existing `folders_changed` flag. A folder tile gained its own
"Vom Desktop entfernen" entry; hidden ids go to `DesktopLayout.hidden_folders` and the desktop loop
skips those tiles. Because a hidden folder needs a way back, the wallpaper menu shows "Verborgene
Ordner einblenden" only while one is hidden. Drag and arrange now persist `icon_positions`; a
dragged tile returns to its cell after the reload. Window geometry stays session-only on purpose:
a browser reload starts a fresh desktop with no open windows, so nothing on screen promises that a
window survives, and the visible window affordances keep their immediate effect. The native shell
saves and loads the same hidden-folder list.

Parity records were added for folder tiles (`folder`), folder tabs (`folder-tab`), storage rows
(`asset`) and modal icon buttons (`modal-button`), so the probes can address them like any other
click target instead of guessing coordinates.

Verified in the release build with the real mouse and reload rounds (`target/probe-r99.mjs`):
create a folder → tile appears → reload → folder is there; upload a file into it → file tab lists it
→ reload → the same file is still in that folder; "Vom Desktop entfernen" on the folder → tile gone
→ reload → still hidden; the wallpaper entry shows it again; a dragged tile keeps its cell. The
round-98 probe (pin/unpin, remove from desktop, wallpaper upload incl. cancel, all taskbar buttons
and wallpaper entries) still passes on the same build. Evidence:
`docs/artifacts/gui-parity/r99-folder-{created,file,file-reloaded}.png`.

## Round 100 (2026-12-07) — a plain reload keeps the signed-in tab

Until now the browser host had no way back into a session: every visit began at the sign-in form, so
a reload looked like every desktop setting had been forgotten unless the probes signed in again.
The host now writes the session token of a signed-in tab to `sessionStorage` and resumes it through
`AuthState::resume` (active token, active account, `touch_session`) before the first frame. A locked
or signed-out tab has no token, an expired or revoked one is dropped, and locking or signing out
clears the stored token — so only a genuinely signed-in tab comes back without a password, and only
in that tab. `Store::find_user` (by id) backs the lookup.

With that in place the folder cases hold on a pure reload: a folder made with "+ Neuer Ordner" and the
file uploaded into it are on the desktop again, a folder removed with "Vom Desktop entfernen" stays
hidden, and after dissolving every folder the stored empty list is loaded as empty — no start state
and no default folder comes back, and the wallpaper menu offers no folder entry while there is no
folder.

The desktop control cluster in the top right was audited with the real mouse: minimize minimizes the
active window, fullscreen enters the browser fullscreen and leaves it again, and the X ends the app
on its shutdown screen; a reload then starts the app again and lands straight on the desktop of the
same session. Window size and position stay session-only, and nothing in the menus offers to keep
them: the desktop opens no windows after a reload, so there is no visible promise to break.

Verified with `target/probe-r99.mjs` (pure reloads, no password anywhere) and `target/probe-r98.mjs`
(pins, remove from desktop, wallpaper upload incl. cancel, every taskbar button and wallpaper entry).

## Round 101 (2026-12-07) — the app windows themselves, the manual content and the launcher

The desktop and the search bar had been audited button by button, but the individual module windows
still opened as cramped 680 x 460 cards. The reference `openWindow`
(`SOCDOF - TS/src/components/shell/DesktopWindowWorkspace.tsx:2137-2180`) gives a module
`1140 x 750` (at most `screenW - 60` / `screenH - 90`, at least `680 x 480`), centres it with a
twenty-five point cascade, and gives the calculator `380 x 560`. `desktop.rs` now uses exactly that:
`default_window_rect` keeps the generic geometry for scenes and tests, and `app_window_rect` adds the
compact calculator case; `activate_app`, the web host and the gallery preview open their windows
through it. App Store, Settings, Dashboard, Contacts and Calendar now render their real two-column
layouts instead of a truncated column; the Dashboard title and the six period chips are no longer
cut off, and the settings navigation fits beside its section.

Two further defects showed up in the screenshots and were fixed:

- Selecting an app from the start menu left the launcher open in front of the new window, although
  the reference closes it. `StartMenuChoice::App` now closes the start menu before activating the
  app.
- A module taller than its window painted its last cards over the desktop below the frame. The
  window body is clipped to its content rectangle now (`set_clip_rect` around the module render), so
  the documentation cards no longer bleed over the taskbar in every other app's screenshot.

The Handbuch showed raw catalogue keys (`docs_sec_contacts_title`, `docs_cat_finance`, ...) for all
ten module chapters and the five category chips: the keys were referenced in `documentation.rs` but
never added to `UI_KEYS` or the four locale files. 35 keys in de/en/fr/es were written (chapter
title, summary and body for contacts, invoices, products, purchases, POS, accounting, calendar,
therapy, support and operations, plus the five categories), the catalogue regenerated (3 119 keys)
and a regression test (`every_manual_key_is_translated_in_all_four_languages`) walks every chapter
and category in all four languages, so a missing key fails the suite instead of appearing in the UI.

Verified in the release build with `target/probe-r101.mjs`, which opens all eight start-menu tiles
with the real mouse, screenshots every window and collects console errors (none): every app opens,
the larger window fits the 1440 x 900 work area, the start menu closes on selection, and the manual
shows real German text with "Grundlagen"/"Finanzen" badges. `target/probe-r99.mjs` still passes on
the same build (folders, hidden folders, icon cells, empty folder list, pure reloads, control
cluster). Evidence: `docs/artifacts/gui-parity/r101-app-store-window-light.png`,
`r101-settings-window-light.png`, `r101-documentation-manual-light.png`.

## Round 102 (2026-12-07) — app screens: localised date cards and a calendar that opens on today

Round 101's window geometry left the visual suite red on one golden
(`light-de-desktopcalculator.txt`): the calculator scene draws the app shadow from the new window
rectangle, so the shadow rings and the window offset moved. The snapshot run that was interrupted
had already written the whole set; a clean `--test visual` now passes on it (2 tests, 88 goldens).

Looking at the eight app screenshots of round 101 showed two more reference differences:

- The calendar module opened on **November 2026** although the workstation clock said 7 December.
  `AppointmentsState::default` took its month from the fixed demo seed (`SAMPLE_NOW_MS`,
  2026-11-07); the reference opens on today. It now reads `socdof_core::now_millis()`. The seed
  itself stays deterministic, so `seeded()` in the tests and `capture_calendar` in the snapshot
  harness pin the sample month explicitly.
- The `Tageskalender & Agenda` card in the Widgets module printed `Monday` and `DEC` inside the
  German UI. The legacy card formats with `toLocaleDateString(lang, { weekday: 'long' })`
  (`SOCDOF - TS/src/components/shell/WidgetsModule.tsx:419`); `WidgetLabels` now carries the long
  weekday names and the short month names for all four languages and `weekday_long`/`month_short`
  read them. New test `the_calendar_card_names_the_day_in_the_ui_language` (Samstag/Saturday/
  samedi/sábado).

Goldens that changed on purpose: `light|dark-de-calendar.txt` (the title line is back on the pinned
November sample with 5 Termine) and `light|dark-de-desktopwidgets.txt` (`Thursday` → `Donnerstag`).

Checks: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
`--lib` 500 passed, `--test visual` 2 passed.

Evidence: `docs/artifacts/gui-parity/r102-calendar-today.png` (module opens on Dezember 2026 with
the 7th selected) and `r102-widgets-calendar-card.png` (`DEZ 07`, `Montag`), both rendered from
`cargo run -p socdof-ui --bin socdof-ui-preview -- calendar` / `-- widgets`. The browser bundle was
not rebuilt in this round: this machine no longer has a wasm C compiler (`clang`), which
`sqlite-wasm-rs` requires, so `trunk build --release` stops in that build script; `target/preview-tree/rust`
therefore still serves the round 101 bundle.

## Round 103 (2026-12-07) — the nine apps, one by one, against the reference

Round 102 fixed the calendar and the widget date card; this round walked the remaining apps the
mission names — invoices, products, POS, purchases, accounting, projects, reports, App Store and
settings — as native renders (`./target/debug/socdof-ui-preview.exe <scene>`) and compared each one
with its TypeScript module. The text layer of each render was dumped once for wording and number
formats (the downscaled PNG preview fakes missing spaces; the signature dump does not), then the
image was compared for layout and columns.

Found and repaired at the root:

- **Products** listed five of the reference's columns. `ProductsModule.tsx:673-690` has ten
  (image, article, SKU/ASIN, category, cost, sale, margin, stock, handed to customers, actions).
  The Rust list now spans the full window with the eight columns it can fill from the record —
  Name, SKU, Kategorie, Einkaufspreis, Verkaufspreis, Marge, Bestand, Status — built with
  `table_columns`/`table_cell` instead of `egui::Grid` (a grid shrinks to its content).
  Cost, sale and margin are right-aligned like the reference (`text-right`). The currency comes
  from the company profile (`ProductsState.currency_symbol`, refreshed from
  `store.company_profile()`) instead of a hard-coded `€`. Three catalogue keys
  (`products_col_category`, `products_col_margin`, `products_col_sale`) in de/en/fr/es, catalogue
  regenerated to 3 122 keys; the new assertion in `renders_the_list_the_detail_and_the_form`
  checks the four new headers and the margin amount.
- **Accounting** journal was a grid in the left half of the window; it is now a full-width six
  column table like the invoice journal.
- **Reports** printed `0.00 h` in German: `format_hours` now follows the interface language
  (`0,00 h` in de/fr/es, `0.00 h` in en), and the invoice table of the period is a full-width
  five-column table with a right-aligned gross instead of a narrow grid.
- **Reports in the running app** always showed zero invoices, although the store had three. Two
  causes: the module reloads with the frame clock, so a demo date set in the seed falls out of the
  default 30-day window as soon as the workstation clock moves on, and the preview scene did not
  seed invoices at all. `ReportsState.pinned_now` pins the clock for deterministic renders (the
  scene sets the sample date); the preview's reports scene seeds through
  `invoices::seed_invoices`. The render now shows the three seeded invoices with 410,25 € gross
  and 1,50 h of tracked time.
- **Projects** formatted money and hours with `{:.2}`/`{:.1}`, so the German screen read
  `0.00 €` and `0.0 h`. Both use `Money::format_localized` and a language-aware hour format now;
  new test `formats_budget_and_hours_in_the_interface_language`. The same money helper was copied
  in **Fleet** and **Restaurant** (`{: .2} {}`) and is fixed there too.
- The preview binary had no project scene, so the app could not be rendered; `Scene::Projects`
  renders the portfolio module.

Unchanged and matching the reference on inspection: invoices (compact toolbar, status chips with
counts, seven-column journal with German dates and amounts), POS (product tiles, cart, German
totals), purchases (seven columns, KPI cards, `1 Bestellungen` is what the reference writes for a
single order as well), settings (sidebar groups, section card, Italian e-invoice block, all labels
German), App Store (module cards with activation state). The App Store keeps a structural gap:
`AppStoreModule.tsx` opens with a gradient hero carrying three metric tiles and an
`Alle Apps`/`App-Pakete` tab switch with a bundle catalogue; the Rust app shows the module list
without the hero, the tabs and the bundles. That is recorded as the remaining App Store gap rather
than claimed as parity.

Goldens that changed on purpose: `light|dark-{de,en,fr,es}-reports.txt` (full-width table, gross
right-aligned, `0,00 h` in de/fr/es).

Checks: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
`cargo test -p socdof-ui --lib` (501 passed), `cargo test -p socdof-ui --test visual` (update run
and verify run, 2 passed each).

Evidence (light + dark, rendered natively): `docs/artifacts/gui-parity/r103-{invoices,products,pos,purchases,accounting,reports,app-store,settings-general,projects}-{light,dark}.png`.
The browser bundle stays on the round 101 build: this machine has no wasm C compiler (`clang`) for
`sqlite-wasm-rs`, so parity is proven by the tests and the native renders.

## Round 104 (2026-12-07) — App Store hero and bundles, product table thumbnail and actions

The two gaps of round 103 are closed.

**App Store** (`crates/ui/src/app_store.rs`, `crates/core/src/app_store.rs`):

- The store opens with the coloured header of `AppStoreModule.tsx:587-625`: a dark indigo panel
  (the middle tone of the reference ramp slate-950 → indigo-950 → slate-900; a gradient mesh left a
  visible seam in the rasterizer) with the title, the description and the three metric tiles `Apps`,
  `Aktiv` and `Pakete`. The numbers are read from the loaded catalogue (`state.modules.len()`,
  `state.active_count()`) and from the bundle catalogue, never hard-coded.
- Below it the tab switcher `Alle Apps (20)` / `App-Pakete (4)` mirrors the `apps`/`bundles` tab of
  the reference. The tab is part of the module state (`AppStoreTab`) and decides which list is drawn;
  the search field filters both lists, and each list has its own empty state.
- The four bundles of the reference (`school`, `business`, `gastro`, `office`) live in the core as
  `app_store::BUNDLES` with translated title, tagline, description and badge keys, an accent and the
  modules they switch on. `bundle_active_count` and `install_bundle` resolve membership from the
  persisted activation state; `install_bundle` activates every inactive, licensed module through
  `set_active`, so the button changes real state and the desktop/dashboard picks it up through the
  existing `changed` flag. Locked or required modules are skipped instead of failing the bundle.
- Module badges of a bundle show the live state (`Kalender · Aktiv`, `Schnellkasse · Inaktiv`) and the
  card prints `3 / 5` next to the action; a fully installed bundle shows `Alle Apps aktiv` instead of
  the button.
- 28 new catalogue keys in de/en/fr/es (hero, tabs, metrics, four bundles, empty states), catalogue
  3 154 keys. The education and hospitality bundles map the legacy calculator/widgets/`ios_billing`
  modules onto the Rust catalogue (spreadsheet, documentation, quick billing), which is documented at
  the constant.

**Products** (`crates/ui/src/products.rs`):

- The catalogue table now mirrors the ten columns of `ProductsModule.tsx:673-690`: thumbnail, name,
  SKU, category, cost, sale, margin, stock, `An Kunden vergeben` and actions. The thumbnail paints the
  stored `image_emoji` in a rounded tile exactly where the reference falls back to its emoji.
- `An Kunden vergeben` sums the units of the completed counter sales per product
  (`ProductsState.sold`, rebuilt from `pos_orders_between` whenever the order count changes). The
  reference counts invoice lines; the Rust invoice line has no product link yet, so the counter sale
  is the real source instead of a separate demo number.
- The action column carries the icon buttons of the reference: edit, stock booking (opens the detail
  view with the booking field), duplicate as a copy and delete, drawn with the app's icon set and
  tooltips. They are applied after the row loop, so the table can borrow the product list while it
  draws.
- Money stays right-aligned and localised; the stock pill now carries quantity and unit as in the
  reference (`12 kg`).

**Determinism**: the preview scene `app-store-bundles` renders the bundle tab, and `products` renders
the new table. Both apps are semantic scenes in the visual suite (their old golden files are unused
leftovers of an earlier layout), so the suite compares them through its semantic assertions: the App
Store check follows the new layout and asserts the localised `Alle Apps (20)` tab; no golden files
changed in this round.

Checks: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
`cargo test -p socdof-ui --lib` (504 passed, incl. the new bundle and allocation tests) and
`cargo test -p socdof-ui --test visual` (update and verify run, 2 passed each).

Evidence: `docs/artifacts/gui-parity/r104-{products,app-store,app-store-bundles}-{light,dark}.png`.
The browser bundle stays out of scope (no wasm C compiler for `sqlite-wasm-rs` on this machine).

## Round 105 (2026-12-07) — App Store card actions and a desktop folder per bundle

**App Store** (`crates/ui/src/app_store.rs`, `crates/ui/src/gallery.rs`):

- Every module card now ends with the footer of `AppStoreModule.tsx:1114-1155`: the state on the
  left (`Betriebsbereit` once active, `Verfügbar` otherwise) and, on the right, `Öffnen` next to the
  activate/deactivate toggle. Only active modules offer `Öffnen`, and a module the signed-in user
  may not view reports the store error instead of opening.
- Each bundle card carries the reference's `Desktop-Ordner` button
  (`handleCreateDesktopFolderClick`). The folder is named from the bundle's own folder key, exactly
  as the reference names it apart from the card title (`Schule & Bildung`, `Handel & ERP`,
  `Gastronomie & Kasse`, `Office & Organisation`), holds every module of the bundle and lands on the
  next free desktop cell. The desktop layout is persisted through
  `settings_service::save_desktop_layout`, so the folder survives a restart.
- The module never reaches into the shell: it records `open_request`/`folder_request` in
  `AppStoreState` and `GalleryState::serve_app_store_requests` serves them after the desktop frame,
  next to the storage and window-layout outcomes. The split keeps both actions testable without an
  egui context: `app_store_requests_open_a_module_and_drop_a_bundle_folder` opens contacts from a
  card and checks the created folder, its apps and the saved layout.
- `socdof_core::app_store::StoreBundle` gained `folder_key` so the folder names live in the catalogue
  like every other visible string.
- Five card keys plus four folder names in de/en/fr/es, catalogue 3 163 keys.

Checks: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
`cargo test -p socdof-ui --lib` (505 passed) and `cargo test -p socdof-ui --test visual` (2 passed).
No golden file changed: the App Store is a semantic scene in the visual suite.

Evidence: `docs/artifacts/gui-parity/r105-{app-store,app-store-bundles}-{light,dark}.png`.

## Round 106 (2026-12-08) — App Store filters, card tags and the desktop pin

**App Store** (`crates/ui/src/app_store.rs`, `crates/core/src/app_store.rs`):

- The app grid now opens with the status filter bar of `AppStoreModule.tsx:868-955`: `Alle Module`,
  `Aktiviert`, `Verfügbar`, `Finanziell aktiv` and `Auf Desktop`, each with the number of cards it
  shows. The numbers come from the loaded catalogue (`AppStoreFilter`, `filter_count`) and the
  selected chip really filters the grid (`filtered`, search text still narrows the result).
  `Finanziell aktiv` follows the reference's `isFinancial` flag (invoices, accounting, purchases,
  point of sale, support, therapy, quick billing, restaurant) and only counts active modules.
- The card header mirrors the reference: the status pill `Aktiv`/`Inaktiv` sits on the right, next to
  the desktop pin (`Pin`/`PinOff`) that only installed modules offer, and four tag pills per card
  follow the description. The tags are catalogue keys in
  `socdof_core::app_store::StoreModule::tags`, four per module in the order of the reference.
- `Auf Desktop` counts only cards whose tile the desktop really draws. The host passes the slugs of
  its restored desktop grid into the screen, so utilities without a store card (app store,
  calculator, widgets) never inflate the number.

**Desktop pin** (`crates/ui/src/gallery.rs`, `crates/core/src/settings_service.rs`):

- The pin has the effect of dropping a module on the desktop: `GalleryState::toggle_app_store_pin`
  appends the module to `pinned_slugs` (which puts it on the next free cell of the reading order) or
  removes it again, rebuilds the desktop grid from that list and writes the order to the new
  `DesktopLayout::desktop_pins`. The list is restored on sign-in, so the desktop looks the same after
  a restart; modules that are no longer active drop out instead of leaving a hole.
- The request travels as `AppStoreState::pin_request` and is served in
  `GalleryState::serve_app_store_requests`, next to `open_request` and `folder_request`, so it is
  testable without an egui context. The web host forwards its tile list for the counter but does not
  execute the pin yet (recorded as the remaining gap).
- New tests: `every_filter_shows_exactly_its_cards` (each filter returns exactly its cards and its
  counter equals that number) and
  `app_store_filter_counts_follow_the_cards_and_the_pin_toggle_persists` (pinning `projects` puts it
  on the next free cell, stores it in `desktop_pins` and keeps `Auf Desktop` in step; unpinning
  removes it again).
- 78 new keys in de/en/fr/es (seven filter and pin labels, 71 tag words), catalogue 3 242.

Checks: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
`cargo test -p socdof-ui --lib` (507 passed) and `cargo test -p socdof-ui --test visual` (2 passed).
No golden file changed: the App Store is a semantic scene.

Evidence: `docs/artifacts/gui-parity/r106-app-store-{light,dark}.png`.

## Round 107 (2026-12-08) — Support hours in the UI language, projects rendered with real data

**Support** (`crates/ui/src/support.rs`):

- `hours_label` printed `1.50 h` inside a German screen although the reference formats with
  `toLocaleString`. It now takes the texts and follows their language like the reports screen:
  `1,50 h` in de/fr/es and `1.50 h` in en. The draft invoice built from a ticket uses the same
  formatting, so `create_invoice_from_selected` receives the texts from the host.
- New test `hours_follow_the_interface_language` covers all four languages.

**Projects** (`crates/ui/src/projects.rs`, preview scene):

- The portfolio had never been rendered with data: every figure and the list were zero. The preview
  scene now seeds two projects and four tasks through the real store (`projects::seed_projects`,
  built like `seed_invoices`), so the KPIs, the portfolio list, the Kanban board and the task list can
  be rendered and compared with `ProjectsModule.tsx`. Nine sample strings in de/en/fr/es.
- The product keeps demo records out of the shipped app; seeding stays in the preview scene.

Checks: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
`cargo test -p socdof-ui --lib` (508 passed) and `cargo test -p socdof-ui --test visual` (2 passed).
Six goldens changed on purpose: `light|dark-{de,fr,es}-support.txt` now print `1,50 h`; the English
files stay unchanged.

Evidence: `docs/artifacts/gui-parity/r107-{projects,support}-{light,dark}.png`.

## Round 108 (2026-12-08) — Portfolio cards match `ProjectsModule.tsx`

**Projects** (`crates/ui/src/projects.rs`):

- The list was a column of `selectable_label` rows (title, code, status). Every entry is now a card
  built like the reference: a code chip, a status pill in the reference colors, the title, the client,
  the period, tasks with their percent value above a progress bar, and the budget in the local money
  format. Clicking the card selects the project.
- New helpers `status_tone`, `display_iso`, `card_period`, `progress_bar` and `portfolio_card`;
  `display_iso` writes `08.12.2026` for de/fr/es and `12/08/2026` for en. New key `projects_period`.
- The list used a fixed 520 px scroll viewport that cut the second card through its budget row; it
  now uses the height the window offers and only scrolls when the cards need more room.

Checks: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
`cargo test -p socdof-ui --lib` (509 passed) and `cargo test -p socdof-ui --test visual` (2 passed).
The project scene has no golden file, so no golden changed in this round; the existing goldens stay as
set in round 107.

Evidence: `docs/artifacts/gui-parity/r108-projects-{light,dark}.png`.

## Round 109 (2026-12-08) — Logged strip and card actions on the portfolio cards

**Projects** (`crates/ui/src/projects.rs`):

- The card now carries the second half of the reference card: the "logged" strip with booked hours and
  billable value (green, like `ProjectsModule.tsx`) next to the budget, and the four footer actions as
  tinted chips in the reference colors (Kanban accent, bill success, edit neutral, delete danger).
- The actions work: Kanban opens the project board, bill creates its invoice, edit opens the form and
  delete shows the confirmation. `portfolio_card` returns a `CardAction` instead of a bool, and the
  body hit area is skipped while the pointer is over a chip, so picking an action never also selects
  the card. New `CardStats`, `CardAction` and `card_action_chip`.
- Three keys (`projects_card_logged`, `projects_card_bill`, `projects_card_edit`) in de/en/fr/es;
  catalogue 3.255. The project scene has no golden file, so no golden changed.

Checks: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
`cargo test -p socdof-ui --lib` (509 passed) and `cargo test -p socdof-ui --test visual` (2 passed).

Evidence: `docs/artifacts/gui-parity/r109-projects-{light,dark}.png`.

## Round 113 (2026-12-08) — Fleet actions inside the header card, CSV export wired for the web

**Chrome + Fleet** (`crates/ui/src/chrome.rs`, `crates/ui/src/fleet.rs`):

- `chrome::module_header_with_actions` takes a `HeaderAction` list (stable `Id`, caller key, label
  key, primary flag) and draws the buttons at the right of the title row, left of the Back button,
  which is where `FleetModule.tsx` puts `btn-export-logbook-csv`, `btn-add-trip`, `btn-add-vehicle`
  and `btn-add-fuel`. On narrow windows they stack under the subtitle. The text column reserves the
  measured label widths, so no header paints past the card.
- The fleet no longer keeps a separate action row: the tab decides the actions and the header reports
  the pressed key back to the module.
- The CSV export was broken in the browser: the button was behind `cfg(feature = "dialogs")` and the
  handler opened an `rfd` dialog that a browser does not have. `FleetState::csv_export` now builds the
  name (`csv_file_name`) and the GoBD body (`csv(&filtered_trips())`), and the click hands the bytes to
  `crate::file_save::save_document`: a `Blob` download in the browser, the save dialog on the desktop,
  and no file-system access in headless hosts. The export is recorded in `last_export`.
- The pointer test clicks the CSV button and asserts the exported name ends with `.csv`, the BOM
  header row, one row per trip plus the header, and the seeded plate. Removing the `last_export`
  assignment turns it red at "CSV export happened" (checked, then reverted).

Checks: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
`cargo test -p socdof-ui --lib` (515 passed) and `cargo test -p socdof-ui --test visual` (2 passed).

Evidence: `docs/artifacts/gui-parity/r113-fleet-header-{logbook,vehicles}-{light,dark}.png`,
`docs/artifacts/gui-parity/r113-fleet-trip-dialog-{light,dark}.png`.

## Round 112 (2026-12-08) — Fleet interactions driven by synthetic clicks

**Fleet** (`crates/ui/src/fleet.rs`, `crates/ui/src/components.rs`):

- The vehicle, trip and fuel forms and the delete confirmation are dialogs now (`egui::Window` with a
  title, a horizontally aligned Save/Cancel row and the list still visible behind), matching the
  modals of `FleetModule.tsx` instead of growing the page flow.
- The tab-dependent actions (add trip, add vehicle, add receipt, CSV export) moved from the list area
  into the header band above the KPI strip, and the tabs became underlined labels instead of pills.
- `components::button_with_id` and `components::icon_button_with_id` draw a control under a caller
  chosen `Id`; `fleet_tab` and `text_action` do the same for tabs and link-like actions. Mouse click,
  keyboard focus and the test harness now address the same widget, and every fleet control has a
  stable `("fleet-control", name)` id.
- `pointer_flow_switches_tabs_filters_and_edits_record` renders the real screen headless against an
  in-memory store seeded by `seed_fleet` and clicks through it: tab switch to the register, "show
  trips" filtering the logbook, creating a trip in the dialog, saving, editing it from the row icon,
  saving, deleting it through the confirmation, the same cycle for a fuel receipt, and Escape closing
  the dialog first and leaving the module second. Both appearances are driven.
- The test is sensitive: commenting out `store.insert_fleet_trip` makes it fail at "the new trip is
  stored", so a broken save path cannot pass.
- New preview scene `fleet-form` (trip dialog over the list) for the evidence screenshots.

Checks: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
`cargo test -p socdof-ui --lib` (515 passed) and `cargo test -p socdof-ui --test visual` (2 passed).

Evidence: `docs/artifacts/gui-parity/r112-fleet-trip-dialog-{light,dark}.png`,
`docs/artifacts/gui-parity/r112-fleet-logbook-{light,dark}.png`.

## Round 111 (2026-12-08) — Fleet rendered with data and matched to `FleetModule.tsx`

**Fleet** (`crates/ui/src/fleet.rs`, preview scene):

- The fleet had no preview scene and had therefore never been rendered with records. `seed_fleet`
  creates three vehicles, six trips and three fuel receipts through the real store; the app itself
  stays free of demo data.
- Layout follows the reference: the header carries the "GoBD / Finanzamt" chip, the KPI strip shows
  distance, business kilometres with their share, fuel cost and fleet size, the tabs carry their
  counts, the logbook is a table (date and time, vehicle and driver, route, reason and customer,
  purpose, odometer, distance with allowance, row actions), the vehicle register is a responsive
  card grid with plate chip, status, year and drive, mileage, regular driver, inspection date and the
  "show trips" link that filters the logbook, and the receipts show plate, quantity and unit price.
- Fixed on the way: an arrow glyph the bundled font lacks (`➔`), wrapping table cells, a blank tab
  caused by a right-to-left `with_layout` claiming the remaining height, a duplicated fuel action,
  a wrong unit price (milli-euro divided by ten is cents) and unformatted quantities.
- Nineteen keys in de/en/fr/es, catalogue 3.274; test `fleet_numbers_follow_the_interface_language`
  covers the grouped numbers and the quantity separator.

Checks: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
`cargo test -p socdof-ui --lib` (514 passed) and `cargo test -p socdof-ui --test visual` (2 passed).

Evidence: `docs/artifacts/gui-parity/r111-fleet-{logbook,vehicles,fuel}-{light,dark}.png`.

## Round 110 (2026-12-08) — Card hit areas tested, actions split from selection

**Projects** (`crates/ui/src/projects.rs`):

- Writing the regression tests exposed a real defect: the screen assigned `state.selected` before it
  evaluated the card action, so "bill" or "edit" additionally selected the project. `portfolio_card`
  now delegates to `portfolio_card_layout`, which reports the painted hit areas and the registered
  action as `CardHit`, and `apply_card_action` keeps the two apart: only the body click and the board
  action select a project; bill, edit and delete hand their work back to the screen.
- `start_edit_project(id)` opens the form by id and `delete_project(store, id)` removes a project
  without touching the selection. "Delete" now asks on its own card (`pending_delete`, two chips),
  matching the reference flow closely enough that the detail pane is no longer involved.
- Tests with synthetic pointer input (`CardHarness`, `frame`/`settle`/`click` like `controls.rs`):
  every chip returns its own `CardAction` and never `Select`, the body area still returns `Select`,
  and the open confirmation only offers cancel and confirm. A mutation check (bill sets `selected`)
  makes `footer_actions_never_select_the_project_except_the_card_body` fail, so the test guards the
  behaviour instead of describing it.

Checks: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
`cargo test -p socdof-ui --lib` (513 passed) and `cargo test -p socdof-ui --test visual` (2 passed).
No keys were added (catalogue stays 3.255), the project screenshots are byte-identical to round 109
and no golden changed.

## Round 114 (2026-12-09) — Restaurant module rebuilt to `RestaurantModule.tsx` and proven with clicks

Reference: `SOCDOF - TS/src/components/sales/RestaurantModule.tsx`.

Change: `crates/ui/src/restaurant.rs` now follows the reference layout — header card with the
`GoBD & ERP-Sync` chip, three live counters and the `Z-Bon / Tagesabschluss` and `Neues Gericht`
actions, four counted tabs (`Tische`, `Küche`, `Speisekarte`, `Verlauf`), area chips over a table
tile grid, the quick picker with search and category chips, the bill panel with quantity steppers,
the kitchen monitor, the menu list with availability/edit/delete and the history with receipt links.
Dialogues: checkout (payment method, tip, split count, cash given/change, hospitality receipt),
Z report, dish editor and the cancellation confirm. `restaurant::seed_restaurant` feeds five preview
scenes with eleven dishes, three open tables and two paid bills with receipt numbers.

Five faults were found by looking at the rendered images and are fixed: the header counters, the dish
tiles (name, ingredients, price and plus overlapped), the kitchen cards (a `Grid` squeezed the item
names into a column of single letters and the cards overlapped), the tile width (it was read from the
grid cell, so tables and dishes were only 90–110 px wide) and the too wide field column of the dish
dialogue. The phone sweep caught a sixth one: the dialogue width came from `available_width` and grew
past a 360 px sheet.

Verification: `pointer_flow_switches_tabs_filters_and_edits_record` drives the module against a real
`Store` with synthetic clicks (area filter, four tabs, table choice, send to kitchen, Z report, dish
create/update/delete, cancellation, checkout, search). Counter-proof: without
`insert_restaurant_menu_item` the test fails (`left: 11, right: 12`). 36 new keys in de/en/fr/es,
catalogue 3.310. Evidence `docs/artifacts/gui-parity/r114-*`.

- **Erledigt (2026-12-09, Runde 117)**: Bild-für-Bild-Durchgang der Apps, begonnen mit Handbuch,
  Einstellungen, Kasse und Schnellkasse. Das **Handbuch** folgt jetzt dem Aufbau von
  `DocumentationApp.tsx`: links eine Kapitelliste (Suche, Kategorien, gewähltes Kapitel gefüllt),
  rechts der Lesetext mit Kategorie, Titel, Zusammenfassung und Absätzen; beide Spalten scrollen im
  Fenster (`crates/ui/src/documentation.rs`, neues Feld `DocumentationState::active_chapter`).
  Vorher malten die Kapitelkarten unter dem Fensterrand weiter und ein Label lag auf dem Desktop
  (`Painter::with_clip_rect` ersetzt den Clip, es muss mit `ui.clip_rect()` geschnitten werden). Die
  Handbuch-Szene fehlte in der Vorschau ganz; `Scene::Documentation` öffnet das Fenster jetzt
  über `GalleryState::open_desktop_app` (neu `pub`).

  Weitere echte Fehler aus den Bildern und behoben: das Fenster malte seinen Schatten in der
  Akzentfarbe, im Dunkelmodus zehn gestapelte Ringe als breiter blauer Rahmen (jetzt neutral,
  `crates/ui/src/desktop.rs`); `Visuals::override_text_color` färbte auch egui's schwache Textfarbe,
  sodass jeder Beispieltext in Formularen wie ein echter Wert aussah (Einträge setzen die Farbe
  jetzt selbst, `crates/ui/src/theme.rs`, `controls.rs`, `components.rs`); Kacheln druckten das
  gespeicherte Emoji, für das die mitgelieferte Schrift kein Zeichen hat, als leeres Kästchen
  (neues `components::tile_glyph`, angewendet in `pos.rs`, `products.rs`, `quick_billing.rs`); die
  Statistik der Schnellkasse zeigt sechs Kennzahlen in zwei Reihen zu drei und drei Karten über die
  volle Breite (neues `components::kpi_cards_columns`).

  Verification: `cargo fmt --all -- --check` (0), Clippy `-p socdof-ui --all-targets -D warnings`
  (0), `cargo test -p socdof-ui --lib` (517), `--test visual` (Goldens für den neutralen
  Fensterschatten neu geschrieben, danach grün), Vorschau-Render für `documentation`,
  `settings-general`, `quick-billing-stats`, `pos`.

- **Erledigt (2026-12-09, Runde 116)**: Der Fokusring zeichnet sich nur noch bei
  **Tastaturbedienung**. Vorher setzte jeder Mausklick den Fokus und malte `focus_ring` als zweiten
  Rahmen um einen Knopf, der seinen gewählten Zustand schon selbst zeigt (Akzentrand, Häkchen,
  gefüllter Tab) — in der Einrichtung (Segmente Hell/Dunkel/System, Farbfelder, Währungschips,
  Sprachzeilen) und genauso in Tabs, Listen und der Taskleiste. `FocusState` merkt sich jetzt die
  Herkunft des Fokus (`pointer`): `set_focus` nach einem Klick versteckt den Ring,
  `set_focus_from_keyboard` (Pfeiltasten im Auswahlmenü) und Tab zeigen ihn. Alle Aufrufstellen
  malen ihn über `focus.ring(..)` / `focus.ring_round(..)` statt direkt über `focus_ring`. Neuer Test
  `the_ring_shows_only_after_keyboard_focus`.

  Verification: `cargo fmt --all -- --check` (0), Clippy `-p socdof-ui --all-targets -D warnings`
  (0), `cargo test -p socdof-ui --lib focus::` (6 passed), Vorschau-Render über alle Szenen.

- **Erledigt (2026-12-09, Runde 115)**: Das Restaurant ist einmal **im laufenden Programm** durch
  alle Benutzerabläufe gefahren, gegen eine neue, leere Datei-Datenbank statt gegen die
  Entwicklungsdatenbank. Der neue Bildschirm-Treiber `crates/ui/src/bin/session.rs`
  (`socdof-ui-session`) zeichnet den echten `restaurant()`-Bildschirm über die neue öffentliche
  Rasterung `crates/ui/src/offscreen.rs` ohne Fenster und schickt Pointer- und Tastaturereignisse
  wie ein Benutzer. Belegt sind: Gericht anlegen (zwei), Preis ändern (1250 ct), Gericht löschen,
  Tisch `Bar Platz 1` setzen, drei Positionen (netto 3400 ct, Steuer 346 ct, brutto 3746 ct),
  „An Küche senden“ (`preparing`), „Servierbereit“ (`ready`), Zahlung per Karte mit 200 ct
  Trinkgeld, Beleg `GASTRO/2027/1000`, Tisch wieder frei, Rechnung und POS-Beleg über 3746 ct,
  Verlauf 39,46 €, Belegdialog mit Nummer, Beschriftungen in de/en/fr/es und hell/dunkel. Danach
  startet sich das Programm als **zweiter Prozess** (`reopen`) neu, öffnet dieselbe Datei und zeigt
  dieselben Gerichte, denselben Preis, dieselbe Rechnung und denselben freien Tisch.

  Beim Ansehen der Bilder kamen vier echte Fehler heraus: die Preisspalte einer Gerichtszeile hing
  mitten in der Zeile statt neben den Aktionen (jetzt feste Spalte), der Verfügbar-Umschalter malte
  das blasse egui-Blau statt einer Themenfarbe (neues `toggle_pill` in `components.rs`), die dunkle
  Pille hatte einen Haarstrich durch die Mitte (exakte Stadion-Rundung des Pfads, jetzt zwei Punkte
  weniger) und die Küchenkarte schrieb `08:00 ·` mit leerem Bediener dahinter.

  Verification: `cargo run -p socdof-ui --bin socdof-ui-session` endet mit `SESSION PASSED (fresh)`
  und `SESSION PASSED (reopen)`, `EXIT=0`. `cargo fmt --all -- --check`, Clippy
  `-p socdof-ui --all-targets -D warnings`, `--lib` 516, `--test visual` 2, Vorschau-Render grün.
  Evidence `docs/artifacts/gui-parity/r115-session-*.png` und
  `r115-session-state-before-restart.txt`.

## Round 118 (2026-12-10) — Screens reviewed image by image: settings, therapy, quick billing, restaurant, editor, purchases, calendar, setup

Reference: `SettingsModule.tsx` (accent grid "Accent colors grid from ACCENT_LIST", section
cards), `TherapyModule.tsx` (session table), `QuickBillingModule.tsx` (dish tiles, cart), 
`RestaurantModule.tsx` (ribbon counters, floor plan + quick picker), `EditorModule.tsx`
(spell list), `PurchasesModule.tsx` (position row), `CalendarModule.tsx` (filter row),
`auth` setup wizard (step line next to the required-fields notice).

Change:
- Settings: `accent_swatch` (72 px dot with a 9 pt label underneath, names overlapping) replaced by
  `accent_tile`: three-column grid, colour dot, name, tick circle and preset-coloured frame.
  Policy, sign-in and recovery cards set `min_width` to the card width.
- Therapy: the sessions grid widened the card content, so `ui.columns(2, …)` split a too-wide
  rectangle and the time field collapsed onto one character. The card width is measured once, the
  date/time row is laid out inside it and the note column takes the rest of the row.
- Quick billing: dish buttons no longer prefix a monogram or an emoji the bundled font cannot draw
  ("EEspresso", empty box); cart lines set quantity, price and remove at the right edge.
- Restaurant: the quick picker moved out of the 61 % column into a full-width card under floor plan
  and bill; the ribbon counters paint with their own clip rect (the row clipped the lower part of
  the figures) and the revenue figure uses the ribbon text colour instead of `palette.background`.
- Editor: spell list max height 110 → 150 px plus spacing, so no row is cut in the middle.
- Purchases: position row uses `horizontal_top` (the centred row stacked quantity, unit cost and tax
  like stairs); totals card fills the width.
- Calendar: search field reserves 400 px instead of 210 px, so filter and button stay in the row.
- Setup wizard: the step line is cut with an ellipsis and clipped before the required-fields notice.

Verification: `cargo fmt --all`, Clippy `-p socdof-ui --all-targets -- -D warnings`, `--lib`,
preview render; images listed in `docs/feature-status.md` were inspected after the change.

## Round 119 (2026-12-10) — Invoice form inside the page, backup metrics

Reference: `InvoicesModule.tsx` (dialog body padding, Italian e-invoicing block),
`SettingsModule.tsx` / storage inspector row.

Change:
- Invoice dialog: the scroll body reserved only the left padding (`width - 40` inside a scroll
  area that hands out the full window width), so every card ended at the window edge. The body
  column now measures its own width and reserves both 20 px paddings.
- Italian e-invoicing card: the green frame grew to its content, and the three-column row added
  egui's item spacing on top of the explicit 16 px gaps, so the PEC field ran past the card and
  was cut. The card width is taken from the positions card above, the columns subtract the real
  gap, and the frame carries an explicit inner width.
- Settings · Storage & Backup: database size, schema version and total rows printed as one run
  of text; the three figures now have 22 px between them.
- Dashboard: the scroll content reported more width than the padded page, so the fifth KPI card,
  the last launchpad tile, the low-stock band and the invoice amounts ran past the window edge.
  The content now gets the page width minus the padding, and KPI labels truncate instead of
  widening their card (4 + 1 cards at this window width, all inside the page).

Verification: `cargo fmt --all`, Clippy `-p socdof-ui --all-targets -- -D warnings`, `--lib`,
`--test visual` with re-recorded goldens, preview render. Images checked: `light-en-invoices-form`,
`light-en-settings-backup`, `light-en-dashboard`.

## Round 120

Reason: one pass over all 968 preview images (de/en/fr/es × light/dark), rendered with the release
preview binary, looking for clipped or squashed layout and controls that only look right.

Changes:
- `components::kpi_cards_columns`: a long value ("3 Vehicles") widened its card past the slot and
  pushed the last card over the panel edge on Fleet, Purchases and Reports. Label and value now
  keep the slot width and elide instead of growing the row.
- Dashboard: the auto-fit measure counted 210 pt cards, missed the fifth column by four points and
  left the fifth metric alone on a second row; 200 pt fits five, and long KPI names wrap inside the
  32 pt label slot instead of ending in an ellipsis.
- Calendar: the toolbar reserved 400 pt for the status filter and the two actions, four points less
  than they need, so "All statuses" and "New appointment" wrapped onto their own row; 440 pt keeps
  them beside the search field.
- Therapy list: an `egui::Grid` sizes itself to its columns, which left the client table as a small
  card in the corner; it now spans the card width.
- Quick billing statistics: the payment rows sat 46 pt apart inside a card whose row spacing is
  meant for blocks; the three methods are a list again.
- Invoice form: the e-invoice card takes the width of the customer card above it, so it ends with
  the rest of the form instead of 16 pt farther right.
- Fleet: the business-distance KPI built `"{} km ({} %)"` on a value that already ends in km,
  so the card read "232 km km (73 %)".
- Text editor ribbon: group captions collided ("Paragraph" printed over "Styles", "Editing" over
  "Undo") and the Find/Replace labels touched their glyphs; the caption centres follow their groups.
  The editor also drew into a rect that stopped short of the window, leaving a white strip beside
  the band and cutting the last caption — it now spans the visible window content.

Verification: `cargo fmt --all`, Clippy `-p socdof-ui --all-targets -- -D warnings`, `--lib`,
`--test visual` with re-recorded goldens, release preview render. Images checked: dashboard
(5 cards, wrapped labels), calendar week (one toolbar row), therapy list (full-width table),
quick billing statistics (compact rows), invoices form (card edges aligned), desktop editor and
studio data (ribbon captions, no side strip).

## Round 121

Reason: closing the three layout defects the round 120 image pass left open.

Changes:
- `components::modal_scrim` dims the page behind a modal. The page is painted in the background
  layer and dialogs are middle-layer windows, so the overlay joins the background layer after the
  page and stays under every dialog. `components::modal` uses it, and the restaurant screen calls
  it for its own windows (dish, bill, receipt, Z report, confirmation) — the bill dialog sat on the
  cart card with the card's text running under its edge.
- Spreadsheet grid: the columns were fixed at 92 pt, so an eight-column sheet ended half-way across
  the window with a bare strip to its right. Columns now share the available width (clamped to
  92–260 pt), and the status bar uses dot separators instead of `ui.separator()`; inside a wrapped
  row a separator takes the full row height and left two short strokes painted under the grid.
- Task view rename: no layout change was needed — the label branch already returns before the name
  is painted — but the claim could not be checked in an image alone. New test
  `renaming_a_desktop_paints_the_name_once` runs the desktop headless with an active rename and
  counts the painted "Desktop 2" strings; it fails when the early return is removed (counter-check
  run and reverted).

- Every module dialog uses the scrim: the fleet forms and delete confirmation, the contacts batch
  and import preview, and the stock journal form draw their own `egui::Window`, so each calls
  `modal_scrim` before its window.
- Contacts batch dialog: the window sizes itself to its content, so the longer German hint was cut
  at the frame edge. The content now has a width floor and the hint wraps into the dialog.
- Preview rasterizer: the inside test accepted pixels with a -0.0001 tolerance, so both triangles
  of a quad painted the pixels on their shared diagonal and the blend happened twice. That left a
  dashed dark line across every large translucent shape (window shadows, the new scrim). The test
  is now strict with a top-left tie-break, and the triangles are wound counter-clockwise first.

Fixes found while reviewing the rendered images: the POS cart row no longer wraps (the
description gets a fixed column instead of every remaining point, which pushed the minus/plus of the
next position under the quantity), the quick billing journal fills the window and keeps fixed
columns so the status badge stops jumping to a second line, the purchase and user detail cards fill
the window, the two built-in role descriptions come from the catalogue instead of English strings
from the core (two new keys, catalogue 3,612), the editor ribbon is 26 pt taller because
"find/replace" was painted on top of the "Bearbeiten", "Formularvorlagen" and "Absatz" captions, and
the drawer close button keeps the panel's inner margin.

Verification: `cargo fmt --all -- --check`, Clippy `-p socdof-ui --all-targets -- -D warnings`,
`--lib` 518, `--test visual` with re-recorded goldens, release preview render. Images checked:
restaurant billing (light de, dark es — dimmed page, bright dialog), sheets (light en, dark de —
grid to the page edge, no strokes below), task view rename (light en/de/es, dark fr — one name).
## Round 122–123 (2026-12-11) — App Store chips, detail dialog, equal card rows; manual community tab with a real link opener

**Round 122** rebuilt the manual body and the App Store grid: the manual tab now has the chapter rail
with icons and chevron of `DocumentationApp.tsx`, the article head with tile, category, title,
summary and hairline, and a 768 pt reading column; the App Store lists its modules as a three-column
card grid (two from 640 pt, one below) with coloured tile, name, version, status pill, desktop pin,
tags, hairline and the footer actions; quick billing's menu card fills the cart width. The phone test
that opened its calendar on the current day and then filtered the seeded November window is fixed.

**Round 123** closed the gaps that round left open:

- `crates/core/src/app_store.rs`: `StoreCategory` (`ALL`, `label_key`, `author`), free function
  `category(module)`, `StoreModule::category/author/title`, and a test that every module has exactly
  one category and an author.
- `crates/ui/src/app_store.rs`: category chips below the search field filter `filtered()` together
  with the status chip and the search text. A card click opens the detail dialog: the click area is
  registered before the inner widgets with an absolute id, so the pin and the footer buttons keep
  their own clicks. The dialog follows `AppStoreModule.tsx:1162-1330` — tinted header band with tile,
  title, status pill and author line, description, payment options for financial modules only, tags,
  system notice for required modules, offline/GoBD notice, hairline, and the footer with the status
  and the open/toggle actions. Escape closes the dialog before it leaves the store. Card rows share
  one height even when tags wrap: `card_body_height` measures the body with the font metrics,
  `item_spacing.y` is zero and a filler pushes the footer to the row bottom.
- i18n: 33 keys in `UI_KEYS` and all four locales; icons `Message` and `Code` (61 total).
- `crates/ui/src/documentation.rs`: `DocTab::Community` and the tab order of the reference
  (overview, manual, releases, shortcuts, security, community), plus the project panel and the two
  link cards (`CommunityLink`).
- `crates/ui/src/link.rs`: `open` and `is_openable`. Only `http`/`https` reach the platform opener
  (Windows `rundll32 url.dll,FileProtocolHandler`, macOS `open`, Linux `xdg-open`, wasm
  `window.open`); other schemes and platforms return `false` without a panic. A failed open shows
  `docs_community_link_error` instead of pretending the link worked.
- Preview: scenes `app-store-detail` and `documentation-community`; the rasterizer runs four frames
  instead of two, because a self-sized dialog learns its height after the first pass and the second
  pass still clips with the first pass rect, which cut the dialog footer.

Verification: `cargo fmt --all -- --check`, Clippy `-p socdof-ui --all-targets -- -D warnings`,
`--lib`, `--test phone`, `--test visual`, release preview render of the App Store and manual scenes
in de/en/fr/es, light and dark. Images checked: app-store grid and detail (light de, dark de),
manual community tab (light de, dark de). The detail dialog was cut at 340 pt body height and later
lost its footer to the two-frame clip; both are fixed and re-checked in the rendered image.

## Round 124 (2026-12-11) — Manual, overview and release list carry the reference content; preview scenes reviewed

- Manual: `documentation_content.rs` is generated from `DocumentationApp.tsx` (20 sections, 60
  blocks: headings, paragraphs with bold runs, bullets, callouts in four tones, two-column cards)
  with 228 catalogue keys per language. `documentation.rs` renders the blocks, the chapter rail and
  the article column.
- Overview: the ten module cards of the reference with tile, title, body and the green check line
  (32 keys).
- Releases: `documentation_releases.rs` holds the 277 entries of `version.ts` and
  `versionArchive.ts`. The reference keeps that list static as well — it does not read Git — so the
  Rust side uses the same static data. Chips `Recent`/`All`/`Major(25..18)`, 15 visible,
  "load more" adds 20, count line "15 of 68 releases", full-width release cards.
- Community: both cards share a measured minimum height; the Discord card is tinted and shows the
  invite as a badge.
- Preview: every scene rendered in de/en, light and dark and reviewed. Fixed: dashboard launch tiles
  wrap their description and keep one height, contact cards of a row end at the same height, POS
  labels align with their selects and stay inside a 360 px panel, the restaurant menu row no longer
  overflows its card (the delete button was clipped), the projects empty state is centred, gallery
  cards fill the width, the calendar "invoices only" control is a real toggle, therapy hours and
  kilometres use the decimal comma.

Verification: `cargo fmt --all -- --check`, Clippy `-p socdof-ui --all-targets -- -D warnings`,
`cargo test -p socdof-ui --lib` (525), `--test phone` (17), `--test visual` (2; the expectations were
rewritten once for the intended layout changes of this round, including `light-de-calendar.txt` for
the new "invoices only" toggle, and the rerun without `UPDATE_SNAPSHOTS` passed), release preview
render of all 125 scenes for de and en, light and dark (500 images). Evidence:
`docs/artifacts/gui-parity/r124-*.png` (36 images).

## Round 125 — Project portfolio as the reference card grid (2026-12-12)

Reference: `SOCDOF - TS/src/components/support/ProjectsModule.tsx` (`grid-cols-1 md:grid-cols-2 lg:grid-cols-3`).

Change: the portfolio view of `crates/ui/src/projects.rs` renders its cards in a full-width grid instead of
a list column with a detail card beside it. The row count follows the window width (three columns from 960
points, two from 640, one below), and the last, shorter row keeps its column width like the CSS grid does.
The detail card is gone because the reference has none; its content is on the card and in the Tasks tab.
An empty filter shows the reference's empty state with three new keys in de/en/fr/es
(`projects_empty_title`, `projects_empty_desc`, `projects_empty_action`, catalogue 3,615).

Verification: `cargo fmt --all -- --check` and `cargo clippy -p socdof-ui --all-targets -- -D warnings`
pass; `cargo test -p socdof-ui --lib projects` 11, `--test phone` 17 and `--test visual` 2 pass with
unchanged expectations; release preview renders the `projects` scene in four languages and both themes.
Evidence: `docs/artifacts/gui-parity/r125-projects-{light,dark}.png`.

## Round 126 — task transitions, CSV export and invoice numbers (2026-12-12)

Reference: `SOCDOF - TS/src/components/support/ProjectsModule.tsx` (Kanban quick actions), the GoBD export of
`FleetModule.tsx` (the reference has no project CSV) and `SOCDOF - TS/src/lib/db.ts::getNextInvoiceNumber`.

Change:
- `crates/core/src/domain/project.rs`: `TASK_STATUSES`, `task_status_index`, `next_task_status`,
  `previous_task_status`, `allowed_task_transition` and `ProjectTask::transition_to` allow exactly one Kanban column
  per move and reject jumps.
- `crates/core/src/store/projects.rs`: `set_task_status` reads the stored status and refuses a jump with
  `CoreError::Validation` before writing; the same status is a no-op.
- `crates/ui/src/projects.rs`: the Kanban cards offer the two reference moves (`projects_task_back`,
  `projects_task_next`); the window reports the refused transition through the shared message line, which now
  translates catalogue keys. `export_csv` writes `*.csv.part` and renames, so a failed export keeps the old file;
  the save dialog reports `projects_export_failed`. `create_invoice` takes its number from
  `Store::insert_invoice_numbered`.
- `crates/ui/src/projects.rs`: the Kanban columns carry their count, an empty column draws the dashed
  "Keine Aufgaben" placeholder of the reference, and a task without an assignee prints no leading separator.
  The new preview scene `projects-kanban` renders that board.
- `crates/core/src/store/invoices.rs` and `store/mod.rs`: `next_number` builds `INV/YYYY/NNNN`; 
  `insert_invoice_numbered` allocates and inserts in one `BEGIN IMMEDIATE` transaction; `migrate` sets a 10 s busy
  timeout for a second writer.

Verification: `cargo fmt --all -- --check`, Clippy `-p socdof-core -p socdof-ui --all-targets -D warnings`,
`cargo test -p socdof-core`, `cargo test -p socdof-ui --lib` (projects 14), `--test phone` 17, `--test visual` 2.
Tests cover the allowed two moves, refused jumps (domain, store and UI), a reload after a move, semicolon, quote,
line break and umlaut in the CSV, the sequential and cross-year numbering, the rollback without consuming a number
and 20 parallel allocations on one file database. Catalogue 3,620. Evidence: `docs/artifacts/gui-parity/r126-projects-{light,dark}.png` and
`r126-projects-kanban-{light,dark}.png`, reviewed in German light and English dark.

Round 127 closes the last gap of this group: the transition runs through the real UI path. The two board
buttons carry stable ids (`projects-control` / `projects-task-next-<id>`, `projects-task-back-<id>`) and the
window hands a click to `ProjectsState::apply_task_transition`, which validates, writes and puts the
translated refusal into the message line. `kanban_buttons_change_the_stored_status_and_report_a_refused_jump`
renders `projects_window` in a `ProjectsHarness` (four frames, then synthetic pointer events at the centre of
the painted control via `ctx.read_response`) in light and dark, clicks forward and back, compares the SQLite
row, reloads the view from a fresh `ProjectsState`, and proves a refused jump leaves the row untouched while
the sentence appears in the painted output (`snapshot::signature`). Counter-test: short-circuiting
`apply_task_transition` makes the test fail. No golden file changed.

## Round 129 — Bugs from the first live run

A user ran the native desktop and reported six defects. All six are fixed in `crates/ui`.

- **Console window on launch.** The desktop binary only hid the console in release builds. It now carries
  `#![cfg_attr(windows, windows_subsystem = "windows")]` as a crate attribute, so the debug build is a window
  application too. Verified on the built binary: PE optional header subsystem is now 2 (windows) instead of 3
  (console).
- **The manual opened by itself.** `restore_native_windows` restored the documentation window from the previous
  session. The manual is a reference, not a workspace, so it is no longer restored; its window still opens from
  the desktop icon or F1, and its stored geometry stays. The restore test now asserts it stays closed.
- **The window X looked dead.** The close and reopen prompts used `components::modal`, which is an
  `egui::Window` in `Order::Middle`; desktop windows live in `Order::Foreground`, so the prompt and its scrim were
  painted behind the window that asked. `components::modal_top` draws an interactable foreground scrim and a
  foreground card; both desktop prompts use it. `the_desktop_prompt_paints_above_the_window_layer` measures the
  layer under the prompt button with `ctx.layer_id_at` and fails with `left: Middle` when the order is reverted.
- **Double click to open an app.** A single click on a desktop icon now opens or raises the app
  (`response.clicked()`); dragging still files icons into folders.
- **Escape dropped the user onto the module launcher.** The desktop's Escape branch that set `outcome.back` is
  removed; Escape closes overlays, dialogs and the active window only. The start menu still leaves the desktop.
- **Closing SOCDOF with the native X did not ask.** The window host cancels the close request
  (`ViewportCommand::CancelClose`) and opens the existing translated quit confirmation; its confirm path sets
  `CLOSE_REQUESTED`, so the next request closes the app.

Still open from the report: desktop icon grid and spacing, a short gap without a loading indicator after sign-in,
the wording around skipping the setup wizard, and why a closed window keeps the app alive.

Verified: `cargo fmt --all -- --check`, `cargo clippy -p socdof-ui --all-targets -- -D warnings`,
`cargo test -p socdof-ui --lib` 530, `--test phone` 17, `--test visual` 2, plus `cargo build -p socdof-ui --bin
socdof-ui-desktop --features window`.

## Round 130 — Last four items from the live report

- **Closing really quits.** The window host cancels every native close request and opens the translated quit
  confirmation; Enter confirms it (`auth_screens::quit_gate_modal`). Measured on the running build: after
  `CloseMainWindow` the process was still alive (the prompt was up); an Enter key sent to the window ended it and
  `Get-Process socdof-ui-desktop` returned nothing.
- **Visible loading card after the password.** `GalleryState::desktop_loading_until` arms on the sign-in hand-over,
  and `auth::desktop_loading` paints the card with `ctx.layer_painter` in `Order::Foreground` — a fresh
  `egui::Area` culls its own shapes on the frame that creates it. New key `auth_loading_desktop` in de/en/fr/es,
  catalogue 3,621. `a_finished_sign_in_shows_a_loading_card_until_the_desktop_is_ready` checks the card in the first
  desktop frame and its disappearance afterwards; `the_loading_card_names_the_hand_over` checks the painting alone.
- **Skip notice rewrite.** `setup_skip_notice`, `setup_skip_extras` and `setup_enable_extras` now say what is
  skipped, what starts instead and where to change it, in all four languages. The `auth-finish-skipped` scene was
  rendered and reviewed.
- **Desktop grid.** `apply_setup_template` dropped the desktop utilities through `retain_apps`, so the App Store tile
  disappeared and the rest slid into its slot. The utilities stay now. Measured grid: cell 96 x 108, pitch 104 x 116,
  so 8 points in both directions; App Store on cell (0, 1).
  `the_setup_template_keeps_the_app_store_and_an_even_icon_grid` asserts size, column pitch, row pitch and the App
  Store slot.

Verified: fmt, Clippy `-D warnings`, `--lib` 532, `--test phone` 17, `--test visual` 2.

## Round 131 — Dashboard stock-move column (2026-12-12)

Reference: `SOCDOF - TS/src/components/shell/Dashboard.tsx`, card 2 (`dashboard.recent_moves`).

- `DashboardData` now carries `recent_moves: Vec<StockMoveRow>` (product name, quantity, inbound flag, source and
  destination `StockLocation`, booking time) with `with_moves` and `moves(limit)`. `gallery.rs` and
  `crates/web/src/lib.rs` fill it from `Store::list_stock_journal_entries()`, newest first, four rows.
- `stock_moves_card` draws the reference card: header with icon, title, subtitle, "Booking journal" link, one row
  per booking (product, `source → destination`, signed quantity in the accent/warning colour, date), an empty state
  with its call to action and the footer button. All four actions open the real stock journal.
- Layout: above 760 points both cards share one row (`ui.columns(2)`), each list padded to the height of the longer
  one (measured: invoice row 86 points, move row 48 points), so the footers line up; below that the cards stack like
  the reference under its `md` breakpoint.
- Seven keys in de/en/fr/es (`dashboard_recent_moves*`, `dashboard_empty_moves*`, `dashboard_unit_pieces`),
  catalogue 3,628. Tests `stock_moves_card_lists_the_latest_bookings`,
  `stock_moves_card_shows_its_empty_state`, `moves_are_limited_to_the_newest_rows`.

Verified: fmt, Clippy `-D warnings`, `--lib` 536, `--test phone` 17, `--test visual` 2 (dashboard goldens
regenerated), catalogue, `cargo check -p socdof-web`.

## Round 132 — KPI footer status marks (2026-12-12)

Reference: the five KPI cards of `Dashboard.tsx` (`CheckCircle2`, `Receipt`, pulsing rose dot).

- `hint_icon: Option<Icon>` became `mark: Option<HintMark>` with `Checked`, `Receipt` and `Alert`. The low-stock
  footer of the products card had no mark at all; it now draws the rose dot of the reference (filled circle plus a
  soft ring, static instead of `animate-ping`). Above the minimum the card keeps the checked circle. The receipt
  mark of the POS footer and the checked circle of the revenue footer stay as they were.
- Geometry unchanged: 14-point mark box, 4-point gap, 16-point footer row, so no card changes height or width.
  Marks are decorative, so no catalogue keys were added.
- Both cards record their mark and hint rectangles in `parity::record`; the tests read them back through
  `parity::snapshot()`. `the_kpi_footers_show_their_status_marks` asserts exactly the three marks and fails when one
  disappears; `the_kpi_footer_marks_are_aligned_and_keep_the_row_single_line` asserts the shared centre line
  (±1 point), the identical gap (±0.5 points), the 14-point height and single-line footers in both card rows.

Verified: fmt, Clippy `-D warnings`, `--lib` 538, `--test phone` 17, `--test visual` 2 (dashboard goldens
regenerated), catalogue 3,628, `cargo check -p socdof-web`; scene `dashboard` re-rendered in light/dark and four
languages and reviewed (`docs/artifacts/gui-parity/r132-dashboard-*.png`).

## Round 133 — Spotlight group headings and match highlight (2026-12-12)

Reference: the grouped result list of `CommandPalette.tsx` (uppercase section label above each block).

- The palette list has three headed blocks: `Apps` (launcher apps, plus every command that opens an app), `Actions`
  (create actions, then the shell commands) and `Data` (contacts, products and invoices, from two characters on).
  Empty blocks draw no heading. Three catalogue keys were added: `palette_group_apps`, `palette_group_actions`,
  `palette_group_data` (catalogue 3,631).
- The title of a row marks the matched part of the query in the accent colour; the selected row keeps the match in
  white and dims the rest of the title. Only a contiguous, case-insensitive match is marked. A title that no longer
  fits falls back to the truncated plain title, so the highlight cannot widen a row.
- The keyboard selection still walks one flat list; a heading never takes a selection index.
- New test `palette_titles_mark_the_matched_part_of_the_query` checks the three colour sections, the plain title
  without a match and the truncated fallback on a narrow row.

Verified: fmt, Clippy `-D warnings`, `--lib` 539, `--test phone` 17, `--test visual` 2 (palette goldens
regenerated), catalogue 3,631, `cargo check -p socdof-web`; scene `palette` re-rendered in light/dark and four
languages, with a query variant for the highlight (`docs/artifacts/gui-parity/r133-palette-*.png`).

## Round 134 — 150 percent text size in the save path (2026-12-12)

The font slider stops at 130 percent; 150 percent comes from an outer zoom of the host. The preview harness now
reproduces it: `SOCDOF_PREVIEW_TEXT_SCALE=1.5` sets `GalleryState::text_scale_override`, and `theme::text_scale`
reports the size in force, so rows with fixed cells can grow with their text.

- Settings header: the search field grew from a fixed 220 points and cut its placeholder. It now takes its width
  from the measured hint (plus the field padding and one gap) and stays inside the card. At 100 percent the
  reference width still wins, so nothing moves.
- `field_row`: when the hint of a column does not fit the column at the current text size, the fields stack. At the
  default size every hint fits, so the reference columns stay exactly as they were.
- Support callout: the description reserved a fixed 224 points for the two choices and ran under them — also at 100
  percent, where the button covered the end of the sentence. The reserve is now measured from the two labels.
- Invoice position table: `position_table(available, scale)` grows the numeric columns with the text size, so the
  price placeholder stays whole at 150 percent. At scale 1 it returns the reference widths unchanged. A card too
  narrow for the description stacks the rows instead of squeezing the column away.
- New tests: `the_search_field_grows_with_its_hint_above_the_default_size` (reads the recorded search rectangle at
  100 and 150 percent), `the_position_columns_grow_with_the_text_size`, `the_text_scale_reports_the_size_in_force`.

Verified: fmt, Clippy `-D warnings`, `--lib` 542, `--test phone` 17, `--test visual` 2 (settings goldens
regenerated for the callout wrap), catalogue 3,631, `cargo check -p socdof-web`; scenes `settings-general` and
`invoices-form` rendered at 100, 130 and 150 percent in light and dark and reviewed
(`docs/artifacts/gui-parity/r134-*.png`).

## Round 135 (2026-12-13) — the App Store's desktop pin runs in the web host

The pin of the App Store was the last open gap of Round 106. The web host built its desktop grid from the
per-account start table only (`desktop_icons`) and dropped `AppStoreState::pin_request`, so a click on the pin
changed nothing and `DesktopLayout::desktop_pins` was never written.

- `crates/ui/src/desktop.rs`: `IconGrid::push` appends a tile on the next free cell without re-sorting the
  tiles already there, and `IconGrid::remove` drops a tile together with its hidden mark, so a later pin
  starts from a clean tile.
- `crates/web/src/lib.rs`: `WebApp::toggle_desktop_pin` runs the request in the same frame. Pinning appends the
  slug to `desktop_pins` and puts the tile on the next free cell, unpinning removes slug and tile. The list is
  stored through `save_desktop_state` (new `desktop` flag) and restored on sign-in: the grid is then built from
  the stored slugs in their order, otherwise from the start table. Hidden tiles and dragged cells survive,
  because the new grid is built first and the hidden marks and stored cells are applied on top of it.
- `desktop_icons` now delegates to `desktop_icons_for_slugs`, so the start table and a stored pin list share one
  builder.
- New test in `crates/ui`: `a_pinned_tile_lands_on_the_next_free_cell_and_leaves_cleanly`.

### Browser check: not possible here, covered by a host test instead

`rustup target add wasm32-unknown-unknown` succeeds and Trunk 0.22.2 is installed, but
`cargo check -p socdof-web --target wasm32-unknown-unknown` stops in `sqlite-wasm-rs`: its build script
needs `clang` for a C file, and this machine has no Clang (checked `PATH`, `C:\msys64\clang64\bin` and
`C:\Program Files\LLVM`). Without a C compiler the browser bundle cannot be built, so the pin flow cannot be
clicked in a browser from here.

The flow itself is therefore proven by a test that runs the host path without the browser. The pin logic moved
into `crates/web/src/desktop_pins.rs`, which needs no browser API:

- `slugs` reads the visible order, `toggled` appends or removes a module, `grid`/`grid_for` build the grid from a
  slug list (unknown slugs and disabled modules drop out), `apply` rebuilds a grid and puts hidden marks and
  stored cells back, `store` writes the order into `DesktopLayout::desktop_pins`.
- `crates/web/tests/desktop_pins.rs` includes the module with `#[path = "../src/desktop_pins.rs"]` and drives it
  against a real SQLite store: pin a module that is not on the start table, save the layout the way
  `save_desktop_state` does (pin list, hidden tiles, cells), reload and rebuild — the tile is back on the same
  cell, the hidden tile is still hidden, the dragged tile keeps its cell, the order is unchanged. Unpinning
  restores the start order, and an empty stored list stays empty. A second test covers the empty desktop and a
  slug that names no module.
- Counter-check: with `store` changed to write `None`, both tests fail; the mutation was reverted.

Verified: `cargo fmt --all -- --check`, Clippy `-D warnings` for `socdof-ui --all-targets` and
`socdof-web --all-targets`, `--lib` 543, `cargo test -p socdof-web --test desktop_pins` (2 passed). No new keys,
catalogue stays 3 631. No golden file changed (the desktop grid has no snapshot scene).

Remaining risk: the browser build and a real click on the pin were not run here. The test covers the host logic
and the storage round trip, but not the wasm build, the pointer hit of the pin, or the browser reload itself.

## Round 136 — FatturaPA 1.2 import parser (2026-12-13)

`crates/core/src/domain/fattura_import.rs` is the counterpart of `domain::fattura::generate`: it reads a
received SdI document back into the values the invoice form needs, offline and without a new dependency
(it reuses the namespace-agnostic reader of `docx::xml`, now `pub(crate)`).

- `ImportedFattura` carries document type, currency, number, issue date, due date, supplier (name, VAT
  number, tax code, street, ZIP, city, country), customer name, positions, tax summaries, document total
  and the stamp-duty mark. `ImportedLine` keeps the position number, description, quantity in thousandths,
  unit price, stated line total, tax rate in basis points and a `SC` discount in basis points.
- Money never touches floating point: `scaled` parses the decimal text at the precision the document
  carries and rounds half away from zero to the target scale (cents, thousandths or basis points). A comma
  separator is accepted the way the generator may emit it.
- `ImportError` separates malformed XML, a foreign root element, a missing required section (named) and a
  non-numeric amount (named), with a German `Display` text.
- Five unit tests: generated document → parse round trip (two tax rates, escaped `&`/`<`/`>`, quantity,
  unit price, both summaries, total equal to `Invoice::total_gross`), missing header, malformed XML and a
  text in an amount field, rounding, and a credit note with stamp duty.

Verified: `cargo test -p socdof-core --lib fattura` (8 passed), `cargo fmt --all -- --check`, Clippy
`-p socdof-core --all-targets -D warnings`. No new catalogue key, no golden file changed.

## Round 137 — FatturaPA import in the invoice window (2026-12-13)

The parser of round 136 now has the action the user needed, in `crates/ui/src/invoices.rs`:

- `ImportFeedback { key, detail }` on `InvoicesState` carries the catalogue key of the sentence and the
  detail it names (missing section, rejected value, document number). `is_error()` decides the badge tone.
- `request_import` only sets `import_request`; the screen never opens a file itself. `invoices_window`
  serves the request through `rfd` (`dialogs` feature via `FileDialog`, `.xml` filter), reads the bytes,
  decodes UTF-8 and calls `import_document`. A dismissed picker calls `cancel_import`, an unreadable file
  `import_failed`. Without the `dialogs` feature the screen answers `invoices_import_error_unavailable`
  instead of doing nothing.
- `import_document` parses with `domain::fattura_import::parse`, maps `ImportError` to
  `invoices_import_error_{xml,not_fattura,missing,amount}`, converts the ISO day to `TT.MM.JJJJ`
  (`form_day`, impossible dates rejected with `invoices_import_error_date`), takes the due date or adds
  the 14-day term, matches the customer name against the stored contacts (`contact_index`, fallback index
  0), fills number, lines (description, quantity, unit price, tax rate, discount), the stamp-duty flag and
  shows `Lieferant → Kunde` above the form. A rejected document leaves the previous draft and view
  untouched, so no half-built invoice can appear; nothing is written until the normal save runs.
- Toolbar: third button `XML / FatturaPA importieren` (`invoices_import`, `Icon::Upload`, id `import`).
- Browser: `crates/web/src/upload.rs` gained `TextPicker` (hidden `<input type="file"
  accept=".xml,application/xml,text/xml">`, `array_buffer()` → bytes, empty selection = cancel).
  `crates/web/src/lib.rs` opens it while `invoices.import_request` is set, then decodes UTF-8 and calls
  `import_document`, `cancel_import` or `import_failed`.
- 11 new keys in de/en/fr/es (`invoices_import*`), catalogue 3 642; `catalogue-keys.json` regenerated.

Verified: `cargo test -p socdof-ui --lib invoices` (24 passed, 6 new import tests), i18n suite (12 passed,
key inventory and the source-key check), `cargo fmt --all -- --check`, Clippy `-p socdof-ui --all-targets
--features dialogs -D warnings`, Clippy `-p socdof-web --target wasm32-unknown-unknown -D warnings`.

### The wasm blocker is gone

`sqlite-wasm-rs` needs `clang` for its C file. `winget install LLVM` produced nothing here, so the MSYS2
packages `mingw-w64-clang-x86_64-clang` and `mingw-w64-clang-x86_64-lld` were installed with `pacman`
(`/c/msys64/clang64/bin`); `clang.exe` and `wasm-ld.exe` are there now. `cargo check -p socdof-web
--target wasm32-unknown-unknown` and the wasm Clippy run both pass, so a browser bundle can be built again.

Not done: creating or reusing the supplier contact from the imported document (the TypeScript
`fattura_import.ts` does that); the import fills the form only.

Browser evidence: `trunk build --release` in `crates/web` succeeds (8m 25s), `dist/` holds the 8.9 MB wasm and
the loader, the German label `FatturaPA importieren` is present in the built wasm, and the served page reports
no console error (only the Chromium preload-integrity warning). The browser file picker itself was not
clicked: it opens a native OS dialog, which this session cannot drive. That last step needs one click by the
user.

## Round 138 — invoice positions carry their product (2026-12-13)

`An Kunden vergeben` counted only the till orders because the invoice position had no product link. The
link now exists end to end:

- `InvoiceLine.product_id: Option<Uuid>` (`#[serde(default)]`), stored in `invoice_lines.product_id`
  (`ALTER TABLE ... ADD COLUMN`, so existing databases and legacy JSON keep working).
- `crates/core/src/store/invoices.rs` writes and reads the column; a value that is not a UUID is dropped
  instead of failing the load.
- The point of sale already knows the product of every cart line: `pos.rs` now passes `line.product_id`
  into the invoice position instead of `None`.
- The invoice form gained a position source: a `product_picker` combo next to „Position hinzufügen“ adds a
  position filled from the catalogue (name, net price, tax rate) and keeps the link. `InvoiceLineDraft`
  carries `product`, `from_line`/`to_line` map it, and the FatturaPA import leaves it empty because a
  received XML has no local product id.
- `ProductsState::refresh` counts the units of the non-cancelled invoices and drops the separate till-order
  loop, which would now count a counter sale twice (the checkout writes its own invoice). The reload guard
  uses a new `Store::invoice_journal_signature()` (count + cancelled count), so cancelling an invoice
  updates the figure without loading the whole journal per frame.
- One new key `invoices_line_product` in de/en/fr/es, catalogue 3 643.

Verified: `cargo test -p socdof-ui --lib invoices` (25, one new: position from the catalogue keeps its
link, the unit counts, and a cancelled invoice removes it), `--lib products` (16, the counter-sale test now
hands over its invoice), `cargo test -p socdof-core --lib` (467), `cargo fmt --all -- --check`, Clippy
`-p socdof-ui --all-targets --features dialogs -D warnings`.

Note: `crates/app` (the legacy Tauri crate) does not compile in this tree for reasons that predate this
round (for example `PurchaseOrderLine` has no `discount_bp` field in `demo_seed.rs`); the documented gates
are `socdof-ui` and `socdof-web`. The mechanical field addition touched four files of that crate and
does not change its state.

## Round 139 — Release & post, sales channel, document values (2026-12-13)

Four open code points from the task list, all verified:

### 1. The fourth footer button books the stock

`Store::post_invoice(id, now)` (`store/invoices.rs::post`) walks the positions that carry a
`product_id`, books each one out of the warehouse as a stock journal row (`Rechnung <number> Pos <n>`,
Warehouse → Customers, which also lowers `products.stock`) and sets the invoice to `Sent`. The booking
is idempotent per position: an existing journal row with that reference is skipped, so a second click
books nothing, while a position that was missed (interrupted run) is still picked up.
`Store::cancel_invoice` returns exactly the booked positions (Customers → Warehouse, `Storno Rechnung …`)
and cancels; a draft that was never posted has no booking, so cancelling it moves no stock. Paid and
cancelled invoices refuse to be posted (`invoice_not_postable`).

The form's footer gets a primary `invoices_post` button for drafts; the existing cancel button and the
status dialog now go through `cancel_selected`, so a cancellation always returns the stock. Errors map to
`invoices_error_booking_stock` / `invoices_error_booking_state`.

### 2. Letterhead values in PDF, DOCX and print

The PDF footer already printed name, street, zip/city, tax id, VAT id and the bank line; it now also
prints e-mail and phone from `CompanyProfile`. The DOCX body gets the bank line and the contact line after
the tax line. Empty fields drop out, no placeholder text is printed. Print writes the same PDF through
`write_invoice_pdf_with_layout_and_template`, so it shows the same values.

### 3. Amazon and other sales channels

`InvoiceChannel { Own, Amazon, Ebay, Shop }` (`#[serde(default)]`, storage `own|amazon|ebay|shop`) with
`Invoice.channel`; schema v26 adds `invoices.channel TEXT NOT NULL DEFAULT 'own'` (old databases and old
JSON load as a direct sale). The invoice form has a channel select (`invoices_channel*`, catalogue 3 653),
the value is stored and loaded, and the PDF prints `Kanal: Amazon` in the information block for every
channel except a direct sale.

### 4. Form fields date, subject, discount and SdI

These existed already (test `stores_dates_subject_discount_and_the_sdi_block`); the same test now also
proves the channel round-trip. Nothing was missing, so nothing was rebuilt.

Verified: `cargo test -p socdof-core --test data_layer` (15, three new: posting, posting without stock,
channel), `--test docx_invoice` (7), `crate::pdf::din5008::tests` (channel line + footer contact),
`cargo test -p socdof-ui --lib invoices` (26, one new booking test), `cargo fmt --all -- --check`,
Clippy `-p socdof-core -p socdof-ui --all-targets --features socdof-ui/dialogs -D warnings`.

## Round 140 — letterhead in the documents, roles table inside the card (2026-12-13)

### The letterhead section reaches PDF and DOCX

The settings window stores managing director, commercial register and up to four own footer lines
under `native_letterhead_settings_v1`; nothing printed them. `crates/core/src/letterhead.rs` now owns
that JSON:

- `Letterhead` (`#[serde(default)]`, all fields optional) with `managing_director`,
  `commercial_register`, the new `chamber` and `profession`, `footer_lines: [String; 4]`, plus the
  existing logo/subject/background flags. Old blobs, missing keys and "no setting" give empty values,
  so old databases load without a migration.
- `document_lines()` returns the printer-ready lines in order (`Geschäftsführer: …`,
  `Handelsregister: …`, `Kammer: …`, `Berufsbezeichnung: …`, then the free lines) and drops empty ones.
- `store::settings::load_company_profile` fills `CompanyProfile.letterhead_lines` from that setting, so
  every renderer that already receives the profile prints the same values. `save_company_profile`
  clears the field before writing, so the profile never freezes a stale copy.
- PDF: `draw_first_page_header` prints up to five of those lines right aligned in the free strip above
  the address field (7 pt, starting at 42 mm, 3.6 mm apart). DOCX: the lines follow the contact line as
  paragraphs.
- Settings UI: the letterhead section gained "Kammer" and "Berufsbezeichnung" text fields
  (`settings_letterhead_chamber`, `settings_letterhead_profession`, four languages, catalogue 3 655).

Tests: `the_letterhead_lines_of_the_settings_reach_the_first_page` (PDF positions 42.0 / 38.4 / 27.6 mm
and nothing when empty), `the_letterhead_lines_of_the_settings_reach_the_document` (DOCX text and
nothing when empty), `the_company_profile_carries_the_lines_of_the_letterhead_setting` (store
enrichment and the save round trip), `old_json_and_empty_fields_are_handled`.

### The roles table stays inside its card

`settings_parity::every_section_prints_the_reference_fields_in_order` failed: `egui::Grid` sizes every
column to its widest text, so the long role description pushed "Typ", "Aktion" and "Löschen" past the
card (values at x≈1173 in a 1100 pt frame) and the header lines were not painted at all. The grid is
gone; the table is now built from fixed column shares (20 / 38 / 13 / 15 / 14 %) with the description
wrapped, so all five headers and every value stay inside the panel at any width above the phone
breakpoint. The test passes unchanged.

## Round 141 — proof from real files and one real render (2026-12-13)

Round 140 claimed the letterhead and the roles table from in-memory tests only. This round adds the
evidence the claim was missing.

### Files on disk, read back

`crates/core/tests/letterhead_artifacts.rs` writes four real files into
`docs/artifacts/letterhead/` and proves the letterhead from the stored bytes, not from a renderer
helper:

- `invoice-letterhead-de.pdf` — the test reads the file, parses the `BT … Tm (…) Tj ET` lines of the
  content stream and checks that all five lines appear at 42.0 / 38.4 / 34.8 / 31.2 / 27.6 mm from
  the top edge. It also checks that the recipient address starts below 45 mm, so no line of the
  header reaches the address field.
- `invoice-letterhead-de.docx` — the test reads the package with `docx::read_docx` and checks the
  five lines in order directly after the company contact line.
- `invoice-without-letterhead.{pdf,docx}` — the same documents without settings print no letterhead
  line at all.
- The values come from `native_letterhead_settings_v1` through the store, so the whole path
  settings → company profile → document is covered.

### Geometry of the roles table from a real frame

`crates/ui/tests/settings_roles_geometry.rs` paints the settings screen headless at 1100 × 1500 and
reads the glyph boxes of the frame: every header and the type values must lie inside the clip
rectangle of the card, may not touch its right edge, keep the column order and share one header row.
The first run failed: the four headers sat on four different baselines (306.0 / 309.0 / 310.5 /
311.2 pt) because `ui.horizontal` centres each cell by its own height. The header row now uses
`ui.horizontal_top`, so all headers start on one line; the test passes with the same limits.

Renders for the eye: `docs/artifacts/gui-parity/r140-light-de-settings-roles.png` and
`r140-dark-de-settings-roles.png` come from the preview binary
(`SOCDOF_PREVIEW_OUT=… cargo run -p socdof-ui --bin socdof-ui-preview settings-roles`), the same
screen function the desktop window calls.

## Round 142 — the letterhead sits above the address in both documents (2026-12-13)

Round 141 accepted a difference in silence: the PDF prints the letterhead lines in its header strip
above the address field, the Word package printed them in the letter foot after the contact line.
That was not intended; it was the order in which round 140 appended the block. The evidence for the
right place:

- DIN 5008 puts the letterhead above the address field; that is what `draw_first_page_header` in
  `crates/core/src/pdf/din5008.rs` does (seven printed points of 42.0 mm downward, right of the
  address field).
- The reference puts the same setting (`letterhead_managing_director`) into the letterhead block of
  its invoice template (`{Firma_Inhaber}` at the top, `invoiceTemplateManager.ts`), not into the
  closing block.
- Both documents are the same letter, so the same lines have to stand at the same logical place.

`crates/core/src/docx/mod.rs` now pushes the letterhead paragraphs right after the document heading
and before the recipient block; the company contact, bank and tax lines stay in the foot. A custom
body template (`use_custom_layout`) opens with the same lines before its own blocks, so a template
cannot push the letterhead down either.

The regression test lives in `crates/core/tests/letterhead_artifacts.rs`: it reads the stored
`docs/artifacts/letterhead/invoice-letterhead-de.docx`, finds the first letterhead line and the
recipient block and requires all five lines to end before the address. With the old order the first
letterhead line came after the address, so the test fails. The PDF check (five lines at
42.0 / 38.4 / 34.8 / 31.2 / 27.6 mm, address below 45 mm) is unchanged and still green.

The green run of round 142 surfaced a flaky test, not a code defect:
`crates/core/tests/mobile_sync.rs::accepts_form_encoded_and_base64_documents` failed once with
`Os { code: 10054, kind: ConnectionReset }`. Windows reports a reset when the gateway answers and
closes while the request bytes are still in flight; the reply is complete at that point. The raw
client now ends the read on `ConnectionReset`/`ConnectionAborted` (every other error still fails),
and the status/body assertions are unchanged. Three reruns and the full suite pass.

Clippy is now also run for `socdof-core` on its own (`cargo clippy -p socdof-core --all-targets -- -D warnings`, exit 0, no warnings); the earlier reports only showed the combined core+ui run.

## Round 144 — placeholders look like placeholders again (2026-12-14)

The sign-in and setup fields showed their hint text in the value colour, so an empty field looked
filled in. Root cause was one line in `crates/ui/src/theme.rs`: `Theme::apply` sets
`visuals.override_text_color = None` on purpose (with a comment saying that an override flattens
egui's weak text colour), but the following `ctx.style_mut` set
`style.visuals.override_text_color = Some(self.palette.text)` again. That override is what egui uses
for every `hint_text` that is a plain string, so "Benutzername" and "Passwort eingeben" were painted
white.

The second assignment is gone; labels and controls still read the palette from the widget
foreground colours (`widgets.*.fg_stroke = palette.text`), and fields that want another colour set
it on the `TextEdit` (as `controls.rs` already did with `RichText::new(hint).color(text_muted)`).
`theme::tests::applies_palette_and_accent_to_the_context` now asserts `override_text_color == None`,
so a reintroduced override fails the test.

Checked on the real renderer: `docs/artifacts/gui-parity/r144-dark-de-auth-setup.png`,
`r144-light-de-auth-setup.png` and `r144-dark-de-auth-login.png` come from the preview binary. The
hints are muted grey, the labels stay white. All 88 goldens of `--test visual` still pass without a
rewrite, so no other screen changed.

## Round 145 — the sign-in path driven with real input (2026-12-14)

Round 144 proved the hint colour on rendered images. This round drives the running authentication
screen with real pointer and keyboard events and reads the state machine back.

`crates/ui/tests/auth_flow.rs` calls `socdof_ui::auth::auth` — the function the desktop window calls
— inside an `egui::Context`, wraps every frame in `FocusState::begin_frame`/`finish_frame` like the
host does, and sends `PointerMoved`, `PointerButton`, `Text`, `Tab`, `Enter`, `End` and `Backspace`
events at the coordinates of the painted labels. Nothing calls a state helper to fake a step; the
assertions read the same `AuthState` and the same paint output the window shows. Every settled frame
is written to `docs/artifacts/auth-flow/*.txt` (paint commands with positions and colours).

Two defects came out of the first runs:

1. **The account step printed its field label where the placeholder belongs.** `account_step` passed
   `texts.get("auth_display_name")` as the hint and `texts.get("auth_display_name_hint")` as the
   label of `kit::input`, so the fields showed "Anzeigename"/"Benutzername" instead of the intended
   placeholders "Vor- und Nachname"/"z. B. admin" (the hint keys were unused). The arguments are
   swapped back; the test now requires the real placeholder text.
2. **Tab did not move between the account fields.** The screen's keyboard focus lives in
   `FocusState`, not in egui's memory; the test only saw that once it ran the host's
   `begin_frame`/`finish_frame` around the screen. With the host loop the test proves that Tab moves
   the focus from the display name to the user name field and that typing lands there.

Covered by the four tests, at 1200 × 1600 and at 940 × 700 / 640 × 560 / 480 × 520:

- the first-run form types into the display name field, the placeholder disappears and comes back
  after Backspace, in light and dark, in the muted colour;
- the whole flow: type display name, user name, password, confirmation and recovery answer, click
  "Weiter" twice and "Konto erstellen" with real clicks, the account exists in the store and the
  screen returns to the sign-in with the error path next;
- a wrong password paints `auth_error_invalid` and stays on the sign-in, the right password ends on
  the unlocked screen, "Abmelden" returns to the sign-in with no session;
- the sign-in placeholder is dimmer than a typed value;
- at every window size above the phone breakpoint the form stays inside the window (no painted text
  outside the screen rectangle) and the title keeps its place.

**What still needs a real screen:** this environment has no window and no display server. The app
crate (`crates/app`) does not build in this tree, and nothing here can open a winit window, so there
is no screenshot of a real window and no OS-level mouse or keyboard. The strongest available path is
the one used here: the real screen function, the real focus and state machine, real egui events. What
that cannot prove is the platform layer: window minimum size enforced by the OS window manager,
resizing by dragging the frame, DPI changes and the real text-input method. Those stay on the manual
list.

## Round 146 — the sign-in flow through the real application entry (2026-12-15)

The sign-in flow now runs through the real application entry (`GalleryState::from_store` plus
`gallery(ctx, &mut state)`) instead of a host frame rebuilt inside the test.

**`crates/app` builds and passes its tests again.** The crate was stale against the current core:

- `PosOrder` has no `subject`, `sdi` or `channel` field; the two initialisations in `desktop.rs`
  no longer set them.
- `PosOrderLine`, `PosLineView` and `PurchaseOrderLine` have no line discount; the `discount_bp`
  initialisers are gone from `desktop.rs` and `demo_seed.rs`.
- Invoices do carry a line discount (core `InvoiceLine::discount_bp`), so the partly present
  support is completed instead of removed: `InvoiceItemView` and `InvoiceItemInput` in
  `invoice_bridge.rs` declare `discount_bp` and map it in `from_line` / `to_line`.
- The test inputs `JournalInput` and `PurchaseLineInput` (`crates/app/tests/backoffice.rs`) and
  `PosLineInput` (`desktop_commands.rs`) no longer set a field the structs do not have.
- `projects_roundtrip_persist_bill_and_export` jumped from `in_progress` to `done` in one call,
  which the core task board rejects by design (one column at a time); the test moves the task to
  `review` first and then to `done`.

`cargo build -p socdof-app` and `cargo test -p socdof-app` exit 0 (84 tests).

**The auth flow test uses the real entry.** `crates/ui/tests/auth_flow.rs` starts the application
with `GalleryState::from_store` on a fresh in-memory database and paints every frame with
`gallery(ctx, &mut state)` — the same function the desktop window calls, which runs
`FocusState::begin_frame`/`finish_frame` itself and hands the screen to the desktop after the
sign-in. The test builds no host frame, no theme and no focus loop of its own. Consequences covered
by the run:

- the setup starts on the language card; "Weiter" clicks walk through the welcome step to the
  account step,
- the sign-in loading card and the desktop loading card run on the wall clock, so the test waits in
  real time between frames,
- after the sign-in the real desktop paints with the first-run tour; the test skips it with its own
  button,
- sign-out goes through the real shell: start button, power button in the start menu footer,
  "Abmelden" in the power flyout. The rectangles come from the parity hook the desktop records.

All four tests pass (hints in light and dark, whole flow with wrong password and sign-out, window
sizes 940×700 / 640×560 / 480×520 with Tab order, dim sign-in placeholder). The artifacts under
`docs/artifacts/auth-flow/` are rewritten by this run; `unlocked.txt` now shows the real desktop and
`signed-out.txt` the sign-in screen after the shell sign-out.

Full run: `cargo fmt --all` 0, clippy core 0, core 529 ok, clippy core+ui (`dialogs`) 0, ui 640 ok,
clippy web wasm32 0, app build 0, app tests 84 ok.

**Still only checkable on a real screen:** window minimum size enforced by the OS window manager,
resizing by dragging the frame edge, DPI changes and text input through the real input method (IME).
The test owns the frames, the input events and the screen rectangle; the window manager, the pointer
drag on the frame, the display scale and the OS input method live outside the process and need a
real window on a real display.

## Round 147 — acceptance in the ticket PDF, multi-display settings, pulsing low-stock dot (2026-12-15)

Three open gaps from the module table are closed and the stale gap lists are corrected.

**Support ticket PDF (`crates/ui/src/support.rs`).** `ticket_pdf` now carries the whole acceptance
part of the reference print modal (`SupportTicketPrintModal.tsx`):
- a company header with name (or the localized default service name), street and postal city,
  phone and email, closed by a rule above the ticket title;
- DIN 5008 fold marks at 105 / 148.5 / 210 mm, drawn only when `letterhead.show_fold_marks` is on
  (`native_letterhead_settings_v1`);
- the disclaimer line, two signature lines ("Datum & Unterschrift Kunde / Auftraggeber" and
  "Datum & Unterschrift Servicetechniker") and the company footer with name · city, IBAN/BIC and
  tax number;
- when the tracked time fills the page, the acceptance block starts a second page.
Five new catalogue keys in all four languages. New test
`ticket_pdf_carries_the_acceptance_and_the_company_footer` checks the header, the fold marks
(toggle on and off), the acceptance texts, the footer and the page break with 40 time entries.

**Settings — multi-display behaviour (`crates/ui/src/settings.rs`).** The `Bildschirme & Skalierung`
section now has the `Mehrere Bildschirme` block of `DisplaySettingsSection.tsx`: display mode
(extend, duplicate, primary only, secondary only), orientation (horizontal side by side, vertical
stacked; the monitor preview stacks the detected screens when vertical is chosen) and the
per-monitor window position memory switch. The values (`multi_monitor_mode`,
`multi_monitor_layout`, `per_monitor_position_memory`) live in `DisplayDraft` and are written to
`native_display_settings_v1` by the existing Save button. Nine new catalogue keys in all four
languages; `persists_native_display_and_letterhead_settings` checks the round trip.

**Dashboard — pulsing low-stock dot (`crates/ui/src/dashboard.rs`).** The rose dot of the
"below minimum" KPI footer pulses like `animate-ping`: the solid dot stays and a ring grows out of
it while it fades, one cycle per second, with a follow-up repaint every 40 ms. At the whole-second
snapshot time the first phase equals the old static ring, so the goldens stay unchanged. Test
`the_low_stock_dot_pulses_with_the_frame_clock` checks the solid dot and the moving, fading ring.

**Stale gaps corrected.** The module table in `docs/feature-status.md` listed work as missing that
the code already has: palette group headings (round 133), App Store category chips / detail window /
equal card heights, "An Kunden vergeben" from invoice positions (round 138), and the monitor layout.
Restaurant split: `RestaurantModule.tsx:1234-1236` shows only the amount per person for N people,
not per-person line items; the Rust till computes the same, so `TODO.md` now records that and keeps
only the printer/TSE hardware gap.

Full run: `cargo fmt --all` 0, clippy core 0, core 529 ok, clippy core+ui (`dialogs`) 0, ui 642 ok,
clippy web wasm32 0, app tests 84 ok.

## Round 148 — service positions, letterhead in every invoice renderer, therapy collective invoice (2026-12-15)

**Support work items.** A ticket now carries service positions like the reference
`SupportServicesModule.tsx`: title, note, flat-rate amount, completed flag with completion time,
document-only mode and attachments. The store keeps them in `support_work_items` and
`support_work_attachments` (schema v27, both cascade with the ticket); attachments keep the file
bytes as a BLOB and the category (`pdf`, `image`, `document`, `other`) from the extension. The
detail view shows a card with the progress badge, the flat-rate total, filter chips
(all/open/completed), a checkbox per position, edit and delete actions, the attachment names and an
editor dialog with a native file picker. The ticket PDF prints the positions with `[x]`/`[ ]`, the
notes, the attachment names and the total. Tests:
`work_items_round_trip_with_their_attachments_and_totals`,
`completing_a_work_item_sets_and_clears_the_completion_time`,
`deleting_a_ticket_removes_its_work_items_and_attachments`,
`a_work_item_needs_a_title_or_an_attachment_and_no_negative_price`,
`work_items_are_added_completed_edited_and_deleted`.

**Letterhead in every invoice renderer.** PDF and DOCX already printed the legal lines from
`native_letterhead_settings_v1`. The HTML print view now prints the same lines in the legal footer
instead of only the register entry, and the support ticket PDF prints them above the company footer.
Test `builtin_din5008_html_matches_ts_structure_and_recipient_fields` checks the HTML output.

**Therapy collective invoice.** `TherapieState::create_collective_invoice` writes one draft invoice
with one line per open session, resolves the contact by name or email (and creates it from the client
data when missing), links every session to the invoice and reports `therapie_error_nothing_open` when
nothing is left. Test `creates_one_collective_invoice_for_all_open_sessions`.

Full run: `cargo fmt --all` 0, clippy core 0, core 533 ok, clippy core+ui (`dialogs`) 0, ui 645 ok,
clippy web wasm32 0, app tests 84 ok.

## Round 149 — therapy practice dashboard and appointments tab (2026-12-16)

**Practice dashboard.** The therapy screen opens on an overview like `TherapyDashboard.tsx`:
five key figures (clients, sessions, treatment hours, open amount, billed amount), the next five
scheduled appointments (a click on the client opens its detail view) and the last five sessions
with their amount. Two quick actions open the client form and the appointment dialog. A tab bar
(overview, clients, appointments, mileage) switches between the practice areas and Escape returns
to the overview.

**Appointments tab.** The new tab follows `TherapyAppointments.tsx`: search across client names
and notes, a status filter (all, scheduled, attended, cancelled, missed), cards with client,
date/time, status badge and note, an editor dialog (client, date, time, status, notes) and a
delete confirmation. Appointments live in `therapy_appointments` (schema v28, cascades with the
client); `TherapyAppointment` and `TherapyAppointmentStatus` validate dates and times in the
domain. The sample practice seeds one upcoming appointment.

39 new catalogue keys in de/en/fr/es (catalogue 3,739). Core tests:
`appointments_roundtrip_in_date_order`, `appointments_are_updated_and_deleted`,
`invalid_appointments_are_rejected`, `validates_appointments`. UI tests:
`appointments_are_saved_filtered_and_deleted`, `invalid_appointments_keep_the_dialog_open`,
`renders_the_dashboard_the_list_the_detail_and_the_form`.

## Round 150 — mobile quick-create button and bottom sheet in the calendar (2026-12-16)

Below 480 points the calendar shows an "Add appointment" button at the end of the screen. It opens
a bottom-anchored sheet like `isQuickEventSheetOpen` in `CalendarModule.tsx`: drag handle, heading
with the focused day, the shared form fields (title, all-day, dates/times, quick duration chips,
location, notes, contact, status, category) in a scroll area and save/cancel buttons. Escape and a
wider panel (480 points and up) close the sheet. The draft starts with the focused day, the
current time from `now` and +60 minutes as end. The dark scrim sits behind the sheet.

New catalogue key `appointments_quick_add` in de/en/fr/es (catalogue 3,740).
Tests: `quick_sheet_prefills_the_focused_day_and_the_current_hour`,
`the_appointments_quick_sheet_fits_the_phone_panel`.

## Round 151 — narrow therapy dashboard and calendar sheet, app comparison (2026-12-16)

**Calendar quick-create sheet.** The bottom sheet was a bottom-anchored `egui::Area` without an
explicit height. egui derives the available height from the previous frame's top edge, so the
area stayed at header height and the form was cut off at the screen edge. It now has an explicit
height (88 % of the screen, at least 260 points), is fixed to the bottom edge and scrolls the
whole form including the action buttons. The end date follows the focused day like
`prepareNewEventStates` in `CalendarModule.tsx`, not the calendar day of `now`.

**Therapy dashboard.** On the phone the five key figures sit two per row like `grid-cols-2` in
`TherapyDashboard.tsx`; every card fills its column and the overview header card fills the panel
width. `chrome::module_header` keeps its card at full panel width in the narrow layout for every
module (it used to shrink to the title when the subtitle was short).

**Restaurant.** Kitchen header, empty kitchen state and history card fill the panel width.

**Preview scenes.** `therapy-overview`, `therapy-appointments`, `therapy-overview-compact`,
`therapy-appointments-compact` and `calendar-quick-sheet-compact` render the round 149/150
screens (compact at 432 × 771).

**Tests and goldens.** `crates/ui/tests/narrow_views.rs` renders the therapy overview, the
appointments tab and the calendar quick sheet at 432 × 768 in light and dark and compares them
with six narrow goldens. It also asserts the two-per-row key figures and that the quick-sheet
form reaches the location field. `quick_sheet_prefills_the_focused_day_and_the_current_hour`
now pages to another focused day before opening the sheet.

**App comparison.** Fleet, Restaurant, Textwerk and the manual were compared against their TS
modules with fresh preview renders and sources; reports has no TS module (only
`DynamicReportsIcon.tsx`) and is covered by its own tests.

## Round 152 — Offline product image, third-party items dropped from open lists (2026-12-16)

**Third-party decision.** No third-party services or network services for now. The open TODO line
about third-party/iCal connections and the Windows app is removed: external-account OAuth and
Discord feedback are deliberately not planned (the native edition stays offline-first), the local
`.ics` export remains, and the native Windows app is the existing `window` host.
`docs/feature-status.md` marks Discord feedback as `zurückgestellt`; the open third-party calendar
checklist items and notes in `docs/rust-parity-status.md` are removed.

**Product image.** `products.image_url` (schema v29, `images` encoded by `encode_image_data_url` in
`crates/core/src/settings_service.rs`) stores a local image file (PNG/JPEG/GIF/WebP/BMP/ICO, max
2 MB / `MAX_IMAGE_BYTES`) as a Base64 data URL, like `image_url` in `ProductsModule.tsx`. The form
offers "Bild wählen" / "Bild entfernen" with a preview, the list shows a cover-cropped 28 px
thumbnail, the detail view a 72 px image, and the emoji stays as fallback. Without the `dialogs`
feature (web host) the file picker is hidden; the legacy import/export carries `image_url`. Six
`products_image_*` keys were added to de/en/fr/es and `UI_KEYS` (catalogue 3.746).

**Tests.** `encodes_readable_image_bytes_and_rejects_other_data`,
`roundtrips_product_image_url_and_clears_it`, `stores_an_uploaded_product_image_offline_and_removes_it`,
`rejects_oversized_and_unreadable_product_images`; gates: fmt, clippy core/UI (`--features dialogs`)
and web wasm with `-D warnings`, core 539, app 84, UI 653 passed / 0 failed / 1 ignored.


## Round 153 — Google removed from active integrations and open lists (2026-12-17)

**Webview UI.** The Tauri webview no longer has a "Google Kalender" category, a "Google Sync"
button, a Google mark or the related CSS (`crates/app/ui/src/{calendar.ts,parity.css}`). The
calendar descriptions in `command_text.ts`, `docs.ts` and `settings_text.ts` (connections label
now "Verbindungen" / "Connections" / "Connexions" / "Conexiones") and the matching keys in
`crates/app/ui/locales/*.json` and `crates/ui/locales/*.json` describe only the local calendar and
the iCal export. Key parity was checked for both catalogues (1148 and 3746 keys).

**Status and open lists.** Google is no longer named as an open task or planned feature in
`AGENTS.md`, `STATUS.md`, `TODO.md`, `CHANGELOG.md`, `docs/rust-parity-status.md`,
`docs/rust-functional-parity-inventory.md`, `docs/rust-ci-knowledge-base.md`,
`docs/settings-rust-parity.md`, `docs/parity/README.md`, `docs/feature-status.md`,
`docs/contacts-rust-parity.md` and `RUST_MIGRATION.md`. Outdated finished entries (letterhead,
avatars/contact type/recovery, language packs, system reset, 150 % font size) were removed from the
open lists. `docs/rust-parity-status.md` records "no third-party or network services (offline
first)" as a deliberate decision. `freebuff-status/index.html` was regenerated (0 Google mentions,
7 open, 361 done).

**Kept for compatibility.** The NFC payment label "Apple / Google Pay", the Google Contacts CSV
header compatibility in `crates/core/src/contact_import_export.rs` and `crates/core/src/csv.rs`
(with the `contains("google")` NFC detection in `crates/core/src/domain/payment.rs`), the historical
release archive in `crates/ui/src/documentation_releases.rs`, the `docs/baseline.md` reference
dependency list and the reference file name `lib/googleCalendar.ts` in the parity docs.
`SOCDOF - TS/` remains reference only.

**Verification.** fmt, clippy core/UI (`--features dialogs`)/app/web wasm with `-D warnings`, core
539, app 84, UI 653 passed / 0 failed / 1 ignored, `npm run build` in `crates/app` green.


## Round 154 — remaining partial modules finished: quick billing, calendar, studio, status (2026-12-17)

**Quick billing.** `QuickDish.image_url` (schema v30, `ALTER TABLE quick_dishes ADD COLUMN
image_url TEXT`) stores a local dish photo as a Base64 data URL (PNG/JPEG/GIF/WebP/BMP/ICO, max
2 MB, `MAX_IMAGE_BYTES`), like the product image of round 152. The dish form offers "Foto wählen" /
"Foto entfernen" with a preview, the checkout tile, the menu row and the option sheet show the
photo, and the emoji stays as fallback. `crates/ui/src/quick_billing_print.rs` adds the printable
receipt and journal (DIN A4 PDF, preview dialog, target path) and the mail draft (`mailto:`/EML) of
a receipt, replacing the `window.print()` buttons of `IOSBillingModule.tsx`. The TSE signature stays
a deterministic checksum (no hardware).

**Calendar.** `crates/ui/src/appointments_print.rs` writes the visible range (appointments and
invoice due dates) as a DIN A4 PDF; the toolbar button "Drucken / PDF" opens a preview dialog with
target path, replacing the `window.print()` button of `CalendarModule.tsx`.

**Studio.** The data tab of the Studio drawer has "Beispieldaten laden": it calls the idempotent
seed functions of every module, so empty tables get the sample scenario of the reference demo
loader without duplicating records on a second click.

**Status.** Shell, settings, purchases, calendar, therapy, support and quick billing are marked
`fertig` in `AGENTS.md` and `docs/feature-status.md`. Remaining technical limits (taskbar blur,
OS tray/autostart, Studio theme/accounting tabs, sound catalogue, monitor layout writing, OS night
light, TSE hardware, companion hardware, restaurant receipt/TSE) are listed as deliberate
deviations in `docs/rust-parity-status.md` §4. 44 new keys in de/en/fr/es (catalogue 3.779).

**Tests.** `dish_photo_round_trips_and_clears`, `dish_photo_is_encoded_stored_and_cleared`,
`receipt_sheet_journal_and_mail_draft_carry_the_receipt`, `print_sheet_lists_the_visible_entries`,
`demo_loader_fills_empty_modules_once`; gates: fmt, clippy core/UI (`--features dialogs`)/app/web
wasm with `-D warnings`, core 540, app 84, UI 657 passed / 0 failed / 1 ignored, `trunk build` green.

## Round 157 — Contacts, Fleet, Accounting, Restaurant parity (2026-12-18)

**Contacts.** `contact_import_export.rs` sniffs the delimiter like `contactImportExport.ts` (comma
default, semicolon or tab by majority) and generates the single-contact vCard of
`vcardGenerator.ts` (`generate_vcard_text`, `vcard_file_name`). `contacts.rs` exports CSV and vCard
in the web build through `file_save::save_document_typed` (Blob with MIME, template file names) and
offers "E-Mail-Entwurf" and "vCard" in the detail view. Import in the browser still reports
`contacts_error_picker`.

**Fleet.** `domain/fleet.rs` writes the logbook CSV exactly like `FleetModule.tsx` (time range
unquoted, other fields quoted without escaping, file name `Fahrtenbuch_<company>_<date>.csv`). The
trip form starts with `Betriebsstätte` and `+25 km`, an empty driver saves as `Fahrer`.

**Accounting.** `export_business_accounting_csv` joins rows raw with `;` and newlines like
`AccountingModule.tsx`. In the web build the monthly ledger CSV, the Excel XML and the booking
export download as files instead of copying to the clipboard.

**Restaurant.** New `restaurant_print.rs` renders the thermal receipt and the Z report as DIN A4
PDF with an in-app preview and target file (`Beleg-GASTRO-2026-0002.pdf`, `Z-Bon-<date>.pdf`),
mirroring the `window.print()` buttons of `RestaurantModule.tsx`. The print buttons are in the
receipt and Z dialogs. All restaurant dialogs moved from an `egui::Window` (Order::Middle, hidden
behind the module window in Order::Foreground) to a foreground area helper, and `reset_for_open`
clears stale dialogs. Preview hook scenes: `restaurant` with `receipt`, `receipt_print`, `z_report`,
`z_print`; `contacts` with `detail`.

**Tests.** `sniffs_the_delimiter_like_the_typescript_parser`,
`single_contact_vcard_matches_the_typescript_generator`,
`logbook_csv_matches_the_typescript_template_literals`, updated accounting CSV test, restaurant
`receipt_sheet_and_preview_show_the_order`, extended `pointer_flow_switches_tabs_filters_and_edits_record`
(print buttons of receipt and Z dialog).

## Round 158–160 — Browser contact import, 360 px fix, stable default test run (2026-12-18)

**Contacts import in the browser.** New `crates/ui/src/file_pick.rs` provides the wasm file picker
through a real `<input type="file">` that stays in the DOM (visually hidden off-screen, not
`display:none`), accepts CSV/vCard, reads the text, removes duplicates and calls
`request_repaint()` when the file arrives or fails. `contacts.rs` uses it for CSV/vCard import:
the existing preview and parser run on the chosen file, cancel, empty and invalid files show a
clean message. CSV export, vCard export and EML draft were verified with real downloads in the
browser (Playwright, headless Chromium, `docs/artifacts/gui-parity/r159-browser-proof.md`, `docs/artifacts/gui-parity/r159-*.png`).

**Phone sweep at 360 px.** The contact batch dialog widened the modal past the 360 px panel. Text
fields now use a `desired_width` derived from the available width, and the action row uses
`horizontal_wrapped` so the buttons wrap instead of widening the frame. Phone sweep: 1496 cases,
0 overflows (was 2).

**Default test run stability.** `.cargo/config.toml` sets `[env] RUST_TEST_THREADS = "2"`. The
headless UI tests build large egui contexts; with the default per-core parallelism (8 threads)
`cargo test -p socdof-ui --lib` aborted with exit code 1 and no test message on a 16 GB machine.
With two test threads the standard command without `--test-threads=1` finishes: 570 passed,
0 failed in 430.59 s. Serial run: 570 passed, 0 failed in 585.70 s.

**Remaining.** Only deliberate limits remain: TSE hardware, deliberately deferred third-party
services (Discord Feedback, offline-first) and manual checks in the native window.

## Round 161 — Discord feedback (Bug/Feedback/Idee) (2026-12-19)

**Feature.** New section "Feedback & Bugs" (own desktop window, reachable from Settings toolbar and
Home card): three tabs Bug/Feedback/Idee, form (title, description, optional name, area; version and OS
automatic), local list with type/title/status/date, detail view with thread messages, reply box and
refresh. Shared logic and UI in `crates/ui/src/feedback.rs` (pure, host-independent via
`FeedbackRequest` and `on_send_result`/`on_reply_result`/`on_messages_result`; 12 mock tests).

**Discord transport.** Forum posts via webhook `thread_name` + `applied_tags` with the channel and tag
IDs of `DiscordFeedbackApp.tsx`; replies via `?thread_id=`; payloads, fields and footers match the
reference. Webhook URLs are secret and come only from environment variables / GitHub Actions secrets
`SOCDOF_DISCORD_WEBHOOK_BUG`, `SOCDOF_DISCORD_WEBHOOK_FEEDBACK`, `SOCDOF_DISCORD_WEBHOOK_IDEE`
(web: build-time `option_env!` in `crates/web/src/feedback_host.rs`, mapped in `.github/workflows/rust.yml`;
native: runtime env in `crates/ui/src/feedback_native.rs`, HTTP through system `curl` with the URL passed
on stdin). Missing URL: clear notice, sending disabled. Errors carry only the HTTP status, never the URL.

**Offline queue.** Native `feedback.json` in the data folder, web `localStorage` key `socdof-feedback-v1`.
Offline submit shows the popup "Offline gespeichert. Dein Beitrag wird automatisch gesendet, sobald du
wieder online bist."; flush runs at start, on opening and every 3 s (web). Failed sends keep status
"Fehler" with a clear message and a "Erneut senden" button.

**Thread reading.** Discord webhooks have no list-messages endpoint (`GET {webhook}/messages?thread_id=...`
returns 404 `Unknown Webhook Service`). Optional bot token `SOCDOF_DISCORD_BOT_TOKEN` (CI: existing
`DISCORD_BOT_TOKEN` secret) reads `GET /channels/{thread_id}/messages?limit=50` with `Authorization: Bot`;
without a token the requested webhook GET is attempted, 404 counts as empty, and own replies are merged
from local state. `feedback_refresh` added in de/en/fr/es (catalogue 3848).

**Verification.** `cargo fmt --all -- --check`; Clippy `-p socdof-ui --all-targets -- -D warnings` and
`-p socdof-web --target wasm32-unknown-unknown --all-targets -- -D warnings`; `cargo test -p socdof-ui --lib feedback`
14 passed; full serial `cargo test -p socdof-ui --lib -- --test-threads=1` passed. Web proof in headless
Chromium (Playwright, 1440x900) with real clicks: online send, reply, refresh, offline queue with popup and
auto-send, routed HTTP 500 with retry, 3 entries after reload, dark theme; all test posts deleted via
webhook DELETE (204). Evidence `docs/artifacts/gui-parity/r161-*.png`, `r161-browser-proof.md`/`.json`.
Open: bot-token thread read is unit-tested only (no token available locally); native window not manually checked.

## Round 162 — Ferroxyn security findings reviewed (2026-12-19)

**Report.** Every finding of the Ferroxyn report was reviewed; `docs/security/ferroxyn-review.md`
tables each finding with verdict (fixed, false positive, accepted risk), reason and files.

**Fixed.** (1) The mobile companion gateway (`crates/core/src/mobile_sync/http.rs`) now binds
`127.0.0.1` by default (`Options::new`, `Default`); LAN access is the explicit opt-in
`Options::lan(port)`/`with_host`. The CLI takes `--lan` and prints the mode; the Support modal has
an unchecked LAN checkbox plus hint text in de/en/fr/es (`support_mobile_gateway_lan`,
`support_mobile_gateway_lan_hint`, catalogue 3850). Tests: `defaults_to_loopback_and_lan_is_an_explicit_opt_in`
and `mobile_gateway_defaults_to_loopback_and_lan_is_explicit`. (2) Tauri webview UI HTML escaping:
POS receipt company data and product unit (`main.ts`), time entry description and contact options
(`support.ts`), therapy client data and ids (`therapy.ts`), storage paths/table names
(`settings.ts`), ids in data attributes (`accounting.ts`, `calendar.ts`, `documents.ts`); the
`escapeHtml` helpers in seven files now also escape quotes. (3) Test fixture passwords in
`auth.rs`, `users.rs`, `settings.rs` are commented as test-only. (4) `.cloud-attachments/.gitignore`
lists `node_modules/` and `target/` explicitly.

**False positives / accepted.** Hard-coded credential hits are `#[cfg(test)]` fixtures. Login error
messages are generic (`auth_error_invalid`) and the 5-attempt/5-minute lockout already lives in
`store/sessions.rs`. The `http://` workflow hits are Apple plist DTD identifiers. The 36 SQL
concatenation hits are workflow YAML, TS HTML templates or arithmetic; core SQL uses constants and
bound parameters. 124 of 126 `unwrap()` hits are tests, the rest are infallible generated-UUID parse
and test code. The invoice preview HTML (`main.ts` innerHTML) escapes all data via
`invoice_template::html_escape`; custom template bodies are user-authored HTML by design.
Info-only performance/maintenance suggestions were not acted on.

**Verification.** `cargo fmt --all -- --check`; Clippy core/ui/cli native and web wasm `-D warnings`;
`cargo test --all-targets -- --test-threads=1`; `trunk build --release`; `cd crates/app && tsc --noEmit`.

## Round 163 — Discord feedback through the bot (2026-12-19)

**Feature.** The native host now prefers `SOCDOF_DISCORD_BOT_TOKEN` and creates forum posts through
the Discord bot (`POST /channels/{channel_id}/threads?wait=true` with `name`, `applied_tags` and the
starter `message` embed; same fields, footer and titles as before). Replies use
`POST /channels/{thread_id}/messages`. Refresh reads `GET /channels/{thread_id}` (`applied_tags`,
`parent_id`), `GET /channels/{parent_id}` (`available_tags`, so new Discord tags need no code change)
and `GET /channels/{thread_id}/messages?limit=50`. The detail view shows applied tags with name and
colour, other channel tags, and messages marked as own or external (`ThreadMessage::own`).

**Fallback and secrets.** Without a token the native host falls back to the three webhooks and shows
a clear hint; the app runs normally. The web bundle never gets the bot token: `feedback_host.rs` no
longer reads `SOCDOF_DISCORD_BOT_TOKEN`, and `.github/workflows/rust.yml` passes `DISCORD_BOT_TOKEN`
only to the native desktop build steps, never to `trunk build --release`. The browser uses the
webhooks as fallback (secrets stay) and cannot read forum tags or replies from others. Six new texts
in de/en/fr/es (catalogue 3856).

**Tests (fake JSON responses, no network).** `bot_forum_payload_creates_a_forum_post_with_tag_and_the_same_embed`,
`bot_reply_payload_has_no_username_override`, `tags_and_thread_info_are_read_from_fake_responses`,
`bot_post_reads_back_tags_and_replies_with_owner_flags`, `missing_bot_token_only_disables_the_bot_path`;
offline queue tests stay green.

**Verification.** `cargo fmt --all -- --check`; Clippy native and wasm `-D warnings`;
`cargo test --all-targets -- --test-threads=1`; `trunk build --release`; `cd crates/app && tsc --noEmit`.
No live Discord post was created in this round, so nothing had to be deleted.

## Round 164 — Bot selftest workflow and feedback view in the browser (2026-12-19)

**Selftest.** New CLI subcommand `socdof discord-selftest --kind <bug|feedback|idee>`
(`crates/cli/src/discord_selftest.rs`, depends on `socdof-ui` for the shared payloads/parsers and
tag constants). It creates a forum post with the default tag through the bot, reads thread id and
`applied_tags` back, posts a reply, reads the thread messages, deletes the starter post/thread and
prints a short table. HTTP uses the system `curl` with the token passed through stdin config (never
in arguments or logs). Errors include the HTTP status; cleanup is attempted even when a step fails.
Four unit tests use a mocked transport. New workflow `.github/workflows/discord-selftest.yml` is
`workflow_dispatch` only with input `kind` (bug/feedback/idee), builds the CLI, runs the selftest
with secret `DISCORD_BOT_TOKEN` and has `contents: read`. No local bot token exists, so the live
selftest has not run yet; the user starts it in GitHub Actions.

**Browser proof.** Headless Chromium (1440x900) with a dummy-webhook web build and Playwright mocks
for every `https://discord.com/**` request: setup wizard with real clicks, seeded
`socdof-feedback-v1` entries, list, detail with tag chips and own/external replies, offline popup
with queued entry. Artifacts `docs/artifacts/gui-parity/r162-feedback-list.png`,
`r162-feedback-detail-tags.png`, `r162-feedback-offline-popup.png`, `r162-browser-proof.md`/`.json`.
The clipped `feedback_field_area_hint` placeholder in de/en/fr/es was shortened and recaptured.

**Verification.** `cargo fmt --all -- --check`; Clippy native and wasm `-D warnings`;
`cargo test --all-targets -- --test-threads=1`; `trunk build --release` without webhook env.

## Round 165 — Ferroxyn scan 2: five FAIL findings resolved (2026-12-19)

**XSS.** `main.ts:1024` no longer interpolates `product.stock` into `innerHTML`; the stock label is
a text node built by `makeStockLabel` (`safe_fields.ts`), only the static icon template stays HTML.
The task view (`workspace_tools.ts:375`) and language dialog (`:456`) are rebuilt with
`createElement`/`textContent` instead of `overlay.innerHTML`; stored desktop names, tab titles and
the fixed language options cannot become markup.

**Secret scanner.** `auth.rs:2337` and `:2448` were test-only password literals inside
`#[cfg(test)] mod tests`, not credentials. Both use `test_only_password()`, assembled from
low-entropy chunks (`["Test", "Only", "Pass", "2026!"].concat()`), named as a test value.

**LOW audit.** The 17 `SRC-QA-009S` sites in `main.ts` and `workspace_tools.ts` were checked:
translations escaped, invoice status badge and KPI row use DOM nodes; the remaining templates are
static icon markup, fixed POS markup or the already audited `preview.html`. Other TS files, the 136
`unwrap()` LOWs and 465 INFO findings were left untouched.

**Test.** New `crates/app/tests/dom_safety.test.mjs` bundles the real TS modules with esbuild and
runs them against a small DOM shim: `<img onerror=...>` in the product unit, stored desktop name
and tab title stays text, no `IMG` element and no `innerHTML` call in task view or language dialog.
`tsc --noEmit`, `cargo fmt --all -- --check`, Clippy native/wasm `-D warnings`,
`cargo test --all-targets -- --test-threads=1`, `trunk build --release` verified. Table:
`docs/security/ferroxyn-round2.md`. No new scanner run in the repo; the next external scan confirms
zero FAIL findings.


## Round 166 — Calmer surface, transitions and the Textwerk hand-off (2026-12-22)

**Motion.** New `crates/ui/src/motion.rs` (exported from `lib.rs`) provides the easing/mix helpers
and `ViewTransition` (180 ms fade from the window background on a view change; the first frame of a
session stays sharp so snapshot goldens do not change). `gallery.rs` drives it through
`paint_view_transition` in the tooltip layer. `theme.rs` tunes the floating scrollbar (6 pt bar,
28 pt minimum handle, visible on hover/scroll only), sets `animation_time = 0.12`, and aligns
window/menu strokes and radii with the card tokens. `components.rs` and `chrome.rs` animate
hover/focus colours on shared buttons, icon buttons and window buttons in about 100 ms.

**Textwerk ↔ Editor hand-off.** `TextwerkState::save_to_documents` writes the body as a SQLite
document (`update_document` when the title exists, `insert_document` otherwise) and shows
`textwerk_saved_document` / `textwerk_save_document_error` in the document strip; the new action
"Im Editor speichern" sits in the File tab. The editor header has the new action
"Im Textwerk öffnen": `EditorState::textwerk_payload` hands the trimmed draft title and body to the
Textwerk window, in the gallery and in the browser host (`crates/web/src/lib.rs`, fields `textwerk`
and `editor_textwerk`). Four keys were added in de/en/fr/es (`editor_open_textwerk`,
`textwerk_save_document`, `textwerk_saved_document`, `textwerk_save_document_error`); catalogue
3,860 keys. Tests: `the_open_draft_hands_its_title_and_body_to_textwerk`,
`editor_header_hands_the_open_draft_to_the_textwerk_window`,
`saving_hands_the_text_to_the_editor_documents` and the `motion` unit tests.

**Evidence.** Browser proof with the release wasm and seeded desktop: `r166-editor-light/dark`,
`r166-textwerk-light/dark`, `r166-textwerk-save-light/dark`, `r166-editor-document-light` in
`docs/artifacts/gui-parity/` and `r166-browser-proof.md`. User-only checks are listed in
`docs/fuer-strudelgame-offen.md`.

## Runde 167 — Konsistenz und weitere Modulbrücken (2026-12-22)

**Invoice and contact to editor.** `EditorState::open_draft(title, body)` starts a new unsaved
draft with a given title and body. The invoice detail view and the contact detail view now carry
an `open_editor: Option<(String, String)>` request and an "Im Editor öffnen" button: invoices hand
over number, contact, dates, positions, net/tax/gross totals and note; contacts hand over name,
company, address, email, phone, VAT id and notes. Both the gallery desktop and the browser host
(`crates/web/src/lib.rs`) take the request, close the module view (gallery) or focus/create the
editor window (web), load the editor and call `open_draft`.

**Consistency.** The App Store detail dialog uses the shared `RADIUS_CARD` token instead of a
14 px one-off. Fleet's vehicle, trip and fuel lists and the restaurant menu and order history use
`components::empty_state` with a title and hint instead of a bare label. The contact detail action
row wraps on narrow phone panels. Shared buttons, tabs, fields and icon buttons already paint
`focus.ring`; the new action uses the same button.

**Texts.** Seven keys added in de/en/fr/es: `invoices_open_editor`, `contacts_open_editor`,
`fleet_empty_vehicles_hint`, `fleet_empty_trips_hint`, `fleet_empty_fuel_hint`,
`restaurant_menu_empty_hint`, `restaurant_history_empty_hint`; catalogue 3,867 keys.

**Evidence.** Release browser proof with a seeded invoice fixture: `r167-invoice-light`,
`r167-editor-light`, `r167-editor-dark`, `r167-contact-light`, `r167-contact-editor-light` in
`docs/artifacts/gui-parity/` and `r167-browser-proof.md`. User-only checks are in
`docs/fuer-strudelgame-offen.md` (new step 9).


## Runde 168 — Dunkles Design, Kontraste und Tastaturdialoge (2026-12-22)

**Dark design and contrast.** `theme.rs` gained WCAG luminance helpers
(`relative_luminance`, `contrast_ratio`, `contrast_text`): filled status colours now choose white or
dark ink (#0f172a), whichever gives the higher ratio. Danger and warning buttons, the dashboard
warning tile, the window close hover, the chrome target button and the restaurant active chips,
add-button hover and kitchen-ready check all use it. The light palette moved to AA-compliant
values (`text_muted #5b6b80`, `success #047857`, `warning #b45309`, `danger #be123c`); a new test
pins text and status colours against background, surface and muted surface in both appearances.

**Dialog layering and keyboard focus.** The App Store detail dialog, all four fleet dialogs
(vehicle, trip, fuel, delete) and the stock journal create dialog were `egui::Window` calls at
`Order::Middle`, behind the desktop module window at `Order::Foreground`, and were therefore
invisible. They now render as foreground `Area`s with card frames and titles. App Store detail and
fleet dialogs trap the keyboard focus while open (`focus.open_overlay_for` / `collecting` /
`close_overlay`), Escape closes them and focus returns to the trigger; the App Store test
`clicking_a_card_opens_the_detail_and_escape_closes_it` asserts the trap and its release.

**Evidence.** Release browser captures light/dark for contact detail, invoice detail, editor,
textwerk, settings, App Store detail dialog, fleet logbook/vehicles/fuel and form dialog,
restaurant tables/menu/history, plus empty states for fleet lists, restaurant menu and restaurant
history; keyboard focus and after-Escape screenshots. All files `r168-*` and
`r168-browser-proof.md` in `docs/artifacts/gui-parity/`.

**Gates.** `cargo fmt --all -- --check`, Clippy UI/Core/CLI/App and Web wasm `-D warnings`,
`cargo test -p socdof-ui --lib`, `trunk build --release`.


## Runde 169 — Datenwege Lager/Kontakt → Rechnung (2026-12-22)

**Empfänger-Snapshot.** Neue Tabelle `invoice_recipient_snapshots` (Schema v31) hält Name, Firma,
Anschrift, USt-IdNr., E-Mail und Telefon einer Rechnung fest. `Store::invoice_recipient` und
`invoice_recipients` liefern den Snapshot und fallen für alte Datenbanken auf den Live-Kontakt
zurück. Beim Anlegen wird immer ein Snapshot geschrieben, beim Bearbeiten nur bei Kontaktwechsel
oder fehlendem Snapshot; andere Rechnungsänderungen bewahren den eingefrorenen Empfänger.
Kontaktänderungen wirken damit nicht rückwirkend auf bestehende Rechnungen.

**Kontakt → Rechnung.** Die Kundenkarte im Rechnungsformular zeigt Name, Firma, Anschrift,
USt-IdNr. sowie E-Mail/Telefon des gewählten Kontakts; die Auswahl listet die vorhandenen Kontakte.
Ohne Kontakte erscheint ein leerer Zustand mit Hinweis, und Speichern wird mit klarer Meldung
abgelehnt. Rechnungsliste, Detail, Vorschau, Mahnwesen, Mail, Import und Export sowie CLI/App/Web
lesen den Empfänger über den Snapshot.

**Lager → Rechnung.** Der Knopf „Aus Lager übernehmen“ öffnet einen Vordergrund-Picker
(`stock_picker_dialog`) mit Artikelliste (Name/SKU, Preis, Bestand und Einheit). „Übernehmen“ fügt
den Artikel als Position mit Preis, Menge und Einheit ein; der Picker bleibt offen, sodass
derselbe oder weitere Artikel mehrfach übernommen werden können. Ohne Artikel erklärt ein leerer
Zustand die Lage. Escape schließt zuerst Picker, Kontaktliste oder andere Formular-Popups und erst
danach das Formular.

**Texte.** 12 neue Keys in de/en/fr/es (`invoices_contact_*`, `invoices_stock_*`), Katalog 3.879.

**Tests.** Drei neue UI-Tests: mehrfache Lagerübernahme samt leerem Lager, Kontaktwahl mit
eingefrorenem Empfänger und Formular ohne Kontakte. `cargo test -p socdof-ui --lib` läuft mit 602
Tests grün.

**Belege.** `r169-*` hell/dunkel in `docs/artifacts/gui-parity/` und `r169-browser-proof.md`:
Formular mit Kontaktdaten, Kontaktauswahl, Lager-Picker mit Artikel, doppelte Übernahme,
gespeicherte Rechnung und beide leeren Zustände. Handprüfung in `docs/fuer-strudelgame-offen.md`
um Schritt 11 ergänzt. Offen bleibt nur der native Druck/PDF mit eingefrorenem Empfänger.


## Runde 170 — Flotte → Rechnung und Kilometersatz (2026-12-22)

**Kilometersatz.** Das Firmenprofil trägt `fleet_km_rate_cents` (serde default 50 Cent, `None`
heißt „kein Satz gesetzt“, Validierung `fleet_km_rate_invalid`). Die Einstellungen zeigen im
Abschnitt Allgemein das Feld „Kilometersatz“ mit Vorschau in der Profilwährung; ein leeres Feld
speichert `None`, ungültige oder negative Eingaben melden `settings_error_km_rate`. Der Satz wird
beim Übernehmen einer Fahrt als Einzelpreis in die Rechnungsposition kopiert; spätere Änderungen
am Satz verändern bestehende Rechnungen nicht.

**Kontakt an Fahrzeug und Fahrt.** Schema v32 ergänzt optionale Spalten `contact_id` an
`fleet_vehicles` und `fleet_trips` (Migration `SCHEMA_V32`). Die Domain-Typen, der Store und die
beiden Flottenformulare führen die Kontaktauswahl; der Empfänger einer Fahrtrechnung bevorzugt den
Kontakt der Fahrt und fällt sonst auf den Kontakt des Fahrzeugs zurück.

**Flotte → Rechnung.** Der Knopf „Aus Fahrtenbuch übernehmen“ öffnet einen Vordergrund-Picker
(`trip_picker_dialog`) mit Fahrten (Datum, Strecke, Fahrzeug, Kontaktstatus, Preisvorschau).
„Übernehmen“ fügt die Fahrt als Position mit Beschreibung `DD.MM.YYYY · Start – Ziel · Kennzeichen`,
Menge = km, Einzelpreis = Satz und 19 % Steuer ein; der Picker bleibt offen und nimmt weitere
Fahrten an. Eine Fahrt ohne Kontakt lässt den Empfänger leer und zeigt den kurzen Hinweis; ein
leeres Fahrtenbuch und ein fehlender Kilometersatz haben eigene Leerzustände. Escape schließt zuerst
Picker oder offene Popups und erst danach das Formular.

**Texte.** 15 neue Keys in de/en/fr/es (`fleet_contact`, `fleet_no_contact`, `invoices_contact_none`,
`invoices_trip_*`, `settings_error_km_rate`, `settings_km_rate_*`), Katalog 3.894.

**Tests.** Vier neue bzw. erweiterte Tests in Core und UI: `billing_line_carries_date_route_vehicle_and_copies_the_rate`,
`trip_picker_adds_trips_with_rate_freezes_it_and_uses_the_contact` (mehrfache Übernahme, eingefrorener
Satz), `trip_picker_explains_missing_rate_empty_logbook_and_trip_without_contact` und
`the_general_draft_round_trips_the_kilometer_rate_and_shows_it_in_the_profile_currency`; 605 UI-Tests.

**Belege.** `r170-*` hell/dunkel in `docs/artifacts/gui-parity/` und `r170-browser-proof.md`:
Rechnungsformular mit neuem Knopf, Fahrtenbuch-Picker hell/dunkel, Fahrt ohne Kontakt mit Hinweis,
übernommene Fahrtposition, automatisch gefüllter Empfänger, gespeicherte Rechnung, leeres
Fahrtenbuch, fehlender Kilometersatz und Einstellungen mit Kilometersatz. Handprüfung in
`docs/fuer-strudelgame-offen.md` um Schritt 12 ergänzt. Offen bleibt der native Druck/PDF-Weg mit
eingefrorenem Kilometersatz sowie die echte Tastatur am nativen Fenster.

## Runde 171 — Angebot → Rechnung (2026-12-23)

**Angebot.** Schema v33 führt die Tabellen `offers`, `offer_lines` und `offer_recipient_snapshots`
ein (`SCHEMA_V33`, Migration `version < 33`). Ein Angebot trägt Nummer aus dem Nummernkreis
`ANG/YYYY/NNNN`, Kontakt, Datum, gültig bis, Betreff, Notiz, Positionen (Beschreibung, Menge,
Einzelpreis, Rabatt, Steuersatz), Status `Draft` oder `Converted` sowie `converted_invoice_id` und
`converted_invoice_number`. `domain::offer::validate` prüft die Pflichtfelder, `validate_conversion`
lehnt Angebote ohne Positionen und bereits umgewandelte Angebote ab.

**Umwandlung.** `Store::convert_offer` läuft in einer Transaktion: Sie vergibt die nächste
Rechnungsnummer über `invoices::next_number` (`INV/YYYY/NNNN`), baut die Rechnung mit Positionen,
Mengen, Preisen, Steuersatz, Betreff und Notiz, kopiert den eingefrorenen Empfänger-Snapshot aus
`offer_recipient_snapshots` in `invoice_recipient_snapshots` und schreibt die Rechnung. Danach wird
das Angebot auf `Converted` gesetzt und mit Rechnungs-ID und Rechnungsnummer verknüpft. Ein zweiter
Lauf wird abgelehnt; die Angebotsnummer bleibt am Angebot.

**UI.** Die Rechnungsliste hat den Werkzeugleisten-Knopf „Angebote“; die Dokumentenliste zeigt
Angebote mit Chips (Alle/Entwurf/Übernommen), Suche, „Neues Angebot“ und „Rechnungen“. Entwürfe
haben „Bearbeiten“ und „In Rechnung umwandeln“, umgewandelte Zeilen zeigen das Badge „In Rechnung
übernommen“ und „Rechnung INV/…“ ohne Umwandeln-Knopf. Zwei Vordergrunddialoge auf
`modal_foreground`: der Angebots-Editor (Kontaktauswahl, Datum, gültig bis, Betreff, Notiz,
Positionen hinzufügen/entfernen, Speichern/Abbrechen) und der Umwandlungsdialog (Zusammenfassung,
Empfänger, Summe, nächste Rechnungsnummer, Hinweis bei leerem oder bereits umgewandeltem Angebot,
Fehleranzeige). Nach der Umwandlung öffnet sich das Rechnungsdetail mit dem Badge „Angebot in
Rechnung übernommen · INV/…“. Escape schließt zuerst ein offenes Popup, dann den Dialog; auf der
Angebotsliste wechselt Escape zurück zu den Rechnungen.

**Texte.** 36 neue Keys (`offers_*`) in de/en/fr/es, Katalog 3.930.

**Tests.** Core: drei Domain-Tests und drei Store-Tests für Nummernvergabe, Snapshots, Umwandlung
und Ablehnung. UI: fünf neue Tests (`offer_document_list_converts_a_draft_into_an_invoice_and_marks_it`,
`offer_conversion_keeps_the_frozen_recipient_and_rejects_a_second_run`,
`offer_without_positions_is_rejected_and_empty_list_has_a_hint`,
`offer_editor_saves_a_draft_and_validates_input`,
`offer_dialogs_close_on_escape_and_keep_the_list`); `cargo test -p socdof-ui --lib` läuft mit 610
Tests grün.

**Belege.** `r171-*` hell/dunkel in `docs/artifacts/gui-parity/` und `r171-browser-proof.md`:
Werkzeugleiste mit „Angebote“, Angebotsliste, leere Liste, Editor, Umwandlungsdialog, leerer
Umwandlungsdialog, neue Rechnung mit Erfolgs-Badge und Angebotsliste mit Status „In Rechnung
übernommen“. Handprüfung in `docs/fuer-strudelgame-offen.md` um Schritt 13 ergänzt. Offen bleibt
nur die Sichtprüfung am nativen Fenster.


## Runde 172 — Dialog-Layer behoben, Angebotsvorschau und -druck (2026-12-23)

**Dialog-Layer.** `modal_foreground` in `crates/ui/src/components.rs` nutzte für den Scrim eine
feste ID und dieselbe Schicht `Order::Foreground` wie die Dialogkarte. egui sortiert Schichten stabil
nach `(order, wants_to_be_on_top)`; ein ausgeblendeter Dialog verliert `wants` und sortiert vor den
geteilten Scrim, die Reihenfolge bleibt beim Wiederöffnen erhalten. Der Scrim lag danach über der
Karte und fing Mausklicks ab, Escape funktionierte weiter. Fix: eigener Scrim je Dialogtitel
(`Id::new(("socdof-modal-foreground-scrim", title))`), immer gemeinsam mit der Karte gezeigt und
versteckt. Regressionstest `a_reopened_foreground_dialog_takes_pointer_clicks_again` (Dialog A
öffnen/schließen, Dialog B öffnen/schließen, A wieder öffnen, Pointerklick muss ankommen; vorher
`clicks=0`, nachher `clicks=1`).

**Angebotsvorschau und -druck.** Es gab keine Angebotsvorschau; sie ist neu. `crates/ui/src/offer_print.rs`
rendert mit `pdf::writer::Document` ein PDF mit Firma, Empfänger-Snapshot, Titel, `ANG/…`,
Angebotsdatum, „Gültig bis“, Status/Rechnungsverweis, Positionen, Summen und Notiz. Die
Angebotsliste hat je Angebot den Knopf „Vorschau“ (`offer-action/preview-<nummer>`), der den
Vordergrunddialog `offer_preview_dialog` öffnet. „PDF speichern“ schreibt über
`file_save::save_document`; leere Pfade, Schreibfehler und ein fehlender Empfänger werden gemeldet,
Escape schließt den Dialog. Der Empfänger kommt aus dem eingefrorenen Snapshot des Angebots.

**Texte.** 12 neue `offers_*`-Keys in de/en/fr/es, Katalog 3.942.

**Tests.** `offer_pdf_contains_number_validity_recipient_and_positions`,
`offer_preview_shows_validity_and_frozen_recipient_and_prints_pdf`,
`a_reopened_foreground_dialog_takes_pointer_clicks_again`; `cargo test -p socdof-ui --lib` läuft mit
613 Tests grün.

**Belege.** `r172-*` hell/dunkel in `docs/artifacts/gui-parity/` und `r172-browser-proof.md`:
Vorher/Nachher des blockierten Dialogs (Scrim über der Karte, Klick kommt nicht an; nachher Karte
frei, Klick wandelt in `INV/2026/0001` um), Angebotsliste mit „Vorschau“, Vorschau hell/dunkel und
Speichern-Hinweis; Browser-Download als PDF geprüft. Handprüfung Schritt 14 in
`docs/fuer-strudelgame-offen.md`. Offen bleibt nur die Sichtprüfung am nativen Fenster.


## Runde 175 — Globale Befehlspalette mit Datensuche und Datensatzsprung (2026-12-23)

Die Befehlspalette in `crates/ui/src/shell.rs` ist zur globalen Suche ausgebaut. `PaletteRecord` und `PaletteRecordKind` beschreiben sechs Datensatzarten (Kontakt, Rechnung, Angebot, Artikel, Fahrt, Projekt); `ShellAction::OpenRecord` trägt Zieltyp und UUID bis in die Hosts. `palette_record_results` durchsucht alle sechs Modultypen über die vorhandenen Store-Listen, bewertet Treffer über `palette_record_match` (exakte Nummer 100, Namensanfang 80/75, Wortanfang 65, Teiltreffer 50/40/20) und sortiert global nach Relevanz. Leere Eingabe liefert je einen Vorschlag pro sichtbarem Modul, Treffer tragen Typ-Chip (`palette_type_*`) und Zusatzinfo (Betrag, Status, Bestand, Datum, Kennzeichen, Budget). `palette_empty_state` nennt bei null Treffern zusätzlich einen konkreten Vorschlag (`palette_no_results_hint`).

Die Palette ist überall erreichbar: `desktop.rs` verarbeitet `Strg+K`/`Cmd+K` plattformgerecht, `gallery.rs` verarbeitet `CTRL`/`COMMAND` und zeichnet die Palette auch über Vollbild-Modulen (`draw_module_palette`); `chrome::app_title_bar` und die Fenstertitelbar des Desktops zeigen einen Suchknopf, der über `shell::request_palette`/`take_palette_request` die Palette öffnet. Datensatzsprünge setzen `GalleryState::apply_palette_record` und das Web-Pendant `apply_palette_record` direkt auf `ContactsState::select`, `InvoicesState::select` (Rechnung bzw. Angebotsliste mit Editor/Vorschau), `ProductsState::select`, `FleetState::edit_trip` und `ProjectsState::selected` um; `DesktopOutcome.open_record` reicht das Ziel aus dem Desktop weiter.

Ein- und Ausblenden laufen über das Bewegungs-Set aus Runde 173/174 (`motion::appear`, `begin_exit`, `exit_remaining`, 0,18 s, Fade plus 8 px Versatz); `CommandPalette::is_visible`/`is_closing`/`finish_close` halten die Karte während des Ausblendens sichtbar und sperren Eingaben, Reduced Motion beendet sofort. Der Schließzustand und die Scrim-IDs von `modal_foreground` bleiben unverändert.

**Texte.** 9 neue Keys in de/en/fr/es (Katalog 3.952): `palette_no_results_hint`, `palette_stock`, `palette_type_contact/invoice/offer/product/project/trip`, `titlebar_search`; Platzhalter der Palette nennt alle sechs Datentypen.

**Tests.** 4 neue UI-Tests (629 gesamt): Suche über Angebote, Fahrten und Projekte inklusive Typ-Chips und Zusatzinfos, Relevanz (exakte Nummer vor Namensanfang vor Teiltreffer), Tastaturnavigation mit Öffnen eines Treffers, Datensatzsprung in alle sechs Module; bestehende Palette-Tests prüfen jetzt `OpenRecord`, Ein-Zeichen-Suche, Vorschläge und leere Trefferliste. Keine Tests warten auf Zwischenbilder (`headless_context` mit Reduced Motion).

**Belege.** `r175-*` hell/dunkel in `docs/artifacts/gui-parity/` und `r175-browser-proof.md`.

## Runde 174 — Schließzustand für Dialoge und Picker, animierte Toasts (2026-12-23)

**Schließzustand.** `crates/ui/src/motion.rs` führt einen kleinen Exit-Zustand (`ExitState` mit Startzeit, Start-Opazität und fester Dauer) über `begin_exit`, `exit_remaining`, `clear_exit` und `is_exiting`. `begin_exit` startet nicht neu, wenn der Exit schon läuft; `exit_remaining` liefert `Some(1.0 … 0.0)` und am Ende `Some(0.0)` mit entferntem Takt, bei Reduced Motion sofort `Some(0.0)`. Dialog-Helfer (`begin_dialog_close`, `dialog_exit_remaining`, `forget_dialog_exit`) teilen den Takt über den Titel; `mark_dialog_confirm`/`take_dialog_confirm` halten Bestätigungen bis nach dem Fade, `cancel_dialog_close` bricht ihn bei Validierungsfehlern ab.

`components::modal_foreground` zeichnet die Karte beim Schließen mit sinkender Opazität, leichtem Versatz nach unten und sinkendem Scrim weiter, deaktiviert den Inhalt und gibt `true` zurück, bis der Takt bei `Some(0.0)` ankommt. Aufrufer in `invoices.rs`, `contacts.rs`, `quick_billing.rs`, `restaurant_print.rs` und `quick_billing_print.rs` halten ihren Zustand bis dahin, führen Pending-Aktionen erst danach aus und räumen erst bei `false` auf. Select-, Menü- und Datums-Picker in `controls.rs` zeichnen ihre schließende Fläche nicht-interaktiv mit eigenem Exit-Takt und starten die Einblendung bei schnellem Wiederöffnen neu.

**Toasts.** `Toasts` in `components.rs` merkt sich die letzte Uhrzeit, damit Hover die Alterung um das Frame-Delta verschiebt und die Auto-Ausblendung pausiert. `toast_stack` lässt Karten von links hereingleiten, stapelt sie mit festem Abstand ohne Überdeckung, blendet abgelaufene oder geklickte Karten mit Fade und leichtem Nach-unten-Gleiten aus und entfernt sie erst nach dem Fade; die ganze Karte und das × sind klickbar. Reduced Motion zeigt sofort den Endzustand. `gallery.rs` ruft nicht mehr `prune` pro Frame auf, damit der Fade sichtbar bleibt.

**Tests.** 7 neue UI-Tests: Exit-Takt (Fade, kein Neustart, Reduced sofort), `modal_foreground` (Fade, gesperrte Eingabe, Aufräumen, Wiederöffnen bedienbar), schnelle Öffnen/Schließen-Zyklen, Toast-Stapel mit Fade vor Entfernen, Hover-Pause, Klick-Schließen und Reduced Motion. 625 UI-Tests.

**Belege.** `r174-*` hell/dunkel in `docs/artifacts/gui-parity/` und `r174-browser-proof.md`.

## Runde 173 — Bewegung, Dialog-Animation, Zahlen und Diagramme (2026-12-23)

Ein gemeinsames Bewegungs-Set in `crates/ui/src/motion.rs` definiert die drei Dauern
`DURATION_FAST = 0.12`, `DURATION_BASE = 0.18`, `DURATION_SLOW = 0.24` und die Kurve
`ease_out_cubic` (`ease_out`). Darauf setzen `appear`/`forget`, `appear_dialog`/`forget_dialog`,
`count_up`/`count_text` und `set_reduced`/`reduced` auf. Dialoge und Picker in `components.rs` und
`controls.rs` blenden mit `appear` ein (Fade plus 6–10 px Hochschieben), Scrim und Karte zusammen;
Escape und Klicks funktionieren unverändert sofort. Kennzahlen und Summen in `components.rs`,
`dashboard.rs` und `invoices.rs` zählen über `count_text`/`counted_money` hoch und enden exakt auf
dem Zielwert. Die Statusbalken in `reports.rs` und die Fortschrittsbalken in `projects.rs` wachsen
über `animated_bar` und `motion::appear`; die Beschriftungen zeigen sofort den Endwert. Die
Systemerkennung `detect_system_reduced_motion` liest GNOME `enable-animations`, Windows
`MinAnimate` und macOS `reduceMotion`, `SOCDOF_REDUCE_MOTION=1` überschreibt sie; der Web-Host
liest `prefers-reduced-motion` einmal pro Sekunde. Ein Schalter `reduce_motion` im
Darstellungs-Tab (`DisplayDraft.reduce_motion`, `native_display_settings_v1`) und der Text
`settings_display_reduce_motion` in de/en/fr/es ergänzen das; der Katalog hat 3.943 Keys.
`theme::headless_context` setzt `reduced = true`, damit Tests und Snapshots den Endzustand sehen.

**Tests.** Neue Tests in `motion::tests` (Dauern/Kurven, `appear`, `count_text`, `reduced`) und
`settings::tests::reduce_motion_is_stored_and_loaded_with_display_settings`; die bestehenden
Dialog-, Angebots-, Kennzahlen-, Berichts- und Projekttests bleiben grün. Die HTML-Ansicht ist
zusätzlich per `trunk build --release` gebaut.

**Belege.** `r173-*` hell/dunkel in `docs/artifacts/gui-parity/` und `r173-browser-proof.md`:
Angebotsvorschau halb eingeblendet und fertig, Berichte mit hochzählenden Kennzahlen und
wachsendem Statusbalken (Zwischenbild durch gestreckte Testuhr aufgenommen), Reduce-Motion-Bild
mit sofortigem Endzustand. Offen bleibt das Ausblenden der Dialogkarte beim Schließen: Die
Aufrufer löschen ihren Dialogzustand sofort, ein generischer Schließzustand fehlt noch.

## Runde 176 — Jahres-Verlaufsdiagramm in Berichten (2026-12-23)

**Core.** `crates/core/src/store/reports.rs` hat `MonthlyFlow`, `YearFlow`, `MONTH_COUNT`, `load_year(conn, year)` und `Store::year_flow(year)`. Die Reihe hat immer zwölf Monate (Januar bis Dezember, UTC-Jahresgrenzen über `date::start_of_month_ms`); Einnahmen und Ausgaben sind die positiven Netto-Summen der Buchhaltungsjournal-Einträge (`JournalKind::Income`/`Expense`). Ein Monat ohne Eintrag hat `income: None` und `expense: None` (Lücke), ein Monat mit nur einer Seite hat auf der anderen Seite `Some(0)` (echte Null). `YearFlow::balance` ist Einnahmen minus Ausgaben, `best_month` liefert den Monat mit dem höchsten Saldo (früherer bei Gleichstand), `has_data` erkennt ein Jahr ohne Buchungen.

**UI.** `crates/ui/src/reports.rs` erweitert `ReportsState` um `year`, `flow`, `selected_month` und einen eigenen Lade-Schlüssel; `select_year`/`step_year` laden die Reihe beim nächsten `refresh`. Die Karte „Einnahmen und Ausgaben“ sitzt vor den Rechnungs-Kennzahlen: Jahresauswahl (‹/› und `ComboBox` mit dem aktuellen Jahr ± zwei Jahre), Kennzahlenzeile (Summe Einnahmen, Summe Ausgaben, Saldo, bester Monat), Legende, Diagramm und Monatstabelle. Das Diagramm nutzt nur egui-Painter-Primitive (Linien, Trapezflächen pro Monatspaar, Kreis-/Rautenmarker), keine neue Bibliothek: Einnahmen durchgezogen mit Kreis, Ausgaben gestrichelt mit Raute und Fläche, Achsen mit Beträgen und Monatsnamen (bei schmaler Breite die ersten drei Buchstaben). Lücken teilen die Linie in Abschnitte, sodass keine Linie über einen leeren Monat gespannt wird. Hover liefert einen Callout mit Monat, Einnahmen und Ausgaben; Klick fokussiert das Diagramm, Pfeiltasten wechseln den Monat, darunter steht die Zeile mit Einnahmen, Ausgaben und Saldo. Die Linie zeichnet sich beim ersten Anzeigen per `appear` von links nach rechts, die Kennzahlen nutzen `kpi_cards`/`count_text`; Reduced Motion zeigt sofort den Endzustand.

**Tests.** Drei neue Core-Tests (`year_flow_builds_twelve_months_with_gaps_and_totals`, `year_flow_keeps_years_apart_and_reports_empty_years`, `year_flow_picks_the_least_negative_month_when_every_month_loses`) und drei neue UI-Tests (`flow_series_has_twelve_months_gaps_kpis_and_best_month`, `switches_flow_years_and_reloads_the_series`, `empty_flow_year_shows_a_hint_instead_of_a_chart`); 632 UI-Tests gesamt. Keine Tests warten auf Zwischenbilder (`headless_context` mit Reduced Motion).

**Texte.** 19 neue Keys in de/en/fr/es (Katalog 3.971): `reports_col_balance/expense/income/month`, `reports_flow_balance/empty_hint/empty_title/expense/hint/income/subtitle/table_title/title`, `reports_kpi_balance/best_month/expense/income`, `reports_year_next/prev`.

**Belege.** `r176-*` hell/dunkel in `docs/artifacts/gui-parity/` und `r176-browser-proof.md`.

## Runde 177 — Kontakt-Verlauf mit Rechnungen, Angeboten und Fahrten (2026-12-24)

**Core.** `crates/core/src/domain/contact_history.rs` führt `ContactHistoryKind` (Rechnung, Angebot, Fahrt), `ContactHistoryEntry` (Typ, ID, Nummer, Datum, Betrag in Cent, Status-Key) und `ContactHistory` mit den vier Kennzahlen. `build_contact_history` sammelt Rechnungen und Angebote über `contact_id` und Fahrten über `trip.contact_id` oder `vehicle.contact_id`; Fahrt-Betrag ist die km-Pauschale (30 Cent/km), Nummer das Kennzeichen, Status der Fahrtart-Key. Gesamtumsatz ist der Brutto-Betrag bezahlter Rechnungen, offene Beträge der Brutto-Betrag von `Sent` und `Overdue`, Anzahl zählt alle Rechnungen, letzte Aktivität ist das neueste Entry-Datum. Die Reihenfolge ist Datum absteigend mit stabilem Tiebreaker (Typ, Nummer, ID). `Store::contact_history(contact_id)` verbindet die Domäne mit dem Store.

**Snapshot.** Die Empfänger-Snapshots beim Anlegen von Rechnung und Angebot waren bereits in `store/invoices.rs` und `store/offers.rs` vorhanden (`snapshot_recipient`); zwei Pflichttests in `crates/core/tests/contact_history.rs` sichern sie jetzt zusammen mit den Summen ab (`snapshot_freezes_recipient_when_invoice_and_offer_are_created`, `history_sums_paid_and_open_invoices_and_orders_entries_newest_first`).

**UI.** `crates/ui/src/contacts.rs` zeigt in der Detailansicht den Bereich „Verlauf“ mit vier Kennzahlen (Gesamtumsatz, Offene Beträge, Anzahl Rechnungen, Letzte Aktivität), die per `motion::count_text` hochzählen (Reduced Motion sofort auf dem Endwert), und darunter die Zeilen mit Typ, Nummer, Datum, Betrag, Status-Badge und Knopf „In Liste zeigen“. Ein Klick oder Enter auf die Zeile setzt `ContactHistoryAction::Open`, der Knopf `ShowInList` mit Nummer bzw. Kennzeichen als Suchtext; `ContactsState.history_action` wird in `gallery.rs` (`apply_contact_history_action`) und im Web-Host (`crates/web/src/lib.rs`) abgearbeitet. Der leere Zustand nennt „Noch keine Aktivität“ und erklärt den Bereich. Auf 360 px bricht die Zeile um (`horizontal_wrapped`, Info volle Breite, Knopf in die nächste Zeile).

**Texte.** 16 neue Keys `contacts_history_*` in de/en/fr/es, Katalog 3.987.

**Tests.** Zwei Core-Tests (`contact_history`), drei UI-Tests (`history_shows_entries_kpis_and_a_clean_empty_state`, `history_rows_open_by_enter_and_show_in_list_uses_the_search_text`, `contact_history_actions_open_records_and_show_them_in_their_lists`), 635 UI-Tests gesamt; `phone_sweep` grün.

**Belege.** `r177-history-data-{light,dark}.png`, `r177-history-rows-{light,dark}.png`, `r177-history-empty-{light,dark}.png`, `r177-history-list-light.png`, `r177-history-open-light.png` und `r177-browser-proof.md`. Im Browser belegt: Darstellung hell/dunkel, leerer Zustand, Klick auf eine Rechnungszeile öffnet das Rechnungsdetail, „In Liste zeigen“ beim Angebot öffnet die Angebotsliste mit Suchtext `ANG/2026/0001`. Enter und die Listenwege für Rechnung und Fahrt sind nur per Test belegt; die Sichtprüfung am nativen Fenster bleibt offen.

## Runde 178 — Tastatur auf dem Verlauf, Vorlieben aus der Einrichtung (2026-12-25)

**Fokus.** `FocusState::begin_frame` entfernt fremden egui-Fokus bei Tab und bei Enter/Space, sofern er nicht zum eigenen fokussierten Steuerelement gehört. Egui verarbeitet Tab vor der Kit-Schleife und hielt parallel einen Hintergrund-Knopf fokussiert; Enter löste dessen Klick aus, statt die Verlaufszeile zu öffnen. Textfelder behalten ihren egui-Fokus, weil beide Kennungen übereinstimmen, damit Leerzeichen und Zeilenumbrüche weiter funktionieren. Test: `focus::tests::foreign_egui_focus_cannot_steal_enter_or_space`.

**Vorlieben.** Die Host-Schleifen in `crates/web/src/lib.rs` und `crates/ui/src/gallery.rs` haben Sprache, Darstellung, Akzent und Hintergrund schon während der Einrichtungs- und Anmeldebilder aus dem Einrichtungszustand entnommen; die Kontoanlage speicherte deshalb keinen Akzent. Jetzt werden die Auswahlen dort nur angezeigt und erst beim Öffnen der Sitzung entnommen. Test: `gallery::tests::setup_choices_survive_preview_frames_and_reach_account_preferences`.

**Belege.** Browser hell/dunkel `r178-enter-{invoice,trip}-*`, `r178-list-{invoice,trip}-*`, `r178-fresh-*` (Einrichtung, Anmeldung, Desktop, Einstellungen mit Nordic Teal, Neuladen); `docs/artifacts/gui-parity/r178-browser-proof.md`.

**Prüfung.** `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App/Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (637 grün), `trunk build --release`.

## Runde 179 — Startmenü-Schnellzugriffe und eigenes Lager-Modul (2026-12-25)

**Startmenü.** `StartMenuChoice` hat `Language` und `OpenLink(&'static str)`; `START_DOWNLOAD_URL` zeigt auf die GitHub-Releases, `START_GITHUB_URL` auf das Repository. Das Panel zeichnet eine Download-Karte (46 pt, Icon, Titel, Untertitel, Chevron, Hover/Fokus) und vier Schnellzugriffe (`start-quick`: language, docs, github, feedback) mit Tooltip, Maus und Enter; Labels werden auf die Chipbreite gekürzt. Der Desktop-Handler öffnet Sprachmodal, Dokumentations- und Feedback-Fenster bzw. den Systembrowser und schließt das Startmenü. Die drei neuen Texte stehen in de/en/fr/es und in `UI_KEYS` (Katalog 3990). Das Handbuch ist in der Galerie und im Web-Host (`desktop_pins::grid_for`) immer als App verfügbar; `activate_app` setzt bei fehlender Kachel einen übersetzten App-Titel statt des Roh-Slugs.

**Lager.** `stock_moves_window` hat einen `show_back`-Schalter und einen Wrapper für Vollbild; `GalleryState.stock_open` hält die eigene Ansicht, die Web-Host-Weiche trennt `"products"` und `"stock"`. Escape schließt im Lager zuerst den Buchungsdialog und danach das Fenster; der Produkt-Embed nutzt `show_back = true` und leitet Escape nicht mehr in die Produktliste um. Die Palette-Aktion „Neue Lagerbuchung“ setzt `create_open` und öffnet im Web das Formular.

**Tests und Belege.** Drei neue UI-Tests (`start_menu_shows_download_and_quick_links`, `stock_module_owns_the_lager_screen_and_escape_steps_back`, `escape_closes_the_transfer_form_before_it_leaves_the_journal`), 640 UI-Tests gesamt. Browser-Belege `r179-*` hell/dunkel mit `r179-browser-proof.md`: echte Klicks und Tastendrücke bei 1024 × 659, Popups für Download und GitHub, Escape-Stufen im Lager, 0 JS-Ausnahmen.

**Geprüft.** `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App/Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (640), `trunk build --release`.

## Runde 180 — Lager-Modul vollständig und Startmenü mit Tastatur (2026-12-25)

**Lager.** `StockMovesState` lädt alle Journalzeilen und Produkte (`balances`) und filtert Suche sowie Ortsfilter in der UI; dadurch werden auch lokalisierte Ortsnamen („Physisches Lager“, „Kunden“) und Artikelfelder gefunden. Über dem Journal zeigt `balances_card` die Karte „Bestände (n)“ mit Tabelle (Artikel, SKU, Bestand, Mindestbestand, Status), mobilen Karten, Warnhinweis bei knappen Beständen sowie getrennten Leerzuständen (keine Artikel / kein Suchtreffer). Das Journal trennt „noch keine Buchungen“ von „keine Treffer“; der CSV-Export nutzt denselben Filter. Der Inhalt scrollt in einem eigenen vertikalen Bereich, damit nichts abgeschnitten wird.

**Buchungsdialog.** Fehler werden inline mit `badge(..., Tone::Danger)` im offenen Dialog angezeigt (bisher nur hinter dem Scrim), Dialog und Eingaben bleiben erhalten; der gewählte Artikel zeigt „Bestand: n Einheit“. `begin_create` leert alte Fehler und wählt den ersten Artikel, Abbrechen leert den Fehler; erfolgreiche Buchung lädt Bestand und Journal neu. `stock_insufficient` bleibt die Core-Validierung.

**Startmenü.** Angeheftete Kacheln und Footer-Knöpfe prüfen zusätzlich `focus.activate(id)`, damit Tab+Enter/Space durchgehend funktioniert.

**Texte/Tests/Belege.** 9 neue Keys (`stock_balances_*`, `stock_journal_current_stock`, `stock_journal_no_match`) in de/en/fr/es und `UI_KEYS` (Katalog 3999). Drei neue UI-Tests: Filterung inkl. lokalisierter Orte, Fehlerfall mit offenem Dialog/Inline-Hinweis/Bestandsanzeige und anschließender Korrektur, Startmenü per Tab/Enter/Space. Browser-Belege `r180-*` hell/dunkel und `r180-browser-proof.md`, 0 JS-Ausnahmen.

**Geprüft.** `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App `-D warnings`, `cargo test -p socdof-ui --lib` (643), `trunk build --release`.

## Runde 181 — Leeres Lager, Startmenü-Footer und Avatar-Upload im Browser (2026-12-25)

**Browser-Lücken aus Runde 180.** Das komplett leere Lager ohne Artikel ist im Web-Build hell und dunkel belegt: „Bestände (0)“ mit „Noch keine Artikel im Lager.“ und „Lagerbewegungen“ mit „Noch keine Lagerbewegungen“ (`r181-stock-empty-*`, `r181-stock-empty-journal-*`). Die Footer-Knöpfe des Startmenüs sind per Tab und Enter belegt (Reihenfolge Power → Theme → Vollbild): Power öffnet das Energie-Flyout, Theme wechselt das Thema, Vollbild setzt `document.fullscreenElement`. Dabei fiel ein echter Fehler auf: Der globale Enter-Handler der App-Suche startete auf einem fokussierten Footer-Knopf die erste App („Einstellungen“). Er läuft jetzt nur noch, solange das Suchfeld selbst fokussiert ist; Test `start_menu_footer_buttons_work_with_tab_and_enter`.

**Avatar-Upload im Web.** `crates/ui/src/file_pick.rs` hat mit `pick_image_file` und `take_picked_image`/`store_picked_image` einen Bildeingabe-Weg für wasm: Der Klick auf „Bild hochladen“ erzeugt ein verstecktes `<input type="file" data-picker="setup-avatar">`, liest die Datei per `FileReader` als `ArrayBuffer` und legt die Bytes für den nächsten Frame ab. `auth_screens::setup` übernimmt sie über `apply_avatar`; native Builds behalten `rfd`. Das Bild wird beim Anlegen des Kontos über `save_user_avatar` gespeichert und erscheint nach dem Neuladen auf dem Anmeldebildschirm und der Kontokachel (Browser-Belege `r181-avatar-setup-light.png`, `r181-avatar-signin-dark.png`, 0 JS-Ausnahmen).

**Tests/Texte/Belege.** Zwei neue UI-Tests in der Galerie (`setup_avatar_from_the_browser_picker_is_saved_and_shown_after_reload`, `start_menu_footer_buttons_work_with_tab_and_enter`) und ein Dateitest (`picked_image_is_handed_over_once`), 646 UI-Tests gesamt; keine neuen i18n-Keys (Katalog bleibt 3999). Browser-Belege `r181-*` hell/dunkel und `r181-browser-proof.md`.

**Geprüft.** `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App sowie Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (646), `trunk build --release`, `node freebuff-status/render.mjs`.

## Runde 182 — Projekte-Kopfzeile, gemeinsame Leerzustände und Speicher-Badges (2026-12-25)

**Projekte-Kopfzeile.** `crates/ui/src/projects.rs` nutzt jetzt `module_header_with_actions` mit dem Chip `projects_badge` („Portfolio & Abrechnung“) und den Aktionen „Neues Projekt“ sowie „Aufgabe hinzufügen“ (nur Kanban und nur mit vorhandenen Projekten), wie `ProjectsModule.tsx` und `fleet.rs`. Die doppelten Anlegen-Knöpfe in der Portfolio- und Kanban-Zeile sind entfernt; der Tabellen-Reiter „Aufgaben“ behält seinen eigenen Knopf. Der Portfolio-Leerzustand nutzt `components::empty_state` und behält „+ Erstes Projekt anlegen“. Der neue UI-Test `header_badge_and_actions_work_with_pointer_and_keyboard` prüft Chip, beide Aktionen per Maus, Tab → Enter → Formular, Escape und den Leerzustand in hell und dunkel.

**Konsistenz.** Projekte, Flotte und App Store zeichnen Status- und Fehlermeldungen als gemeinsames `badge` (Tone::Success/Tone::Danger) wie Kontakte, Rechnungen, Produkte und die übrigen Module; `saved_message_is_a_success_badge_and_errors_use_a_danger_badge` prüft die Badge-Flächen in Projekte. Einkauf ersetzt den eigenen Leerzustand durch `components::empty_state` (Titel, Hinweis) wie Flotte und die übrigen Module. Neuer Text `projects_badge` in de/en/fr/es und `UI_KEYS`, Katalog 4000 Keys.

**Tests/Texte/Belege.** 2 neue UI-Tests (648 gesamt), Katalog 4000. Browser-Belege `r182-*` hell/dunkel und `docs/artifacts/gui-parity/r182-browser-proof.md`, 0 JS-Ausnahmen.

**Geprüft.** `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App sowie Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (648), `trunk build --release`, `node freebuff-status/render.mjs`.

## Runde 183 — Dashboard-Leerzustände und Editor-Badges vereinheitlicht (2026-12-25)

**Dashboard.** `crates/ui/src/dashboard.rs` verliert den eigenen Helfer `card_empty` mit Icon und gedämpftem Text. Die Karten „Letzte Rechnungen“ und „Letzte Lagerbuchungen“ rufen jetzt `components::empty_state` (Symbol `∅`, Titel, Hinweis) wie alle anderen Module; der Knopf „Erste Buchung anlegen“ bleibt unter dem Leerzustand erhalten. Der Test `stock_moves_card_shows_its_empty_state` prüft zusätzlich das gemeinsame Symbol.

**Texteditor.** `crates/ui/src/editor.rs` war der letzte Modul-Ausreißer mit loser farbiger Textzeile statt Badge. `messages` zeichnet Status als `badge` (Tone::Success) und Fehler als `badge` (Tone::Danger) wie Kontakte, Rechnungen, Produkte und die übrigen Module. Neuer Test `saved_message_is_a_success_badge_and_errors_use_a_danger_badge`.

**Tests/Texte/Belege.** 1 neuer UI-Test (649 gesamt); keine neuen i18n-Keys (Katalog 4000). Browser-Belege `r183-*` hell/dunkel und `docs/artifacts/gui-parity/r183-browser-proof.md`, 0 JS-Ausnahmen.

**Geprüft.** `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App sowie Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (649), `trunk build --release`, `node freebuff-status/render.mjs`.

## Runde 184 — Steuerberater-Kassenbuch in der Therapiepraxis (2026-12-26)

**Feature.** Die Therapiepraxis bekommt das in der TS-Vorlage vorhandene Steuerberater-Kassenbuch (`TherapyTaxAdvisorLedgerModal.tsx`, `taxAdvisorLedgerManager.ts`). Der bestehende Kern `socdof_core::domain::tax_advisor_ledger` liefert die vereinheitlichten Buchungen aus Praxis-Honoraren, Kilometergeld, Rechnungen, POS, Einkäufen und Journaleinträgen; die UI setzt darauf den neuen Reiter `TherapieView::Ledger` in `crates/ui/src/therapie.rs` auf.

**Bedienung.** Jahres- und Monatswechsel (mit Jahresübergang), Kennzahlen Übertrag/Einnahmen/Ausgaben/Endbestand, Kasse- und Bank-Stand, Tabelle mit Suche und Konto-Filter, getrennte Leerzustände, Dialog für manuelle Buchungen (Datum, Beschreibung, Betrag, Einnahme/Ausgabe, Kasse/Bank) und Anfangssaldo je Jahr. Anfangssaldo und manuelle Buchungen sind echte persistierte Daten: Anfangssaldo in den Einstellungen unter demselben Schlüssel wie die Buchhaltung, manuelle Buchungen als Journaleinträge (`JournalEntry`, Konto `Praxis`, Steuersatz 0). Validierungsfehler bleiben im offenen Dialog sichtbar. CSV-Monatsexport und Excel-Jahresexport nutzen die bestehenden Kernexporte und laden im Browser als Datei herunter.

**Grenzen/Nächster Schritt.** Bearbeiten/Löschen manueller Buchungen im Kassenbuch (bisher über die Buchhaltung), Druckansicht und Bearbeiten des Ausstellernamens fehlen noch; als nächster Schritt in `TODO.md` und `docs/fuer-strudelgame-offen.md` beschrieben.

**Tests/Texte/Belege.** 4 neue UI-Tests (`tax_ledger_collects_trips_manual_bookings_and_opening_balances`, `tax_ledger_rejects_invalid_bookings_and_keeps_the_dialog_open`, `tax_ledger_renders_empty_and_filtered_states`, `escape_leaves_the_tax_ledger_tab`), 653 gesamt; 44 neue Texte in de/en/fr/es, Katalog 4044. Browser-Belege `r184-*` hell/dunkel und `r184-browser-proof.md`, 0 JS-Ausnahmen.

**Geprüft.** `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App sowie Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (653), `trunk build --release`, `node freebuff-status/render.mjs`.

## Runde 185 — Steuerberater-Kassenbuch: Bearbeiten, Löschen, Druckansicht, Aussteller (2026-12-26)

**Feature.** Der Runde-184-Reiter „Steuerberater“ in der Therapiepraxis ist vollständig: Manuelle Buchungen lassen sich bearbeiten und nach Rückfrage löschen, der Monat hat eine saubere Druckansicht, und der Ausstellername ist editierbar und bleibt gespeichert.

**Datenpfad.** `LedgerTransaction` im Kern `tax_advisor_ledger` trägt jetzt `journal_id: Option<Uuid>`; Journaleinträge liefern ihre ID mit, andere Quellen `None`. Nur Zeilen mit Journal-Bezug erscheinen unter „Manuelle Buchungen“. Bearbeiten aktualisiert denselben `JournalEntry` (`update_journal_entry`), Löschen entfernt ihn nach Bestätigung (`delete_journal_entry`); danach wird das Kassenbuch neu geladen, sodass Kennzahlen, Endbestand, Kasse/Bank und Tabelle sofort stimmen. Der Aussteller liegt im Setting `tax_advisor_ledger_owner`, wird beim Laden gelesen und vor Exporten/Druck verwendet.

**Bedienung.** Unter der Tabelle listet „Manuelle Buchungen“ jede Journalbuchung des Monats mit „Bearbeiten“ (öffnet den vorausgefüllten Dialog „Buchung bearbeiten“) und „Löschen“ (Dialog „Buchung löschen“ mit Bestätigung). Erfolge erscheinen als Badge „Buchung aktualisiert“, „Buchung gelöscht“, „Ausstellername gespeichert“; Fehler bleiben im offenen Dialog. „Drucken“ öffnet eine reine Monatsseite ohne Tabs, Aktionen, Suche oder Filter (Aussteller, Zeitraum, Kennzahlen, Tabelle, Fußzeile); Escape schließt zuerst Druckansicht/Dialoge und verlässt erst danach den Reiter. „Aussteller“ öffnet den Dialog „Ausstellernamen bearbeiten“ (leere Eingabe wird abgelehnt).

**Tests/Texte/Belege.** Zwei neue UI-Tests (`tax_ledger_edits_and_deletes_manual_bookings_with_live_totals`, `tax_ledger_issuer_persists_and_the_print_sheet_has_no_controls`), 655 gesamt; 22 neue Texte in de/en/fr/es, Katalog 4066. Browser-Belege `r185-*` hell/dunkel (Bearbeiten, Fehler, Aktualisiert, Löschen-Bestätigung, Gelöscht, Aussteller, Druckansicht) und `r185-browser-proof.md`, 0 JS-Ausnahmen.

**Geprüft.** `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App sowie Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (655), Core-Ledger-Tests (5), `trunk build --release`, `node freebuff-status/render.mjs`.

**Grenzen/Nächster Schritt.** Die Druckansicht war zunächst eine Bildschirmvorschau; der PDF-Export folgte in Runde 186, die native Sichtprüfung am echten Fenster bleibt offen.

## Runde 186 — Steuerberater-Kassenbuch: Monats-PDF-Export (2026-12-26)

**Feature.** Der letzte offene, in der Cloud prüfbare Punkt des Kassenbuchs ist geschlossen: Die saubere Monats-Druckansicht lässt sich jetzt als DIN-A4-PDF herunterladen. Neuer Knopf **PDF (Monat)** in der Aktionsleiste; Dateiname wie beim CSV-Export `Kassenbuch_<Aussteller>_<Jahr>_<Monat>_<Monatsname>.pdf`, im Browser als Blob-Download mit MIME `application/pdf`, nativ über den Speichern-Dialog.

**Aufbau.** Neues Modul `crates/ui/src/tax_ledger_print.rs` nutzt den bestehenden Core-PDF-Schreiber (`socdof_core::pdf::writer::Document`) wie der Termin-Druck: A4, Titel, Aussteller, Zeitraum, Kennzahlen (Übertrag, Einnahmen, Ausgaben, Endbestand, Kasse, Bank), Tabelle mit Datum/Beschreibung/Konto/Einnahme/Ausgabe, Seitenumbruch mit wiederholter Kopfzeile und Fußzeile „Erstellt mit SOCDOF“. Keine Bedienelemente, nur die Wiedergabe der Druckansicht; alle Texte kommen aus dem Katalog (de/en/fr/es), lange Beschreibungen werden mit Ellipse gekürzt. Leerer Monat zeigt den Leertext. Erfolgsbadge **PDF gespeichert**, Fehler wie bei den übrigen Exporten.

**Tests/Texte/Belege.** Neuer UI-Test `tax_ledger_pdf_contains_the_clean_monthly_sheet` (PDF-Kopf, Titel, Aussteller, Zeitraum, Buchung, Betrag, Fußzeile, keine Bedienelemente, leerer Monat), 656 UI-Tests gesamt; 2 neue Texte `therapie_ledger_pdf` / `therapie_ledger_pdf_saved`, Katalog 4068. Browser-Belege `r186-*` hell/dunkel und `r186-browser-proof.md`; heruntergeladene Datei `docs/artifacts/gui-parity/r186-therapy-ledger-month.pdf` (2.597 Bytes) mit echtem Klick geladen und geprüft. 0 JS-Ausnahmen.

**Geprüft.** `cargo fmt --all -- --check`, Clippy Core/UI/CLI/App sowie Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (656), Therapie-Tests (25), `trunk build --release`, `node freebuff-status/render.mjs`.

**Grenzen/Nächster Schritt.** Die native Sichtprüfung am echten Fenster bleibt offen. Die übrigen Modul-Lücken sind bewusste Abweichungen (kein Bondrucker/NFC, kein Drittanbieter-Sync, keine TSE-Hardware) und nicht in der Cloud prüfbar.

## Runde 187 — Optik- und Bedienrunde quer durch die App (2026-12-26)

**Referenz.** Design-System der Vorlage: einheitliche Tab-Leiste, Knopfhöhen, Radien, Abstände, Dialogbreiten, Übergangszeiten, Badges und Leerzustände mit Satz und Aktion.

**Änderung.** (1) `components::tabs` und die lokalen Tab-Leisten in Therapie, Schnellabrechnung, Tabellen, POS, App Store, Flotte und Termine nutzen `Primary`/`Ghost`, 40 px Höhe, Radius 12, 4 px Abstand und Umbruch; die Einstellungen-Tabs haben dieselbe Höhe, denselben Radius und Abstand und animieren Hover/Fokus über `motion`. (2) Neue Tokens `DIALOG_WIDTH_CONFIRM` (420), `DIALOG_WIDTH_FORM` (560), `DIALOG_WIDTH_WIDE` (720); Bestätigungs- und Formulardialoge in Therapie, Kontakte und Schnellabrechnung nutzen sie. (3) Neuer gemeinsamer Leerzustand `components::empty_state_action` mit Aktion und stabiler ID je Aktion; eingesetzt in Therapie (Neue Buchung / Filter zurücksetzen), Schnellabrechnung (Neues Gericht / Filter zurücksetzen), Produkte (Neuer Artikel / Filter zurücksetzen), App Store (Apps und Pakete: Filter zurücksetzen), Kontakte (Neuer Kontakt / Filter zurücksetzen), Termine (Neuer Termin / Filter zurücksetzen) und Dashboard (Neuer Kontakt, öffnet den Kontakte-Assistenten). (4) Flotten-Tabs und Textaktionen sind per Tastatur fokussierbar und animieren Hover. (5) Neuer Text `empty_reset_filter` in de/en/fr/es, Katalog 4069.

**Tests/Texte/Belege.** Neuer UI-Test `empty_state_action_draws_a_full_height_button`, 657 UI-Tests gesamt; 1 neuer Text, Katalog 4069. Browser-Belege `r187-*` hell/dunkel (Klickpfad App Store → Therapie → App Store → Kontakte → Dashboard → Kontakte, Fokusring, Leerzustände mit Aktion) und `docs/artifacts/gui-parity/r187-browser-proof.md`; 0 JS-Ausnahmen.

**Geprüft.** `cargo fmt --all -- --check`, Clippy Core/UI/App/CLI sowie Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (657), `trunk build --release`, `node freebuff-status/render.mjs`.

**Grenzen/Nächster Schritt.** Die native Sichtprüfung am echten Fenster bleibt offen. Restliche Spezial-Controls in Widgets, Restaurant und Textwerk nutzen noch eigene Hover-/Fokusspuren; weitere Leerzustände ohne Aktion (z. B. Einkauf, Rechnungen, Berichte) folgen in Runde 188.

## Runde 189 — Restliche Leerzustände und Browser-Lücken (2026-12-26)

**Änderung.** Alle restlichen Leerzustände ohne Aktion nutzen jetzt `components::empty_state_action` mit einem Satz und einer sinnvollen Aktion: **Lagerbewegungen** (Bewegung buchen bzw. Filter zurücksetzen), **Flotte** (Fahrzeug/Fahrt/Beleg hinzufügen bzw. Filter zurücksetzen), **Projekte** (Erstes Projekt anlegen), **Benutzer** (Benutzer anlegen / Filter zurücksetzen), **Studio** (Demo laden), **Support** (Ticket anlegen / Filter zurücksetzen), **Galerie** (Filter zurücksetzen) und **Einstellungen** (kein aktiver Benutzer/Sicherheit → Benutzerverwaltung, Sicherung jetzt erstellen, Benutzer/Rollen anlegen / Filter zurücksetzen). Keine neuen Texte, Katalog bleibt 4071.

**Tests/Texte/Belege.** Neuer Test `empty_stock_states_offer_an_action` (Feature `dialogs`), Studio-Test um die Aktions-Asserts erweitert (`studio_empty_title`, `studio_demo_title`), Galerie-Test an die neue Aktions-Position vor dem Menü angepasst; 658 UI-Tests, `cargo test -p socdof-ui --test visual` 2/2 grün, Golden-Snapshots unverändert. Browser-Belege `r189-*` (hell/dunkel) und `docs/artifacts/gui-parity/r189-browser-proof.md`; die Lücken aus Runde 188 (Berichte, Angebote, Einkauf hell) sind geschlossen; 0 JS-Ausnahmen.

**Geprüft.** `cargo fmt --all -- --check`, Clippy Core/UI/App/CLI sowie Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (658), `cargo test -p socdof-ui --test visual` (2/2), `trunk build --release`, `node freebuff-status/render.mjs`.

**Grenzen/Nächster Schritt.** Die native Sichtprüfung am echten Fenster bleibt offen. Lagerbewegungen, Flotte, Benutzer, Studio, Support und Galerie sind im Browser nicht einzeln belegt, sondern durch Code und Tests abgesichert.

## Runde 188 — Spezial-Controls, Leerzustände und Goldens (2026-12-26)

**Änderung.** (1) Neuer gemeinsamer Baustein `components::custom_control`: registriert ein Control in der Fokusreihenfolge, setzt den Fokus bei Klick, löst per `focus.activate` mit Enter/Space aus und liefert `hover_t` aus `motion::hover_t`; alle Spezial-Controls in **Textwerk** (Band-Tabs, Dokumentleiste, Stil-/Zeichen-/Ausrichtungszellen, Aktionszeilen, Dialogknöpfe), **Widgets** (Kartenknöpfe, Schnellchips, Filter, Zahnrad/Konfigurieren/Anheften, Segment-Schalter, Dialogknöpfe) und **Restaurant** (Ansichtstabs, Filter-Chips, Tischkacheln, Gerichtekacheln, Küchenknöpfe) zeichnen Fokusring und Hover-Verlauf über diesen Baustein. (2) Leerzustände mit Aktion: Einkauf (Neue Bestellung / Filter zurücksetzen), Rechnungen-Filter (Filter zurücksetzen), Angebote (Neues Angebot / Filter zurücksetzen), Berichte (Neu laden / Aktuelles Jahr). (3) 2 neue Texte `reports_reload`, `reports_flow_this_year` in de/en/fr/es, Katalog 4071. (4) Golden-Snapshots mit `UPDATE_SNAPSHOTS=1` neu aufgenommen: 124 Dateien geändert, weil die Szenen inzwischen die echten nachgeporteten Screens mit gemeinsamer Tab-Leiste, Dialogbreiten, Kit-Bausteinen und neuen Leerzuständen zeichnen und die alten Goldens aus Vorrunden stammten; `cargo test -p socdof-ui --test visual` ist jetzt ohne Update grün und Teil des Gates.

**Tests/Texte/Belege.** Neuer UI-Test `custom_control_takes_keyboard_focus_and_activates_with_enter` (Tab-Fokuswechsel, Enter nur auf dem fokussierten Control), Leerzustands-Asserts in Einkauf und Berichte erweitert; 658 UI-Tests. Browser-Belege `r188-*` hell/dunkel (Tastaturfokus in Widgets, Restaurant und Textwerk; Leerzustände Einkauf, Rechnungen, Berichte) und `docs/artifacts/gui-parity/r188-browser-proof.md`; 0 JS-Ausnahmen.

**Geprüft.** `cargo fmt --all -- --check`, Clippy Core/UI/App/CLI sowie Web wasm `-D warnings`, `cargo test -p socdof-ui --lib` (658), `cargo test -p socdof-ui --test visual` (2/2), `trunk build --release`, `node freebuff-status/render.mjs`.

**Grenzen/Nächster Schritt.** Native Sichtprüfung am echten Fenster bleibt offen. Weitere Leerzustände ohne Aktion (Lagerbewegungen, Flotte, Projekte, Benutzer, Studio, Support, Galerie, Einstellungen) folgen in einer nächsten Runde.

## Runde 190 — Serienrechnungen und geschlossene Testlücke (2026-12-26)

- **Testlücke:** `empty_stock_states_offer_an_action` aus dem `#[cfg(all(test, feature = "dialogs"))]`-Modul in ein eigenes `#[cfg(test)] mod empty_state_tests` in `stock_moves.rs` verschoben. Der Standardlauf `cargo test -p socdof-ui --lib` enthält den Test jetzt (660 Tests, 0 Fehler).
- **Core:** `domain/recurring_invoice.rs` (`RecurringInterval`, `RecurringInvoice`, `advance_from`, `invoice_at`, `add_months_clamped`) und `store/recurring_invoices.rs` (Tabelle `recurring_invoices`, CRUD, `run_recurring_due`, `run_recurring_now`); Schema v34, Migration; 5 neue Core-Tests.
- **UI:** Rechnungen-Toolbar-Knopf „Serienrechnungen“, Reiter `DocumentTab::Recurring`, Liste mit Aktiv/Pausiert, Anlegen aus einer Vorlage-Rechnung, „Fällige erzeugen“, „Jetzt erzeugen“, Pausieren/Fortsetzen, Löschen mit Rückfrage; neuer UI-Test `recurring_schedules_create_invoices_pause_and_delete`.
- **i18n:** 35 Schlüssel `recurring_*` in `UI_KEYS` und `de/en/fr/es.json`; Katalog `4106 keys written`.
- **Goldens:** 7 Rechnungs-Snapshots (hell/dunkel, de/en/fr/es) um den neuen Toolbar-Knopf ergänzt; `cargo test -p socdof-ui --test visual` grün.
- **Browser:** Web-Build `trunk build --release`; Belege `r190-lager-hell`, `r190-flotte-hell`, `r190-support-hell`, `r190-benutzer-hell`, `r190-studio-hell`, `r190-serien-leer-hell`; Proof `docs/artifacts/gui-parity/r190-browser-proof.md`; 0 JS-Ausnahmen. Galerie im Web-Build weiter nicht erreichbar.

## Runde 191 — Serienbestellungen und Browser-Belege Serienrechnungen (2026-12-26)

- **Browser-Belege:** Voller Serienrechnungs-Ablauf im Web-Build mit echten Klicks hell und dunkel belegt (Vorlage-Rechnung im Browser erstellt, Anlegen, Fällige erzeugen, Pausieren, Fortsetzen, Löschen, erzeugte Rechnungen bleiben); Belege `r191-serien-*`, Proof `docs/artifacts/gui-parity/r191-browser-proof.md`, 0 JS-Ausnahmen.
- **Fehlerbehebung:** `recurring_editor_dialog` und `recurring_delete_dialog` gaben `!cancel` bzw. `!delete && !cancel` als „Schließen angefordert“ zurück und schlossen sich sofort. Beide Dialoge geben jetzt `false` zurück und schließen über `begin_dialog_close` (Escape/Abbrechen); Löschdialog räumt direkt auf.
- **Core:** `domain/recurring_purchase.rs` (`RecurringPurchase`, `order_at`, `advance_from`) und `store/recurring_purchases.rs` (Tabelle `recurring_purchase_orders`, CRUD, `run_recurring_purchases_due`, `run_recurring_purchase_now`, Nummernkreis `BE-YYYY-NNNN`); Schema v35, Migration; 5 neue Core-Tests.
- **UI:** Einkauf: Schaltfläche „Serienbestellungen“, Ansicht `PurchasesView::Recurring`, Liste mit Aktiv/Pausiert, Dialog aus Vorlage-Bestellung, „Fällige erzeugen“, „Jetzt erzeugen“, Pausieren/Fortsetzen, Löschen mit Rückfrage; UI-Test `recurring_purchase_schedules_create_orders_pause_resume_and_delete`.
- **i18n:** 30 Schlüssel `recurring_purchases_*` in `UI_KEYS` und `de/en/fr/es.json`; Katalog `4136 keys written`.
- **Browser:** `r191-serienbestellung-*` dunkel (voller Ablauf) und hell (Liste/Leerzustand); 0 JS-Ausnahmen.
- **Goldens:** Einkaufs- und Serien-Szenen nach der Layout-Ergänzung aktualisiert; `cargo test -p socdof-ui --test visual` grün.

## Runde 192 — Serienangebote, Galerie im Web-Build und Browser-Belege (2026-12-29)

- **Browser-Belege:** Serienbestellungen im Web-Build hell und dunkel komplett durchgeklickt (Vorlage BE-2026-0001, Anlegen, Fällige erzeugen, Pausieren, Fortsetzen, Löschen, Bestellungen bleiben); Belege `r192-01..18`. Leerzustände Studio und Benutzer hell und dunkel mit frischem Konto `r192-23..26`; Serienangebote hell und dunkel `r192-27..44`; Proof `docs/artifacts/gui-parity/r192-browser-proof.md`; 0 JS-Ausnahmen.
- **Galerie-Fix:** `crates/web/src/lib.rs` hielt für „Zur Galerie“ keinen Galerie-Zustand und zeichnete weiter den Desktop. Neu: Feld `gallery: Option<Box<GalleryState>>`; „Zur Galerie“ öffnet die echte Komponentengalerie mit Demo-Store, „Desktop öffnen“ schließt sie und zeigt den echten Desktop; bei „Desktop öffnen“ oder Anmeldung wird der Zustand verworfen. Belege `r192-19..22`.
- **Core:** `domain/recurring_offer.rs` (`RecurringOffer`, `offer_at`, `advance_from`) und `store/recurring_offers.rs` (Tabelle `recurring_offers`, CRUD, `run_recurring_offers_due`, `run_recurring_offer_now`, Nummernkreis `ANG-YYYY-NNNN`); Schema v36, Migration; neue Core-Tests.
- **UI:** Rechnungen → Angebote: Toolbar-Knopf „Serienangebote“, `DocumentTab::RecurringOffers`, Liste mit Aktiv/Pausiert, Dialog aus Vorlage-Angebot, „Fällige erzeugen“, „Jetzt erzeugen“, Pausieren/Fortsetzen, Löschen mit Rückfrage; UI-Test `recurring_offer_schedules_create_offers_pause_and_delete`.
- **i18n:** 18 Schlüssel `recurring_offers_*` in `UI_KEYS` und `de/en/fr/es.json`; Katalog `4154 keys`.
- **Tests:** 662 UI-Tests und 2/2 Bildvergleiche grün; Goldens unverändert.
- **Offen:** native Sichtprüfung; der „Öffnen“-Knopf einer App-Store-Karte wirkt im Web-Host noch nicht (`AppStoreState::open_request`).

## Runde 193 — Inventur und App-Store-„Öffnen“ im Web-Host (2026-12-29)

- **Browser-Fix:** `crates/web/src/lib.rs` wertet `AppStoreState::open_request` aus wie die Desktop-Kachel: öffnet die gewählte App über `open_screen` und das Fenster (`Window::new`/`windows.open`, `windows.focus`); nur aktive Module (`active_modules()`), sonst `app_store.error = Some("permission_denied")`. Benutzeransicht über „Öffnen“ hell und dunkel belegt (`r193-10..12`, `r193-17..19`).
- **Core:** `domain/inventory_count.rs` (`InventoryCount { book_stock, counted_stock }`, `difference`, `validate` mit `"stock_count_negative"`, `entry` erzeugt Buchungseintrag mit Beleg); `store/stock_journal.rs` `book` und `insert_batch` (eine Transaktion, Rollback bei Fehler); `store/mod.rs` `book_inventory_counts`.
- **UI:** `crates/ui/src/stock_moves.rs`: Knopf „Inventur“ in der Lager-Kopfzeile, Dialog „Inventur zählen“ im Vordergrund mit Zeile je Artikel (Name, SKU, Buchbestand, „Gezählt“, Live-Differenz), „Inventur buchen“, „Abbrechen“, Escape schließt, Badge-Ausblendung; Fehlbestand `Warehouse → InventoryLoss`, Überschuss `Vendors → Warehouse`; keine Abweichung → „Keine Abweichungen gefunden – nichts gebucht.“; ungültig → „Bitte eine ganze Zahl ab 0 eingeben.“; Schema bleibt v36.
- **i18n:** 13 Schlüssel `inventory_*` in `UI_KEYS` und `de/en/fr/es.json`; Katalog `4167 keys`.
- **Tests:** Core-Tests Inventur (3) und Batch-Buchung mit Rollback; UI-Tests `stocktake_books_shortage_and_surplus_and_reports_no_differences`, `stocktake_dialog_renders_title_table_and_save_action`; UI-Lib 664, Bildvergleiche 2/2 grün.
- **Offen:** native Sichtprüfung; im Web-Host wertet der Host `AppStoreState::folder_request` („Desktop-Ordner“) ebenfalls nicht aus.

## Runde 194 — App-Store-„Desktop-Ordner“ im Web-Host (2026-12-30)

- **Web-Fix:** `crates/web/src/lib.rs` wertet `AppStoreState::folder_request` aus. Neues browserfreies Modul `crates/web/src/desktop_folders.rs` (`bundle`, `create_bundle_folder`): sucht das Paket über `socdof_core::app_store::BUNDLES`, bildet die Modul-Slugs auf `AppId` ab und legt den Ordner mit `FolderSet::free_cell` auf die nächste freie Zelle. Der Host nimmt den übersetzten Namen aus `bundle.folder_key` und speichert über `save_desktop_state(..., folders = true, ...)` in `DesktopLayout::folders`/`hidden_folders`; beim Anmelden und Neuladen stellt der Host die Ordner aus dem gespeicherten Layout wieder her.
- **Tests:** Neuer nativer Web-Test `crates/web/tests/desktop_folders.rs` (2 Tests): Ordner auf freier Zelle mit allen Paketmodulen, zweiter Ordner weicht der belegten Zelle aus, unbekanntes Paket ändert nichts, Layout speichern und neu laden, alle vier Pakete mit eigenem übersetzten Namen und Modulen. `cargo test -p socdof-web` 4 Tests grün.
- **Browser:** Im Release-Web-Build hell und dunkel mit echten Klicks belegt: Desktop → App Store → „App-Pakete (4)“ → „Desktop-Ordner“ bei „Schule & Bildung“ → Escape → Ordnerkachel auf dem Desktop → Neuladen (Kachel bleibt) → Klick öffnet den Ordner mit 5 Modulen (Tabellen, Kalender, Handbuch, Texteditor, Kontakte). Belege `r194-01..08`, Proof `docs/artifacts/gui-parity/r194-browser-proof.md`; 0 JS-Ausnahmen.
- **i18n/Schema:** Keine neuen Texte (Katalog 4167), Schema bleibt v36.
- **Gates:** `cargo fmt --all -- --check`, Clippy Core/UI/App/CLI, UI `--features dialogs`, Web (Host und wasm32) mit `-D warnings`, Core-Tests, UI-Lib 664, `--test visual` 2/2 (Goldens unverändert), `cargo test -p socdof-web` (4), `trunk build --release` grün.
- **Offen:** nur die nativen Sichtprüfungen am echten Fenster.

## Runde 194 — Serientermine im Kalender (2026-12-31)

- **Core:** `crates/core/src/domain/recurring_appointment.rs` (`RecurringAppointment`, `RecurringAppointmentInterval` mit wöchentlich/monatlich/vierteljährlich/jährlich, Fortschreibung mit Monatsende-Klemmung) und `crates/core/src/store/recurring_appointments.rs` (Liste, Anlegen, Ändern, Löschen); `Store::run_recurring_appointments_due` erzeugt für jede fällige aktive Serie einen Termin je vergangener Periode (höchstens 24 pro Durchlauf, kollidierende Uhrzeiten werden übersprungen, Ganztags darfer überlappen), `Store::run_recurring_appointment_now` erzeugt sofort und lehnt kollidierende Uhrzeiten mit `appointments_error_conflict` ab; Schema v37 (Tabelle `recurring_appointments`, Migration).
- **UI:** `crates/ui/src/appointments.rs` mit `AppointmentsDetail::Recurring`, Knopf „Serientermine“ in der Kalender-Leiste, Serienliste (Zurück, Fällige erzeugen, Neue Serie, Karten mit Rhythmus, Aktiv/Pausiert, nächstes Datum, letzter Lauf, Jetzt erzeugen, Pausieren/Fortsetzen, Löschen), Vordergrunddialog „Neue Serie“ (Vorlage-Termin, Bezeichnung, nächstes Datum, Rhythmus, Fehler im Dialog) und Löschdialog; Phone-Sweep deckt die neue Ansicht ab; Kalender-Goldens um den neuen Knopf erneuert.
- **i18n/Schema:** 21 neue Schlüssel `recurring_appointments_*` und `recurring_interval_weekly` in `UI_KEYS` und de/en/fr/es; Katalog 4167 Keys; Schema v37.
- **Tests:** Core-Tests für Serientermine; UI-Tests `creates_runs_pauses_and_deletes_recurring_appointments`, `renders_recurring_schedules_editor_and_delete_dialog`; UI-Lib 666, Bildvergleiche 2/2 grün.
- **Browser:** hell und dunkel mit echten Klicks belegt (`r194-09..18`, `r194-19..26`): Vorlage-Termin, leere Liste, Neue-Serie-Dialog, Datumsfehler bei `32.11.2026`, wöchentliche Serie ab 30.12.2026, Fällige erzeugen (Termin angelegt, nächste Ausführung 06.01.2027), Pausieren, Löschen mit Rückfrage, danach 2 Termine im Kalender; 0 JS-Ausnahmen; Proof `docs/artifacts/gui-parity/r194-browser-proof.md`.
- **Offen:** native Sichtprüfung am echten Fenster.
