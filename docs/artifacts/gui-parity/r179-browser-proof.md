# Runde 179 — Browser-Belege: Startmenü-Schnellzugriffe und eigenes Lager-Modul

Geprüft am 2026-12-25 im Release-Web-Build (`trunk build --release`, Port 3001) bei
1024 × 659 mit echtem Mausklick und echten Tastendrücken. Konto: frisch über die Einrichtung
angelegt (Deutsch, Dunkel, Akzent Teal), Thema für die hellen Belege über den Taskbar-Knopf
gewechselt. Zustand und Regionen kamen aus `window.wasmBindings.socdof_parity()`,
die Popups aus echten Browser-Popup-Ereignissen. In allen Läufen: **0 JS-Ausnahmen**
(`pageerror` leer), keine Fehlkonsole.

## Startmenü: Download-Karte und Schnellzugriffe

| Schritt | Aktion | Beobachtung hell | Beobachtung dunkel | Beleg |
|---|---|---|---|---|
| Startmenü öffnen | Klick auf Start in der Taskbar | Karte „SOCDOF Desktop herunterladen“ mit Untertitel und Pfeil; Chips `DE`, `Handbuch`, `GitHub`, `Feedback` vollständig lesbar; 7 angeheftete Kacheln inkl. `Handbuch`; Panel passt vollständig ins Fenster | gleich | `r179-start-menu-light.png`, `r179-start-menu-dark.png` |
| Sprachchip | Klick auf `DE` | Startmenü schließt, Sprachmodal mit Deutsch/English/Français/Español öffnet; Escape schließt das Modal | gleich | `r179-start-language-light.png`, `r179-start-language-dark.png` |
| Handbuch-Chip | Klick auf `Handbuch` | Startmenü schließt, Fenster `Handbuch` mit dem Portal öffnet; Fenstertitel `Handbuch` (nicht mehr der Roh-Slug `documentation`) | gleich | `r179-start-docs-light.png`, `r179-start-docs-dark.png` |
| GitHub-Chip | Klick auf `GitHub` | Popup `https://github.com/Strudelcode/SOCDOF`; Startmenü danach geschlossen | im Lauf mitgeprüft | – (URL protokolliert) |
| Download-Karte | Klick auf die Karte | Popup öffnet die Release-Seite (`https://github.com/Strudelcode/SOCDOF/releases/tag/v25.2.22`, Weiterleitung von `releases/latest`); Startmenü danach geschlossen | im Lauf mitgeprüft | – (URL protokolliert) |

Die frühere Abweichung „Katalogzahl 3987“ ist korrigiert: die drei neuen Texte stehen jetzt
auch in `UI_KEYS`; der Katalog hat **3990** Keys je Sprache.

## Lager-Kachel: eigenes Modul statt Produktjournal

| Schritt | Aktion | Beobachtung hell | Beobachtung dunkel | Beleg |
|---|---|---|---|---|
| Lager öffnen | Klick auf die Desktop-Kachel `Lager` | Eigenes Fenster `Lager` mit Kopf „Lagerbewegungen“; kein „Zurück zu Produkte“-Knopf, keine Produktliste | gleich | `r179-stock-light.png`, `r179-stock-dark.png` |
| Buchung öffnen | Klick auf „Bewegung erfassen“ | Dialog „Neue Lagerbewegung“ mit Artikel, Menge, Herkunft, Ziel, Belegreferenz, Notiz, Speichern/Abbrechen | gleich | `r179-stock-form-light.png`, `r179-stock-form-dark.png` |
| Escape 1 | Taste Escape | Nur der Dialog schließt; das Lager-Fenster bleibt offen (`windows` enthält weiter `stock`) | gleich | `r179-stock-after-escape-light.png`, `r179-stock-after-escape-dark.png` |
| Escape 2 | Taste Escape | Das Lager-Fenster schließt; `windows` ist leer | gleich | – (Zustand protokolliert) |

## Ergebnis

- Startmenü: Download-Karte und alle vier Schnellzugriffe öffnen ihre Ziele; das Startmenü
  schließt bei jedem Ziel; die Fenstertitel sind übersetzt.
- Lager: eigener Modulbildschirm ohne Produktjournal-Rückweg; Escape schließt zuerst den
  Buchungsdialog und dann das Fenster.
- 0 JS-Ausnahmen in allen hellen und dunklen Läufen.
