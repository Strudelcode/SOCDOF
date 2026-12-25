# Runde 180 — Browser-Belege: Lager-Modul vollständig und Startmenü mit Tastatur

Geprüft am 2026-12-25 im Release-Web-Build (`trunk build --release`, Port 3001) bei
1024 × 659 mit echter Maus und echten Tastendrücken. Konto über die Einrichtung angelegt
(Deutsch, Dunkel, Akzent Teal), `Produkte` über den App Store angeheftet; Thema für die
hellen Belege über den Taskbar-Knopf gewechselt. Zustand und Regionen kamen aus
`window.wasmBindings.socdof_parity()`. In den Läufen: **0 JS-Ausnahmen**.

## Lager: Bestände, Buchungen, Suche, leere Trefferzustände, zu wenig Bestand

Angelegt wurde der Artikel **Kaffee** (`KAF-01`, Meldebestand 0) und über zwei Eingänge
ein Bestand von 4 Stk aufgebaut. Gebucht wurde im eigenen Modul **Lager** (Palette-Aktion
„Wareneingang oder Lagerbuchung tätigen“ öffnet das Fenster `Lager`).

| Schritt | Aktion | Beobachtung hell | Beobachtung dunkel | Beleg |
|---|---|---|---|---|
| Bestände | Lager öffnen | Karte „Bestände (1)“ mit Tabelle Artikel/SKU/Bestand/Mindestbestand/Status: `Kaffee`, `3 Stk`, Mindestbestand `—`, Status „Bestand in Ordnung“; darunter vier Kennzahlen und das Journal | gleich | `r180-stock-journal-light.png`, `r180-stock-journal-dark.png` |
| Buchung (gültig) | „Bewegung erfassen“, Menge 1, Herkunft Physisches Lager, Ziel Kunden, Beleg `WH/OUT/001`, Speichern | Dialog schließt, „Lagerbewegung gespeichert“, Bestand sinkt auf `3 Stk`, Gesamtbuchungen 1, Warenausgänge 1; Journalzeile mit Datum, Beleg, `Kaffee`, `Physisches Lager`, `Kunden`, `-1` | gleich | `r180-stock-journal-light.png`, `r180-stock-journal-dark.png` |
| Suche mit lokalisiertem Ort | Suchtext `physisches lager` | „Bestände (0)“ mit leerem Trefferhinweis „Keine Artikel passen zur Suche.“; Journal zeigt die Buchung weiter, weil der übersetzte Ortsname gefunden wird | gleich | `r180-stock-search-dark.png` |
| Kein Treffer | Suchtext `gibtesnicht` | Bestände-Karte und Journal zeigen je einen klaren leeren Zustand („Keine Artikel passen zur Suche.“ / „Keine Lagerbewegungen passen zu Suche oder Filter.“) | gleich | `r180-stock-nomatch-light.png`, `r180-stock-nomatch-dark.png` |
| Zu wenig Bestand | „Bewegung erfassen“, Menge 5, Herkunft Physisches Lager, Ziel Kunden, Beleg `WH/OUT/002`, Speichern | Dialog bleibt offen, Eingaben bleiben, inline roter Hinweis „Der Lagerbestand reicht für diesen Abgang nicht aus.“, Bestandsanzeige „Bestand: 3 Stk“; Bestand und Journal unverändert | gleich | `r180-stock-insufficient-light.png`, `r180-stock-insufficient-dark.png` |

Hinweis: Die Karten „Bestände“ und „Lagerbewegungen“ zeigen leere Zustände sowohl
für „noch keine Daten“ als auch für „kein Suchtreffer“; im Browser belegt sind die
Treffer-leer-Zustände hell und dunkel.

## Startmenü: Download-Karte und Schnellzugriffe mit Tab, Enter und Space

Das Startmenü wurde über den Start-Knopf geöffnet; der Fokus liegt zuerst im Suchfeld.
Die Tab-Reihenfolge führt über die acht angehefteten Kacheln zur Download-Karte und
danach zu den vier Chips Sprache, Handbuch, GitHub, Feedback.

| Schritt | Aktion | Beobachtung | Beleg |
|---|---|---|---|
| Download-Karte hell | 9× Tab | Fokusrahmen liegt sichtbar um die Karte „SOCDOF Desktop herunterladen“ | `r180-start-card-focus-light.png` |
| Download-Karte dunkel | 9× Tab, Enter | Fokusrahmen um die Karte; Enter öffnet das Popup `https://github.com/Strudelcode/SOCDOF/releases/tag/v25.2.22` und schließt das Startmenü | `r180-start-card-focus-dark.png` (URL protokolliert) |
| Sprachchip hell | 10× Tab, Space | Fokusrahmen um `DE`; Space öffnet das Sprachmodal (Zeilen de/en/fr/es), Escape schließt es | `r180-start-chip-focus-light.png` |
| Handbuch-Chip dunkel | 11× Tab, Enter | Fokusrahmen um `Handbuch`; Enter öffnet das Fenster mit Titel „Handbuch“, das Startmenü ist zu | `r180-start-chip-focus-dark.png` |

## Ergebnis

- Lager: Bestände, gültige Buchung, Suche über Artikel und lokalisierte Orte, leere
  Trefferzustände sowie der Fehlerfall „zu wenig Bestand“ mit offen bleibendem Dialog
  sind im Web-Build hell und dunkel belegt.
- Startmenü: Karte und Schnellzugriffe sind per Tab erreichbar, zeigen den Fokusrahmen
  und lösen mit Enter bzw. Space ihre Ziele aus.
- 0 JS-Ausnahmen; die Sichtprüfung am echten nativen Fenster bleibt offen.
