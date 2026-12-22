# Runde 169 — Browser-Belege (hell/dunkel)

Aufgenommen mit `trunk build --release` (Web-Host) in Chromium 1440 × 900, Oberfläche Deutsch.
Drei Fixtures:
- `/tmp/r169-data.sqlite`: Kontakte „Einkauf Nordlicht / Nordlicht Handels GmbH“ (Anschrift, USt-IdNr., E-Mail, Telefon) und „Muster GmbH“, Produkte „Handschuhe Nitril“ (19,90 €, 17 Stück), „Montage vor Ort“ (80,00 €, 4 h), „Beratung“ (125,00 €, 3 Stunde).
- `/tmp/r169-empty-stock.sqlite`: keine Produkte, Kontakte vorhanden.
- `/tmp/r169-no-contacts.sqlite`: keine Kontakte und keine Produkte.

## Belege

| Ansicht | Hell | Dunkel |
|---|---|---|
| Neues Rechnungsformular mit Kontaktdaten (Name, Firma, Anschrift, USt-IdNr., E-Mail/Telefon) | `r169-form-contact-light.png` | `r169-form-contact-dark.png` |
| Kontaktauswahl geöffnet (Einkauf Nordlicht, Muster GmbH) | `r169-contact-picker-light.png` | `r169-contact-picker-dark.png` |
| Lager-Picker mit Artikeln (Preis, Bestand, Einheit, „Übernehmen“) | `r169-stock-picker-light.png` | `r169-stock-picker-dark.png` |
| Zwei Übernahmen desselben Artikels im offenen Picker | `r169-stock-picker-twice-light.png` | — |
| Formular mit zwei gleichen Lagerpositionen (39,80 € netto, 7,56 € MwSt., 47,36 € brutto) | `r169-stock-duplicate-light.png` | `r169-stock-duplicate-dark.png` |
| Gespeicherte Rechnung 2026-0008 (Entwurf, Empfänger Einkauf Nordlicht, beide Positionen) | `r169-invoice-saved-light.png` | `r169-invoice-saved-dark.png` |
| Lager-Picker leer (keine Artikel, Hinweis) | `r169-stock-empty-light.png` | `r169-stock-empty-dark.png` |
| Rechnungsformular ohne Kontakte (Hinweis, Speichern gesperrt) | `r169-contacts-empty-light.png` | `r169-contacts-empty-dark.png` |

## Sicht- und Funktionsprüfung

- Kontakt → Rechnung: Im neuen Formular zeigt die Kundenkarte Name, Firma, Anschrift, USt-IdNr.
  und E-Mail/Telefon des gewählten Kontakts; die Auswahl listet beide vorhandenen Kontakte. Der
  Empfänger wird beim Speichern als Snapshot festgehalten (Schema v31, `invoice_recipient_snapshots`),
  spätere Kontaktänderungen verändern gespeicherte Rechnungen nicht.
- Lager → Rechnung: „Aus Lager übernehmen“ öffnet den Vordergrund-Picker mit Artikelname, SKU,
  Preis sowie Bestand und Einheit. „Übernehmen“ fügt eine Position mit Preis, Menge 1 und
  Steuersatz ein; der Picker bleibt offen und nimmt denselben Artikel mehrfach an. Nach
  „Schließen“ steht die Rechnung mit beiden Positionen und korrekter Summe im Formular und lässt
  sich als Entwurf speichern.
- Leere Zustände: ohne Artikel erklärt der Picker, dass im Lager nichts vorhanden ist; ohne
  Kontakte erklärt das Formular, dass zuerst ein Kontakt angelegt werden muss, und verweigert das
  Speichern mit klarer Meldung.
- Tastatur: Escape schließt zuerst den Lager-Picker bzw. die offene Kontaktliste und erst danach
  das Formular; die Belege zeigen Formular und Picker in beiden Designs vollständig lesbar.
