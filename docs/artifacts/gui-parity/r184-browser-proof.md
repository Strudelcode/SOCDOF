# Browser-Beleg Runde 184 (2026-12-26)

Web-Build `trunk build --release`, ausgeliefert über `python3 -m http.server 3001 --directory crates/web/dist`.
Frisches Konto im Browser angelegt (Deutsch, Konto „Ada Tester“), Modul **Therapie** im App Store aktiviert und angeheftet, Reiter **Steuerberater** geöffnet. Viewport 1024×659. Alle Belege mit echten Klicks und Tastendrücken aufgenommen.

## Steuerberater-Kassenbuch

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r184-therapy-ledger-empty-light.png` | Hell, Februar 2026 ohne Buchungen | Reiter „Steuerberater“, Jahres-/Monatswechsel, Aktionen „Anfangssaldo / Neue Buchung / CSV (Monat) / Excel (Jahr)“, Kennzahlen (Übertrag 75,00 € aus dem Vormonat), Leerzustand „Keine Buchungen in diesem Monat“ mit Hinweis |
| `r184-therapy-ledger-empty-dark.png` | Dunkel, gleicher Zustand | Gleiche Inhalte im dunklen Thema |
| `r184-therapy-ledger-saved-light.png` | Hell, Januar 2026 mit manueller Buchung | Grünes Badge „Kassenbuch gespeichert“, Kennzahlen Übertrag 100,00 € / Einnahmen 0,00 € / Ausgaben 25,00 € / Endbestand 75,00 €, Kasse 75,00 € · Bank 0,00 €, Tabellenzeile `2026-01-15 Praxisbedarf Kasse – 25,00 €` |
| `r184-therapy-ledger-saved-dark.png` | Dunkel, gleicher Zustand | Gleiche Werte und Tabellenzeile im dunklen Thema |
| `r184-therapy-ledger-filter-dark.png` | Dunkel, Filter „Bank“ im Januar | Nur die Kassenbuchung vorhanden, Filter „Bank“ aktiv, Leerzustand „Keine Treffer für Suche und Filter“ |
| `r184-therapy-ledger-error-light.png` | Hell, „Neue Buchung“ ohne Beschreibung gespeichert | Dialog bleibt offen, roter Hinweis „Bitte eine Beschreibung eingeben.“ im Dialog und als Badge; Datum, Art und Konto bleiben erhalten |
| `r184-therapy-ledger-opening-light.png` | Hell, Dialog „Anfangssaldo bearbeiten“ | Felder „Kasse zu Jahresbeginn“ und „Bank zu Jahresbeginn“ |

## Ablauf

1. Anfangssaldo: Kasse `100,00`, Bank `200,00` eingegeben und gespeichert (Dialog `r184-therapy-ledger-opening-light.png`); Wert erscheint als Übertrag und bleibt nach Neuladen erhalten.
2. Manuelle Buchung: „Neue Buchung“ geöffnet, zuerst ohne Beschreibung gespeichert (Fehlerfall, Dialog bleibt offen), dann Datum `2026-01-15`, Beschreibung `Praxisbedarf`, Betrag `25,00`, Art „Ausgabe“, Konto „Kasse“ eingegeben und gespeichert; erscheint in der Tabelle, Ausgaben und Endbestand rechnen mit.
3. Monatswechsel: über `›` von Januar auf Februar 2026 gewechselt; Übertrag übernimmt den Kassenstand (75,00 €), Februar zeigt den Leerzustand.
4. Filter: „Bank“ aktiviert; die Kassenbuchung wird ausgeblendet und der „Keine Treffer“-Zustand erscheint; danach zurück auf „Alle“.
5. Exporte: Klick auf **CSV (Monat)** lädt `Kassenbuch_Praxis_2026_1_Januar.csv`, Klick auf **Excel (Jahr)** lädt `Ein_und_Ausgaben_Praxis_2026.xls` (Download-Ereignisse im Browser mit Dateinamen erfasst).

## Konsole

Während der Bedienung erfasst: 0 `pageerror`-Ereignisse und 0 `console.error`-Meldungen. Keine JS-Ausnahmen.

## Hinweise

- Das Modul „Therapie“ war im frischen Konto nicht angeheftet und wurde wie in der Vorlage über den App Store gesucht, aktiviert und mit der Nadel angeheftet; danach Neuladen und Öffnen der Kachel.
- Eingaben in Datums-, Text- und Betragsfeldern erfolgten als echte Tastendrücke, Klicks mit Mausbewegung, Druck und Loslassen.
