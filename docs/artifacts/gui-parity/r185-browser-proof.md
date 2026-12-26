# Browser-Beleg Runde 185 (2026-12-26)

Web-Build `trunk build --release`, ausgeliefert über `python3 -m http.server 3001 --directory crates/web/dist`.
Frisches Konto im Browser angelegt (Deutsch, Konto „Ada Tester“), Modul **Therapie** im App Store aktiviert und angeheftet, Reiter **Steuerberater** geöffnet. Viewport 1024×659. Alle Belege mit echten Klicks und Tastendrücken aufgenommen; Eingaben in egui-Feldern zeichenweise.

## Steuerberater-Kassenbuch: Bearbeiten, Löschen, Aussteller, Druck

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r185-therapy-ledger-edit-light.png` | Hell, Dialog „Buchung bearbeiten“ | Vorausgefüllt mit Datum `2026-01-15`, Beschreibung `Praxisbedarf`, Betrag `25,00`, Art „Ausgabe“, Konto „Kasse“; Titel „Buchung bearbeiten“ |
| `r185-therapy-ledger-edit-error-light.png` | Hell, Bearbeiten mit ungültigem Betrag gespeichert | Dialog bleibt offen, roter Hinweis „Bitte einen gültigen Betrag eingeben.“; Datum, Beschreibung und Art bleiben erhalten |
| `r185-therapy-ledger-updated-light.png` | Hell, nach Bearbeitung | Badge „Buchung aktualisiert“; Kennzahlen Übertrag 100,00 € / Einnahmen 0,00 € / Ausgaben 40,00 € / Endbestand 60,00 €; darunter Kasse 100,00 € / Bank -40,00 € |
| `r185-therapy-ledger-updated-dark.png` | Dunkel, gleicher Zustand | Gleiche Werte inklusive Badge im dunklen Thema |
| `r185-therapy-ledger-issuer-dark.png` | Dunkel, Dialog „Ausstellernamen bearbeiten“ | Pflichtfeld „Ausstellername“ |
| `r185-therapy-ledger-issuer-saved-dark.png` | Dunkel, nach Speichern des Ausstellers | Grünes Badge „Ausstellername gespeichert“; Karte mit Reiter „Steuerberater“ und Aktionen „Drucken“ / „Aussteller“ |
| `r185-therapy-ledger-print-dark.png` | Dunkel, Druckansicht Monat Januar 2026 | Saubere Seite: Titel „Steuerberater-Kassenbuch“, `Aussteller: Praxis Nord`, `Zeitraum: Januar 2026`, Kennzahlen (Übertrag 100,00 / Einnahmen 0,00 / Ausgaben 40,00 / Endbestand 60,00 / Kasse 100,00 / Bank -40,00); keine Tabs, Aktionen, Suche oder Filter |
| `r185-therapy-ledger-print-table-dark.png` | Dunkel, Druckansicht unten | Tabelle mit `2026-01-15 · Praxisbedarf korrigiert · Bank · 40,00 €`, Fußzeile „Erstellt mit SOCDOF“ und Hinweis „Mit Escape zurück zum Kassenbuch.“ |
| `r185-therapy-ledger-print-light.png` | Hell, Druckansicht oben | Gleiche saubere Seite mit Aussteller `Praxis Nord`, Zeitraum Januar 2026 und Kennzahlen |
| `r185-therapy-ledger-delete-confirm-dark.png` | Dunkel, Rückfrage vor dem Löschen | Dialog „Buchung löschen“ mit Text „Diese Buchung wird dauerhaft aus dem Kassenbuch und dem Journal entfernt.“, Aktionen „Löschen“ und „Abbrechen“ |
| `r185-therapy-ledger-deleted-dark.png` | Dunkel, nach Bestätigung | Badge „Buchung gelöscht“; Kennzahlen Übertrag 100,00 € / Einnahmen 0,00 € / Ausgaben 40,00 € / Endbestand 60,00 € |

## Ablauf

1. Anfangssaldo Kasse `100,00`, Bank `200,00` gespeichert; manuelle Ausgabe „Praxisbedarf“ `25,00` (Kasse, 2026-01-15) angelegt.
2. **Bearbeiten** geöffnet: Dialog zeigte die Werte der Buchung. Zuerst ungültiger Betrag (`40,00` versehentlich zerstört → Fehlerbadge, Dialog blieb offen), dann Beschreibung um ` korrigiert`, Betrag `40,00`, Konto „Bank“ eingegeben und gespeichert. Badge „Buchung aktualisiert“; Kennzahlen wechselten sofort auf Ausgaben 40,00 € / Endbestand 60,00 €, Kasse 100,00 € / Bank -40,00 €; dieselbe Journal-ID blieb erhalten (Test).
3. **Aussteller** geöffnet, `Praxis Nord` eingegeben, gespeichert; nach Neuladen der Seite (Web-Build mit korrigierter Druckansicht) blieben Aussteller, Buchung und Werte erhalten.
4. Zweite Ausgabe „Kaffee“ `10,00` (Kasse) angelegt; Zwischenstand Ausgaben 50,00 € / Endbestand 50,00 €. **Löschen** geöffnet, Rückfrage gelesen, bestätigt: Badge „Buchung gelöscht“, Zeile verschwand, Kennzahlen sprangen zurück auf Ausgaben 40,00 € / Endbestand 60,00 €.
5. **Drucken** geöffnet; Druckansicht hell und dunkel aufgenommen, Escape führte zurück zum Kassenbuch.
6. Nach dem Neuladen mit dem finalen Build: keine JS-Ausnahmen bei Escape/Klick-Sequenzen (Drucken, Aussteller, Neue Buchung) gemessen.

## Konsole

Gemessen mit `page.on('pageerror')` und `page.on('console')`: 0 `pageerror`-Ereignisse und 0 `console.error`-Meldungen während der abschließenden Bedienung. Die Server-Vorschau protokolliert lediglich den Browser-Standardabruf `/favicon.ico` mit 404 (kein JS-Fehler) sowie GPU-Performance-Warnungen des Vorschau-Browsers.

## Hinweise

- Das Modul „Therapie“ war im frischen Konto nicht angeheftet und wurde über den App Store gesucht, aktiviert, angeheftet und nach Neuladen über die Kachel geöffnet.
- Eingaben in Datums-, Text- und Betragsfeldern erfolgten als echte Tastendrücke (`keyboard.press`), Klicks mit Mausbewegung, Druck und Loslassen. Die Druckansicht enthält keine Bedienelemente; die Rückkehr erfolgt per Escape.
- Die Druckansicht ist eine Bildschirmvorschau. Ein PDF-Export ist nicht Teil dieser Runde.
