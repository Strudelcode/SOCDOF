# Runde 167 — Browser-Belege (Release-WASM, 1440×900)

Ablauf mit `trunk build --release` (`crates/web/dist`) und Playwright/Chromium gegen
`http://127.0.0.1:8091/`, gesäte Desktop-Datenbank mit einer Testrechnung (`2026-0007`,
Kunde „Einkauf Nordlicht“, eine Position) und dem vorhandenen Kontakt:
Rechnungen öffnen, „Öffnen“ in der Zeile, runterscrollen zur Aktionszeile, „Im Editor öffnen“;
danach Kontakte öffnen, den Kontakt „Einkauf Nordlicht“ wählen, runterscrollen, „Im Editor öffnen“.

| Beleg | Was zu sehen ist |
|---|---|
| `r167-invoice-light.png` | Rechnungsdetail hell mit der neuen Aktionszeile („Im Editor öffnen“ neben „XML / FatturaPA“) |
| `r167-editor-light.png` | Editor hell nach der Übergabe: Titel „Rechnung 2026-0007“, Body mit Kontakt, Daten, Position, Netto/MwSt/Gesamt und Notiz |
| `r167-editor-dark.png` | Editor dunkel mit demselben übergebenen Rechnungsentwurf |
| `r167-contact-light.png` | Kontaktdetail hell mit „Im Editor öffnen“ in der Aktionszeile |
| `r167-contact-editor-light.png` | Editor hell nach der Kontakt-Übergabe: Titel „Kontakt Einkauf Nordlicht“, Body mit Anschrift, E-Mail und Telefon |

Zusätzlich grün: `cargo test -p socdof-ui --lib` (598 bestanden, 0 fehlgeschlagen),
`invoice_request_opens_the_editor_with_its_text`,
`opening_a_draft_replaces_the_unsaved_document`, `cargo fmt --all -- --check`,
Clippy `-D warnings` (UI/Core/CLI/App und Web wasm) und `trunk build --release`.
Nicht separat im Browser abgelichtet: die neuen leeren Zustände in Flotte und Restaurant
(Schnellkasse) sowie das Kontaktdetail im dunklen Design; die vorhandenen Screenshots der
Runde 166 decken Editor/Textwerk dunkel ab. Nicht geprüft: echtes natives Fenster und die
Discord-Bot-Live-Strecke (siehe `docs/fuer-strudelgame-offen.md`).
