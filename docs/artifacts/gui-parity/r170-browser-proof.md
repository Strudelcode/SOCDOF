# Runde 170 — Browser-Belege (hell/dunkel)

Aufgenommen mit `trunk build --release` (Web-Host) in Chromium 1440 × 900, Oberfläche Deutsch.
Drei Fixtures:
- `/tmp/r170-data.sqlite`: Kontakte „Einkauf Nordlicht / Nordlicht Handels GmbH“ und „Muster GmbH“, Kilometersatz 50 Cent (0,50 €/km), Fahrzeug „HH-F 204“ mit Kontakt „Einkauf Nordlicht“, Fahrt 20.12.2026 Hamburg – Lübeck (60 km, Kontakt am Fahrzeug), dazu Fahrzeug „M-SO 2026“ ohne Kontakt und Fahrt 21.12.2026 Berlin – Potsdam (25 km, ohne Kontakt).
- `/tmp/r170-empty-trips.sqlite`: gleiche Stammdaten, aber keine Fahrten im Fahrtenbuch.
- `/tmp/r170-no-rate.sqlite`: Fahrten vorhanden, aber `fleet_km_rate_cents` ist `null` (kein Kilometersatz gesetzt).

## Belege

| Ansicht | Hell | Dunkel |
|---|---|---|
| Neues Rechnungsformular mit Knopf „Aus Fahrtenbuch übernehmen“ neben „Aus Lager übernehmen“ | `r170-invoice-form-light.png` | — |
| Fahrtenbuch-Picker mit zwei Fahrten, Kontaktstatus und Preisvorschau (25 km × 0,50 € = 12,50 €; 60 km × 0,50 € = 30,00 €) | `r170-trip-picker-light.png` | `r170-trip-picker-dark.png` |
| Fahrt ohne Kontakt übernommen: Empfänger leer, Hinweis „Diese Fahrt hat keinen Kontakt. Wähle oben einen Empfänger.“ | `r170-trip-no-contact-light.png` | `r170-trip-no-contact-dark.png` |
| Übernommene Fahrt als Position (20.12.2026 · Hamburg – Lübeck · HH-F 204, 60 km × 0,50 € = 30,00 €) | `r170-trip-lines-light.png` | `r170-trip-lines-dark.png` |
| Empfänger automatisch aus dem Fahrzeugkontakt „Einkauf Nordlicht“ | `r170-trip-contact-light.png` | `r170-trip-contact-dark.png` |
| Gespeicherte Rechnung 2026-0008 (Entwurf, Empfänger Einkauf Nordlicht, Fahrtposition 30,00 € netto, 5,70 € MwSt., 35,70 € brutto) | `r170-trip-invoice-saved-light.png` | `r170-trip-invoice-saved-dark.png` |
| Fahrtenbuch-Picker ohne Fahrten (Leerzustand „Keine Fahrten im Fahrtenbuch“) | `r170-trip-empty-light.png` | `r170-trip-empty-dark.png` |
| Fahrtenbuch-Picker ohne Kilometersatz („Kein Kilometersatz gesetzt“, Hinweis auf die Einstellungen) | `r170-trip-rate-missing-light.png` | `r170-trip-rate-missing-dark.png` |
| Einstellungen, Abschnitt Allgemein: Feld „Kilometersatz“ mit Wert 0,50 und Vorschau „0,50 € pro km“ | `r170-settings-km-rate-light.png` | `r170-settings-km-rate-dark.png` |

## Sicht- und Funktionsprüfung

- Flotte → Rechnung: „Aus Fahrtenbuch übernehmen“ öffnet den Vordergrund-Picker mit den Fahrten
  (Datum, Strecke, Fahrzeug, Kontaktstatus, Preisvorschau aus dem gespeicherten Kilometersatz).
  „Übernehmen“ fügt die Fahrt als Position mit Datum, Strecke, Fahrzeug und gespeichertem
  Kilometersatz als Einzelpreis ein (Menge = km, 19 % MwSt.); der Picker bleibt offen und nimmt
  weitere Fahrten an. Im Beleg steht die gespeicherte Position mit 60 km × 0,50 € = 30,00 € netto.
- Empfänger: Die Fahrt Hamburg – Lübeck trägt keinen eigenen Kontakt; der Empfänger kommt deshalb
  aus dem Kontakt des Fahrzeugs „HH-F 204“ („Einkauf Nordlicht“) und ist im Formular ausgewählt.
  Die Fahrt Berlin – Potsdam hat weder Fahrt- noch Fahrzeugkontakt; der Empfänger bleibt leer mit
  dem kurzen Hinweis. Ein späterer Wechsel des Kilometersatzes in den Einstellungen ändert die
  gespeicherte Rechnung nicht, weil der Satz als Einzelpreis in der Position eingefroren ist
  (zusätzlich im UI-Test `trip_picker_adds_trips_with_rate_freezes_it_and_uses_the_contact`).
- Einstellungen: Das Feld „Kilometersatz“ steht im Abschnitt Allgemein bei der Währung und zeigt
  die Vorschau in der Profilwährung (0,50 € pro km); gespeichert wird in Cent im Firmenprofil
  (`fleet_km_rate_cents`). Ein leeres Feld bedeutet „kein Satz gesetzt“ und wird im Picker als
  Leerzustand erklärt.
- Leere Zustände: Der Picker erklärt sowohl das leere Fahrtenbuch als auch den fehlenden
  Kilometersatz in beiden Designs vollständig lesbar.
- Tastatur: Escape schließt zuerst den Fahrtenbuch-Picker und erst danach das Rechnungsformular;
  die Picker-Fläche fängt den Fokus wie die übrigen Vordergrund-Dialoge ab.
