# Runde 172 — Dialog-Layer, Angebotsvorschau und -druck (hell/dunkel)

Aufgenommen mit `trunk build --release` (Web-Host) in Chromium 1440 × 900, Oberfläche Deutsch.
Fixture: `/tmp/r171-data.sqlite` (Schema v33) mit Kontakt „Einkauf Nordlicht“, Angebot `ANG/2026/0001`
(Entwurf, zwei Positionen, brutto 865,73 €, Gültig bis 21.01.2027, eingefrorener Empfänger-Snapshot)
und Angebot `ANG/2026/0002` (Entwurf ohne Positionen).

## Vorher/Nachher des Dialog-Problems

Ablauf im Browser: **Angebote** öffnen → **In Rechnung umwandeln** bei `ANG/2026/0002` öffnen und mit
Escape schließen → **Bearbeiten** bei `ANG/2026/0001` öffnen und **Abbrechen** → **In Rechnung
umwandeln** bei `ANG/2026/0001` öffnen → auf **Umwandeln** klicken.

| Zustand | Hell | Dunkel |
|---|---|---|
| Vorher: Dialog geöffnet, vor dem Klick auf „Umwandeln“ | `r172-before-dialog-open-light.png` | `r172-before-dialog-open-dark.png` |
| Vorher: nach dem Klick auf „Umwandeln“ — der graue Scrim liegt über der Dialogkarte, der Klick kommt nicht an, der Dialog bleibt offen | `r172-before-dialog-blocked-light.png` | `r172-before-dialog-blocked-dark.png` |
| Nachher: zweiter Umwandlungsdialog geöffnet, Karte liegt über dem Scrim | `r172-after-dialog-open-light.png` | `r172-after-dialog-open-dark.png` |
| Nachher: nach dem Klick auf „Umwandeln“ — der Klick kommt an, die Rechnung `INV/2026/0001` mit Erfolgs-Badge öffnet sich | `r172-after-dialog-click-arrived-light.png` | `r172-after-dialog-click-arrived-dark.png` |

Ursache: `modal_foreground` in `crates/ui/src/components.rs` legte den Scrim mit einer festen ID
(`socdof-modal-foreground-scrim`) und `Order::Foreground` an, dieselbe Schicht wie die Dialogkarte.
egui sortiert Schichten stabil nach `(order, wants_to_be_on_top)`; ein ausgeblendeter Dialog verliert
`wants` und sortiert vor den geteilten Scrim. Beim Wiederöffnen blieb diese Reihenfolge: Der Scrim lag
über der Dialogkarte und fing alle Mausklicks ab, Tastatur und Escape gingen weiter. Fix: Jeder Dialog
bekommt einen eigenen Scrim (`Id::new(("socdof-modal-foreground-scrim", title))`), der immer zusammen
mit der Karte gezeigt und versteckt wird. Regressionstest:
`components::tests::a_reopened_foreground_dialog_takes_pointer_clicks_again` (Dialog A öffnen,
schließen, Dialog B öffnen, schließen, A wieder öffnen, Pointerklick muss ankommen; vor dem Fix
`clicks=0`, danach `clicks=1`).

## Angebotsvorschau und Druck

| Ansicht | Hell | Dunkel |
|---|---|---|
| Angebotsliste mit neuem Knopf **Vorschau** bei jedem Angebot | `r172-offer-list-light.png` | `r172-offer-list-dark.png` |
| Vorschau `ANG/2026/0001`: Firma, Titel „Angebot“, Nummer, Datum, **Gültig bis**, Status, eingefrorener Empfänger „Einkauf Nordlicht“ mit USt-IdNr., Dateifeld und „PDF speichern“ | `r172-offer-preview-light.png` | `r172-offer-preview-dark.png` |
| Nach **PDF speichern**: Hinweis „PDF gespeichert: Angebot-ANG-2026-0001.pdf“ | `r172-offer-preview-saved-light.png` | `r172-offer-preview-saved-dark.png` |

Die Vorschau ist scrollbar; unter dem Empfänger folgen Betreff, Positionen, Summen und Notiz. Der
Browser-Download `Angebot-ANG-2026-0001.pdf` wurde im Skript aufgefangen und geprüft: `%PDF-1.4`,
3109 Bytes, Inhalt mit „Angebot“, `ANG/2026/0001`, „Angebotsdatum: 22.12.2026“, „Gültig bis:
21.01.2027“, Empfänger „Einkauf Nordlicht / Hafenstraße 4 / 20457 Hamburg / Deutschland“, beiden
Positionen, Netto 727,50 €, MwSt. 138,23 €, Gesamt 865,73 € und der Notiz.

## Was zusätzlich geprüft wurde

- Regressionstest: `a_reopened_foreground_dialog_takes_pointer_clicks_again` in `components::tests`.
- PDF: `offer_print::tests::offer_pdf_contains_number_validity_recipient_and_positions` (Nummer,
  Datum, Gültigkeit, Empfänger und Positionen im PDF-Text).
- Vorschau mit eingefrorenem Empfänger:
  `invoices::tests::offer_preview_shows_validity_and_frozen_recipient_and_prints_pdf` (Vorschau zeigt
  Nummer, Gültigkeit, Datum und den alten Empfänger „Altname GmbH / Alte Straße 1“, nicht den
  geänderten Kontakt „Neuname AG / Neue Straße 9“; PDF enthält denselben Snapshot und die Nummer).
- Alle vier Sprachen: 12 neue `offers_*`-Keys in `de`, `en`, `fr`, `es`; Katalog mit 3.942 Keys neu
  erzeugt, `i18n`-Tests grün.
- Sichtprüfung: Alle Belege hell und dunkel angesehen. Vorher ist der Scrim über der Dialogkarte
  sichtbar und der Klick wirkungslos; nachher liegt die Karte frei über dem Scrim und der Klick
  wandelt um. Die Vorschau ist in beiden Designs vollständig lesbar, der Speichern-Hinweis erscheint
  im Dialog.
