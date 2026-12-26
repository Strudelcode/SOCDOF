# Browser-Beleg Runde 183 (2026-12-26)

Web-Build `trunk build --release`, ausgeliefert über `python3 -m http.server 3001 --directory crates/web/dist`.
Frisches Konto im Browser angelegt (Deutsch, Konto „Ada Tester“, Modul **Texteditor** im App Store aktiviert und angeheftet).
Viewport 1024×659. Alle Belege mit echten Klicks und Tastendrücken aufgenommen.

## 1. Dashboard-Leerzustände (gemeinsamer `empty_state`)

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r183-dashboard-empty-light.png` | Hell, Dashboard mit leerem Konto | Karten „Letzte Rechnungen“ und „Letzte Lagerbuchungen“ zeigen den gemeinsamen Leerzustand mit Symbol `∅`, Titel und Hinweis; CTA „Erste Buchung anlegen“ bleibt in der Lagerkarte |
| `r183-dashboard-empty-dark.png` | Dunkel, gleiche Ansicht | Gleiche Karten, Symbole und Hinweise im dunklen Thema |

## 2. Texteditor: Erfolgs- und Fehler-Badge

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r183-editor-saved-light.png` | Hell, Dokument „Notiz 183“ mit 3 Wörtern gespeichert | Grünes Badge „Dokument gespeichert.“ (Tone::Success) unter der Kopfzeile, Status-Chip „Gespeichert“, Dokument in der Liste |
| `r183-editor-saved-dark.png` | Dunkel, gleicher Zustand | Grünes Badge „Dokument gespeichert.“ im dunklen Thema |
| `r183-editor-error-light.png` | Hell, Speichern bei leerem Inhalt | Rotes Badge „Bitte Inhalt eingeben.“ (Tone::Danger) unter der Kopfzeile |
| `r183-editor-error-dark.png` | Dunkel, Speichern bei leerem Dokumentnamen (Ctrl+S) | Rotes Badge „Bitte einen Dokumentnamen angeben.“ (Tone::Danger) im dunklen Thema |

## Konsole

Beim Neuladen erfasst: 0 `pageerror`-Ereignisse und 0 `console.error`-Meldungen. Keine JS-Ausnahmen.

## Hinweise

- Der Editor wurde über den App Store gesucht („Texteditor“), aktiviert („Modul aktiviert.“) und über das Nadel-Symbol angeheftet; nach Neuladen auf dem Desktop geöffnet.
- Die Eingaben im Dokumenttext erfolgten zeichenweise per Tastendruck; „Speichern“ per Klick, der letzte Fehlerfall per Strg+S.
