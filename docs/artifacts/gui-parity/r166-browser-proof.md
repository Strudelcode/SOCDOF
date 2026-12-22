# Runde 166 — Browser-Belege (Release-WASM, 1440×900)

Ablauf mit `trunk build --release` (`crates/web/dist`) und Playwright/Chromium gegen
`http://127.0.0.1:8091/`, gesäte Desktop-Datenbank (`target/desktop-parity.snapshot`):
Texteditor aus dem App Store auf den Desktop holen und öffnen, Dokumentnamen „Angebot“ tippen,
„Im Textwerk öffnen“, im Textwerk „Guten Tag, anbei unser Angebot.“ tippen, Reiter „Datei“ →
„Im Editor speichern“, Seite neu laden und den Texteditor wieder öffnen.

| Beleg | Was zu sehen ist |
|---|---|
| `r166-editor-light.png` | Editor hell: Entwurf „Angebot“, neuer Knopf „Im Textwerk öffnen“ im Kopf |
| `r166-textwerk-light.png` | Textwerk hell: Tab „Angebot“ und der übergebene Text |
| `r166-textwerk-save-light.png` | Textwerk hell, Reiter „Datei“ mit „Im Editor speichern“ und Hinweis „Im Editor gespeichert“ |
| `r166-editor-document-light.png` | Editor hell nach Neuladen: Dokument „Angebot“ (5 Wörter) in der Liste, Text geladen, Status „Gespeichert“ |
| `r166-editor-dark.png` | Editor dunkel: Dokument „Angebot“ und Knopf „Im Textwerk öffnen“ |
| `r166-textwerk-dark.png` | Textwerk dunkel: übergebener Entwurf |
| `r166-textwerk-save-dark.png` | Textwerk dunkel, „Im Editor gespeichert“ |

Zusätzlich grün: `cargo test -p socdof-ui --lib` (596 bestanden, 0 fehlgeschlagen), `saving_hands_the_text_to_the_editor_documents`,
`editor_header_hands_the_open_draft_to_the_textwerk_window`,
`the_open_draft_hands_its_title_and_body_to_textwerk`, `motion::tests::*`,
`cargo fmt --all -- --check`, Clippy `-D warnings` und `trunk build --release`.
Nicht geprüft: echtes natives Fenster und die Discord-Bot-Live-Strecke (siehe `docs/fuer-strudelgame-offen.md`).
