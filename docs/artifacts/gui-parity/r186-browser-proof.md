# Browser-Beleg Runde 186 (2026-12-26)

Web-Build `trunk build --release`, ausgeliefert über `python3 -m http.server 3001 --directory crates/web/dist`.
Frisches Konto im Browser angelegt (Deutsch, Konto „Ada Tester“), Modul **Therapie** im App Store aktiviert und angeheftet, Reiter **Steuerberater** geöffnet. Viewport 1024×659. Alle Belege mit echten Klicks und Tastendrücken aufgenommen; Eingaben in egui-Feldern zeichenweise.

## Steuerberater-Kassenbuch: Monats-PDF

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r186-therapy-ledger-pdf-button-light.png` | Hell, Aktionen des Kassenbuchs | Neuer Knopf **PDF (Monat)** zwischen „Excel (Jahr)“ und „Drucken“; darunter Drucken und Aussteller; Kennzahlen und Kasse/Bank sichtbar |
| `r186-therapy-ledger-pdf-saved-light.png` | Hell, nach Klick auf **PDF (Monat)** | Grünes Badge „PDF gespeichert“; Übertrag 300,00 €, Einnahmen 0,00 €, Ausgaben 25,00 €, Endbestand 275,00 €, Kasse 75,00 € / Bank 200,00 € |
| `r186-therapy-ledger-pdf-saved-dark.png` | Dunkel, gleicher Zustand | Gleicher Badge und gleiche Werte im dunklen Thema |
| `r186-therapy-ledger-print-dark.png` | Dunkel, unveränderte saubere Druckansicht | Monatsseite ohne Bedienelemente, Aussteller `Praxis Nord`, Zeitraum Januar 2026, Kennzahlen und Tabelle |
| `r186-therapy-ledger-month.pdf` | Heruntergeladene Datei aus dem Browser | 2.597 Bytes, `%PDF-1.4`; enthält Titel „Steuerberater-Kassenbuch“, `Aussteller: Praxis Nord`, `Zeitraum: Januar 2026`, Kennzahlen, `2026-01-15`, `Praxisbedarf`, `25,00 €` und `Erstellt mit SOCDOF` |

## Ablauf

1. Anfangssaldo Kasse `100,00`, Bank `200,00` gespeichert; manuelle Ausgabe „Praxisbedarf“ `25,00` (Kasse, 2026-01-15) angelegt; Aussteller `Praxis Nord` gespeichert. Kennzahlen: Übertrag 300,00 € (Kasse + Bank), Ausgaben 25,00 €, Endbestand 275,00 €.
2. **PDF (Monat)** per echtem Mausklick geklickt. Der Browser meldete den Download `Kassenbuch_Praxis_Nord_2026_1_Januar.pdf`; die Datei wurde als `docs/artifacts/gui-parity/r186-therapy-ledger-month.pdf` abgelegt und geprüft (PDF-Kopf, Texte, Beträge, Fußzeile). Die Seite zeigte den grünen Badge „PDF gespeichert“.
3. Thema über die Taskleiste auf Dunkel umgeschaltet; Badge, Knopf und Kennzahlen im dunklen Beleg geprüft.
4. **Drucken** geöffnet: Die saubere Druckansicht ist unverändert und enthält weiterhin keine Bedienelemente; Escape führte zurück.
5. Abschließende Bedienung (PDF-Klick, Drucken, Escape) mit `page.on('pageerror')` und `page.on('console')` überwacht: 0 `pageerror`-Ereignisse und 0 `console.error`-Meldungen.

## Konsole

0 JS-Ausnahmen. Der Browser-Standardabruf `/favicon.ico` der Vorschau liefert wie in den Vorrunden 404 (kein JS-Fehler); GPU-Warnungen des Vorschau-Browsers sind keine Anwendungsfehler.

## Hinweise

- Eingaben in Datums-, Text- und Betragsfeldern erfolgten als echte Tastendrücke (`keyboard.press`), Klicks mit Mausbewegung, Druck und Loslassen.
- Die PDF-Datei wird nativ über den Speichern-Dialog des Systems und im Browser als Blob-Download über `file_save::save_document_typed` mit MIME `application/pdf` geschrieben.
- Ein Test prüft zusätzlich den leeren Monat, den Seitenaufbau ohne Bedienelemente und die PDF-Signatur.
