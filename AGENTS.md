# SOCDOF — Rules & Status Tracker for AI Agents

> Every AI working in this repository MUST follow these rules and update both this status matrix and `RUST_MIGRATION.md` after every completed work block.

## 1. Non-Negotiable Engineering Rules

1. **Alles in RUST!**
   - Business logic, domain validation, persistence (SQLite `Store`), PDF/XML generation, CSV/ICS/vCard/DOCX/Email export & import belong in `crates/core` (`socdof-core`).
   - User interface belongs in pure Rust (`crates/ui` with `egui`, plus `crates/web` for browser WASM and `crates/app` for desktop shell).
   - `SOCDOF - TS/` is the behavioral & visual **reference** only — never add new user features only in TypeScript or move logic back to JS/TS. Keep root `npm run dev` working until the Rust web/desktop shells completely replace preview/packaging.
2. **Dark + Light Mode & Professional Look**
   - Every screen and control must render cleanly in **both Dark and Light Mode** using `Theme` and `crate::tokens` (never hardcoded colors, no flashy/generic "AI-look", no leaked internal developer/prompt notes in UI copy).
3. **4 Languages From Day One (`de`, `en`, `fr`, `es`)**
   - No hardcoded visible strings in Rust UI or Core errors.
   - Add every UI key to `crates/ui/src/i18n.rs` (`UI_KEYS`) and all four `crates/ui/locales/{de,en,fr,es}.json` files, then regenerate `crates/ui/catalogue-keys.json` via:
     `cargo run -p socdof-ui --bin socdof-ui-catalogue`
   - Code comments and documentation remain in technical English.
4. **No Mock Data or Stubs**
   - Every control must read/write real SQLite records through `Store` / core services and enforce real validation & permissions.
5. **Memory-Safe Verification Commands (4 GB RAM / 0 Swap Containers)**
   - Run Rust builds sequentially (never spawn concurrent `cargo` processes) and keep memory small:
     ```bash
     export PATH="$HOME/.cargo/bin:$PATH"
     export CARGO_BUILD_JOBS=1
     export CARGO_INCREMENTAL=0
     export CARGO_PROFILE_DEV_DEBUG=0
     export CARGO_PROFILE_TEST_DEBUG=0
     ```
   - Verify **one crate at a time**:
     - `cargo fmt --all -- --check`
     - `cargo clippy -p socdof-core --all-targets -- -D warnings`
     - `cargo clippy -p socdof-ui --all-targets -- -D warnings`
     - `cargo clippy -p socdof-app --all-targets -- -D warnings`
     - `cargo clippy -p socdof-cli --all-targets -- -D warnings`
     - `cargo test -p socdof-core` / `socdof-ui` / `socdof-app` / `socdof-cli`
     - `cd crates/web && trunk build` (verify WASM compiles cleanly)
6. **Mandatory Status Protocol for All AIs**
   - Only mark `fertig` / `[x]` when **both** Rust feature parity with `SOCDOF - TS/` **and** tests/clippy/fmt are verified green.
   - Use `teilweise` / `[~]` whenever core backend exists or partial UI exists, and explicitly write what remains in the status file.
   - At the end of every work block update **all three**:
     1. [`docs/feature-status.md`](docs/feature-status.md) — the module row (status, code paths, gap, evidence number)
        and a new row in its changelog table.
     2. `RUST_MIGRATION.md` — a dated section with reference, change and verification.
     3. `docs/rust-parity-status.md` — the German overall picture (done / partial / open / deviations / numbers).
   - Regenerate `crates/ui/locales/catalogue-keys.json` after i18n changes and add a light+dark scene image
     under `docs/artifacts/gui-parity/` for every completed UI point.
   - Never mark a module complete from a compile alone: name the command you ran and the result.

---

## 2. Live Feature Parity Status

The detailed, per-module status is maintained in [`docs/feature-status.md`](docs/feature-status.md).
That file is the single source of truth: every AI updates its module row, names the remaining gap and
adds a row to its changelog after each work block. There is deliberately no second matrix here.

Overview (details, code paths and evidence are in the status file):

| Area | Status |
|---|---|
| Shell, taskbar, windows, virtual desktops | `fertig` — taskbar, windows, desktops, search, the widgets module with its customizer and the Studio drawer (letterhead, data, layout, sample data) follow the reference; deliberate deviations: no backdrop blur (egui), no OS tray/autostart (the reference is a browser app), the Studio theme/accounting tabs live in the Settings sections |
| Auth, setup wizard, users & roles | `fertig` — the web host follows the browser theme on `System` (`rust-53`) |
| Settings | `fertig` — 16 sections, factory reset, letterhead in every renderer, language packs, navigation/overview, display scaling, night light and sound work; deliberate deviations: no sound catalogue (no audio backend), night light tints the window, monitor layout is detection and preview only (the reference writes no layout), no third-party connections |
| Flotte | `fertig` — Tabelle, Fahrzeugkarten, Belege, Kennzahlen und Tabs folgen `FleetModule.tsx`; Formulare und Löschrückfrage sind Dialoge, die Aktionen sitzen **in der Kopfkarte** (`module_header_with_actions`), der CSV-Export läuft über `file_save` auch im Browser, und `pointer_flow_switches_tabs_filters_and_edits_record` klickt Anlegen, Bearbeiten, Löschen, Fahrzeugfilter, Tab-Wechsel und CSV-Export gegen einen echten Store durch (Belege `r112-fleet-*`, `r113-fleet-*`); Restaurant in Runde 114/115 und 151 geprüft |
| App Store, contacts, accounting, projects, restaurant, textwerk, editor, reports, users | `fertig` — details, tests and evidence in `docs/feature-status.md` |
| Invoices | `fertig` — CRUD, status, dunning, mail, payment, PDF/DOCX, templates, FatturaPA inspector, status filter chips with counts and duplicate as a new draft |
| Products | `fertig` — CRUD, labels, reorder assistant, double-entry journal, category/low-stock chips with counts, duplicate as a copy, link extractor for marketplaces and shops (name, SKU, ASIN, category, shop, description), local product image (Base64 data URL, max. 2 MB, Runde 152) |
| Purchases | `fertig` — product link per position, duplicate, KPIs, PDF print and mail draft done; the Amazon reorder channel deliberately reports that no channel is connected (no third-party services) |
| POS | `fertig` — product tiles, barcode quick add, cart with discount, checkout and Z report with text export (schema v24, seed, three preview scenes, four languages); deliberately open: no receipt printer or card/NFC terminal (payment methods are only recorded), Z report is a Rust extension, invoice only with a selected customer, no pixel comparison |
| Calendar | `fertig` — work week, all-day, categories, invoice entries, ICS export, print as PDF (Runde 154) and the mobile quick-create sheet (Runde 150) are done; third-party sync deliberately not planned |
| Therapy | `fertig` — clients, sessions, practice dashboard, appointments tab, single/collective billing and mileage are done; session defaults and dates match the reference (`new_session_defaults_match_the_typescript_date_time_and_duration`), the legacy backup carries no therapy data (the reference stores it locally) |
| Support & mobile companion | `fertig` — tickets, work items, ticket PDF acceptance, timesheets, invoice from ticket and the mobile JSON import are done and covered by workflow tests; real companion hardware is not part of the reference (import via JSON) |
| Documentation | `fertig` — manual content (20 chapters, 60 blocks), overview and release archive follow the reference; the real browser start is a manual check |
| **Quick billing / Schnellkasse (`ios_billing`)** | `fertig` — dish photos offline (Base64, max. 2 MB, schema v30), receipt and journal PDF, mail draft (Runde 154); the TSE signature stays a deterministic checksum (no hardware) |
| **Spreadsheet (`table`)** | `fertig` — the reference template storage is unused and not ported |
| Feedback (Discord) | `fertig` — Bug/Feedback/Idee als Forenbeiträge mit Tag über den Discord-Bot (`SOCDOF_DISCORD_BOT_TOKEN`), Tags/Thread-Antworten zurücklesen (eigen/fremd), Offline-Warteschlange mit automatischem Versand; ohne Token Webhook-Rückfall (`SOCDOF_DISCORD_WEBHOOK_BUG`/`_FEEDBACK`/`_IDEE`), Web-Bundle nie mit Bot-Token (Webhooks als Rückfall), Live-Selbsttest per Workflow `discord-selftest` (`socdof discord-selftest --kind <bug|feedback|idee>`, Secret `DISCORD_BOT_TOKEN`), Runde 163/164; Ferroxyn-Runde 165: XSS-FAILs in `main.ts`/`workspace_tools.ts` per DOM-Aufbau und Testpasswörter in `auth.rs` per `test_only_password()` beseitigt (`docs/security/ferroxyn-round2.md`) |

Status values: `fertig` = behaviour, persistence and tests verified against `SOCDOF - TS/`;
`teilweise` = real data path works and the named gap is listed; `offen` = not present in Rust;
`abweichend` = deliberate difference with a reason in `docs/rust-parity-status.md`.

## 3. Repository Structure Quick Reference

- `crates/core/` — Domain entities, money/date math, PDF/FatturaPA/CSV/ICS/vCard/DOCX, `mobile_sync`, `settings_service`, SQLite `store/`
- `crates/ui/` — Pure Rust `egui` UI components, themes, 4-language `locales/`, all 18 module screens + `gallery.rs` (`socdof-ui-desktop`)
- `crates/web/` — Browser WASM host (`Trunk`, IndexedDB SQLite persistence)
- `crates/app/` — Desktop shell state (`Shell`), headless CLI, Tauri compatibility layer (`src-tauri`)
- `crates/cli/` — Headless CLI for all core services
- `SOCDOF - TS/` — Legacy TypeScript/React reference app (also backs root `npm run dev` on port 3000)

<!-- freebuff-status-regeln -->
## Statusdatei pflegen (wichtig)
Halte im Projektordner die Datei `STATUS.md` IMMER aktuell, damit der Nutzer in einem Statusfenster mitlesen kann.
Schreibe in einfacher, normaler Sprache. Keine Dateipfade, keine Terminal-Befehle, kein Fachjargon.
Aktualisiere die Datei vor jedem größeren Schritt und danach. Format genau so:

# Projekt: <Name des Projekts>

## Gerade dran
<ein bis zwei Sätze: was passiert gerade, zum Beispiel "Ich baue die Startseite mit dem Login-Knopf.">

## Aufgaben
- [x] Erledigte Aufgabe
- [~] Aufgabe, an der ich gerade arbeite
- [ ] Noch offene Aufgabe

## Stand
<kurze Zusammenfassung, wie weit das Projekt ist und was als Nächstes kommt>

## Verlauf
- <Uhrzeit> <was gerade passiert ist, in einem Satz>
(neueste Einträge oben, höchstens 15 Einträge behalten)

## 7. Statusfenster und TODO.md (verbindlich, immer)
<!-- freebuff-status-window -->
- Halte `STATUS.md` immer aktuell: **Hauptthema**, **Gerade dran**, **Unterpunkte** (die kleinen
  Schritte des Hauptthemas), **Aufgaben**, **Stand** und **Verlauf**. Alles in einfacher Sprache, ohne
  Dateipfade, Terminal-Befehle oder Fachjargon.
- Trage in `TODO.md` die offenen Aufgaben ein und hake sie dort und in `STATUS.md` gemeinsam ab.
- Das Statusfenster in `freebuff-status/` zeigt Hauptthema, Gerade dran, Unterpunkte, Aufgaben
  (aus `STATUS.md` und `TODO.md`), Stand und Verlauf. Nach jeder Änderung
  `node freebuff-status/render.mjs` ausführen und die Vorschau neu laden.
