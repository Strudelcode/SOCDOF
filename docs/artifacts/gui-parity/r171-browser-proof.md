# Runde 171 — Browser-Belege (hell/dunkel)

Aufgenommen mit `trunk build --release` (Web-Host) in Chromium 1440 × 900, Oberfläche Deutsch.
Zwei Fixtures (Schema v33):
- `/tmp/r171-data.sqlite`: Kontakt „Einkauf Nordlicht“, Angebot `ANG/2026/0001` (Entwurf, zwei Positionen: Beratungspaket Q1 2 × 150,00 € und Einführung Workshop 1 × 450,00 €, brutto 865,73 €, Notiz „Gültig 30 Tage, inklusive Abstimmung.“, eingefrorener Empfänger-Snapshot), Angebot `ANG/2026/0002` (Entwurf ohne Positionen).
- `/tmp/r171-no-offers.sqlite`: gleiche Stammdaten, keine Angebote.

## Belege

| Ansicht | Hell | Dunkel |
|---|---|---|
| Rechnungsliste mit neuem Werkzeugleisten-Knopf „Angebote“ | `r171-invoices-toolbar-light.png` | `r171-invoices-toolbar-dark.png` |
| Angebotsliste (Dokumentenliste) mit Chips Alle/Entwurf/Übernommen, Suche und Entwürfen `ANG/2026/0002`, `ANG/2026/0001` | `r171-offer-list-light.png` | `r171-offer-list-dark.png` |
| Angebotsliste ohne Angebote (Leerzustand „Noch keine Angebote“ mit „Neues Angebot“) | `r171-offer-empty-list-light.png` | `r171-offer-empty-list-dark.png` |
| Angebots-Editor (Kontakt, Datum, gültig bis, Betreff, Notiz, Positionen, Hinzufügen/Entfernen, Speichern/Abbrechen) | `r171-offer-editor-light.png` | `r171-offer-editor-dark.png` |
| Umwandlungsdialog für `ANG/2026/0001` mit Empfänger, Summe, Hinweis und nächster Rechnungsnummer `INV/2026/0001` | `r171-offer-convert-dialog-light.png` | `r171-offer-convert-dialog-dark.png` |
| Umwandlungsdialog für `ANG/2026/0002` ohne Positionen: Hinweis „Dieses Angebot hat keine Positionen …“, kein Umwandeln-Knopf | `r171-offer-empty-light.png` | `r171-offer-empty-dark.png` |
| Neue Rechnung `INV/2026/0001` nach Umwandlung: Positionen, Mengen, Preise, Empfänger „Einkauf Nordlicht“, Notiz und Erfolgs-Badge „Angebot in Rechnung übernommen · INV/2026/0001“ | `r171-offer-invoice-light.png` | `r171-offer-invoice-dark.png` |
| Angebotsliste nach der Umwandlung: `ANG/2026/0001` mit Badge „In Rechnung übernommen“ und „Rechnung INV/2026/0001“, kein Umwandeln-Knopf mehr; `ANG/2026/0002` weiter als Entwurf | `r171-offer-converted-list-light.png` | `r171-offer-converted-list-dark.png` |

## Sicht- und Funktionsprüfung

- Angebot → Rechnung: „In Rechnung umwandeln“ öffnet den Vordergrunddialog mit Zusammenfassung und
  der nächsten Rechnungsnummer aus dem Nummernkreis der Rechnungen (`INV/YYYY/NNNN`). Nach „Umwandeln“
  entsteht eine neue Rechnung mit Positionen, Mengen, Preisen, Steuer, Notiz, Betreff und dem
  eingefrorenen Empfänger-Snapshot des Angebots. Die Angebotsnummer bleibt am Angebot; die neue
  Rechnung trägt `INV/2026/0001`.
- Status und Doppelumwandlung: Nach der Umwandlung wechselt die Ansicht in die neue Rechnung und
  zeigt das Badge „Angebot in Rechnung übernommen · INV/2026/0001“. In der Angebotsliste steht
  `ANG/2026/0001` mit Badge „In Rechnung übernommen“ und dem Verweis „Rechnung INV/2026/0001“;
  der Umwandeln-Knopf fehlt. Ein zweiter Lauf wird zusätzlich in der Domäne abgelehnt
  (`validate_conversion` und Test `offer_conversion_keeps_the_frozen_recipient_and_rejects_a_second_run`).
- Empfänger-Snapshot: Die Umwandlung kopiert den in `offer_recipient_snapshots` eingefrorenen
  Empfänger in den Rechnungs-Snapshot; spätere Änderungen am Kontakt „Einkauf Nordlicht“ ändern
  weder das Angebot noch die neue Rechnung. Das Deckt der Test
  `offer_conversion_keeps_the_frozen_recipient_and_rejects_a_second_run` ab; im Beleg steht der
  Empfänger „Einkauf Nordlicht“ in Angebot und Rechnung.
- Leere Zustände und Fehlerfälle: `ANG/2026/0002` ohne Positionen öffnet den Dialog mit klarem
  Hinweis und ohne Umwandeln-Knopf; die leere Angebotsliste zeigt „Noch keine Angebote“ mit
  „Neues Angebot“. Ein bereits umgewandeltes Angebot wird in Domäne und Store abgelehnt; ein
  Fehler beim Anlegen der Zielrechnung hält den Dialog offen und meldet „Die Rechnung konnte nicht
  angelegt werden. Bitte erneut versuchen.“ (Fehlerpfad `convert_offer` / `offers_error_convert`,
  geprüft in `offer_document_list_converts_a_draft_into_an_invoice_and_marks_it` und
  `offer_conversion_keeps_the_frozen_recipient_and_rejects_a_second_run`).
- Tastatur: Die Dialoge laufen über `modal_foreground` wie die übrigen Vordergrund-Dialoge; Escape
  schließt zuerst ein offenes Popup, dann den Editor bzw. Umwandlungsdialog. Escape auf der
  Angebotsliste wechselt zurück zu den Rechnungen. Der Test
  `offer_dialogs_close_on_escape_and_keep_the_list` prüft Editor, Umwandlungsdialog und Liste.
- Sichtprüfung: Alle Belege hell und dunkel angesehen; Texte, Badges, Chips und Schaltflächen sind
  in beiden Designs vollständig lesbar, der Umwandlungsdialog liegt über der Liste und die neue
  Rechnung zeigt die übernommenen Positionen und den Erfolgs-Badge.
