# Runde 168 — Browser-Belege (hell/dunkel)

Aufgenommen mit `trunk build --release` (Web-Host) in Chromium 1440 × 900, Oberfläche Deutsch,
Fixture mit Rechnung 2026-0007, Kontakt, Flotte (1 Fahrzeug/Fahrt/Tankbeleg), Restaurant
(11 Gerichte, 1 bezahlte Bestellung) und Pins für Flotte, Restaurant und Editor. Leere Zustände
mit einem Fixture ohne Flotteneinträge, ohne Restaurant-Bestellung bzw. ohne Gerichte.

## Belege

| Ansicht | Hell | Dunkel |
|---|---|---|
| Kontaktdetail | `r168-contacts-light.png` | `r168-contacts-dark.png` |
| Rechnungsdetail | `r168-invoice-light.png` | `r168-invoice-dark.png` |
| Einstellungen | `r168-settings-light.png` | `r168-settings-dark.png` |
| Editor | `r168-editor-light.png` | `r168-editor-dark.png` |
| Textwerk | `r168-textwerk-light.png` | `r168-textwerk-dark.png` |
| App-Store-Detaildialog | `r168-appstore-dialog-light.png` | `r168-appstore-dialog-dark.png` |
| App-Store-Dialog mit Tastaturfokus | — | `r168-appstore-focus-dark.png` |
| App-Store nach Escape | — | `r168-appstore-after-escape-dark.png` |
| Flotte Fahrtenbuch | `r168-fleet-trips-light.png` | `r168-fleet-trips-dark.png` |
| Flotte Fahrzeuge | `r168-fleet-vehicles-light.png` | `r168-fleet-vehicles-dark.png` |
| Flotte Tankbelege | `r168-fleet-fuel-light.png` | `r168-fleet-fuel-dark.png` |
| Flotten-Formular (Dialog) | `r168-fleet-form-light.png` | `r168-fleet-form-dark.png` |
| Flotten-Formular mit Tastaturfokus | — | `r168-fleet-form-focus-dark.png` |
| Flotte nach Escape | — | `r168-fleet-form-after-escape-dark.png` |
| Restaurant Tische | `r168-restaurant-light.png` | `r168-restaurant-dark.png` |
| Restaurant Speisekarte | `r168-restaurant-menu-light.png` | `r168-restaurant-menu-dark.png` |
| Restaurant Bestellhistorie | `r168-restaurant-history-light.png` | `r168-restaurant-history-dark.png` |
| Flotte leer (Fahrtenbuch/Fahrzeuge/Tankbelege) | `r168-fleet-empty-{trips,vehicles,fuel}-light.png` | `r168-fleet-empty-{trips,vehicles,fuel}-dark.png` |
| Restaurant Speisekarte leer | `r168-restaurant-menu-empty-light.png` | `r168-restaurant-menu-empty-dark.png` |
| Restaurant Bestellhistorie leer | `r168-restaurant-history-empty-light.png` | `r168-restaurant-history-empty-dark.png` |

## Sicht- und Tastaturprüfung

- App-Store-Detail, Flottenformulare und Lagerjournal-Dialog liegen als `Order::Foreground`-Fläche
  über der Modul-Ebene und sind in beiden Designs vollständig sichtbar; vorher lagen sie hinter dem
  Fenster.
- Füllfarben von Danger-, Warning- und Success-Knöpfen, aktiven Chips und Icon-Kacheln tragen
  `theme::contrast_text` (dunkle Tinte auf hellen Füllungen, Weiß auf dunklen); die helle Palette
  wurde für WCAG AA (≥ 4,5:1) nachgezogen, Test
  `palette_text_and_status_colours_keep_wcag_aa_contrast`.
- Tastatur: Tab im App-Store-Dialog und im Flottenformular zeigt den Fokusring auf dem nächsten
  Bedienelement; Escape schließt den Dialog und gibt den Fokus an den Auslöser zurück
  (`r168-appstore-focus-dark`, `r168-appstore-after-escape-dark`,
  `r168-fleet-form-focus-dark`, `r168-fleet-form-after-escape-dark`).
