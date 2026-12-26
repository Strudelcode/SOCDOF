# Browser-Beleg Runde 187 (2026-12-26)

Web-Build `trunk build --release`, ausgeliefert über `python3 -m http.server 3001 --directory crates/web/dist`.
Frisches Konto im Browser angelegt (Deutsch, Konto „Ada Tester“), Modul **Therapie** im App Store aktiviert und angeheftet. Viewport 1024×659. Alle Belege mit echten Klicks, Mausbewegungen und Tastendrücken aufgenommen; Eingaben in egui-Feldern als echte Tastendrücke. Klickpfad: Anmeldung → App Store → Therapie (Kassenbuch) → App Store (Suche/App-Pakete) → Kontakte → Dashboard → Kontakte.

## Belege

| Beleg | Zustand | Geprüft im Bild |
| --- | --- | --- |
| `r187-therapy-overview-light.png` | Hell, Therapie Übersicht | Tab-Leiste mit aktivem Primary-Tab **Übersicht**, inaktiven Ghost-Tabs, 4-px-Abstand, 40-px-Höhe und Radius 12 |
| `r187-therapy-ledger-empty-light.png` | Hell, Reiter Steuerberater | Gleiche Tab-Leiste; aktiver Tab **Steuerberater** |
| `r187-therapy-ledger-empty-action-light.png` | Hell, leerer Monat | Leerzustand „Keine Buchungen in diesem Monat“ mit Satz und Aktion **Neue Buchung** |
| `r187-therapy-entry-dialog-light.png` | Hell, Klick auf **Neue Buchung** | Dialog „Manuelle Buchung“ in einheitlicher Formularbreite 560 px; Escape schließt |
| `r187-therapy-ledger-empty-action-dark.png` | Dunkel, leerer Monat | Gleicher Leerzustand und gleiche Aktion im dunklen Thema |
| `r187-therapy-ledger-nomatch-light.png` | Hell, Suche `zzz` | Leerzustand „Keine Treffer“ mit Aktion **Filter zurücksetzen** |
| `r187-therapy-ledger-nomatch-dark.png` | Dunkel, Suche `zzz` | Gleicher Zustand im dunklen Thema |
| `r187-therapy-reset-light.png` | Hell, nach Klick auf **Filter zurücksetzen** | Suche geleert, Monat wieder leer mit **Neue Buchung**; kein ungewollter Dialog |
| `r187-therapy-reset-dark.png` | Dunkel, nach Klick auf **Filter zurücksetzen** | Gleiches Ergebnis im dunklen Thema, Aktion und Tabs sichtbar |
| `r187-focus-light.png` | Hell, Tastaturfokus | Sichtbarer Fokusring nach Tab-Druck auf dem Fenster-Knopf |
| `r187-appstore-empty-light.png` | Hell, App Store Suche `zzz` | Tab-Leiste **Alle Apps (20)** / **App-Pakete (4)** mit Primary/Ghost; Leerzustand „Kein Modul gefunden“ mit **Filter zurücksetzen** |
| `r187-appstore-reset-light.png` | Hell, nach Reset | Modulkatalog wieder sichtbar, gleiche Tab-Leiste |
| `r187-appstore-bundles-empty-light.png` | Hell, Reiter App-Pakete, Suche `zzz` | Leerzustand „Kein App-Paket gefunden“ mit **Filter zurücksetzen** |
| `r187-appstore-dark.png` | Dunkel, App Store | Gleiche Tabs (App-Pakete aktiv), Karten und Abstände im dunklen Thema |
| `r187-contacts-new-dark.png` | Dunkel, Klick auf **Neuer Kontakt** im Leerzustand | Assistent „Neuer Kontakt“ geöffnet |
| `r187-contacts-nomatch-dark.png` | Dunkel, Kontakte Suche `zzz` | „Keine Treffer“ mit **Filter zurücksetzen** |
| `r187-contacts-empty-light.png` | Hell, nach Reset | „Noch keine Kontakte“ mit Satz und Aktion **Neuer Kontakt** |
| `r187-dashboard-light.png` | Hell, Dashboard mit leerem Konto | Leerzustand „Noch keine Daten“ mit Satz und Aktion **Neuer Kontakt** |
| `r187-dashboard-dark.png` | Dunkel, Dashboard | Gleicher Leerzustand und gleiche Aktion im dunklen Thema |
| `r187-dashboard-to-contact-light.png` | Hell, Klick auf **Neuer Kontakt** im Dashboard | Wechsel in den Kontakte-Assistenten; Modul-Verknüpfung funktioniert |

## Ablauf

1. Frisches Konto „Ada Tester“ (`ada187`) über die Einrichtung angelegt (Deutsch, Passwort `Testpass123!`, Sicherheitsantwort `Fido`), angemeldet.
2. Im App Store **Therapie** aktiviert und angeheftet, Seite neu geladen, Therapie vom Desktop geöffnet, Reiter **Steuerberater** geöffnet. Leerzustand mit **Neue Buchung** geprüft; Klick öffnet den Dialog in 560 px. Schließen mit Escape.
3. Suche `zzz` eingegeben: „Keine Treffer“ mit **Filter zurücksetzen**. Klick setzt Suche und Kanal-Filter zurück und zeigt wieder **Neue Buchung**, ohne Folgeaktion. Hell und dunkel geprüft.
4. Tastaturfokus mit Tab geprüft: Fokusring sichtbar.
5. App Store geöffnet: Tab-Leiste Primary/Ghost mit 4-px-Abstand, Suche `zzz` → „Kein Modul gefunden“ mit Reset; Klick stellt den Katalog wieder her. Reiter **App-Pakete** mit Suche `zzz` → „Kein App-Paket gefunden“ mit Reset. Hell und dunkel geprüft.
6. Kontakte geöffnet: leerer Zustand mit **Neuer Kontakt**; Klick öffnet den Assistenten. Suche `zzz` → „Keine Treffer“ mit Reset; Klick stellt den leeren Zustand wieder her. Hell und dunkel geprüft.
7. Dashboard über die Suche der Taskleiste geöffnet: leerer Zustand mit **Neuer Kontakt**; Klick wechselt in den Kontakte-Assistenten. Hell und dunkel geprüft.
8. Abschließende Bedienung (Dashboard-Aktion, Escape, Reload) mit `page.on('pageerror')` und `page.on('console')` überwacht: 0 `pageerror`-Ereignisse und 0 `console.error`-Meldungen.

## Konsole

0 JS-Ausnahmen. Der Browser-Standardabruf `/favicon.ico` der Vorschau liefert wie in den Vorrunden 404 (kein JS-Fehler); GPU-Warnungen des Vorschau-Browsers sind keine Anwendungsfehler.

## Hinweise

- Der Dialog „Neue Buchung“ öffnet per Aktion im Leerzustand direkt `state.ledger.entry_open`; der Klick löst keinen zweiten Knopf an derselben Stelle aus (eigene stabile ID je Aktion).
- Die Tastatur-Fokusringe auf Aktionsknöpfen und Tabs kommen aus dem gemeinsamen `components`-Kit; die Tab-Bars teilen jetzt Primary/Ghost, 40 px Höhe, Radius 12 und 4 px Abstand.
- Leerzustände mit Aktion nutzen den neuen gemeinsamen Baustein `components::empty_state_action`.
