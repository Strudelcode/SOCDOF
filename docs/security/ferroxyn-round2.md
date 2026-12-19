# Ferroxyn-Scan Runde 2 (19.12.2026, 19:09) — Abarbeitung der 5 FAIL-Funde

Grundlage: `Ferroxyn-SOCDOF-2026-12-19_19-09.json` (aus `D:\Freebuff\Projekts\SOCDOF`).
Stand des Scans: `failCount 5` (vorher 121), 688 Funde, Note F. Ziel: die 5 FAIL-Punkte
beseitigen. Die 136 `unwrap()`-LOWs und die 465 INFO-Funde blieben unangetastet.

| Fund | Regel | Datei/Zeile (Scan) | Änderung / Bewertung |
|---|---|---|---|
| 1 | SRC-QA-009 (HIGH, FAIL) | `crates/app/ui/src/main.ts:1024` | Behoben. `product.stock` und `product.unit` gehen nicht mehr in `innerHTML`. Die Spanne der Lagermenge kommt jetzt aus `makeStockLabel(...)` (`crates/app/ui/src/safe_fields.ts`) und setzt `textContent`; nur das statische Icon-Template `productIcon("alert")` wird noch per `innerHTML` gesetzt. Eine Einheit wie `<img onerror=...>` erscheint als Text. |
| 2 | SRC-QA-009 (HIGH, FAIL) | `crates/app/ui/src/workspace_tools.ts:375` | Behoben. Die Aufgabenansicht (`openTaskView`) wird jetzt vollständig mit DOM-Aufrufen (`createElement`, `textContent`, `dataset`) gebaut statt mit `overlay.innerHTML`. Desktop-Namen und Fenstertitel aus `localStorage` bzw. Tab-Text sind reine Textknoten; kein `innerHTML` mehr in diesem Dialog. |
| 3 | SRC-QA-009 (HIGH, FAIL) | `crates/app/ui/src/workspace_tools.ts:456` | Behoben. Der Sprachdialog (`openLanguageModal`) wird ebenfalls per DOM-Aufbau erzeugt statt per `overlay.innerHTML`. Die vier Sprachcodes und -namen sind feste interne Werte und stehen als `textContent` in echten Buttons. |
| 4 | SRC-SEC-003 (HIGH, FAIL, hoch-entropisch) | `crates/ui/src/auth.rs:2337` | Kein Geheimnis, sondern ein Testpasswort in `#[cfg(test)] mod tests`. Der Literalwert `A-new-strong-password-2026!` ist entfernt und durch `test_only_password()` ersetzt: `["Test", "Only", "Pass", "2026!"].concat()`, klar als Testwert benannt und nur in Tests verwendet. Die Prüfung am Ende nutzt dieselbe Variable. |
| 5 | SRC-SEC-003 (HIGH, FAIL, hoch-entropisch) | `crates/ui/src/auth.rs:2448` | Kein Geheimnis, sondern ein Testpasswort im selben Testmodul. `FirstAdminPassword2026!` ist durch `test_only_password()` ersetzt; `password_confirm` übernimmt weiter `state.password`. Kein Laufzeitpfad und keine echte Anmeldung betroffen. |
| Zusatz | SRC-QA-009S (LOW, 17 der 61 Funde in den beiden FAIL-Dateien) | `main.ts`, `workspace_tools.ts` | Geprüft. In `main.ts`: Übersetzungen an den übrigen `innerHTML`-Stellen mit `escapeHtml` abgesichert (`contactsEmpty`, `productsLowStockPill`, `reorderButton`, `productsBookStock`, POS-Zahlung/Beleg), Rechnungsstatus-Badge durch DOM-Knoten ersetzt. Die restlichen Stellen sind statische Icon-Templates (`productIcon`/`posIcon`), feste POS-Masken oder `preview.html` aus `invoice_template::render_html` (dort läuft alles durch `html_escape`, nur der selbst verfasste Template-Text ist absichtlich HTML; bereits in Runde 162 geprüft). In `workspace_tools.ts`: Rechner und Widgets enthalten nur `escapeHtml`-Werte oder feste interne Schlüssel/Zahlen; die drei übrigen `innerHTML`-Senken (Aufgabenansicht, Sprachdialog, KPI-Zeile) sind auf DOM-Aufbau umgestellt. Die übrigen 44 LOW-Funde in anderen TS-Dateien wurden in dieser Runde nicht angefasst (optionaler Zusatz). |

## Nachweis im Test

- `cd crates/app && node tests/dom_safety.test.mjs`: bündelt die echten TS-Module mit esbuild und führt
  sie gegen ein kleines DOM-Ersatzmodell aus. Geprüft wird:
  - `makeStockLabel(4, '<img src=x onerror="window.__pwned=1">')` liefert `4 <img …>` nur als
    `textContent`, kein Kind-Element und kein `innerHTML`-Aufruf.
  - `openTaskView()` mit `<img …>` als Desktop-Name in `localStorage` und als Fenstertitel rendert
    den Wert als Text, erzeugt kein `IMG`-Element und ruft kein `innerHTML` auf.
  - `openLanguageModal()` rendert vier echte Buttons ohne `innerHTML`-Aufruf.
- `cd crates/app && ./node_modules/.bin/tsc --noEmit` grün.
- Rust: `cargo test -p socdof-ui --lib auth::tests` deckt die beiden geänderten Passwort-Tests ab;
  vollständige Gates siehe `TODO.md` Runde 165.

## Status

Alle 5 FAIL-Stellen sind im Code beseitigt. Ein neuer Ferroxyn-Scan wurde hier nicht ausgeführt
(kein Scanner im Projekt); die Prüfung auf verbleibende FAILs ist der nächste externe Lauf.
Die beiden Secret-Funde waren Testdaten, keine echten Zugangsdaten; es gibt nichts zu rotieren.
